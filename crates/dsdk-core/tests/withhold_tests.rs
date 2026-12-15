//! 6 家银行批量代扣送盘解析与回盘文件生成单元测试（含 SM4-GCM、中行 200B、交行 12 列、邮储 224/226B）

use dsdk_core::withhold::sm4::{decrypt_gcm_hex, encrypt_gcm_hex};
use dsdk_core::*;
use std::collections::HashMap;

const SAMPLE_LINE_1: &str = "100000000201|100001|202611|22.50|22.50|0.00|测试用户A|6222020200000000001||6222000000000000001";
const SAMPLE_LINE_2: &str = "100000000202|100002|202611|54.84|50.00|4.84|测试用户B|6222020200000000002||6222000000000000001";
const TEST_SM4_KEY: &str = "0123456789ABCDEFFEDCBA9876543210";

#[test]
fn test_sm4_gcm_roundtrip_utf8() {
    let plain = format!("{}\n{}\n", SAMPLE_LINE_1, SAMPLE_LINE_2);
    let cipher = encrypt_gcm_hex(&plain, TEST_SM4_KEY).expect("encrypt ok");
    assert!(cipher.bytes().all(|b| b.is_ascii_hexdigit()));
    let dec = decrypt_gcm_hex(&cipher, TEST_SM4_KEY).expect("decrypt ok");
    assert_eq!(dec, plain);
    assert!(decrypt_gcm_hex(&cipher, "00000000000000000000000000000000").is_err());
    // 非 ASCII 输入不能 panic，必须返回 Validation 错误
    assert!(decrypt_gcm_hex("中文密钥非法输入", TEST_SM4_KEY).is_err());
    assert!(encrypt_gcm_hex("test", "中文密钥").is_err());
}

#[test]
fn test_all_6_banks_send_to_return_formats() {
    let gbk_two_lines = encode_gbk(&format!("{}\r\n{}\r\n", SAMPLE_LINE_1, SAMPLE_LINE_2)).unwrap();

    // 1. 工商 002 & 农商 009: 11 列 GBK CRLF
    for bank in [WithholdBank::Icbc, WithholdBank::Rcb] {
        let mut doc = parse_send_file(bank, "SC00920261215.TXT", &gbk_two_lines, None).unwrap();
        assert_eq!(doc.suggested_return_name, "YH00920261215.TXT");
        doc.rows[1].status_code = "2041".into();
        let out = generate_return_bytes(&doc, None).unwrap();
        let txt = decode_gbk(&out);
        let lines: Vec<&str> = txt.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].split('|').count(), 11);
        assert!(lines[0].ends_with("|2000"));
        assert!(lines[1].ends_with("|2041"));
    }

    // 2. 中国 004: 11 列每行补空格至 200 GBK 字节
    let mut boc = parse_send_file(WithholdBank::Boc, "SC00420261215.TXT", &gbk_two_lines, None).unwrap();
    boc.apply_batch_status("2099");
    let boc_out = generate_return_bytes(&boc, None).unwrap();
    let boc_txt = decode_gbk(&boc_out);
    for line in boc_txt.lines() {
        assert_eq!(encode_gbk(line).unwrap().len(), 200);
        assert_eq!(line.split('|').nth(10).unwrap().trim(), "2099");
    }

    // 3. 交通 008: 12 列含尾空段 |
    let bcm = parse_send_file(WithholdBank::Bcm, "SC00820261215.TXT", &gbk_two_lines, None).unwrap();
    let bcm_out = generate_return_bytes(&bcm, None).unwrap();
    let bcm_txt = decode_gbk(&bcm_out);
    assert_eq!(bcm_txt.lines().next().unwrap().split('|').count(), 12);
    assert!(bcm_txt.lines().next().unwrap().ends_with("|2000|"));

    // 4. 邮储 010: 定宽 12 位首列 -> 226 GBK 字节/行, LF
    let psbc = parse_send_file(WithholdBank::Psbc, "SC01020261215.TXT", &gbk_two_lines, None).unwrap();
    assert_eq!(psbc.col0_width, 12);
    let psbc_out = generate_return_bytes(&psbc, None).unwrap();
    assert!(!psbc_out.windows(2).any(|w| w == b"\r\n"));
    let psbc_txt = decode_gbk(&psbc_out);
    for line in psbc_txt.lines() {
        assert_eq!(encode_gbk(line).unwrap().len(), 226);
        assert!(line.ends_with("|2000"));
    }

    // 5. 建设 001: 整文件 SM4-GCM 密文送盘 -> 整文件 SM4-GCM 密文回盘
    let ccb_plain = format!("{}\n{}\n", SAMPLE_LINE_1, SAMPLE_LINE_2);
    let ccb_cipher = encrypt_gcm_hex(&ccb_plain, TEST_SM4_KEY).unwrap();
    let mut ccb = parse_send_file(WithholdBank::Ccb, "SC00120261215.TXT", ccb_cipher.as_bytes(), Some(TEST_SM4_KEY)).unwrap();
    let mut ov = HashMap::new();
    ov.insert("100002".to_string(), "2041".to_string());
    ccb.apply_overrides(&ov);
    assert_eq!(ccb.count_summary(), (2, 1, 1));
    let ccb_ret_hex = String::from_utf8(generate_return_bytes(&ccb, Some(TEST_SM4_KEY)).unwrap()).unwrap();
    let ccb_ret_plain = decrypt_gcm_hex(&ccb_ret_hex, TEST_SM4_KEY).unwrap();
    let ccb_lines: Vec<&str> = ccb_ret_plain.lines().collect();
    assert!(ccb_lines[0].ends_with("|2000"));
    assert!(ccb_lines[1].ends_with("|2041"));

    // 6. 文件名自动识别银行校验
    assert_eq!(detect_bank_from_filename("SC00120261104.TXT"), Some(WithholdBank::Ccb));
    assert_eq!(detect_bank_from_filename("SC01020261104.TXT"), Some(WithholdBank::Psbc));
    assert_eq!(detect_bank_from_filename("SC00920261104.TXT"), Some(WithholdBank::Rcb));
}
