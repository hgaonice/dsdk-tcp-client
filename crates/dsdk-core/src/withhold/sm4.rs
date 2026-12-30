//! 纯 Rust GB/T 32907 SM4 分组密码与 NIST SP 800-38D SM4-GCM 实现
//!
//! 严格对齐 3.x/4.x `SM4Utils.encryptGcm / decryptGcm`（`SM4/GCM/NoPadding`，16 字节 IV = 密钥本身，UTF-8 明文，Hex 密文+16B Tag）。

use crate::error::DsdkError;

const SBOX: [u8; 256] = [
    0xd6, 0x90, 0xe9, 0xfe, 0xcc, 0xe1, 0x3d, 0xb7, 0x16, 0xb6, 0x14, 0xc2, 0x28, 0xfb, 0x2c, 0x05,
    0x2b, 0x67, 0x9a, 0x76, 0x2a, 0xbe, 0x04, 0xc3, 0xaa, 0x44, 0x13, 0x26, 0x49, 0x86, 0x06, 0x99,
    0x9c, 0x42, 0x50, 0xf4, 0x91, 0xef, 0x98, 0x7a, 0x33, 0x54, 0x0b, 0x43, 0xed, 0xcf, 0xac, 0x62,
    0xe4, 0xb3, 0x1c, 0xa9, 0xc9, 0x08, 0xe8, 0x95, 0x80, 0xdf, 0x94, 0xfa, 0x75, 0x8f, 0x3f, 0xa6,
    0x47, 0x07, 0xa7, 0xfc, 0xf3, 0x73, 0x17, 0xba, 0x83, 0x59, 0x3c, 0x19, 0xe6, 0x85, 0x4f, 0xa8,
    0x68, 0x6b, 0x81, 0xb2, 0x71, 0x64, 0xda, 0x8b, 0xf8, 0xeb, 0x0f, 0x4b, 0x70, 0x56, 0x9d, 0x35,
    0x1e, 0x24, 0x0e, 0x5e, 0x63, 0x58, 0xd1, 0xa2, 0x25, 0x22, 0x7c, 0x3b, 0x01, 0x21, 0x78, 0x87,
    0xd4, 0x00, 0x46, 0x57, 0x9f, 0xd3, 0x27, 0x52, 0x4c, 0x36, 0x02, 0xe7, 0xa0, 0xc4, 0xc8, 0x9e,
    0xea, 0xbf, 0x8a, 0xd2, 0x40, 0xc7, 0x38, 0xb5, 0xa3, 0xf7, 0xf2, 0xce, 0xf9, 0x61, 0x15, 0xa1,
    0xe0, 0xae, 0x5d, 0xa4, 0x9b, 0x34, 0x1a, 0x55, 0xad, 0x93, 0x32, 0x30, 0xf5, 0x8c, 0xb1, 0xe3,
    0x1d, 0xf6, 0xe2, 0x2e, 0x82, 0x66, 0xca, 0x60, 0xc0, 0x29, 0x23, 0xab, 0x0d, 0x53, 0x4e, 0x6f,
    0xd5, 0xdb, 0x37, 0x45, 0xde, 0xfd, 0x8e, 0x2f, 0x03, 0xff, 0x6a, 0x72, 0x6d, 0x6c, 0x5b, 0x51,
    0x8d, 0x1b, 0xaf, 0x92, 0xbb, 0xdd, 0xbc, 0x7f, 0x11, 0xd9, 0x5c, 0x41, 0x1f, 0x10, 0x5a, 0xd8,
    0x0a, 0xc1, 0x31, 0x88, 0xa5, 0xcd, 0x7b, 0xbd, 0x2d, 0x74, 0xd0, 0x12, 0xb8, 0xe5, 0xb4, 0xb0,
    0x89, 0x69, 0x97, 0x4a, 0x0c, 0x96, 0x77, 0x7e, 0x65, 0xb9, 0xf1, 0x09, 0xc5, 0x6e, 0xc6, 0x84,
    0x18, 0xf0, 0x7d, 0xec, 0x3a, 0xdc, 0x4d, 0x20, 0x79, 0xee, 0x5f, 0x3e, 0xd7, 0xcb, 0x39, 0x48,
];

const FK: [u32; 4] = [0xa3b1bac6, 0x56aa3350, 0x677d9197, 0xb27022dc];
const CK: [u32; 32] = [
    0x00070e15, 0x1c232a31, 0x383f464d, 0x545b6269, 0x70777e85, 0x8c939aa1, 0xa8afb6bd, 0xc4cbd2d9,
    0xe0e7eef5, 0xfc030a11, 0x181f262d, 0x343b4249, 0x50575e65, 0x6c737a81, 0x888f969d, 0xa4abb2b9,
    0xc0c7ced5, 0xdce3eaf1, 0xf8ff060d, 0x141b2229, 0x30373e45, 0x4c535a61, 0x686f767d, 0x848b9299,
    0xa0a7aeb5, 0xbcc3cad1, 0xd8dfe6ed, 0xf4fb0209, 0x10171e25, 0x2c333a41, 0x484f565d, 0x646b7279,
];

fn tau(a: u32) -> u32 {
    let b = a.to_be_bytes();
    u32::from_be_bytes([
        SBOX[b[0] as usize],
        SBOX[b[1] as usize],
        SBOX[b[2] as usize],
        SBOX[b[3] as usize],
    ])
}

fn expand_key(key: &[u8; 16]) -> [u32; 32] {
    let mut k = [0u32; 36];
    for i in 0..4 {
        let w = u32::from_be_bytes([key[i * 4], key[i * 4 + 1], key[i * 4 + 2], key[i * 4 + 3]]);
        k[i] = w ^ FK[i];
    }
    let mut rk = [0u32; 32];
    for i in 0..32 {
        let t = tau(k[i + 1] ^ k[i + 2] ^ k[i + 3] ^ CK[i]);
        k[i + 4] = k[i] ^ (t ^ t.rotate_left(13) ^ t.rotate_left(23));
        rk[i] = k[i + 4];
    }
    rk
}

fn encrypt_block(rk: &[u32; 32], block: &[u8; 16]) -> [u8; 16] {
    let mut x = [0u32; 36];
    for i in 0..4 {
        x[i] = u32::from_be_bytes([
            block[i * 4],
            block[i * 4 + 1],
            block[i * 4 + 2],
            block[i * 4 + 3],
        ]);
    }
    for i in 0..32 {
        let b = tau(x[i + 1] ^ x[i + 2] ^ x[i + 3] ^ rk[i]);
        let l = b ^ b.rotate_left(2) ^ b.rotate_left(10) ^ b.rotate_left(18) ^ b.rotate_left(24);
        x[i + 4] = x[i] ^ l;
    }
    let mut out = [0u8; 16];
    for (idx, word) in [x[35], x[34], x[33], x[32]].iter().enumerate() {
        out[idx * 4..idx * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn gf_mul(x: u128, y: u128) -> u128 {
    let mut z = 0u128;
    let mut v = x;
    for i in 0..128 {
        if (y >> (127 - i)) & 1 == 1 {
            z ^= v;
        }
        let lsb = v & 1;
        v >>= 1;
        if lsb == 1 {
            v ^= 0xE100_0000_0000_0000_0000_0000_0000_0000;
        }
    }
    z
}

fn ghash(h: u128, data: &[u8]) -> u128 {
    let mut y = 0u128;
    for chunk in data.chunks(16) {
        let mut blk = [0u8; 16];
        blk[..chunk.len()].copy_from_slice(chunk);
        y = gf_mul(y ^ u128::from_be_bytes(blk), h);
    }
    y
}

fn ghash_with_len(h: u128, cipher: &[u8]) -> [u8; 16] {
    let mut y = ghash(h, cipher);
    let len_block = ((cipher.len() as u128) * 8) & 0xFFFF_FFFF_FFFF_FFFF;
    y = gf_mul(y ^ len_block, h);
    y.to_be_bytes()
}

fn inc32(counter: &mut [u8; 16]) {
    let n =
        u32::from_be_bytes([counter[12], counter[13], counter[14], counter[15]]).wrapping_add(1);
    counter[12..16].copy_from_slice(&n.to_be_bytes());
}

fn compute_j0(h: u128, iv: &[u8; 16]) -> [u8; 16] {
    // 16 字节 IV（非 12 字节）按 NIST SP 800-38D: J0 = GHASH(H, IV || 0^64 || len(IV)_64)
    let mut buf = [0u8; 32];
    buf[..16].copy_from_slice(iv);
    buf[24..32].copy_from_slice(&128u64.to_be_bytes());
    ghash(h, &buf).to_be_bytes()
}

fn gctr(rk: &[u32; 32], icb: [u8; 16], input: &[u8]) -> Vec<u8> {
    let mut cb = icb;
    let mut out = Vec::with_capacity(input.len());
    for chunk in input.chunks(16) {
        let ks = encrypt_block(rk, &cb);
        for (a, b) in chunk.iter().zip(ks.iter()) {
            out.push(a ^ b);
        }
        inc32(&mut cb);
    }
    out
}

pub fn decode_hex(hex: &str) -> Result<Vec<u8>, DsdkError> {
    let clean: Vec<u8> = hex.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !clean.len().is_multiple_of(2) {
        return Err(DsdkError::Validation("Hex 长度必须为偶数".into()));
    }
    if !clean.iter().all(|b| b.is_ascii_hexdigit()) {
        return Err(DsdkError::Validation(
            "非法 Hex 字符（仅允许 0-9、a-f、A-F）".into(),
        ));
    }
    clean
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let s = std::str::from_utf8(pair)
                .map_err(|_| DsdkError::Validation("非法 Hex 字符".into()))?;
            u8::from_str_radix(s, 16).map_err(|_| DsdkError::Validation("非法 Hex 字符".into()))
        })
        .collect()
}

fn parse_key(hex_key: &str) -> Result<[u8; 16], DsdkError> {
    let bytes = decode_hex(hex_key)?;
    if bytes.len() != 16 {
        return Err(DsdkError::Validation(
            "SM4-GCM 密钥必须为 32 位十六进制字符（16 字节）".into(),
        ));
    }
    let mut key = [0u8; 16];
    key.copy_from_slice(&bytes);
    Ok(key)
}

/// SM4-GCM 加密（IV = 密钥本身，返回大写 Hex：密文 + 16 字节 Tag）
pub fn encrypt_gcm_hex(plain_utf8: &str, hex_key: &str) -> Result<String, DsdkError> {
    let key = parse_key(hex_key)?;
    let rk = expand_key(&key);
    let h = u128::from_be_bytes(encrypt_block(&rk, &[0u8; 16]));
    let j0 = compute_j0(h, &key);
    let mut ctr = j0;
    inc32(&mut ctr);
    let mut cipher = gctr(&rk, ctr, plain_utf8.as_bytes());
    let s = ghash_with_len(h, &cipher);
    let tag_mask = encrypt_block(&rk, &j0);
    for i in 0..16 {
        cipher.push(s[i] ^ tag_mask[i]);
    }
    Ok(cipher.iter().map(|b| format!("{:02X}", b)).collect())
}

/// SM4-GCM 解密（IV = 密钥本身，校验 16 字节认证 Tag 后返回 UTF-8 明文）
pub fn decrypt_gcm_hex(cipher_hex: &str, hex_key: &str) -> Result<String, DsdkError> {
    let key = parse_key(hex_key)?;
    let raw = decode_hex(cipher_hex)?;
    if raw.len() < 16 {
        return Err(DsdkError::Validation(
            "SM4-GCM 密文长度不足 16 字节 Tag".into(),
        ));
    }
    let (ct, tag) = raw.split_at(raw.len() - 16);
    let rk = expand_key(&key);
    let h = u128::from_be_bytes(encrypt_block(&rk, &[0u8; 16]));
    let j0 = compute_j0(h, &key);
    let s = ghash_with_len(h, ct);
    let tag_mask = encrypt_block(&rk, &j0);
    let mut diff = 0u8;
    for i in 0..16 {
        diff |= (s[i] ^ tag_mask[i]) ^ tag[i];
    }
    if diff != 0 {
        return Err(DsdkError::Validation(
            "SM4-GCM 解密认证失败（密钥不匹配或密文已损坏）".into(),
        ));
    }
    let mut ctr = j0;
    inc32(&mut ctr);
    let plain = gctr(&rk, ctr, ct);
    String::from_utf8(plain)
        .map_err(|_| DsdkError::Validation("SM4-GCM 解密结果非有效 UTF-8".into()))
}
