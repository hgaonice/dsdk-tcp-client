//! 13 - 费用查询（未缴 0 / 已缴 1，只读，含多行明细）

use crate::bus::FieldSpec;
use crate::protocol::{ParsedBody, slice_fixed_fields, zip_kv};

pub fn fields() -> Vec<FieldSpec> {
    vec![
        FieldSpec {
            key: "clientCode",
            label: "户号",
            placeholder: "如 100001",
            default_value: "",
            required: true,
            fixed_width: 20,
            is_amount: false,
        },
        FieldSpec {
            key: "chargeCancelState",
            label: "缴费状态 (0未缴/1已缴)",
            placeholder: "0 或 1",
            default_value: "0",
            required: true,
            fixed_width: 1,
            is_amount: false,
        },
        FieldSpec {
            key: "bgnChargeDate",
            label: "开始日期 (YYYYMMDD)",
            placeholder: "可空，如 20250101",
            default_value: "20250101",
            required: false,
            fixed_width: 8,
            is_amount: false,
        },
        FieldSpec {
            key: "endChargeDate",
            label: "结束日期 (YYYYMMDD)",
            placeholder: "可空，如 20261231",
            default_value: "20261231",
            required: false,
            fixed_width: 8,
            is_amount: false,
        },
    ]
}

pub fn parse_response_body(sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
    let labels = [
        "户号",
        "户名",
        "地址",
        "手机号",
        "余额",
        "应收总额",
        "实收总额",
        "欠费总额",
        "明细条数",
    ];
    let cols: Vec<String> = [
        "抄表/开账日",
        "起码",
        "止码",
        "水量",
        "减免量",
        "水费",
        "违约金",
        "已缴",
        "欠费",
        "状态",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    if sep == '|' {
        let pipe_vals: Vec<String> = body_text.split('|').map(|s| s.trim().to_string()).collect();
        let summary = zip_kv(&labels, &pipe_vals);
        let mut rows = Vec::new();
        let mut idx = 9;
        while idx + 10 <= pipe_vals.len() {
            rows.push(pipe_vals[idx..idx + 10].to_vec());
            idx += 10;
        }
        ParsedBody {
            summary_fields: summary,
            detail_columns: cols,
            detail_rows: rows,
        }
    } else {
        let sum_widths = [20, 50, 50, 20, 15, 15, 15, 15, 2];
        let sum_len: usize = sum_widths.iter().sum();
        let vals = slice_fixed_fields(body_bytes, &sum_widths);
        let summary = zip_kv(&labels, &vals);
        let mut rows = Vec::new();
        let det_widths = [8, 8, 8, 8, 8, 15, 15, 15, 15, 8];
        let det_len: usize = det_widths.iter().sum();
        let mut pos = sum_len;
        while pos + det_len <= body_bytes.len() {
            rows.push(slice_fixed_fields(
                &body_bytes[pos..pos + det_len],
                &det_widths,
            ));
            pos += det_len;
        }
        ParsedBody {
            summary_fields: summary,
            detail_columns: cols,
            detail_rows: rows,
        }
    }
}
