//! 键盘输入事件处理与后台裸 TCP 发送动作

use crate::state::{ActiveField, DsdkApp, SendState};
use dsdk_core::send_and_receive;
use gpui::{Context, KeyDownEvent, Window};

impl DsdkApp {
    fn active_string_mut(&mut self) -> Option<&mut String> {
        match self.active_field.clone()? {
            ActiveField::Host => Some(&mut self.host),
            ActiveField::Port => Some(&mut self.port),
            ActiveField::Timeout => Some(&mut self.timeout_sec),
            ActiveField::BankLsh => Some(&mut self.bank_lsh),
            ActiveField::TradeDate => Some(&mut self.trade_date),
            ActiveField::AccountType => Some(&mut self.account_type),
            ActiveField::Biz(key) => Some(self.biz_values.entry(key).or_default()),
        }
    }

    pub fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let ctrl = event.keystroke.modifiers.control;

        if ctrl && key == "v" {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                let clean = text.replace(['\r', '\n'], "");
                if let Some(buf) = self.active_string_mut() {
                    buf.push_str(&clean);
                    self.confirm_write_pending = false;
                    cx.notify();
                }
            }
            return;
        }
        if key == "backspace" {
            if let Some(buf) = self.active_string_mut() {
                buf.pop();
                self.confirm_write_pending = false;
                cx.notify();
            }
            return;
        }
        if key == "escape" {
            self.bank_dropdown_open = false;
            self.bus_dropdown_open = false;
            self.confirm_write_pending = false;
            cx.notify();
            return;
        }
        if !ctrl
            && !event.keystroke.modifiers.alt
            && let Some(ch) = &event.keystroke.key_char
            && !ch.chars().any(|c| c.is_control())
            && let Some(buf) = self.active_string_mut()
        {
            buf.push_str(ch);
            self.confirm_write_pending = false;
            cx.notify();
        }
    }

    pub fn trigger_send(&mut self, cx: &mut Context<Self>) {
        if self.bus_code.is_write() && !self.confirm_write_pending {
            self.confirm_write_pending = true;
            self.status_toast = Some("⚠ 当前为写库业务，请再次点击「确认发送」执行".into());
            cx.notify();
            return;
        }
        self.confirm_write_pending = false;

        let port: u16 = match self.port.trim().parse() {
            Ok(p) if p > 0 => p,
            _ => {
                *self.send_state.lock().unwrap() =
                    SendState::Done(Err("端口必须为 1–65535 整数".into()));
                cx.notify();
                return;
            }
        };
        let timeout: u64 = self.timeout_sec.trim().parse().unwrap_or(30);
        let packet = match self.build_current_packet() {
            Ok(p) => p,
            Err(err) => {
                *self.send_state.lock().unwrap() = SendState::Done(Err(err));
                cx.notify();
                return;
            }
        };

        let host = self.host.trim().to_string();
        self.last_packet = Some(packet.clone());
        self.status_toast = Some(format!(
            "正在发送 {} 字节至 {}:{} ...",
            packet.total_bytes, host, port
        ));
        *self.send_state.lock().unwrap() = SendState::Sending;
        cx.notify();

        let state_ref = self.send_state.clone();
        cx.spawn(async move |this, cx| {
            let result = std::thread::spawn(move || {
                send_and_receive(&host, port, timeout, &packet)
                    .map(Box::new)
                    .map_err(|e| e.to_string())
            })
            .join()
            .unwrap_or_else(|_| Err("TCP 后台线程异常退出".into()));

            *state_ref.lock().unwrap() = SendState::Done(result);
            let _ = this.update(cx, |app, cx| {
                app.status_toast = Some("已收到服务端响应".into());
                cx.notify();
            });
        })
        .detach();
    }
}
