//! 原始请求报文反向解析与校验（供 GUI 报文输入框双向联动回填表单）

use crate::bus::BusCode;
use crate::bus::builder::{BuildRequest, build_packet, validate_field_value};
use crate::error::DsdkError;
use crate::protocol::{
    BuiltPacket, HEADER_LENGTH, MAX_PACKAGE_LENGTH, MIN_PACKAGE_LENGTH, Separator, encode_gbk,
    slice_fixed_fields,
};
use chrono::NaiveDate;
use std::collections::HashMap;

/// 原始请求报文解析后的完整结构（可直接回填下拉框与输入框）
#[derive(Debug, Clone)]
pub struct ParsedRequestPacket {
    pub bus_code: BusCode,
    pub bank_code: String,
    pub bank_lsh: String,
    pub trade_date: String,
    pub separator: Separator,
    pub account_type: String,
    pub fields: HashMap<String, String>,
    pub packet: BuiltPacket,
}

/// 校验并反向解析外部/手工输入的原始请求报文文本
pub fn parse_request_packet(raw_text: &str) -> Result<ParsedRequestPacket, DsdkError> {
    let clean = raw_text.trim_matches(|c| c == '\r' || c == '\n');
    if clean.is_empty() {
        return Err(DsdkError::Validation("报文不能为空".into()));
    }
    let raw_bytes = encode_gbk(clean)?;
    if raw_bytes.len() < HEADER_LENGTH {
        return Err(DsdkError::Validation(format!(
            "报文不足 43 字节定长头（当前 {} B）",
            raw_bytes.len()
        )));
    }
    let header_str = std::str::from_utf8(&raw_bytes[..HEADER_LENGTH])
        .map_err(|_| DsdkError::Validation("前 43 字节报文头必须为纯 ASCII 字符".into()))?;
    if !header_str.is_ascii() {
        return Err(DsdkError::Validation(
            "前 43 字节报文头必须为纯 ASCII 字符".into(),
        ));
    }

    let bus_str = &header_str[0..2];
    let bank_code = &header_str[2..5];
    let bank_lsh = &header_str[5..25];
    let trade_date = &header_str[25..33];
    let sep_ch = header_str.as_bytes()[33] as char;
    let len_str = &header_str[34..38];
    let msg_code = &header_str[38..41];
    let account_type = &header_str[41..43];

    let bus_code = BusCode::from_code(bus_str).ok_or_else(|| {
        DsdkError::Validation(format!(
            "不支持的业务码: {}（仅支持 12-18、21-24）",
            bus_str
        ))
    })?;
    if !bank_code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(DsdkError::Validation(format!(
            "银行码必须为 3 位数字，当前: {}",
            bank_code
        )));
    }
    if !bank_lsh.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(DsdkError::Validation(
            "20 位银行流水号必须为 ASCII 字母或数字".into(),
        ));
    }
    if NaiveDate::parse_from_str(trade_date, "%Y%m%d").is_err() {
        return Err(DsdkError::Validation(format!(
            "交易日期非法: {}（应为 YYYYMMDD）",
            trade_date
        )));
    }
    let separator = match sep_ch {
        '|' => Separator::Pipe,
        ' ' => Separator::Space,
        _ => {
            return Err(DsdkError::Validation(format!(
                "分隔符仅允许 | 或空格，当前: {}",
                sep_ch
            )));
        }
    };
    if bus_code == BusCode::ChargeCancel && separator == Separator::Space {
        return Err(DsdkError::Validation(
            "15 冲正业务仅支持 | 分隔符，不支持空格定长".into(),
        ));
    }
    let declared_len: usize = len_str
        .parse()
        .map_err(|_| DsdkError::Validation(format!("4 位包长非数字: {}", len_str)))?;
    if !(MIN_PACKAGE_LENGTH..=MAX_PACKAGE_LENGTH).contains(&declared_len) {
        return Err(DsdkError::Validation(format!(
            "包长超出范围 43..=9999: {}",
            declared_len
        )));
    }
    if declared_len != raw_bytes.len() {
        return Err(DsdkError::Validation(format!(
            "包长校验失败：头声明 {:04}，实际 GBK 字节数 {}（可点「修正包长」）",
            declared_len,
            raw_bytes.len()
        )));
    }
    if msg_code != "000" {
        return Err(DsdkError::Validation(format!(
            "请求报文结果码应为 000，当前: {}",
            msg_code
        )));
    }
    if !account_type.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(DsdkError::Validation(format!(
            "账户类型必须为 2 位 ASCII，当前: {}",
            account_type
        )));
    }

    let body_bytes = &raw_bytes[HEADER_LENGTH..];
    if body_bytes.is_empty() {
        return Err(DsdkError::Validation("业务数据区不能为空".into()));
    }
    let body_text = &clean[HEADER_LENGTH..];
    let specs = bus_code.fields();
    let values: Vec<String> = match separator {
        Separator::Pipe => {
            let parts: Vec<String> = body_text.split('|').map(|s| s.trim().to_string()).collect();
            if parts.len() != specs.len() {
                return Err(DsdkError::Validation(format!(
                    "业务 {} 要求 {} 个 | 分隔字段，当前解析到 {} 个",
                    bus_code.code(),
                    specs.len(),
                    parts.len()
                )));
            }
            parts
        }
        Separator::Space => {
            let widths: Vec<usize> = specs.iter().map(|s| s.fixed_width).collect();
            slice_fixed_fields(body_bytes, &widths)
        }
    };

    let mut fields = HashMap::with_capacity(specs.len());
    for (spec, val) in specs.iter().zip(values) {
        validate_field_value(spec, &val)?;
        fields.insert(spec.key.to_string(), val);
    }

    let req = BuildRequest {
        bus_code,
        bank_code: bank_code.to_string(),
        bank_lsh: bank_lsh.to_string(),
        trade_date: trade_date.to_string(),
        separator,
        account_type: account_type.to_string(),
        fields: fields.clone(),
    };
    let packet = build_packet(&req)?;

    Ok(ParsedRequestPacket {
        bus_code,
        bank_code: bank_code.to_string(),
        bank_lsh: bank_lsh.to_string(),
        trade_date: trade_date.to_string(),
        separator,
        account_type: account_type.to_string(),
        fields,
        packet,
    })
}

/// 自动按实际 GBK 字节数重算并修正报文头 [34..38) 的 4 位包长
pub fn fix_packet_length(raw_text: &str) -> Result<String, DsdkError> {
    let clean = raw_text.trim_matches(|c| c == '\r' || c == '\n');
    let raw_bytes = encode_gbk(clean)?;
    if raw_bytes.len() < HEADER_LENGTH {
        return Err(DsdkError::Validation(
            "报文不足 43 字节，无法修正包长".into(),
        ));
    }
    if raw_bytes.len() > MAX_PACKAGE_LENGTH {
        return Err(DsdkError::PacketTooLarge(raw_bytes.len()));
    }
    let header_str = std::str::from_utf8(&raw_bytes[..HEADER_LENGTH])
        .map_err(|_| DsdkError::Validation("前 43 字节报文头必须为纯 ASCII".into()))?;
    if !header_str.is_ascii() {
        return Err(DsdkError::Validation(
            "前 43 字节报文头必须为纯 ASCII".into(),
        ));
    }
    Ok(format!(
        "{}{:04}{}",
        &header_str[0..34],
        raw_bytes.len(),
        &clean[38..]
    ))
}
