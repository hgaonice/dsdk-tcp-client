//! 14 - 实时缴费（写库，含 14/16/17 共享的缴费/发票回包解析）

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
        FieldSpec {
            key: "cciPayAmount",
            label: "缴费金额 (元)",
            placeholder: "如 22.50",
            default_value: "",
            required: true,
            fixed_width: 15,
            is_amount: true,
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

/// 14 缴费 / 16 重开发票 / 17 补打发票 共用同一套响应体格式（17 汇总 + N×4 费项明细）
pub fn parse_pay_or_invoice_response(sep: char, body_bytes: &[u8], body_text: &str) -> ParsedBody {
    let labels = [
        "户号",
        "客户号",
        "户名",
        "地址",
        "发票类型",
        "上次抄表日",
        "本次抄表日",
        "起码",
        "止码",
        "实用水量",
        "计费水量",
        "表状态",
        "户状态",
        "应收金额",
        "实缴金额",
        "欠费/余额",
        "费项条数",
    ];
    let cols: Vec<String> = ["费用项", "水量", "金额", "单价"]
        .iter()
        .map(|s| s.to_string())
        .collect();

    if sep == '|' {
        let pipe_vals: Vec<String> = body_text.split('|').map(|s| s.trim().to_string()).collect();
        let summary = zip_kv(&labels, &pipe_vals);
        let mut rows = Vec::new();
        let mut idx = 17;
        while idx + 4 <= pipe_vals.len() {
            rows.push(pipe_vals[idx..idx + 4].to_vec());
            idx += 4;
        }
        ParsedBody {
            summary_fields: summary,
            detail_columns: cols,
            detail_rows: rows,
        }
    } else {
        let sum_widths = [20, 30, 50, 50, 15, 8, 8, 8, 8, 8, 8, 20, 20, 15, 15, 15, 2];
        let sum_len: usize = sum_widths.iter().sum();
        let vals = slice_fixed_fields(body_bytes, &sum_widths);
        let summary = zip_kv(&labels, &vals);
        let mut rows = Vec::new();
        let det_widths = [16, 8, 15, 8];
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
