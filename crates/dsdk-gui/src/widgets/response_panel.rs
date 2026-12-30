//! 右侧服务端回包解析面板（状态卡片 + 主信息 KV + 明细表 + 原始回包）

use crate::state::{DsdkApp, SendState};
use dsdk_core::ParsedResponse;
use gpui::prelude::FluentBuilder;
use gpui::*;

impl DsdkApp {
    pub fn render_response_panel(
        &self,
        send_state: SendState,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id("right-panel")
            .flex_1()
            .h_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().font_weight(FontWeight::BOLD).child("服务端回包解析"))
                    .when_some(self.status_toast.clone(), |p, msg| {
                        p.child(div().text_xs().text_color(rgb(0x8b949e)).child(msg))
                    }),
            )
            .child(match send_state {
                SendState::Idle => div()
                    .p_4()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(rgb(0x30363d))
                    .text_sm()
                    .text_color(rgb(0x8b949e))
                    .child("填写左侧参数后点击「发送 TCP 报文」，此处将展示成功/失败状态、错误原因、结构化业务字段与原始报文。"),
                SendState::Sending => div()
                    .p_4()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(rgb(0x58a6ff))
                    .text_sm()
                    .text_color(rgb(0x58a6ff))
                    .child("正在连接前置机并等待 GBK 回包..."),
                SendState::Done(Err(err)) => div()
                    .p_4()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(rgb(0xf85149))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(rgb(0xf85149)).child("✗ 发送 / 通信失败"))
                    .child(div().text_sm().text_color(rgb(0xe6edf3)).child(err)),
                SendState::Done(Ok(resp)) => self.render_parsed_response(&resp, cx),
            })
    }

    fn render_parsed_response(&self, resp: &ParsedResponse, cx: &mut Context<Self>) -> Div {
        let banner_border = if resp.success {
            rgb(0x238636)
        } else {
            rgb(0xf85149)
        };
        let banner_text = if resp.success {
            rgb(0x3fb950)
        } else {
            rgb(0xf85149)
        };
        let raw_resp_copy = resp.raw_text.clone();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(banner_border)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(banner_text)
                                    .child(if resp.success {
                                        format!(
                                            "✓ 成功 | 结果码 {} ({})",
                                            resp.msg_code, resp.msg_desc
                                        )
                                    } else {
                                        format!(
                                            "✗ 失败 | 结果码 {} ({})",
                                            resp.msg_code, resp.msg_desc
                                        )
                                    }),
                            )
                            .child(div().text_xs().text_color(rgb(0x8b949e)).child(format!(
                                "耗时 {} ms | 回包 {} B",
                                resp.elapsed_ms, resp.total_bytes
                            ))),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(if resp.protocol_ok {
                                rgb(0x8b949e)
                            } else {
                                rgb(0xd29922)
                            })
                            .child(if resp.protocol_ok {
                                format!(
                                    "协议头校验通过 | 业务={} 银行={} 账户类型={} 流水={}",
                                    resp.header.bus_code,
                                    resp.header.bank_code,
                                    resp.header.account_type,
                                    resp.header.bank_lsh
                                )
                            } else {
                                format!("⚠ 协议校验告警: {}", resp.protocol_warnings.join("; "))
                            }),
                    ),
            )
            .when(!resp.summary_fields.is_empty(), |p| {
                p.child(
                    div()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(0x161b22))
                        .border_1()
                        .border_color(rgb(0x30363d))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(0x58a6ff))
                                .mb_1()
                                .child("业务返回信息"),
                        )
                        .children(resp.summary_fields.iter().map(|(k, v)| {
                            div()
                                .flex()
                                .py_0p5()
                                .border_b_1()
                                .border_color(rgb(0x21262d))
                                .text_xs()
                                .child(
                                    div()
                                        .w(px(140.0))
                                        .text_color(rgb(0x8b949e))
                                        .child(k.clone()),
                                )
                                .child(div().flex_1().text_color(rgb(0xe6edf3)).child(v.clone()))
                        })),
                )
            })
            .when(!resp.detail_rows.is_empty(), |p| {
                p.child(
                    div()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(0x161b22))
                        .border_1()
                        .border_color(rgb(0x30363d))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(0x58a6ff))
                                .mb_1()
                                .child(format!("明细列表（共 {} 条）", resp.detail_rows.len())),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .pb_1()
                                .border_b_1()
                                .border_color(rgb(0x30363d))
                                .text_xs()
                                .text_color(rgb(0x8b949e))
                                .children(
                                    resp.detail_columns
                                        .iter()
                                        .map(|c| div().flex_1().child(c.clone())),
                                ),
                        )
                        .children(resp.detail_rows.iter().map(|row| {
                            div()
                                .flex()
                                .gap_2()
                                .py_0p5()
                                .border_b_1()
                                .border_color(rgb(0x21262d))
                                .text_xs()
                                .children(row.iter().map(|cell| div().flex_1().child(cell.clone())))
                        })),
                )
            })
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(rgb(0x30363d))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x8b949e))
                                    .child("原始回包 (GBK 解码)"),
                            )
                            .child(
                                div()
                                    .id("btn-copy-resp")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(0x21262d))
                                    .text_xs()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            raw_resp_copy.clone(),
                                        ));
                                        this.status_toast = Some("已复制回包原文到剪贴板".into());
                                        cx.notify();
                                    }))
                                    .child("复制回包"),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xc9d1d9))
                            .child(resp.raw_text.clone()),
                    ),
            )
    }
}
