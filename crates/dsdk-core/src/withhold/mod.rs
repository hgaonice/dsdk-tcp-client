//! 银行批量代扣送盘解析与回盘文件生成模块（7 家银行 + 11 种回盘状态码）

pub mod generator;
pub mod parser;
pub mod sm4;

pub use generator::generate_return_bytes;
pub use parser::{looks_like_hex_cipher, parse_send_file};

use crate::error::DsdkError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 送盘 10 列固定表头（对齐 3.x/4.x 批量代扣规范）
pub const SEND_COLUMNS: [&str; 10] = [
    "费用ID/流水号",
    "用户户号",
    "水费年月",
    "应交合计",
    "水费金额",
    "滞纳金",
    "委托开户名",
    "用户银行账号",
    "身份证号码",
    "水司账号",
];

/// 邮储定宽 10 列默认字节宽（首列按送盘实际宽度自适应 10B 或 12B）
pub const PSBC_BODY_WIDTHS: [usize; 10] = [10, 10, 6, 12, 12, 12, 80, 25, 18, 25];

/// 兴业 006 无分隔符纯定长 10 列字节宽（3.x `BankCollectServiceImpl#getFile` 006 分支）
/// 送盘 210B/行；回盘再追加 4B 结果码 = 214B/行（GBK，CRLF）
pub const CIB_BODY_WIDTHS: [usize; 10] = [10, 10, 6, 12, 12, 12, 80, 25, 18, 25];

/// 支持的 7 家批量代扣银行
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WithholdBank {
    Ccb,  // 001 建设银行（整文件 SM4-GCM）
    Icbc, // 002 工商银行（GBK 11 列 CRLF）
    Boc,  // 004 中国银行（GBK 11 列，行尾补空格至 200B，CRLF）
    Cib,  // 006 兴业银行（无分隔符纯定长 10 列 210B + 4B 结果码，CRLF）
    Bcm,  // 008 交通银行（GBK 12 列含尾空段，CRLF）
    Rcb,  // 009 农商银行（GBK 11 列 CRLF）
    Psbc, // 010 邮储银行（GBK 11 列定宽 + 竖线，LF）
}

pub const ALL_WITHHOLD_BANKS: &[WithholdBank] = &[
    WithholdBank::Ccb,
    WithholdBank::Icbc,
    WithholdBank::Boc,
    WithholdBank::Cib,
    WithholdBank::Bcm,
    WithholdBank::Rcb,
    WithholdBank::Psbc,
];

impl WithholdBank {
    pub fn code(self) -> &'static str {
        match self {
            Self::Ccb => "001",
            Self::Icbc => "002",
            Self::Boc => "004",
            Self::Cib => "006",
            Self::Bcm => "008",
            Self::Rcb => "009",
            Self::Psbc => "010",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ccb => "建设银行",
            Self::Icbc => "工商银行",
            Self::Boc => "中国银行",
            Self::Cib => "兴业银行",
            Self::Bcm => "交通银行",
            Self::Rcb => "农商银行",
            Self::Psbc => "邮储银行",
        }
    }

    pub fn format_desc(self) -> &'static str {
        match self {
            Self::Ccb => "11列 | 整文件 SM4-GCM (UTF-8/CRLF)",
            Self::Icbc => "11列 | GBK 竖线不定长 (CRLF)",
            Self::Boc => "11列 | GBK 竖线，每行右补空格至 200B (CRLF)",
            Self::Cib => "10列 | 无分隔符纯定长 210B + 4B结果码 (CRLF)",
            Self::Bcm => "12列 | GBK 竖线，末尾附空段 | (CRLF)",
            Self::Rcb => "11列 | GBK 竖线不定长 (CRLF)",
            Self::Psbc => "11列 | GBK 竖线+字节定宽 224/226B (LF)",
        }
    }

    pub fn display_label(self) -> String {
        format!("{} - {}", self.code(), self.name())
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_lowercase().as_str() {
            "001" | "ccb" | "ccbdk" | "jsyh" => Some(Self::Ccb),
            "002" | "icbc" | "icbcdk" | "gsyh" => Some(Self::Icbc),
            "004" | "boc" | "bocdk" | "zgyh" => Some(Self::Boc),
            "006" | "cib" | "cibdk" | "xingye" | "xyyh" => Some(Self::Cib),
            "008" | "bcm" | "bcmdk" | "jtyh" => Some(Self::Bcm),
            "009" | "rcb" | "rcbdk" | "nsyh" => Some(Self::Rcb),
            "010" | "psbc" | "psbcdk" | "ycyh" => Some(Self::Psbc),
            _ => None,
        }
    }
}

/// 回盘状态码定义（来自 3.x `BankCollectServiceImpl.getDkResult` 与 4.x `return_flag`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReturnStatusPreset {
    pub code: &'static str,
    pub label: &'static str,
    pub is_success: bool,
}

pub const RETURN_STATUS_PRESETS: &[ReturnStatusPreset] = &[
    ReturnStatusPreset {
        code: "2000",
        label: "成功",
        is_success: true,
    },
    ReturnStatusPreset {
        code: "2041",
        label: "余额不足",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2099",
        label: "初始状态(未作代扣)",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2042",
        label: "金额超限(代理金额为零或超限)",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2011",
        label: "户名不对",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2012",
        label: "身份证号不对",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2013",
        label: "水司帐号不对",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2021",
        label: "无此帐号",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2022",
        label: "帐号已销户",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2023",
        label: "帐号已挂失",
        is_success: false,
    },
    ReturnStatusPreset {
        code: "2024",
        label: "帐号被冻结",
        is_success: false,
    },
];

pub fn return_status_label(code: &str) -> &'static str {
    RETURN_STATUS_PRESETS
        .iter()
        .find(|s| s.code == code.trim())
        .map(|s| s.label)
        .unwrap_or("自定义失败码")
}

/// 单条代扣记录（对应送盘文件 1 行）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithholdRow {
    pub row_no: usize,
    pub fee_id: String,
    pub client_code: String,
    pub year_month: String,
    pub deduct_amount: String,
    pub charge_amount: String,
    pub penalty_amount: String,
    pub account_name: String,
    pub bank_account: String,
    pub id_card: String,
    pub water_account: String,
    pub status_code: String,
}

impl WithholdRow {
    pub fn cells(&self) -> [&str; 10] {
        [
            &self.fee_id,
            &self.client_code,
            &self.year_month,
            &self.deduct_amount,
            &self.charge_amount,
            &self.penalty_amount,
            &self.account_name,
            &self.bank_account,
            &self.id_card,
            &self.water_account,
        ]
    }
}

/// 已加载的送盘文档模型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithholdDocument {
    pub bank: WithholdBank,
    pub source_name: String,
    pub suggested_return_name: String,
    pub col0_width: usize,
    pub source_encrypted: bool,
    pub rows: Vec<WithholdRow>,
}

impl WithholdDocument {
    pub fn apply_batch_status(&mut self, status_code: &str) -> Result<(), DsdkError> {
        let code = validate_return_status(status_code)?;
        for row in &mut self.rows {
            row.status_code = code.to_string();
        }
        Ok(())
    }

    /// 按行号（1起）或户号覆写单行回盘状态
    pub fn apply_overrides(
        &mut self,
        overrides: &HashMap<String, String>,
    ) -> Result<(), DsdkError> {
        let mut validated: HashMap<String, String> = HashMap::new();
        for (k, v) in overrides {
            validated.insert(k.trim().to_string(), validate_return_status(v)?.to_string());
        }
        for row in &mut self.rows {
            if let Some(code) = validated.get(&row.row_no.to_string()) {
                row.status_code = code.clone();
            } else if let Some(code) = validated.get(&row.client_code) {
                row.status_code = code.clone();
            }
        }
        Ok(())
    }

    pub fn count_summary(&self) -> (usize, usize, usize) {
        let total = self.rows.len();
        let ok = self
            .rows
            .iter()
            .filter(|r| r.status_code.trim() == "2000")
            .count();
        (total, ok, total - ok)
    }
}

/// 校验回盘状态码必须在 11 码白名单内
pub fn validate_return_status(code: &str) -> Result<&str, DsdkError> {
    let trimmed = code.trim();
    if RETURN_STATUS_PRESETS.iter().any(|s| s.code == trimmed) {
        Ok(trimmed)
    } else {
        Err(DsdkError::Validation(format!(
            "回盘状态码非法: {}（仅允许 {:?}）",
            code,
            RETURN_STATUS_PRESETS
                .iter()
                .map(|s| s.code)
                .collect::<Vec<_>>()
        )))
    }
}

/// 根据送盘文件名推算回盘文件名（如 `SC00920261104.TXT` -> `YH00920261104.TXT`）
pub fn suggest_return_filename(source_name: &str, bank: WithholdBank) -> String {
    let base = filename_basename(source_name);
    if strip_sc_prefix(base).is_some() {
        format!("YH{}", strip_sc_prefix(base).unwrap())
    } else {
        format!(
            "YH{}{}.TXT",
            bank.code(),
            crate::protocol::today_trade_date()
        )
    }
}

/// 取路径最后一段文件名（按 char 处理，不按字节下标切）
fn filename_basename(source_name: &str) -> &str {
    source_name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(source_name)
}

/// 若文件名以 ASCII `SC` 开头（忽略大小写），返回去掉前 2 个 ASCII 字符后的剩余部分
fn strip_sc_prefix(base: &str) -> Option<&str> {
    if base.len() >= 2
        && base.as_bytes()[0].eq_ignore_ascii_case(&b'S')
        && base.as_bytes()[1].eq_ignore_ascii_case(&b'C')
    {
        Some(&base[2..])
    } else {
        None
    }
}

/// 根据送盘文件名自动识别银行（如 `SC01020261104.TXT` -> 邮储 `010`，`SC001...` -> 建行 `001`）
pub fn detect_bank_from_filename(source_name: &str) -> Option<WithholdBank> {
    let base = filename_basename(source_name);
    let rest = strip_sc_prefix(base)?;
    let code = rest.get(..3)?;
    if code.bytes().all(|b| b.is_ascii_digit()) {
        WithholdBank::from_code(code)
    } else {
        None
    }
}
