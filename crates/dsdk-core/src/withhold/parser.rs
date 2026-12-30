//! 银行批量代扣送盘文件解析器（兼容明文 GBK / 邮储定宽 / 兴业纯定长 / 建行 SM4-GCM 整文件密文）

use crate::error::DsdkError;
use crate::protocol::{decode_gbk, slice_fixed_fields};
use crate::withhold::sm4::decrypt_gcm_hex;
use crate::withhold::{
    CIB_BODY_WIDTHS, WithholdBank, WithholdDocument, WithholdRow, suggest_return_filename,
};

pub fn looks_like_hex_cipher(bytes: &[u8]) -> bool {
    let mut count = 0usize;
    for &b in bytes {
        if b.is_ascii_whitespace() {
            continue;
        }
        if !b.is_ascii_hexdigit() {
            return false;
        }
        count += 1;
    }
    count >= 32 && count.is_multiple_of(2)
}

/// 解析银行送盘文件字节为结构化表格模型（默认每户状态为 `2000` 成功）
pub fn parse_send_file(
    bank: WithholdBank,
    source_name: &str,
    bytes: &[u8],
    sm4_gcm_key: Option<&str>,
) -> Result<WithholdDocument, DsdkError> {
    if bytes.is_empty() {
        return Err(DsdkError::Validation("送盘文件为空".into()));
    }

    // 兴业 006 无分隔符纯定长（GBK 210B/行），按 3.x `BankCollectServiceImpl#getChar` 的位置切片
    if bank == WithholdBank::Cib {
        let need: usize = CIB_BODY_WIDTHS.iter().sum();
        let mut rows = Vec::new();
        for (idx, raw_line) in bytes.split(|&b| b == b'\n').enumerate() {
            let line = raw_line.strip_suffix(b"\r").unwrap_or(raw_line);
            if line.iter().all(|b| b.is_ascii_whitespace()) {
                continue;
            }
            if line.len() < need {
                return Err(DsdkError::Validation(format!(
                    "第 {} 行长度不足 {} 字节（当前 {} 字节），请确认所选银行与文件格式一致",
                    idx + 1,
                    need,
                    line.len()
                )));
            }
            let vals = slice_fixed_fields(&line[..need], &CIB_BODY_WIDTHS);
            rows.push(WithholdRow {
                row_no: rows.len() + 1,
                fee_id: vals[0].clone(),
                client_code: vals[1].clone(),
                year_month: vals[2].clone(),
                deduct_amount: vals[3].clone(),
                charge_amount: vals[4].clone(),
                penalty_amount: vals[5].clone(),
                account_name: vals[6].clone(),
                bank_account: vals[7].clone(),
                id_card: vals[8].clone(),
                water_account: vals[9].clone(),
                status_code: "2000".to_string(),
            });
        }
        if rows.is_empty() {
            return Err(DsdkError::Validation(
                "送盘文件未解析出任何有效数据行".into(),
            ));
        }
        return Ok(WithholdDocument {
            bank,
            source_name: source_name.to_string(),
            suggested_return_name: suggest_return_filename(source_name, bank),
            col0_width: 10,
            source_encrypted: false,
            rows,
        });
    }

    let (text, source_encrypted) = if bank == WithholdBank::Ccb && looks_like_hex_cipher(bytes) {
        let key = sm4_gcm_key
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .ok_or_else(|| {
                DsdkError::Validation("建行 SM4-GCM 密文送盘文件必须提供 32 位 Hex 密钥".into())
            })?;
        let hex_str = std::str::from_utf8(bytes)
            .map_err(|_| DsdkError::Validation("建行密文文件包含非 ASCII 字节".into()))?;
        (decrypt_gcm_hex(hex_str, key)?, true)
    } else {
        (decode_gbk(bytes), false)
    };

    let mut rows = Vec::new();
    let mut max_col0_width = 10usize;

    for (idx, raw_line) in text.lines().enumerate() {
        if raw_line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = raw_line.split('|').collect();
        if cols.len() < 10 {
            return Err(DsdkError::Validation(format!(
                "第 {} 行列数不足 10 列（当前 {} 列），请确认所选银行与文件格式一致",
                idx + 1,
                cols.len()
            )));
        }
        if bank == WithholdBank::Psbc {
            let w = crate::protocol::encode_gbk(cols[0])?.len();
            if w > max_col0_width {
                max_col0_width = w;
            }
        }
        let clean = |s: &str| s.trim().to_string();
        rows.push(WithholdRow {
            row_no: rows.len() + 1,
            fee_id: clean(cols[0]),
            client_code: clean(cols[1]),
            year_month: clean(cols[2]),
            deduct_amount: clean(cols[3]),
            charge_amount: clean(cols[4]),
            penalty_amount: clean(cols[5]),
            account_name: clean(cols[6]),
            bank_account: clean(cols[7]),
            id_card: clean(cols[8]),
            water_account: clean(cols[9]),
            status_code: "2000".to_string(),
        });
    }

    if rows.is_empty() {
        return Err(DsdkError::Validation(
            "送盘文件未解析出任何有效数据行".into(),
        ));
    }

    Ok(WithholdDocument {
        bank,
        source_name: source_name.to_string(),
        suggested_return_name: suggest_return_filename(source_name, bank),
        col0_width: max_col0_width,
        source_encrypted,
        rows,
    })
}
