//! 22 - 代扣委托变更（写库，9 字段；3.x YcPayService:317 强校验户号+新银行卡号必填，其余选填）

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
            key: "bankAccountName",
            label: "开户名",
            placeholder: "可空，4.x 为空沿用原户名",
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
            key: "bankAccount",
            label: "新银行卡号",
            placeholder: "变更后银行账号",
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
            placeholder: "可空，4.x 为空沿用原协议号",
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
            "变更成功（22 委托变更回包体固定为空，头 accountType=22）".into(),
        )],
        detail_columns: vec![],
        detail_rows: vec![],
    }
}
