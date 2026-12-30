//! 银行批量代扣回盘文件生成器（严格对齐 7 家银行 3.x/4.x 实样与策略）

use crate::error::DsdkError;
use crate::protocol::{encode_gbk, pad_gbk_fixed};
use crate::withhold::sm4::encrypt_gcm_hex;
use crate::withhold::{
    CIB_BODY_WIDTHS, PSBC_BODY_WIDTHS, WithholdBank, WithholdDocument, WithholdRow,
};

fn validate_status(row: &WithholdRow) -> Result<&str, DsdkError> {
    let code = crate::withhold::validate_return_status(&row.status_code).map_err(|e| match e {
        DsdkError::Validation(msg) => DsdkError::Validation(format!("第 {} 行{}", row.row_no, msg)),
        other => other,
    })?;
    Ok(code)
}

fn join_plain_10(row: &WithholdRow) -> String {
    row.cells().join("|")
}

/// 按所选银行规范生成最终可回盘文件字节流
pub fn generate_return_bytes(
    doc: &WithholdDocument,
    sm4_gcm_key: Option<&str>,
) -> Result<Vec<u8>, DsdkError> {
    if doc.rows.is_empty() {
        return Err(DsdkError::Validation("回盘数据为空，无法生成文件".into()));
    }

    match doc.bank {
        // 工行 002 / 农商 009：11 列竖线分隔，GBK，CRLF
        WithholdBank::Icbc | WithholdBank::Rcb => {
            let mut out = String::new();
            for row in &doc.rows {
                let st = validate_status(row)?;
                out.push_str(&join_plain_10(row));
                out.push('|');
                out.push_str(st);
                out.push_str("\r\n");
            }
            encode_gbk(&out)
        }
        // 中行 004：11 列竖线分隔，每行右补空格至 200 GBK 字节（不足补齐，超 200 保留原样），GBK，CRLF
        WithholdBank::Boc => {
            let mut bytes = Vec::new();
            for row in &doc.rows {
                let st = validate_status(row)?;
                let line = format!("{}|{}", join_plain_10(row), st);
                let mut line_gbk = encode_gbk(&line)?;
                while line_gbk.len() < 200 {
                    line_gbk.push(b' ');
                }
                bytes.extend_from_slice(&line_gbk);
                bytes.extend_from_slice(b"\r\n");
            }
            Ok(bytes)
        }
        // 交行 008：12 列（10 业务列 + 结果码 + 尾空段 |），GBK，CRLF
        WithholdBank::Bcm => {
            let mut out = String::new();
            for row in &doc.rows {
                let st = validate_status(row)?;
                out.push_str(&join_plain_10(row));
                out.push('|');
                out.push_str(st);
                out.push_str("|\r\n");
            }
            encode_gbk(&out)
        }
        // 兴业 006：无分隔符纯定长（10 列固定宽度 210B + 4B 结果码 = 214B/行），GBK，CRLF
        WithholdBank::Cib => {
            let mut out = String::new();
            for row in &doc.rows {
                let st = validate_status(row)?;
                let cells = row.cells();
                for (cell, &w) in cells.iter().zip(CIB_BODY_WIDTHS.iter()) {
                    out.push_str(&pad_gbk_fixed(cell, w)?);
                }
                out.push_str(&pad_gbk_fixed(st, 4)?);
                out.push_str("\r\n");
            }
            encode_gbk(&out)
        }
        // 邮储 010：11 列定宽 + 竖线（首列按送盘宽度 10B 或 12B 自适应，结果码 4B），GBK，LF
        WithholdBank::Psbc => {
            let mut widths = PSBC_BODY_WIDTHS;
            widths[0] = doc.col0_width.max(10);
            let mut out = String::new();
            for row in &doc.rows {
                let st = validate_status(row)?;
                let cells = row.cells();
                for (i, (&cell, &w)) in cells.iter().zip(widths.iter()).enumerate() {
                    if i > 0 {
                        out.push('|');
                    }
                    out.push_str(&pad_gbk_fixed(cell, w)?);
                }
                out.push('|');
                out.push_str(&pad_gbk_fixed(st, 4)?);
                out.push('\n');
            }
            encode_gbk(&out)
        }
        // 建行 001：11 列竖线分隔（UTF-8 CRLF），提供 SM4-GCM 密钥时整文件加密为大写 Hex
        WithholdBank::Ccb => {
            let mut plain = String::new();
            for row in &doc.rows {
                let st = validate_status(row)?;
                plain.push_str(&join_plain_10(row));
                plain.push('|');
                plain.push_str(st);
                plain.push_str("\r\n");
            }
            if let Some(key) = sm4_gcm_key.map(str::trim).filter(|k| !k.is_empty()) {
                let hex = encrypt_gcm_hex(&plain, key)?;
                Ok(hex.into_bytes())
            } else if doc.source_encrypted {
                Err(DsdkError::Validation(
                    "建行加密送盘生成回盘必须提供 32 位 Hex SM4-GCM 密钥".into(),
                ))
            } else {
                Ok(plain.into_bytes())
            }
        }
    }
}
