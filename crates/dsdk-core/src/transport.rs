//! 裸 TCP 传输层：严格按 43 字节头声明包长精确拆帧收发（防半包/粘包，无 Telnet 协商字节）

use crate::bus::parse_response;
use crate::error::DsdkError;
use crate::protocol::{
    BuiltPacket, HEADER_LENGTH, MAX_PACKAGE_LENGTH, MIN_PACKAGE_LENGTH, ParsedResponse,
};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

/// 发送请求报文并按 43B 头声明包长精确收包 + 结构化解析
pub fn send_and_receive(
    host: &str,
    port: u16,
    timeout_sec: u64,
    packet: &BuiltPacket,
) -> Result<ParsedResponse, DsdkError> {
    let start = Instant::now();
    let host_trimmed = host.trim();
    if host_trimmed.is_empty() {
        return Err(DsdkError::Validation("服务端 IP 不能为空".into()));
    }
    let addr_str = format!("{}:{}", host_trimmed, port);
    let addr = addr_str
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| DsdkError::Validation(format!("无法解析服务地址: {}", addr_str)))?;

    let timeout = Duration::from_secs(timeout_sec.max(1));
    let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;

    stream.write_all(&packet.raw_bytes)?;
    stream.flush()?;

    // 1. 先精确读满 43 字节响应头
    let mut header_buf = [0u8; HEADER_LENGTH];
    stream.read_exact(&mut header_buf)?;

    let len_str = std::str::from_utf8(&header_buf[34..38])
        .map_err(|_| DsdkError::InvalidResponse("响应头包长字段非 ASCII".into()))?;
    let total_len: usize = len_str
        .parse()
        .map_err(|_| DsdkError::InvalidResponse(format!("响应头包长非法: {}", len_str)))?;
    if !(MIN_PACKAGE_LENGTH..=MAX_PACKAGE_LENGTH).contains(&total_len) {
        return Err(DsdkError::InvalidResponse(format!(
            "响应包长超出协议范围: {}",
            total_len
        )));
    }

    // 2. 再精确读取剩余业务数据字节
    let body_len = total_len - HEADER_LENGTH;
    let mut body_buf = vec![0u8; body_len];
    if body_len > 0 {
        stream.read_exact(&mut body_buf)?;
    }

    let mut full_raw = Vec::with_capacity(total_len);
    full_raw.extend_from_slice(&header_buf);
    full_raw.extend_from_slice(&body_buf);

    let elapsed_ms = start.elapsed().as_millis();
    parse_response(&packet.header, &full_raw, elapsed_ms)
}
