//! 15 - 缴费冲正（写库，仅支持 | 分隔符）

use crate::bus::FieldSpec;
use crate::protocol::{ParsedBody, split_body_values, zip_kv};

pub fn fields() -> Vec<FieldSpec> {
    vec![
        FieldSpec {
            key: "orderNumber",
            label: "原缴费银行流水号",
            placeholder: "20位原缴费 bankLsh",
            default_value: "",
            required: true,
            fixed_width: 20,
            is_amount: false,
        },
        FieldSpec {
            key: "cciPayAmount",
            label: "冲正金额 (元)",
            placeholder: "如 22.50",
            default_value: "",
            required: true,
            fixed_width: 15,
            is_amount: true,
        },
    ]
}

pub fn parse_response_body(sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
    let labels = ["冲正结果码", "冲正金额"];
    let vals = split_body_values(sep, body_bytes, body_text, &[10, 15]);
    ParsedBody {
        summary_fields: zip_kv(&labels, &vals),
        detail_columns: vec![],
        detail_rows: vec![],
    }
}
