//! 23 - 代扣委托撤销（写库，4 字段；3.x YcPayService:361 强校验户号+银行卡号必填，其余选填）

use crate::bus::FieldSpec;
use crate::protocol::ParsedBody;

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
            key: "idCard",
            label: "证件号",
            placeholder: "可空",
            default_value: "",
            required: false,
            fixed_width: 18,
            is_amount: false,
        },
        FieldSpec {
            key: "bankAccount",
            label: "银行卡号",
            placeholder: "已签约银行账号（3.x必填）",
            default_value: "",
            required: true,
            fixed_width: 25,
            is_amount: false,
        },
        FieldSpec {
            key: "contractNo",
            label: "协议号",
            placeholder: "可空，4.x 为空默认当前协议号",
            default_value: "",
            required: false,
            fixed_width: 20,
            is_amount: false,
        },
    ]
}

pub fn parse_response_body() -> ParsedBody {
    ParsedBody {
        summary_fields: vec![(
            "协议处理结果".into(),
            "撤销成功（23 委托撤销回包体固定为空，头 accountType=23）".into(),
        )],
        detail_columns: vec![],
        detail_rows: vec![],
    }
}
