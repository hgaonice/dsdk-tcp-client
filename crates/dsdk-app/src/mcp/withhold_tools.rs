//! MCP 批量代扣回盘工具定义与执行（list_banks / parse_send_file / generate_return_file）

use dsdk_core::{
    ALL_WITHHOLD_BANKS, RETURN_STATUS_PRESETS, SEND_COLUMNS, WithholdBank, generate_return_bytes,
    parse_send_file, return_status_label,
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn schema_items() -> Vec<Value> {
    vec![
        json!({
            "name": "dsdk_withhold_list_banks",
            "description": "列出批量代扣回盘支持的 7 家银行（001建行/002工行/004中行/006兴业/008交行/009农商/010邮储）、送盘 10 列表头与 11 种回盘状态码（2000成功/2041余额不足/2099未作代扣等）。",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "dsdk_withhold_parse_send_file",
            "description": "按银行解析本地批量代扣送盘文件（SC*.TXT），返回表头、总笔数、建议回盘文件名与逐户明细（支持 limit 分页）。",
            "inputSchema": {
                "type": "object",
                "required": ["bank_code", "input_path"],
                "properties": {
                    "bank_code": { "type": "string", "description": "银行码：001/002/004/006/008/009/010" },
                    "input_path": { "type": "string", "description": "送盘文件本地路径" },
                    "sm4_key": { "type": "string", "description": "可选，建行 001 SM4-GCM 32位Hex密钥（不传读环境变量 DSDK_CCB_SM4_GCM_KEY）" },
                    "limit": { "type": "integer", "description": "返回最大明细行数，默认 100" }
                }
            }
        }),
        json!({
            "name": "dsdk_withhold_generate_return_file",
            "description": "根据银行送盘文件生成对应银行格式的回盘文件（YH*.TXT），支持批量默认状态与按行号/户号单独指定每户回盘状态。",
            "inputSchema": {
                "type": "object",
                "required": ["bank_code", "input_path"],
                "properties": {
                    "bank_code": { "type": "string", "description": "银行码：001/002/004/006/008/009/010" },
                    "input_path": { "type": "string", "description": "送盘文件本地路径" },
                    "output_path": { "type": "string", "description": "可选，输出回盘路径；默认生成在送盘同目录 YH{bank}{date}.TXT" },
                    "default_status": { "type": "string", "description": "批量默认回盘状态码，默认 2000（成功）" },
                    "row_statuses": { "type": "object", "description": "可选，按行号(1起)或户号覆盖单户状态，如 {\"2\":\"2041\",\"100001\":\"2099\"}", "additionalProperties": { "type": "string" } },
                    "sm4_key": { "type": "string", "description": "可选，建行 001 SM4-GCM 32位Hex密钥" }
                }
            }
        }),
    ]
}

fn resolve_sm4_key(args: &Value) -> Option<String> {
    args.get("sm4_key")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .or_else(|| {
            std::env::var("DSDK_CCB_SM4_GCM_KEY")
                .ok()
                .filter(|s| !s.trim().is_empty())
        })
}

pub fn try_call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    match name {
        "dsdk_withhold_list_banks" => {
            let banks: Vec<_> = ALL_WITHHOLD_BANKS
                .iter()
                .map(|b| json!({"code": b.code(), "name": b.name(), "format": b.format_desc()}))
                .collect();
            Some(Ok(json!({
                "banks": banks,
                "sendColumns": SEND_COLUMNS,
                "returnStatuses": RETURN_STATUS_PRESETS,
            })))
        }
        "dsdk_withhold_parse_send_file" => Some(handle_parse(args)),
        "dsdk_withhold_generate_return_file" => Some(handle_generate(args)),
        _ => None,
    }
}

fn handle_parse(args: &Value) -> Result<Value, String> {
    let bank_str = args
        .get("bank_code")
        .and_then(Value::as_str)
        .ok_or("缺少 bank_code")?;
    let input_path = args
        .get("input_path")
        .and_then(Value::as_str)
        .ok_or("缺少 input_path")?;
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(100) as usize;
    let wb =
        WithholdBank::from_code(bank_str).ok_or_else(|| format!("未知代扣银行码: {}", bank_str))?;
    let bytes = std::fs::read(input_path).map_err(|e| format!("读取送盘文件失败: {}", e))?;
    let name = Path::new(input_path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("SC.TXT");
    let key = resolve_sm4_key(args);
    let doc = parse_send_file(wb, name, &bytes, key.as_deref()).map_err(|e| e.to_string())?;
    let preview: Vec<_> = doc.rows.iter().take(limit).collect();
    Ok(json!({
        "bank": wb.code(),
        "bankName": wb.name(),
        "format": wb.format_desc(),
        "sourceName": doc.source_name,
        "suggestedReturnName": doc.suggested_return_name,
        "totalRows": doc.rows.len(),
        "returnedRows": preview.len(),
        "columns": SEND_COLUMNS,
        "rows": preview,
    }))
}

fn handle_generate(args: &Value) -> Result<Value, String> {
    let bank_str = args
        .get("bank_code")
        .and_then(Value::as_str)
        .ok_or("缺少 bank_code")?;
    let input_path = args
        .get("input_path")
        .and_then(Value::as_str)
        .ok_or("缺少 input_path")?;
    let default_status = args
        .get("default_status")
        .and_then(Value::as_str)
        .unwrap_or("2000");
    let wb =
        WithholdBank::from_code(bank_str).ok_or_else(|| format!("未知代扣银行码: {}", bank_str))?;
    let bytes = std::fs::read(input_path).map_err(|e| format!("读取送盘文件失败: {}", e))?;
    let src = Path::new(input_path);
    let name = src.file_name().and_then(|s| s.to_str()).unwrap_or("SC.TXT");
    let key = resolve_sm4_key(args);
    let mut doc = parse_send_file(wb, name, &bytes, key.as_deref()).map_err(|e| e.to_string())?;
    doc.apply_batch_status(default_status)
        .map_err(|e| e.to_string())?;

    if let Some(obj) = args.get("row_statuses").and_then(Value::as_object) {
        let mut map = HashMap::new();
        for (k, v) in obj {
            map.insert(
                k.clone(),
                v.as_str()
                    .map(String::from)
                    .unwrap_or_else(|| v.to_string()),
            );
        }
        doc.apply_overrides(&map).map_err(|e| e.to_string())?;
    }

    let out_bytes = generate_return_bytes(&doc, key.as_deref()).map_err(|e| e.to_string())?;
    let out_path: PathBuf = match args
        .get("output_path")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        Some(p) => PathBuf::from(p),
        None => src
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&doc.suggested_return_name),
    };
    std::fs::write(&out_path, &out_bytes).map_err(|e| format!("写入回盘文件失败: {}", e))?;
    let (total, ok, fail) = doc.count_summary();
    Ok(json!({
        "bank": wb.code(),
        "bankName": wb.name(),
        "inputPath": input_path,
        "outputPath": out_path,
        "bytes": out_bytes.len(),
        "totalRows": total,
        "successRows": ok,
        "failRows": fail,
        "defaultStatus": default_status,
        "defaultStatusLabel": return_status_label(default_status),
    }))
}
