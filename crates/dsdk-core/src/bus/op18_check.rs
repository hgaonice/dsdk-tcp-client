//! 18 - 总账对账（写库；3.x/4.x 仅对账日期必填，笔数与金额非空时才参与文件核对）

use crate::bus::FieldSpec;
use crate::protocol::{ParsedBody, split_body_values, zip_kv};

pub fn fields() -> Vec<FieldSpec> {
    vec![
        FieldSpec {
            key: "checkDate",
            label: "对账日期 (YYYYMMDD)",
            placeholder: "如 20261116",
            default_value: "",
            required: true,
            fixed_width: 8,
            is_amount: false,
        },
        FieldSpec {
            key: "successNum",
            label: "成功总笔数",
            placeholder: "可空，填写时与对账文件核对",
            default_value: "1",
            required: false,
            fixed_width: 8,
            is_amount: false,
        },
        FieldSpec {
            key: "successAmount",
            label: "成功总金额 (元)",
            placeholder: "可空，填写时与对账文件核对",
            default_value: "",
            required: false,
            fixed_width: 15,
            is_amount: true,
        },
    ]
}

pub fn parse_response_body(sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
    let labels = ["对账日期", "成功总笔数", "成功总金额"];
    let vals = split_body_values(sep, body_bytes, body_text, &[8, 8, 15]);
    ParsedBody {
        summary_fields: zip_kv(&labels, &vals),
        detail_columns: vec![],
        detail_rows: vec![],
    }
}
