//! 顶部连接配置栏：IP、端口、超时、环境预设与分隔符切换

use crate::state::{ActiveField, DsdkApp};
use dsdk_core::Separator;
use gpui::*;

impl DsdkApp {
    pub fn render_top_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .px_4()
            .py_2()
            .bg(rgb(0x161b22))
            .border_b_1()
            .border_color(rgb(0x30363d))
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0x58a6ff))
                    .mr_2()
                    .child("DsDk 银行 TCP 调试器 (4.x)"),
            )
            .child(div().text_xs().text_color(rgb(0x8b949e)).child("IP:"))
            .child(self.render_input(
                "in-host",
                ActiveField::Host,
                &self.host,
                "127.0.0.1",
                Some(130.0),
                cx,
            ))
            .child(div().text_xs().text_color(rgb(0x8b949e)).child("端口:"))
            .child(self.render_input(
                "in-port",
                ActiveField::Port,
                &self.port,
                "8888",
                Some(68.0),
                cx,
            ))
            .child(div().text_xs().text_color(rgb(0x8b949e)).child("超时(s):"))
            .child(self.render_input(
                "in-timeout",
                ActiveField::Timeout,
                &self.timeout_sec,
                "30",
                Some(48.0),
                cx,
            ))
            .child(
                div()
                    .id("preset-test")
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x21262d))
                    .border_1()
                    .border_color(rgb(0x30363d))
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.host = "127.0.0.1".into();
                        this.port = "8888".into();
                        cx.notify();
                    }))
                    .child("本地 127.0.0.1:8888"),
            )
            .child(
                div()
                    .id("preset-local")
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x21262d))
                    .border_1()
                    .border_color(rgb(0x30363d))
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.host = "127.0.0.1".into();
                        this.port = "18808".into();
                        cx.notify();
                    }))
                    .child("本地 127.0.0.1:18808"),
            )
            .child(
                div()
                    .id("toggle-sep")
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x21262d))
                    .border_1()
                    .border_color(rgb(0x30363d))
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.separator = match this.separator {
                            Separator::Pipe => Separator::Space,
                            Separator::Space => Separator::Pipe,
                        };
                        cx.notify();
                    }))
                    .child(format!("分隔符: {}", self.separator.label())),
            )
    }
}
