//! GUI 双向联动动作：表单↔报文同步、包长自动修正与后台 TCP 发送

use crate::gui::history::PendingSend;
use crate::gui::{DsdkClientApp, SendState};
use dsdk_core::{
    BANK_PRESETS, BuildRequest, build_packet, fix_packet_length, parse_request_packet,
    send_and_receive,
};
use eframe::egui;
use std::time::Instant;

/// 自定义银行码校验：恰好 3 位 ASCII 数字
pub fn is_valid_custom_bank_code(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|b| b.is_ascii_digit())
}

impl DsdkClientApp {
    /// 表单 -> 报文：任一下拉框或输入框变动时重新组包并刷新报文框
    pub fn sync_packet_from_form(&mut self) {
        self.confirm_write_pending = false;
        if self.bank_custom_mode {
            let code = self.custom_bank_input.clone();
            if !is_valid_custom_bank_code(&code) {
                self.custom_bank_code = None;
                self.current_packet = Err(format!(
                    "自定义银行码必须为 3 位数字（0-9），当前: {}",
                    if code.is_empty() { "(空)" } else { &code }
                ));
                return;
            }
            self.custom_bank_code = Some(code);
        }
        let req = BuildRequest {
            bus_code: self.bus_code,
            bank_code: self.active_bank_code(),
            bank_lsh: self.bank_lsh.clone(),
            trade_date: self.trade_date.clone(),
            separator: self.separator,
            account_type: self.account_type.clone(),
            fields: self.biz_values.clone(),
        };
        match build_packet(&req) {
            Ok(pkt) => {
                self.raw_packet_input = pkt.full_text.clone();
                self.current_packet = Ok(pkt);
            }
            Err(err) => {
                self.current_packet = Err(err.to_string());
            }
        }
    }

    /// 报文 -> 表单：手工输入/粘贴外部报文时实时校验并自动回选下拉框与输入框
    pub fn sync_form_from_raw_packet(&mut self) {
        self.confirm_write_pending = false;
        match parse_request_packet(&self.raw_packet_input) {
            Ok(parsed) => {
                if let Some(pos) = BANK_PRESETS.iter().position(|b| b.code == parsed.bank_code) {
                    self.bank_idx = pos;
                    self.bank_custom_mode = false;
                    self.custom_bank_input.clear();
                    self.custom_bank_code = None;
                } else {
                    self.bank_custom_mode = true;
                    self.custom_bank_input = parsed.bank_code.clone();
                    self.custom_bank_code = Some(parsed.bank_code);
                }
                self.bus_code = parsed.bus_code;
                self.separator = parsed.separator;
                self.bank_lsh = parsed.bank_lsh;
                self.trade_date = parsed.trade_date;
                self.account_type = parsed.account_type;
                self.biz_values = parsed.fields;
                self.current_packet = Ok(parsed.packet);
                self.toast = "✓ 已按报文自动回选银行/业务并回填表单".into();
            }
            Err(err) => {
                self.current_packet = Err(err.to_string());
            }
        }
    }

    /// 按实际 GBK 字节数自动修正报文头 [34..38) 包长并重新解析回填
    pub fn fix_raw_packet_length(&mut self) {
        match fix_packet_length(&self.raw_packet_input) {
            Ok(fixed) => {
                self.raw_packet_input = fixed;
                self.sync_form_from_raw_packet();
            }
            Err(err) => self.current_packet = Err(err.to_string()),
        }
    }

    pub fn trigger_send(&mut self, ctx: &egui::Context) {
        if self.bus_code.is_write() && !self.confirm_write_pending {
            self.confirm_write_pending = true;
            self.toast = "⚠ 当前为写库业务，请再次点击「确认发送」执行".into();
            return;
        }
        self.confirm_write_pending = false;

        let port: u16 = match self.port.trim().parse() {
            Ok(p) if p > 0 => p,
            _ => {
                *self.send_state.lock().unwrap() =
                    SendState::Done(Err("端口必须为 1–65535 整数".into()));
                return;
            }
        };
        let timeout: u64 = self.timeout_sec.trim().parse().unwrap_or(30);
        let packet = match &self.current_packet {
            Ok(p) => p.clone(),
            Err(err) => {
                *self.send_state.lock().unwrap() = SendState::Done(Err(err.clone()));
                return;
            }
        };

        let host = self.host.trim().to_string();
        self.toast = format!(
            "正在发送 {} 字节至 {}:{} ...",
            packet.total_bytes, host, port
        );
        self.pending_send = Some(PendingSend {
            host: host.clone(),
            port,
            bus_code: self.bus_code.code().to_string(),
            bank_code: packet.header.bank_code.clone(),
            request_text: packet.full_text.clone(),
            started: Instant::now(),
        });
        *self.send_state.lock().unwrap() = SendState::Sending;

        let state_ref = self.send_state.clone();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = send_and_receive(&host, port, timeout, &packet)
                .map(Box::new)
                .map_err(|e| e.to_string());
            *state_ref.lock().unwrap() = SendState::Done(res);
            repaint_ctx.request_repaint();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_bank_code_requires_exactly_three_digits() {
        assert!(is_valid_custom_bank_code("099"));
        assert!(is_valid_custom_bank_code("000"));
        assert!(!is_valid_custom_bank_code("99"));
        assert!(!is_valid_custom_bank_code("0099"));
        assert!(!is_valid_custom_bank_code("09a"));
        assert!(!is_valid_custom_bank_code(" 099"));
        assert!(!is_valid_custom_bank_code(""));
        assert!(!is_valid_custom_bank_code("０09"));
    }

    #[test]
    fn custom_bank_code_flows_into_packet_header_and_blocks_invalid() {
        let mut app = DsdkClientApp::initial();
        app.bank_custom_mode = true;
        app.custom_bank_input = "099".into();
        app.sync_packet_from_form();
        let pkt = app.current_packet.as_ref().unwrap();
        assert_eq!(pkt.header.bank_code, "099");
        assert_eq!(&pkt.full_text[2..5], "099");

        for bad in ["99", "0099", "09a", ""] {
            app.custom_bank_input = bad.into();
            app.sync_packet_from_form();
            assert!(
                app.current_packet.is_err(),
                "invalid code {bad:?} must be rejected"
            );
            assert!(app.custom_bank_code.is_none());
        }
    }
}
