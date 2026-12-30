//! 响应字节帧解析与协议头一致性校验

use crate::bus::BusCode;
use crate::error::{DsdkError, error_code_message};
use crate::protocol::{DsdkHeader, HEADER_LENGTH, ParsedBody, ParsedResponse, decode_gbk, to_hex};

/// 解析响应字节帧并校验协议头一致性
pub fn parse_response(
    req_header: &DsdkHeader,
    raw: &[u8],
    elapsed_ms: u128,
) -> Result<ParsedResponse, DsdkError> {
    if raw.len() < HEADER_LENGTH {
        return Err(DsdkError::InvalidResponse(format!(
            "响应长度不足 43 字节，实际: {}",
            raw.len()
        )));
    }
    // 43 字节定长头必须全部为 ASCII；否则按字节下标切片会 panic
    if !raw[..HEADER_LENGTH].is_ascii() {
        return Err(DsdkError::InvalidResponse("响应头包含非 ASCII 字节".into()));
    }
    let header_str = std::str::from_utf8(&raw[..HEADER_LENGTH])
        .map_err(|_| DsdkError::InvalidResponse("响应头包含非 ASCII 字节".into()))?;
    let declared_len: usize = header_str[34..38]
        .parse()
        .map_err(|_| DsdkError::InvalidResponse("响应头包长非数字".into()))?;

    let resp_header = DsdkHeader {
        bus_code: header_str[0..2].to_string(),
        bank_code: header_str[2..5].to_string(),
        bank_lsh: header_str[5..25].to_string(),
        trade_date: header_str[25..33].to_string(),
        separator: header_str.as_bytes()[33] as char,
        package_len: declared_len,
        msg_code: header_str[38..41].to_string(),
        account_type: header_str[41..43].to_string(),
    };

    let body_text = decode_gbk(&raw[HEADER_LENGTH..]);
    let raw_text = format!("{}{}", header_str, body_text);

    let mut warnings = Vec::new();
    if declared_len != raw.len() {
        warnings.push(format!(
            "声明包长({})与实际字节数({})不一致",
            declared_len,
            raw.len()
        ));
    }
    if resp_header.bus_code != req_header.bus_code {
        warnings.push(format!(
            "回包业务码({})与请求({})不一致",
            resp_header.bus_code, req_header.bus_code
        ));
    }
    if resp_header.bank_lsh != req_header.bank_lsh {
        warnings.push("回包流水号与请求不一致".into());
    }
    let bus = BusCode::from_code(&resp_header.bus_code);
    let expected_acc = if bus.map(|b| b.is_contract()).unwrap_or(false) {
        resp_header.bus_code.as_str()
    } else {
        req_header.account_type.as_str()
    };
    if resp_header.account_type != expected_acc {
        warnings.push(format!(
            "回包账户类型({})与预期({})不一致",
            resp_header.account_type, expected_acc
        ));
    }

    let success = resp_header.msg_code == "000";
    let msg_desc = error_code_message(&resp_header.msg_code).to_string();

    let parsed_body = if success {
        match bus {
            Some(bc) if !body_text.is_empty() || bc.is_contract() => {
                bc.parse_response_body(resp_header.separator, &raw[HEADER_LENGTH..], &body_text)
            }
            _ => ParsedBody::default(),
        }
    } else if !body_text.is_empty() {
        ParsedBody {
            summary_fields: vec![("服务端附加信息".into(), body_text.clone())],
            ..Default::default()
        }
    } else {
        ParsedBody::default()
    };

    Ok(ParsedResponse {
        success,
        msg_code: resp_header.msg_code.clone(),
        msg_desc,
        protocol_ok: warnings.is_empty(),
        protocol_warnings: warnings,
        header: resp_header,
        summary_fields: parsed_body.summary_fields,
        detail_columns: parsed_body.detail_columns,
        detail_rows: parsed_body.detail_rows,
        raw_text,
        raw_hex: to_hex(raw),
        total_bytes: raw.len(),
        elapsed_ms,
    })
}
