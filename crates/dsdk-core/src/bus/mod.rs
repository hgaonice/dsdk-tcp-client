//! 12–24 业务模块总入口：业务码枚举、字段定义与独立业务分发

pub mod builder;
pub mod op12_query;
pub mod op13_query_bill;
pub mod op14_pay;
pub mod op15_cancel;
pub mod op16_reopen_invoice;
pub mod op17_reprint_invoice;
pub mod op18_check;
pub mod op21_contract_sign;
pub mod op22_contract_change;
pub mod op23_contract_cancel;
pub mod op24_contract_search;
pub mod parser;
pub mod request_parser;

pub use builder::{BuildRequest, build_packet};
pub use parser::parse_response;
pub use request_parser::{ParsedRequestPacket, fix_packet_length, parse_request_packet};

use crate::protocol::ParsedBody;
use serde::{Deserialize, Serialize};

/// 12–24 业务码（共 11 类，无 19/20）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BusCode {
    ChargeQuery,     // 12
    ChargeQueryBill, // 13
    ChargePay,       // 14
    ChargeCancel,    // 15
    ReopenInvoice,   // 16
    ReprintInvoice,  // 17
    ChargeCheck,     // 18
    ContractSign,    // 21
    ContractChange,  // 22
    ContractCancel,  // 23
    ContractSearch,  // 24
}

pub const ALL_BUS_CODES: &[BusCode] = &[
    BusCode::ChargeQuery,
    BusCode::ChargeQueryBill,
    BusCode::ChargePay,
    BusCode::ChargeCancel,
    BusCode::ReopenInvoice,
    BusCode::ReprintInvoice,
    BusCode::ChargeCheck,
    BusCode::ContractSign,
    BusCode::ContractChange,
    BusCode::ContractCancel,
    BusCode::ContractSearch,
];

/// 业务表单字段定义（供 UI/CLI/MCP 动态渲染与校验）
#[derive(Debug, Clone)]
pub struct FieldSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub placeholder: &'static str,
    pub default_value: &'static str,
    pub required: bool,
    pub fixed_width: usize,
    pub is_amount: bool,
}

impl BusCode {
    pub fn code(self) -> &'static str {
        match self {
            Self::ChargeQuery => "12",
            Self::ChargeQueryBill => "13",
            Self::ChargePay => "14",
            Self::ChargeCancel => "15",
            Self::ReopenInvoice => "16",
            Self::ReprintInvoice => "17",
            Self::ChargeCheck => "18",
            Self::ContractSign => "21",
            Self::ContractChange => "22",
            Self::ContractCancel => "23",
            Self::ContractSearch => "24",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::ChargeQuery => "用户信息查询",
            Self::ChargeQueryBill => "费用查询（未缴/已缴）",
            Self::ChargePay => "实时缴费",
            Self::ChargeCancel => "缴费冲正",
            Self::ReopenInvoice => "重开发票",
            Self::ReprintInvoice => "补打发票",
            Self::ChargeCheck => "总账对账",
            Self::ContractSign => "代扣委托签约",
            Self::ContractChange => "代扣委托变更",
            Self::ContractCancel => "代扣委托撤销",
            Self::ContractSearch => "代扣委托查询",
        }
    }

    pub fn display_label(self) -> String {
        if self.is_write() {
            format!("{} - {} [写库]", self.code(), self.name())
        } else {
            format!("{} - {}", self.code(), self.name())
        }
    }

    pub fn is_write(self) -> bool {
        matches!(
            self,
            Self::ChargePay
                | Self::ChargeCancel
                | Self::ChargeCheck
                | Self::ContractSign
                | Self::ContractChange
                | Self::ContractCancel
        )
    }

    pub fn is_contract(self) -> bool {
        matches!(
            self,
            Self::ContractSign | Self::ContractChange | Self::ContractCancel | Self::ContractSearch
        )
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "12" => Some(Self::ChargeQuery),
            "13" => Some(Self::ChargeQueryBill),
            "14" => Some(Self::ChargePay),
            "15" => Some(Self::ChargeCancel),
            "16" => Some(Self::ReopenInvoice),
            "17" => Some(Self::ReprintInvoice),
            "18" => Some(Self::ChargeCheck),
            "21" => Some(Self::ContractSign),
            "22" => Some(Self::ContractChange),
            "23" => Some(Self::ContractCancel),
            "24" => Some(Self::ContractSearch),
            _ => None,
        }
    }

    pub fn fields(self) -> Vec<FieldSpec> {
        match self {
            Self::ChargeQuery => op12_query::fields(),
            Self::ChargeQueryBill => op13_query_bill::fields(),
            Self::ChargePay => op14_pay::fields(),
            Self::ChargeCancel => op15_cancel::fields(),
            Self::ReopenInvoice => op16_reopen_invoice::fields(),
            Self::ReprintInvoice => op17_reprint_invoice::fields(),
            Self::ChargeCheck => op18_check::fields(),
            Self::ContractSign => op21_contract_sign::fields(),
            Self::ContractChange => op22_contract_change::fields(),
            Self::ContractCancel => op23_contract_cancel::fields(),
            Self::ContractSearch => op24_contract_search::fields(),
        }
    }

    pub fn parse_response_body(self, sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
        match self {
            Self::ChargeQuery => op12_query::parse_response_body(sep, body_bytes, body_text),
            Self::ChargeQueryBill => {
                op13_query_bill::parse_response_body(sep, body_bytes, body_text)
            }
            Self::ChargePay => op14_pay::parse_pay_or_invoice_response(sep, body_bytes, body_text),
            Self::ChargeCancel => op15_cancel::parse_response_body(sep, body_bytes, body_text),
            Self::ReopenInvoice => {
                op16_reopen_invoice::parse_response_body(sep, body_bytes, body_text)
            }
            Self::ReprintInvoice => {
                op17_reprint_invoice::parse_response_body(sep, body_bytes, body_text)
            }
            Self::ChargeCheck => op18_check::parse_response_body(sep, body_bytes, body_text),
            Self::ContractSign => op21_contract_sign::parse_response_body(),
            Self::ContractChange => op22_contract_change::parse_response_body(),
            Self::ContractCancel => op23_contract_cancel::parse_response_body(),
            Self::ContractSearch => {
                op24_contract_search::parse_response_body(sep, body_bytes, body_text)
            }
        }
    }
}
