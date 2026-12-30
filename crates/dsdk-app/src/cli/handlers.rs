//! CLI 子命令具体执行与格式化输出

use crate::cli::CliCommand;
use dsdk_core::{
    ALL_BUS_CODES, BANK_PRESETS, BuildRequest, BusCode, Separator, build_packet, generate_bank_lsh,
    send_and_receive, today_trade_date,
};
use serde_json::json;
use std::collections::HashMap;

fn parse_kv_params(items: &[String]) -> Result<HashMap<String, String>, String> {
    let mut map = HashMap::new();
    for item in items {
        let (k, v) = item
            .split_once('=')
            .ok_or_else(|| format!("参数格式错误（应为 key=value）: {}", item))?;
        map.insert(k.trim().to_string(), v.trim().to_string());
    }
    Ok(map)
}

fn parse_sep(s: &str) -> Result<Separator, String> {
    match s.trim().to_lowercase().as_str() {
        "pipe" | "|" => Ok(Separator::Pipe),
        "space" | " " => Ok(Separator::Space),
        _ => Err(format!("不支持的分隔符: {}（仅支持 pipe 或 space）", s)),
    }
}

pub fn execute(cmd: CliCommand) -> Result<(), String> {
    match cmd {
        CliCommand::Withhold { action } => crate::cli::withhold::execute(action),
        CliCommand::List { json: as_json } => handle_list(as_json),
        CliCommand::Build {
            bank,
            bus,
            params,
            lsh,
            date,
            account_type,
            sep,
            json: as_json,
        } => {
            let bus_code =
                BusCode::from_code(&bus).ok_or_else(|| format!("未知业务码: {}", bus))?;
            let fields = parse_kv_params(&params)?;
            let req = BuildRequest {
                bus_code,
                bank_code: bank,
                bank_lsh: lsh.unwrap_or_else(generate_bank_lsh),
                trade_date: date.unwrap_or_else(today_trade_date),
                separator: parse_sep(&sep)?,
                account_type,
                fields: fields.clone(),
            };
            let pkt = build_packet(&req).map_err(|e| e.to_string())?;
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({"inputParams": fields, "packet": pkt}))
                        .unwrap()
                );
            } else {
                println!(
                    "✓ 组包校验通过 | 总长 {} B (头 43B + 数据 {}B GBK)",
                    pkt.total_bytes, pkt.body_bytes
                );
                println!("入参: {:?}", fields);
                println!("报文: {}", pkt.full_text);
            }
            Ok(())
        }
        CliCommand::Send {
            host,
            port,
            timeout,
            bank,
            bus,
            params,
            lsh,
            date,
            account_type,
            sep,
            confirm_write,
            json: as_json,
        } => {
            let bus_code =
                BusCode::from_code(&bus).ok_or_else(|| format!("未知业务码: {}", bus))?;
            if bus_code.is_write() && !confirm_write {
                return Err(format!(
                    "业务 {} ({}) 属于写库操作，请显式追加 --confirm-write 确认执行",
                    bus_code.code(),
                    bus_code.name()
                ));
            }
            let fields = parse_kv_params(&params)?;
            let req = BuildRequest {
                bus_code,
                bank_code: bank,
                bank_lsh: lsh.unwrap_or_else(generate_bank_lsh),
                trade_date: date.unwrap_or_else(today_trade_date),
                separator: parse_sep(&sep)?,
                account_type,
                fields: fields.clone(),
            };
            let pkt = build_packet(&req).map_err(|e| e.to_string())?;
            let resp = send_and_receive(&host, port, timeout, &pkt).map_err(|e| e.to_string())?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&json!({"target": format!("{}:{}", host, port), "inputParams": fields, "requestPacket": pkt.full_text, "response": resp})).unwrap());
            } else {
                println!("目标服务: {}:{}", host, port);
                println!("请求入参: {:?}", fields);
                println!("请求报文({}B): {}", pkt.total_bytes, pkt.full_text);
                println!("------------------------------------------------------------");
                let status = if resp.success {
                    "✓ 成功"
                } else {
                    "✗ 失败"
                };
                println!(
                    "执行结果: {} | 结果码: {} ({}) | 耗时: {}ms",
                    status, resp.msg_code, resp.msg_desc, resp.elapsed_ms
                );
                if !resp.protocol_ok {
                    println!("协议告警: {}", resp.protocol_warnings.join("; "));
                }
                if !resp.summary_fields.is_empty() {
                    println!("\n[出参主信息]");
                    for (k, v) in &resp.summary_fields {
                        println!("  {}: {}", k, v);
                    }
                }
                if !resp.detail_rows.is_empty() {
                    println!("\n[明细列表 ({} 条)]", resp.detail_rows.len());
                    println!("  {}", resp.detail_columns.join(" | "));
                    for row in &resp.detail_rows {
                        println!("  {}", row.join(" | "));
                    }
                }
                println!("\n原始回包({}B): {}", resp.total_bytes, resp.raw_text);
            }
            Ok(())
        }
    }
}

fn handle_list(as_json: bool) -> Result<(), String> {
    if as_json {
        let banks: Vec<_> = BANK_PRESETS.iter().map(|b| json!({"code": b.code, "name": b.name, "orgCode": b.org_code, "legacyPort": b.legacy_port})).collect();
        let ops: Vec<_> = ALL_BUS_CODES.iter().map(|&bc| {
            let fields: Vec<_> = bc.fields().into_iter().map(|f| json!({"key": f.key, "label": f.label, "required": f.required, "maxGbkBytes": f.fixed_width})).collect();
            json!({"code": bc.code(), "name": bc.name(), "isWrite": bc.is_write(), "fields": fields})
        }).collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({"banks": banks, "operations": ops})).unwrap()
        );
    } else {
        println!("=== 支持银行 (6 家) ===");
        for b in BANK_PRESETS {
            println!(
                "  {}  {} ({})  旧端口:{}",
                b.code, b.name, b.org_code, b.legacy_port
            );
        }
        println!("\n=== 支持业务 (12-24 共 11 类) ===");
        for &bc in ALL_BUS_CODES {
            let tag = if bc.is_write() {
                "[写库]"
            } else {
                "[只读]"
            };
            println!("  {}  {} {}", bc.code(), bc.name(), tag);
            for f in bc.fields() {
                println!(
                    "      {} {:18} ({}, <= {}B)",
                    if f.required { "*" } else { " " },
                    f.key,
                    f.label,
                    f.fixed_width
                );
            }
        }
    }
    Ok(())
}
