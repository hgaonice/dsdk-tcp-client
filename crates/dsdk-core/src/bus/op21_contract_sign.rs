//! 21 - 代扣委托签约（写库，10 字段；3.x YcPayService:275 强校验户号+银行卡号必填，其余选填）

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
            placeholder: "可空，4.x 取客户档案",
            default_value: "",
            required: false,
            fixed_width: 18,
            is_amount: false,
        },
        FieldSpec {
            key: "bankAccountName",
            label: "开户名",
            placeholder: "3.x可空 / 4.x建议填",
            default_value: "",
            required: false,
            fixed_width: 60,
            is_amount: false,
        },
        FieldSpec {
            key: "address",
            label: "地址",
            placeholder: "可空",
            default_value: "",
            required: false,
            fixed_width: 60,
            is_amount: false,
        },
        FieldSpec {
            key: "zipCode",
            label: "邮编",
            placeholder: "可空，如 363000",
            default_value: "363000",
            required: false,
            fixed_width: 6,
            is_amount: false,
        },
        FieldSpec {
            key: "tel",
            label: "固话",
            placeholder: "可空，如 010-00000000",
            default_value: "",
            required: false,
            fixed_width: 15,
            is_amount: false,
        },
        FieldSpec {
            key: "mobile",
            label: "手机号",
            placeholder: "可空，4.x 取客户档案",
            default_value: "",
            required: false,
            fixed_width: 15,
            is_amount: false,
        },
        FieldSpec {
            key: "bankAccount",
            label: "银行卡号",
            placeholder: "扣款银行账号",
            default_value: "",
            required: true,
            fixed_width: 25,
            is_amount: false,
        },
        FieldSpec {
            key: "waterBankAccount",
            label: "水司收款账号",
            placeholder: "可空",
            default_value: "",
            required: false,
            fixed_width: 25,
            is_amount: false,
        },
        FieldSpec {
            key: "contractNo",
            label: "协议号",
            placeholder: "可空，服务端自动处理",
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
            "签约成功（21 委托签约回包体固定为空，头 accountType=21）".into(),
        )],
        detail_columns: vec![],
        detail_rows: vec![],
    }
}
