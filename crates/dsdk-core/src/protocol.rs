//! DsDk 43 字节定长报文头、GBK 编解码、银行预设与基础模型

use crate::error::DsdkError;
use chrono::Local;
use encoding_rs::GBK;
use serde::{Deserialize, Serialize};

pub const HEADER_LENGTH: usize = 43;
pub const MIN_PACKAGE_LENGTH: usize = HEADER_LENGTH;
pub const MAX_PACKAGE_LENGTH: usize = 9999;

/// 内置 6 家水司前置机银行选项（含兴业 006）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankPreset {
    pub code: &'static str,
    pub name: &'static str,
    pub org_code: &'static str,
    pub legacy_port: u16,
}

pub const BANK_PRESETS: &[BankPreset] = &[
    BankPreset {
        code: "002",
        name: "工商银行",
        org_code: "icbcds",
        legacy_port: 8802,
    },
    BankPreset {
        code: "004",
        name: "中国银行",
        org_code: "bocds",
        legacy_port: 8804,
    },
    BankPreset {
        code: "006",
        name: "兴业银行",
        org_code: "cibds",
        legacy_port: 8806,
    },
    BankPreset {
        code: "008",
        name: "交通银行",
        org_code: "bcmds",
        legacy_port: 8808,
    },
    BankPreset {
        code: "009",
        name: "农商银行",
        org_code: "rcbds",
        legacy_port: 8809,
    },
    BankPreset {
        code: "010",
        name: "邮储银行",
        org_code: "psbcds",
        legacy_port: 8810,
    },
];

/// 分隔符模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Separator {
    /// 竖线分隔（变长，推荐）
    Pipe,
    /// 空格分隔（按 GBK 字节宽度右补空格定长）
    Space,
}

impl Separator {
    pub fn as_char(self) -> char {
        match self {
            Separator::Pipe => '|',
            Separator::Space => ' ',
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Separator::Pipe => "| (竖线变长)",
            Separator::Space => "空格 (定长补位)",
        }
    }
}

/// 43 字节定长报文头（12–24 所有业务统一包含）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DsdkHeader {
    pub bus_code: String,
    pub bank_code: String,
    pub bank_lsh: String,
    pub trade_date: String,
    pub separator: char,
    pub package_len: usize,
    pub msg_code: String,
    pub account_type: String,
}

/// 已构建的请求报文
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltPacket {
    pub header: DsdkHeader,
    pub body_text: String,
    pub full_text: String,
    pub raw_bytes: Vec<u8>,
    pub total_bytes: usize,
    pub body_bytes: usize,
    pub gbk_hex: String,
}

/// 解析后的回包结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedResponse {
    pub success: bool,
    pub msg_code: String,
    pub msg_desc: String,
    pub protocol_ok: bool,
    pub protocol_warnings: Vec<String>,
    pub header: DsdkHeader,
    pub summary_fields: Vec<(String, String)>,
    pub detail_columns: Vec<String>,
    pub detail_rows: Vec<Vec<String>>,
    pub raw_text: String,
    pub raw_hex: String,
    pub total_bytes: usize,
    pub elapsed_ms: u128,
}

/// 单个业务的解析结果（主信息 KV + 可选明细表）
#[derive(Debug, Clone, Default)]
pub struct ParsedBody {
    pub summary_fields: Vec<(String, String)>,
    pub detail_columns: Vec<String>,
    pub detail_rows: Vec<Vec<String>>,
}

/// 生成 20 位唯一银行流水号（yyyyMMddHHmmss + 6 位微秒）
pub fn generate_bank_lsh() -> String {
    let now = Local::now();
    let prefix = now.format("%Y%m%d%H%M%S").to_string();
    let suffix = now.timestamp_subsec_micros() % 1_000_000;
    format!("{}{:06}", prefix, suffix)
}

/// 生成今日交易日期（YYYYMMDD）
pub fn today_trade_date() -> String {
    Local::now().format("%Y%m%d").to_string()
}

/// 编码为 GBK 字节
pub fn encode_gbk(text: &str) -> Result<Vec<u8>, DsdkError> {
    let (cow, _, had_errors) = GBK.encode(text);
    if had_errors {
        return Err(DsdkError::GbkEncode);
    }
    Ok(cow.into_owned())
}

/// 解码 GBK 字节为 UTF-8 String
pub fn decode_gbk(bytes: &[u8]) -> String {
    let (cow, _, _) = GBK.decode(bytes);
    cow.into_owned()
}

/// 按 GBK 字节宽度截断或右补空格
pub fn pad_gbk_fixed(value: &str, width: usize) -> Result<String, DsdkError> {
    let mut out = String::new();
    let mut used = 0usize;
    for ch in value.chars() {
        let s = ch.to_string();
        let bytes = encode_gbk(&s)?;
        if used + bytes.len() > width {
            break;
        }
        out.push(ch);
        used += bytes.len();
    }
    while used < width {
        out.push(' ');
        used += 1;
    }
    Ok(out)
}

/// 按定长 GBK 字节切片读取字段
pub fn slice_fixed_fields(body_bytes: &[u8], widths: &[usize]) -> Vec<String> {
    let mut out = Vec::with_capacity(widths.len());
    let mut pos = 0usize;
    for &w in widths {
        if pos >= body_bytes.len() {
            out.push(String::new());
            continue;
        }
        let end = (pos + w).min(body_bytes.len());
        out.push(decode_gbk(&body_bytes[pos..end]).trim().to_string());
        pos = end;
    }
    out
}

/// 将字段标签与值配对为 KV 列表
pub fn zip_kv(labels: &[&str], vals: &[String]) -> Vec<(String, String)> {
    labels
        .iter()
        .enumerate()
        .map(|(i, &k)| (k.to_string(), vals.get(i).cloned().unwrap_or_default()))
        .collect()
}

/// 按分隔符提取字段值（`|` 拆分或空格定长切片）
pub fn split_body_values(
    sep: char,
    body_bytes: &[u8],
    body_text: &str,
    widths: &[usize],
) -> Vec<String> {
    if sep == '|' {
        body_text.split('|').map(|s| s.trim().to_string()).collect()
    } else {
        slice_fixed_fields(body_bytes, widths)
    }
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}
