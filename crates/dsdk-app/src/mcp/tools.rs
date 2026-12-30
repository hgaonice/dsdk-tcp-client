//! MCP 工具 Schema 定义与 12-24 业务调用实现

use dsdk_core::{
    ALL_BUS_CODES, BANK_PRESETS, BuildRequest, BusCode, Separator, build_packet,
    error_code_message, generate_bank_lsh, send_and_receive, today_trade_date,
};
use serde_json::{Value, json};
use std::collections::HashMap;

pub fn schema() -> Value {
    let mut items = vec![
        json!({
            "name": "dsdk_list_operations",
            "description": "列出 4.x 银行 TCP (DsDk) 支持的 6 家银行（002/004/006/008/009/010）与 12-24 共 11 类业务的入参字段定义、GBK 字节上限及是否写库。",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "dsdk_build_packet",
            "description": "按银行码、业务码(12-24)与动态业务参数组装 DsDk TCP 报文并校验 43B 报文头、GBK 字节长度与日期/金额格式（只读不发送）。",
            "inputSchema": {
                "type": "object",
                "required": ["bank_code", "bus_code", "params"],
                "properties": {
                    "bank_code": { "type": "string", "description": "3位银行码：002/004/006/008/009/010" },
                    "bus_code": { "type": "string", "description": "2位业务码：12-18 或 21-24" },
                    "params": { "type": "object", "additionalProperties": { "type": "string" } },
                    "bank_lsh": { "type": "string" },
                    "trade_date": { "type": "string" },
                    "account_type": { "type": "string" },
                    "separator": { "type": "string", "enum": ["pipe", "space"] }
                }
            }
        }),
        json!({
            "name": "dsdk_send_packet",
            "description": "组包并向指定银行前置机 IP:端口 发送裸 TCP (GBK) 请求，自动解析返回是否成功、结果码/失败原因、主信息 KV 与多行明细。写库业务(14/15/18/21/22/23)必须传 confirm_write=true。",
            "inputSchema": {
                "type": "object",
                "required": ["host", "port", "bank_code", "bus_code", "params"],
                "properties": {
                    "host": { "type": "string" },
                    "port": { "type": "integer" },
                    "timeout_sec": { "type": "integer" },
                    "bank_code": { "type": "string" },
                    "bus_code": { "type": "string" },
                    "params": { "type": "object", "additionalProperties": { "type": "string" } },
                    "bank_lsh": { "type": "string" },
                    "trade_date": { "type": "string" },
                    "account_type": { "type": "string" },
                    "separator": { "type": "string", "enum": ["pipe", "space"] },
                    "confirm_write": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "dsdk_explain_error",
            "description": "查询 DsDk 三位结果码（000-016、999）的中文释义。",
            "inputSchema": {
                "type": "object",
                "required": ["code"],
                "properties": { "code": { "type": "string" } }
            }
        }),
    ];
    items.extend(crate::mcp::withhold_tools::schema_items());
    Value::Array(items)
}

fn extract_req(args: &Value) -> Result<(BusCode, HashMap<String, String>, BuildRequest), String> {
    let bank = args
        .get("bank_code")
        .and_then(Value::as_str)
        .ok_or("缺少 bank_code")?;
    let bus_str = args
        .get("bus_code")
        .and_then(Value::as_str)
        .ok_or("缺少 bus_code")?;
    let bus_code = BusCode::from_code(bus_str).ok_or_else(|| format!("未知业务码: {}", bus_str))?;
    let params_obj = args
        .get("params")
        .and_then(Value::as_object)
        .ok_or("缺少 params 对象")?;
    let mut fields = HashMap::new();
    for (k, v) in params_obj {
        fields.insert(
            k.clone(),
            v.as_str()
                .map(String::from)
                .unwrap_or_else(|| v.to_string()),
        );
    }
    let sep = if args.get("separator").and_then(Value::as_str) == Some("space") {
        Separator::Space
    } else {
        Separator::Pipe
    };
    let req = BuildRequest {
        bus_code,
        bank_code: bank.to_string(),
        bank_lsh: args
            .get("bank_lsh")
            .and_then(Value::as_str)
            .map(String::from)
            .unwrap_or_else(generate_bank_lsh),
        trade_date: args
            .get("trade_date")
            .and_then(Value::as_str)
            .map(String::from)
            .unwrap_or_else(today_trade_date),
        separator: sep,
        account_type: args
            .get("account_type")
            .and_then(Value::as_str)
            .unwrap_or("XJ")
            .to_string(),
        fields: fields.clone(),
    };
    Ok((bus_code, fields, req))
}

pub fn call(name: &str, args: &Value) -> Result<Value, String> {
    if let Some(res) = crate::mcp::withhold_tools::try_call(name, args) {
        return res;
    }
    match name {
        "dsdk_list_operations" => {
            let banks: Vec<_> = BANK_PRESETS.iter().map(|b| json!({"code": b.code, "name": b.name, "orgCode": b.org_code, "legacyPort": b.legacy_port})).collect();
            let ops: Vec<_> = ALL_BUS_CODES.iter().map(|&bc| {
                let fields: Vec<_> = bc.fields().into_iter().map(|f| json!({"key": f.key, "label": f.label, "required": f.required, "maxGbkBytes": f.fixed_width})).collect();
                json!({"code": bc.code(), "name": bc.name(), "isWrite": bc.is_write(), "fields": fields})
            }).collect();
            Ok(json!({"banks": banks, "operations": ops}))
        }
        "dsdk_build_packet" => {
            let (_, fields, req) = extract_req(args)?;
            let pkt = build_packet(&req).map_err(|e| e.to_string())?;
            Ok(json!({"inputParams": fields, "packet": pkt}))
        }
        "dsdk_send_packet" => {
            let host = args
                .get("host")
                .and_then(Value::as_str)
                .ok_or("缺少 host")?;
            let port = args
                .get("port")
                .and_then(Value::as_u64)
                .ok_or("缺少 port")? as u16;
            let timeout = args
                .get("timeout_sec")
                .and_then(Value::as_u64)
                .unwrap_or(30);
            let confirm = args
                .get("confirm_write")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let (bus_code, fields, req) = extract_req(args)?;
            if bus_code.is_write() && !confirm {
                return Err(format!(
                    "业务 {} ({}) 属于写库操作，必须显式传 confirm_write=true",
                    bus_code.code(),
                    bus_code.name()
                ));
            }
            let pkt = build_packet(&req).map_err(|e| e.to_string())?;
            let resp = send_and_receive(host, port, timeout, &pkt).map_err(|e| e.to_string())?;
            Ok(
                json!({"target": format!("{}:{}", host, port), "inputParams": fields, "requestPacket": pkt.full_text, "response": resp}),
            )
        }
        "dsdk_explain_error" => {
            let code = args
                .get("code")
                .and_then(Value::as_str)
                .ok_or("缺少 code")?;
            Ok(
                json!({"code": code, "success": code.trim() == "000", "message": error_code_message(code)}),
            )
        }
        _ => Err(format!("未知工具: {}", name)),
    }
}
