//! 12-24 × 6 家银行（含兴业 006）全矩阵 TCP 往返与参数校验集成测试

use dsdk_core::*;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;

fn sample_fields(bus: BusCode) -> HashMap<String, String> {
    let mut m = HashMap::new();
    match bus {
        BusCode::ChargeQuery | BusCode::ContractSearch => {
            m.insert("clientCode".into(), "100001".into());
        }
        BusCode::ChargeQueryBill => {
            m.insert("clientCode".into(), "100001".into());
            m.insert("chargeCancelState".into(), "0".into());
            m.insert("bgnChargeDate".into(), "20250101".into());
            m.insert("endChargeDate".into(), "20261231".into());
        }
        BusCode::ChargePay => {
            m.insert("clientCode".into(), "100001".into());
            m.insert("bgnChargeDate".into(), "20250101".into());
            m.insert("endChargeDate".into(), "20261231".into());
            m.insert("cciPayAmount".into(), "22.50".into());
            m.insert("invoiceNum".into(), "000000000001".into());
        }
        BusCode::ChargeCancel => {
            m.insert("orderNumber".into(), "20261116165844751449".into());
            m.insert("cciPayAmount".into(), "22.50".into());
        }
        BusCode::ReopenInvoice => {
            m.insert("orderNumber".into(), "20261116165844751449".into());
            m.insert("invoiceNum".into(), "000000000001".into());
        }
        BusCode::ReprintInvoice => {
            m.insert("clientCode".into(), "100001".into());
            m.insert("mrMonth".into(), "202611".into());
            m.insert("invoiceNum".into(), "000000000001".into());
        }
        BusCode::ChargeCheck => {
            m.insert("checkDate".into(), "20261116".into());
            m.insert("successNum".into(), "1".into());
            m.insert("successAmount".into(), "22.50".into());
        }
        BusCode::ContractSign => {
            for (k, v) in [
                ("clientCode", "100001"),
                ("idCard", "100000200000000000"),
                ("bankAccountName", "测试用户"),
                ("address", "示例大道100号"),
                ("zipCode", "363000"),
                ("tel", "010-00000000"),
                ("mobile", "13800138000"),
                ("bankAccount", "6222020200000000201"),
                ("waterBankAccount", ""),
                ("contractNo", "DEVBCM20261116S01"),
            ] {
                m.insert(k.into(), v.into());
            }
        }
        BusCode::ContractChange => {
            for (k, v) in [
                ("clientCode", "100001"),
                ("idCard", "100000200000000000"),
                ("bankAccountName", "测试用户"),
                ("address", "示例大道100号"),
                ("zipCode", "363000"),
                ("tel", "010-00000000"),
                ("bankAccount", "6222020200000000202"),
                ("waterBankAccount", ""),
                ("contractNo", "DEVBCM20261116S01"),
            ] {
                m.insert(k.into(), v.into());
            }
        }
        BusCode::ContractCancel => {
            for (k, v) in [
                ("clientCode", "100001"),
                ("idCard", "100000200000000000"),
                ("bankAccount", "6222020200000000202"),
                ("contractNo", "DEVBCM20261116S01"),
            ] {
                m.insert(k.into(), v.into());
            }
        }
    }
    m
}

fn mock_body(bus: BusCode) -> &'static str {
    match bus {
        BusCode::ChargeQuery => {
            "100001|13800138000|示例大道100号|测试用户|正常|22.50|0.00|20261101|20261130"
        }
        BusCode::ChargeQueryBill => {
            "100001|测试用户|示例大道100号|13800138000|0.00|22.50|22.50|0.00|1|20261101|100|110|10|0|22.50|0.00|22.50|0.00|1"
        }
        BusCode::ChargePay | BusCode::ReopenInvoice | BusCode::ReprintInvoice => {
            "100001|100001|测试用户|示例大道100号|电子发票|20261001|20261101|100|110|10|10|正常|正常|22.50|22.50|0.00|1|基本水费|10|22.50|2.25"
        }
        BusCode::ChargeCancel => "000|22.50",
        BusCode::ChargeCheck => "20261116|1|22.50",
        BusCode::ContractSign | BusCode::ContractChange | BusCode::ContractCancel => "",
        BusCode::ContractSearch => {
            "100001|100000200000000000|测试用户|示例大道100号|363000|010-00000000|6222020200000000201||DEVBCM20261116S01"
        }
    }
}

#[test]
fn test_all_6_banks_x_11_bus_codes_tcp_roundtrip() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock tcp");
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        for _ in 0..(BANK_PRESETS.len() * ALL_BUS_CODES.len()) {
            let (mut stream, _) = listener.accept().unwrap();
            let mut hdr = [0u8; HEADER_LENGTH];
            stream.read_exact(&mut hdr).unwrap();
            let total: usize = std::str::from_utf8(&hdr[34..38]).unwrap().parse().unwrap();
            let mut body = vec![0u8; total - HEADER_LENGTH];
            stream.read_exact(&mut body).unwrap();
            let bus_str = std::str::from_utf8(&hdr[0..2]).unwrap();
            let bus = BusCode::from_code(bus_str).unwrap();
            let resp_body = encode_gbk(mock_body(bus)).unwrap();
            let acc = if bus.is_contract() {
                bus_str
            } else {
                std::str::from_utf8(&hdr[41..43]).unwrap()
            };
            let resp_hdr = format!(
                "{}{:04}000{}",
                std::str::from_utf8(&hdr[0..34]).unwrap(),
                HEADER_LENGTH + resp_body.len(),
                acc
            );
            let mut frame = resp_hdr.into_bytes();
            frame.extend_from_slice(&resp_body);
            stream.write_all(&frame).unwrap();
        }
    });
    for bank in BANK_PRESETS {
        for &bus in ALL_BUS_CODES {
            let req = BuildRequest {
                bus_code: bus,
                bank_code: bank.code.into(),
                bank_lsh: "20261208190000000001".into(),
                trade_date: "20261208".into(),
                separator: Separator::Pipe,
                account_type: "XJ".into(),
                fields: sample_fields(bus),
            };
            let pkt = build_packet(&req).unwrap();
            let resp = send_and_receive("127.0.0.1", port, 5, &pkt).unwrap();
            assert!(resp.success && resp.protocol_ok && !resp.summary_fields.is_empty());
        }
    }
    server.join().unwrap();
}

#[test]
fn test_validations_and_sample_packet() {
    let mut f = HashMap::new();
    f.insert("clientCode".into(), "1003389".into());
    let req = BuildRequest {
        bus_code: BusCode::ChargeQuery,
        bank_code: "009".into(),
        bank_lsh: "00092026120257876033".into(),
        trade_date: "20261202".into(),
        separator: Separator::Pipe,
        account_type: "XJ".into(),
        fields: f,
    };
    let pkt = build_packet(&req).unwrap();
    assert_eq!(
        pkt.full_text,
        "120090009202612025787603320261202|0050000XJ1003389"
    );
    assert!(
        send_and_receive(" ", 8888, 5, &pkt)
            .unwrap_err()
            .to_string()
            .contains("IP 不能为空")
    );

    let mut bad_date = req.clone();
    bad_date.trade_date = "20261399".into();
    assert!(
        build_packet(&bad_date)
            .unwrap_err()
            .to_string()
            .contains("合法 8 位日期")
    );

    let mut bad_len = req;
    bad_len
        .fields
        .insert("clientCode".into(), "123456789012345678901".into());
    assert!(
        build_packet(&bad_len)
            .unwrap_err()
            .to_string()
            .contains("超过上限")
    );
}

#[test]
fn test_parse_request_packet_bidirectional_and_fix_length() {
    // 1. 直接解析用户外部提供的现成报文并回填校验
    let raw = "120090009202612025787603320261202|0050000XJ1003389";
    let parsed = parse_request_packet(raw).expect("sample raw packet should parse");
    assert_eq!(parsed.bus_code, BusCode::ChargeQuery);
    assert_eq!(parsed.bank_code, "009");
    assert_eq!(parsed.bank_lsh, "00092026120257876033");
    assert_eq!(parsed.trade_date, "20261202");
    assert_eq!(
        parsed.fields.get("clientCode").map(String::as_str),
        Some("1003389")
    );

    // 2. 12-24 全部 11 类业务组包 -> 反向解析往返一致（含 21/22 中文 GBK）
    for &bus in ALL_BUS_CODES {
        let req = BuildRequest {
            bus_code: bus,
            bank_code: "008".into(),
            bank_lsh: "20261209150000000001".into(),
            trade_date: "20261209".into(),
            separator: Separator::Pipe,
            account_type: "XJ".into(),
            fields: sample_fields(bus),
        };
        let built = build_packet(&req).unwrap();
        let back = parse_request_packet(&built.full_text).unwrap();
        assert_eq!(back.bus_code, bus);
        assert_eq!(back.fields, req.fields);
    }

    // 3. 手改外部报文导致包长不符 -> 校验拦截 -> fix_packet_length 自动修正恢复
    let wrong_len = "120090009202612025787603320261202|0050000XJ10033899";
    assert!(
        parse_request_packet(wrong_len)
            .unwrap_err()
            .to_string()
            .contains("包长校验失败")
    );
    let fixed = fix_packet_length(wrong_len).unwrap();
    let ok = parse_request_packet(&fixed).unwrap();
    assert_eq!(ok.packet.total_bytes, 51);
    assert_eq!(
        ok.fields.get("clientCode").map(String::as_str),
        Some("10033899")
    );

    // 4. 21 委托签约空协议号（132B 脱敏测试报文）应直接校验通过
    let sign_empty_contract = "210090009202803045796580020280304|0132000XJ61003400|110101199001010011|测试用户|示例大道100号|||13800138000|6222020200000000000001||";
    let p21 =
        parse_request_packet(sign_empty_contract).expect("21 with empty contractNo must pass");
    assert_eq!(p21.bus_code, BusCode::ContractSign);
    assert_eq!(p21.bank_code, "009");
    assert_eq!(p21.packet.total_bytes, 132);
    assert_eq!(p21.fields.get("contractNo").map(String::as_str), Some(""));
}

#[test]
fn test_regression_non_ascii_response_header_returns_err_without_panic() {
    let req_header = DsdkHeader {
        bus_code: "12".into(),
        bank_code: "009".into(),
        bank_lsh: "20261202150000000001".into(),
        trade_date: "20261202".into(),
        separator: '|',
        package_len: 50,
        msg_code: "000".into(),
        account_type: "XJ".into(),
    };
    // 43 字节头中混入中文（GBK 2 字节），旧实现按字节下标切 str 会 panic
    let mut raw = Vec::new();
    raw.extend_from_slice(b"1200900092026120215000000"); // 28 bytes
    raw.extend_from_slice(&encode_gbk("中文").unwrap()); // replaces bytes 28..32
    raw.extend_from_slice(b"0202|0050000XJ1003389"); // tail
    assert_eq!(raw.len(), 43 + 7);
    let res = parse_response(&req_header, &raw, 1);
    assert!(res.is_err(), "non-ascii header must be rejected, not panic");
    assert!(res.unwrap_err().to_string().contains("非 ASCII"));
}

#[test]
fn test_regression_amount_validation_rejects_non_decimal() {
    let req = BuildRequest {
        bus_code: BusCode::ChargePay,
        bank_code: "009".into(),
        bank_lsh: "20261202150000000001".into(),
        trade_date: "20261202".into(),
        separator: Separator::Pipe,
        account_type: "XJ".into(),
        fields: sample_fields(BusCode::ChargePay),
    };
    for bad in [
        "NaN", "inf", "1e5", "-5.00", "12.345", " ", "22.5.0", "22.", ".5", "1,000",
    ] {
        let mut r = req.clone();
        r.fields.insert("cciPayAmount".into(), bad.into());
        assert!(build_packet(&r).is_err(), "amount {bad:?} must be rejected");
    }
    for ok in ["22", "22.5", "22.50", "0", "0.00", "1000000.00"] {
        let mut r = req.clone();
        r.fields.insert("cciPayAmount".into(), ok.into());
        assert!(build_packet(&r).is_ok(), "amount {ok:?} must be accepted");
    }
}

#[test]
fn test_regression_non_ascii_request_header_returns_err_without_panic() {
    // 构造一个 43 字节头中含中文（GBK 双字节）的请求报文：旧实现按字节下标切 str 会 panic
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"12009000920261202"); // 17
    bytes.extend_from_slice(&encode_gbk("中文").unwrap()); // 4 bytes
    bytes.extend_from_slice(b"150000000001|0000000000"); // pad to header
    while bytes.len() < 43 {
        bytes.push(b'0');
    }
    bytes.extend_from_slice(encode_gbk("1003389").unwrap().as_slice());
    let total = bytes.len();
    let len_pos = 34usize;
    let len_str = format!("{:04}", total);
    bytes[len_pos..len_pos + 4].copy_from_slice(len_str.as_bytes());
    let raw_request = decode_gbk(&bytes);

    let res = parse_request_packet(&raw_request);
    assert!(
        res.is_err(),
        "non-ascii request header must be rejected, not panic"
    );
    assert!(res.unwrap_err().to_string().contains("ASCII"));

    let fix_res = fix_packet_length(&raw_request);
    assert!(
        fix_res.is_err(),
        "fix_packet_length must reject non-ascii header, not panic"
    );
}
