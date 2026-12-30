//! CLI 批量代扣回盘子命令：`dsdk cli withhold list|parse|generate`

use clap::Subcommand;
use dsdk_core::{
    ALL_WITHHOLD_BANKS, RETURN_STATUS_PRESETS, SEND_COLUMNS, WithholdBank, generate_return_bytes,
    parse_send_file, return_status_label,
};
use serde_json::json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub enum WithholdCommand {
    /// 列出支持的 7 家代扣银行格式与 11 种回盘状态码
    List {
        #[arg(long)]
        json: bool,
    },
    /// 解析送盘文件并输出结构化列表
    Parse {
        #[arg(long)]
        bank: String,
        #[arg(short = 'i', long)]
        input: PathBuf,
        #[arg(long)]
        sm4_key: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// 根据送盘文件与每户/批量状态生成回盘文件（YH*.TXT）
    Generate {
        #[arg(long)]
        bank: String,
        #[arg(short = 'i', long)]
        input: PathBuf,
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        /// 批量默认状态码（默认 2000 成功，可设 2041/2099 等）
        #[arg(long, default_value = "2000")]
        default_status: String,
        /// 单行或按户号覆盖状态，可重复传入：-s 2=2041 -s 100001=2099
        #[arg(short = 's', long = "status", value_name = "ROW_OR_CLIENT=CODE")]
        overrides: Vec<String>,
        #[arg(long)]
        sm4_key: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

fn parse_overrides(items: &[String]) -> Result<HashMap<String, String>, String> {
    let mut map = HashMap::new();
    for item in items {
        let (k, v) = item
            .split_once('=')
            .ok_or_else(|| format!("状态覆盖格式错误（应为 行号或户号=状态码）: {}", item))?;
        map.insert(k.trim().to_string(), v.trim().to_string());
    }
    Ok(map)
}

fn resolve_sm4_key(arg: Option<String>) -> Option<String> {
    arg.filter(|s| !s.trim().is_empty()).or_else(|| {
        std::env::var("DSDK_CCB_SM4_GCM_KEY")
            .ok()
            .filter(|s| !s.trim().is_empty())
    })
}

pub fn execute(cmd: WithholdCommand) -> Result<(), String> {
    match cmd {
        WithholdCommand::List { json: as_json } => {
            if as_json {
                let banks: Vec<_> = ALL_WITHHOLD_BANKS
                    .iter()
                    .map(|b| json!({"code": b.code(), "name": b.name(), "format": b.format_desc()}))
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "banks": banks,
                        "sendColumns": SEND_COLUMNS,
                        "returnStatuses": RETURN_STATUS_PRESETS,
                    }))
                    .unwrap()
                );
            } else {
                println!("=== 支持的 7 家代扣银行 ===");
                for b in ALL_WITHHOLD_BANKS {
                    println!("  {}  {}  —  {}", b.code(), b.name(), b.format_desc());
                }
                println!("\n=== 支持的 11 种回盘状态码 ===");
                for s in RETURN_STATUS_PRESETS {
                    println!("  {}  {}", s.code, s.label);
                }
            }
            Ok(())
        }
        WithholdCommand::Parse {
            bank,
            input,
            sm4_key,
            limit,
            json: as_json,
        } => {
            let wb = WithholdBank::from_code(&bank)
                .ok_or_else(|| format!("未知代扣银行码: {}", bank))?;
            let bytes = std::fs::read(&input).map_err(|e| format!("读取送盘文件失败: {}", e))?;
            let name = input
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("SC.TXT");
            let key = resolve_sm4_key(sm4_key);
            let doc =
                parse_send_file(wb, name, &bytes, key.as_deref()).map_err(|e| e.to_string())?;
            if as_json {
                let preview: Vec<_> = doc.rows.iter().take(limit).collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "bank": wb.code(),
                        "bankName": wb.name(),
                        "sourceName": doc.source_name,
                        "suggestedReturnName": doc.suggested_return_name,
                        "totalRows": doc.rows.len(),
                        "columns": SEND_COLUMNS,
                        "rows": preview,
                    }))
                    .unwrap()
                );
            } else {
                println!(
                    "银行: {} ({}) | 共 {} 户 | 建议回盘名: {}",
                    wb.name(),
                    wb.code(),
                    doc.rows.len(),
                    doc.suggested_return_name
                );
                println!("# | {}", SEND_COLUMNS.join(" | "));
                for row in doc.rows.iter().take(limit) {
                    println!("{} | {}", row.row_no, row.cells().join(" | "));
                }
            }
            Ok(())
        }
        WithholdCommand::Generate {
            bank,
            input,
            output,
            default_status,
            overrides,
            sm4_key,
            json: as_json,
        } => {
            let wb = WithholdBank::from_code(&bank)
                .ok_or_else(|| format!("未知代扣银行码: {}", bank))?;
            let bytes = std::fs::read(&input).map_err(|e| format!("读取送盘文件失败: {}", e))?;
            let name = input
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("SC.TXT");
            let key = resolve_sm4_key(sm4_key);
            let mut doc =
                parse_send_file(wb, name, &bytes, key.as_deref()).map_err(|e| e.to_string())?;
            doc.apply_batch_status(&default_status)
                .map_err(|e| e.to_string())?;
            let ov_map = parse_overrides(&overrides)?;
            doc.apply_overrides(&ov_map).map_err(|e| e.to_string())?;

            let out_bytes =
                generate_return_bytes(&doc, key.as_deref()).map_err(|e| e.to_string())?;
            let out_path = output.unwrap_or_else(|| {
                input
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join(&doc.suggested_return_name)
            });
            std::fs::write(&out_path, &out_bytes)
                .map_err(|e| format!("写入回盘文件失败: {}", e))?;
            let (total, ok, fail) = doc.count_summary();
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "bank": wb.code(),
                        "bankName": wb.name(),
                        "inputPath": input,
                        "outputPath": out_path,
                        "bytes": out_bytes.len(),
                        "totalRows": total,
                        "successRows": ok,
                        "failRows": fail,
                        "defaultStatus": default_status,
                        "defaultStatusLabel": return_status_label(&default_status),
                    }))
                    .unwrap()
                );
            } else {
                println!("✓ 回盘文件已生成: {}", out_path.display());
                println!(
                    "  银行: {} ({}) | 大小: {} B | 共 {} 户（成功 {} / 失败 {}）",
                    wb.name(),
                    wb.code(),
                    out_bytes.len(),
                    total,
                    ok,
                    fail
                );
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsdk_core::encode_gbk;

    #[test]
    fn test_cli_generate_rejects_invalid_default_status() {
        let line = "100000000201|100001|202611|22.50|22.50|0.00|测试用户A|6222020200000000001||6222000000000000001";
        let path = std::env::temp_dir().join("dsdk_cli_bad_status_SC009.txt");
        std::fs::write(&path, encode_gbk(line).unwrap()).unwrap();
        let out = std::env::temp_dir().join("dsdk_cli_bad_status_out.txt");
        let res = execute(WithholdCommand::Generate {
            bank: "009".into(),
            input: path.clone(),
            output: Some(out.clone()),
            default_status: "9".into(),
            overrides: Vec::new(),
            sm4_key: None,
            json: true,
        });
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&out);
        let err = res.unwrap_err();
        assert!(err.contains("回盘状态码非法"), "unexpected error: {err}");
    }
}
