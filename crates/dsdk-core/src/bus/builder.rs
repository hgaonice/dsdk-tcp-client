//! 请求报文组装与全量参数校验（43B 报文头、GBK 字节上限、日期/金额/枚举/整数）

use crate::bus::{BusCode, FieldSpec};
use crate::error::DsdkError;
use crate::protocol::{
    BuiltPacket, DsdkHeader, HEADER_LENGTH, MAX_PACKAGE_LENGTH, Separator, encode_gbk,
    pad_gbk_fixed, to_hex,
};
use chrono::NaiveDate;
use std::collections::HashMap;

/// 组包请求参数
#[derive(Debug, Clone)]
pub struct BuildRequest {
    pub bus_code: BusCode,
    pub bank_code: String,
    pub bank_lsh: String,
    pub trade_date: String,
    pub separator: Separator,
    pub account_type: String,
    pub fields: HashMap<String, String>,
}

/// 金额字段校验：仅允许非负十进制数，最多 2 位小数（如 22 / 22.5 / 22.50）
/// 拒绝 NaN、inf、1e5 科学计数、负数、超过 2 位小数与含空白的输入
pub fn is_valid_amount(val: &str) -> bool {
    let (int_part, frac_part) = match val.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (val, None),
    };
    if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    match frac_part {
        Some(f) => !f.is_empty() && f.len() <= 2 && f.bytes().all(|b| b.is_ascii_digit()),
        None => true,
    }
}

pub(crate) fn validate_field_value(spec: &FieldSpec, val: &str) -> Result<(), DsdkError> {
    if spec.required && val.is_empty() {
        return Err(DsdkError::Validation(format!(
            "必填字段「{}」不能为空",
            spec.label
        )));
    }
    if val.is_empty() {
        return Ok(());
    }
    let gbk_len = encode_gbk(val)?.len();
    if gbk_len > spec.fixed_width {
        return Err(DsdkError::Validation(format!(
            "字段「{}」GBK 字节长度({})超过上限 {} 字节",
            spec.label, gbk_len, spec.fixed_width
        )));
    }
    if spec.is_amount && !is_valid_amount(val) {
        return Err(DsdkError::Validation(format!(
            "字段「{}」金额格式非法: {}（仅允许非负十进制数，最多 2 位小数，如 22.50）",
            spec.label, val
        )));
    }
    match spec.key {
        "bgnChargeDate" | "endChargeDate" | "checkDate" => {
            if val.len() != 8 || NaiveDate::parse_from_str(val, "%Y%m%d").is_err() {
                return Err(DsdkError::Validation(format!(
                    "字段「{}」必须为合法 8 位日期 YYYYMMDD",
                    spec.label
                )));
            }
        }
        "mrMonth" => {
            let valid_ym = val.len() == 6
                && val.bytes().all(|b| b.is_ascii_digit())
                && (1..=12).contains(&val[4..6].parse::<u32>().unwrap_or(0));
            if !valid_ym {
                return Err(DsdkError::Validation(format!(
                    "字段「{}」必须为合法 6 位账务月 YYYYMM",
                    spec.label
                )));
            }
        }
        "chargeCancelState" if val != "0" && val != "1" => {
            return Err(DsdkError::Validation(
                "字段「缴费状态」仅允许填 0（未缴）或 1（已缴）".into(),
            ));
        }
        "successNum" if val.parse::<u64>().is_err() => {
            return Err(DsdkError::Validation(format!(
                "字段「{}」必须为非负整数",
                spec.label
            )));
        }
        _ => {}
    }
    Ok(())
}

/// 组装并校验请求报文（43B 定长头 + GBK 业务数据）
pub fn build_packet(req: &BuildRequest) -> Result<BuiltPacket, DsdkError> {
    let bank = req.bank_code.trim();
    if bank.len() != 3 || !bank.bytes().all(|b| b.is_ascii_digit()) {
        return Err(DsdkError::Validation(
            "银行码必须为 3 位数字（如 008/009）".into(),
        ));
    }
    let lsh = req.bank_lsh.trim();
    if lsh.len() != 20 || !lsh.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(DsdkError::Validation(
            "银行流水号必须为 20 位 ASCII 字母或数字".into(),
        ));
    }
    let trade_date = req.trade_date.trim();
    if trade_date.len() != 8 || NaiveDate::parse_from_str(trade_date, "%Y%m%d").is_err() {
        return Err(DsdkError::Validation(
            "交易日期必须为合法 8 位日期 YYYYMMDD".into(),
        ));
    }
    let acc_type = req.account_type.trim();
    if acc_type.len() != 2 || !acc_type.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(DsdkError::Validation(
            "账户类型必须为 2 位 ASCII 字符（默认 XJ）".into(),
        ));
    }
    if req.bus_code == BusCode::ChargeCancel && req.separator == Separator::Space {
        return Err(DsdkError::Validation(
            "15 冲正业务仅支持 | 分隔符，不支持空格定长".into(),
        ));
    }

    let specs = req.bus_code.fields();
    let mut body_parts = Vec::with_capacity(specs.len());
    for spec in &specs {
        let val = req
            .fields
            .get(spec.key)
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        validate_field_value(spec, &val)?;
        match req.separator {
            Separator::Pipe => {
                if val.contains('|') {
                    return Err(DsdkError::Validation(format!(
                        "字段「{}」不能包含分隔符 |",
                        spec.label
                    )));
                }
                body_parts.push(val);
            }
            Separator::Space => body_parts.push(pad_gbk_fixed(&val, spec.fixed_width)?),
        }
    }

    let body_text = match req.separator {
        Separator::Pipe => body_parts.join("|"),
        Separator::Space => body_parts.concat(),
    };
    let body_bytes_vec = encode_gbk(&body_text)?;
    let total_bytes = HEADER_LENGTH + body_bytes_vec.len();
    if total_bytes > MAX_PACKAGE_LENGTH {
        return Err(DsdkError::PacketTooLarge(total_bytes));
    }

    let header_str = format!(
        "{}{}{}{}{}{:04}000{}",
        req.bus_code.code(),
        bank,
        lsh,
        trade_date,
        req.separator.as_char(),
        total_bytes,
        acc_type
    );
    let mut raw_bytes = Vec::with_capacity(total_bytes);
    raw_bytes.extend_from_slice(header_str.as_bytes());
    raw_bytes.extend_from_slice(&body_bytes_vec);

    Ok(BuiltPacket {
        header: DsdkHeader {
            bus_code: req.bus_code.code().to_string(),
            bank_code: bank.to_string(),
            bank_lsh: lsh.to_string(),
            trade_date: trade_date.to_string(),
            separator: req.separator.as_char(),
            package_len: total_bytes,
            msg_code: "000".to_string(),
            account_type: acc_type.to_string(),
        },
        body_text: body_text.clone(),
        full_text: format!("{}{}", header_str, body_text),
        gbk_hex: to_hex(&raw_bytes),
        raw_bytes,
        total_bytes,
        body_bytes: body_bytes_vec.len(),
    })
}
