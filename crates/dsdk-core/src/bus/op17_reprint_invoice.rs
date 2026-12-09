//! 17 - 补打发票（只读）

use crate::bus::{FieldSpec, op14_pay};
use crate::protocol::ParsedBody;

pub fn fields() -> Vec<FieldSpec> {
    vec![
        FieldSpec {
            key: "clientCode",
            label: "户号 (clientCode)",
            placeholder: "如 100001",
            default_value: "",
            required: true,
            fixed_width: 20,
            is_amount: false,
        },
        FieldSpec {
            key: "mrMonth",
            label: "账务月 (YYYYMM)",
            placeholder: "如 202611",
            default_value: "",
            required: true,
            fixed_width: 8,
            is_amount: false,
        },
        FieldSpec {
            key: "invoiceNum",
            label: "发票号",
            placeholder: "可空，如 000000000001",
            default_value: "000000000001",
            required: false,
            fixed_width: 12,
            is_amount: false,
        },
    ]
}

pub fn parse_response_body(sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
    op14_pay::parse_pay_or_invoice_response(sep, body_bytes, body_text)
}
