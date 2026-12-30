//! 实时报文预览区、GBK 包长校验状态与发送/复制操作栏

use crate::state::{DsdkApp, SendState};
use dsdk_core::BuiltPacket;
use gpui::*;

impl DsdkApp {
    pub fn render_preview_and_actions(
        &self,
        preview: &Result<BuiltPacket, String>,
        is_sending: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .pt_2()
            .border_t_1()
            .border_color(rgb(0x21262d))
            .child(match preview {
                Ok(pkt) => div()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(rgb(0x238636))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_xs().text_color(rgb(0x3fb950)).child(format!(
                        "✓ 组包校验通过 | 总长 {} B (头 43B + 数据 {}B GBK)",
                        pkt.total_bytes, pkt.body_bytes
                    )))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xc9d1d9))
                            .child(pkt.full_text.clone()),
                    ),
                Err(err) => div()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(rgb(0xf85149))
                    .text_xs()
                    .text_color(rgb(0xf85149))
                    .child(format!("✗ {}", err)),
            })
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .id("btn-send")
                            .flex_1()
                            .py_2()
                            .rounded_md()
                            .flex()
                            .justify_center()
                            .items_center()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .cursor_pointer()
                            .bg(if is_sending {
                                rgb(0x30363d)
                            } else if self.confirm_write_pending {
                                rgb(0xd29922)
                            } else if self.bus_code.is_write() {
                                rgb(0x9e6a03)
                            } else {
                                rgb(0x238636)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !matches!(*this.send_state.lock().unwrap(), SendState::Sending) {
                                    this.trigger_send(cx);
                                }
                            }))
                            .child(if is_sending {
                                "正在发送..."
                            } else if self.confirm_write_pending {
                                "⚠ 确认发送 [写库操作]"
                            } else {
                                "发送 TCP 报文"
                            }),
                    )
                    .child(
                        div()
                            .id("btn-copy-req")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0x21262d))
                            .border_1()
                            .border_color(rgb(0x30363d))
                            .text_xs()
                            .flex()
                            .items_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Ok(pkt) = this.build_current_packet() {
                                    cx.write_to_clipboard(ClipboardItem::new_string(pkt.full_text));
                                    this.status_toast = Some("已复制请求报文到剪贴板".into());
                                    cx.notify();
                                }
                            }))
                            .child("复制报文"),
                    ),
            )
    }
}
