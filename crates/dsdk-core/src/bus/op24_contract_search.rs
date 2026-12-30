//! 24 - 代扣委托查询（只读，9 字段回包，头 accountType=24）

use crate::bus::FieldSpec;
use crate::protocol::{ParsedBody, split_body_values, zip_kv};

pub fn fields() -> Vec<FieldSpec> {
    vec![FieldSpec {
        key: "clientCode",
        label: "户号 (clientCode)",
        placeholder: "如 100001",
        default_value: "",
        required: true,
        fixed_width: 20,
        is_amount: false,
    }]
}

pub fn parse_response_body(sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
    let labels = [
        "户号",
        "证件号",
        "开户名",
        "地址",
        "邮编",
        "固话",
        "银行卡号",
        "水司收款账号",
        "协议号",
    ];
    let vals = split_body_values(
        sep,
        body_bytes,
        body_text,
        &[20, 18, 60, 60, 6, 15, 25, 25, 20],
    );
    ParsedBody {
        summary_fields: zip_kv(&labels, &vals),
        detail_columns: vec![],
        detail_rows: vec![],
    }
}
