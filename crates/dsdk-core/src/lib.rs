//! DsDk 4.x 银行 TCP 报文核心协议库

pub mod bus;
pub mod error;
pub mod protocol;
pub mod transport;
pub mod withhold;

pub use bus::{
    ALL_BUS_CODES, BuildRequest, BusCode, FieldSpec, ParsedRequestPacket, build_packet,
    fix_packet_length, parse_request_packet, parse_response,
};
pub use error::{DsdkError, error_code_message};
pub use protocol::{
    BANK_PRESETS, BankPreset, BuiltPacket, DsdkHeader, HEADER_LENGTH, MAX_PACKAGE_LENGTH,
    MIN_PACKAGE_LENGTH, ParsedBody, ParsedResponse, Separator, decode_gbk, encode_gbk,
    generate_bank_lsh, today_trade_date,
};
pub use transport::send_and_receive;
pub use withhold::{
    ALL_WITHHOLD_BANKS, RETURN_STATUS_PRESETS, ReturnStatusPreset, SEND_COLUMNS, WithholdBank,
    WithholdDocument, WithholdRow, detect_bank_from_filename, generate_return_bytes,
    looks_like_hex_cipher, parse_send_file, return_status_label, suggest_return_filename,
};
