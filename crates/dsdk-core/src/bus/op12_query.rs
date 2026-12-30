//! 12 - 用户信息查询（只读）

use crate::bus::FieldSpec;
use crate::protocol::{ParsedBody, split_body_values, zip_kv};

pub fn fields() -> Vec<FieldSpec> {
    vec![FieldSpec {
        key: "clientCode",
        label: "户号 (clientCode)",
        placeholder: "如 1003389",
        default_value: "",
        required: true,
        fixed_width: 20,
        is_amount: false,
    }]
}

pub fn parse_response_body(sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
    let labels = [
        "户号",
        "手机号",
        "地址",
        "户名",
        "用户状态",
        "欠费/应收金额",
        "账户余额",
        "欠费起日",
        "欠费止日",
    ];
    let vals = split_body_values(
        sep,
        body_bytes,
        body_text,
        &[20, 20, 50, 50, 10, 20, 20, 8, 8],
    );
    ParsedBody {
        summary_fields: zip_kv(&labels, &vals),
        detail_columns: vec![],
        detail_rows: vec![],
    }
}
