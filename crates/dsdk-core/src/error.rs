//! DsDk 协议错误类型与 18 个三位结果码字典（对齐 4.x `DsdkErrorCode`）

use thiserror::Error;

/// 协议组包、校验与 TCP 通信错误
#[derive(Debug, Error)]
pub enum DsdkError {
    #[error("参数校验失败: {0}")]
    Validation(String),
    #[error("GBK 编码失败: 包含无法用 GBK 表示的字符")]
    GbkEncode,
    #[error("包长超限: {0} 字节（协议上限 9999）")]
    PacketTooLarge(usize),
    #[error("TCP 连接/通信失败: {0}")]
    Io(#[from] std::io::Error),
    #[error("回包协议非法: {0}")]
    InvalidResponse(String),
}

/// 三位结果码中文释义（对齐 4.x `DsdkErrorCode`）
pub fn error_code_message(code: &str) -> &'static str {
    match code.trim() {
        "000" => "处理结果正确",
        "001" => "无此用户",
        "002" => "对帐错误 / 无欠费或对账单未收到",
        "003" => "提交失败",
        "004" => "补打发票的发票号更新失败",
        "005" => "业务ID错误",
        "006" => "允许处理的开帐日期个数错误",
        "007" => "冲正错误",
        "008" => "银行错误",
        "009" => "缺少日期 / 报文参数错误",
        "010" => "无数据",
        "011" => "已缴费",
        "012" => "已开票",
        "013" => "进帐流水号重复",
        "014" => "金额不符",
        "015" => "还有以前欠费",
        "016" => "非委托代扣户 / 协议不存在",
        "999" => "其他故障（前置机或中心异常）",
        _ => "未知结果码",
    }
}
