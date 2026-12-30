//! 43B 公共报文头参数与 12-24 动态业务参数表单

use crate::state::{ActiveField, DsdkApp};
use dsdk_core::{generate_bank_lsh, today_trade_date};
use gpui::*;

impl DsdkApp {
    pub fn render_header_and_biz_form(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(0x21262d))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x8b949e))
                                    .child("报文头公共参数 (43B)"),
                            )
                            .child(
                                div()
                                    .id("btn-refresh-lsh")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(0x21262d))
                                    .text_xs()
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.bank_lsh = generate_bank_lsh();
                                        this.trade_date = today_trade_date();
                                        cx.notify();
                                    }))
                                    .child("刷新流水/日期"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(70.0))
                                    .text_xs()
                                    .text_color(rgb(0x8b949e))
                                    .child("20位流水"),
                            )
                            .child(self.render_input(
                                "in-lsh",
                                ActiveField::BankLsh,
                                &self.bank_lsh,
                                "20位流水号",
                                None,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(70.0))
                                    .text_xs()
                                    .text_color(rgb(0x8b949e))
                                    .child("交易日期"),
                            )
                            .child(self.render_input(
                                "in-date",
                                ActiveField::TradeDate,
                                &self.trade_date,
                                "YYYYMMDD",
                                Some(120.0),
                                cx,
                            ))
                            .child(div().text_xs().text_color(rgb(0x8b949e)).child("账户类型"))
                            .child(self.render_input(
                                "in-acc",
                                ActiveField::AccountType,
                                &self.account_type,
                                "XJ",
                                Some(56.0),
                                cx,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(0x21262d))
                    .child(div().text_xs().text_color(rgb(0x58a6ff)).child(format!(
                        "业务参数（{} - {}）",
                        self.bus_code.code(),
                        self.bus_code.name()
                    )))
                    .children(self.bus_code.fields().into_iter().map(|spec| {
                        let val = self.biz_values.get(spec.key).cloned().unwrap_or_default();
                        let label = if spec.required {
                            format!("* {}", spec.label)
                        } else {
                            spec.label.to_string()
                        };
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(140.0))
                                    .text_xs()
                                    .text_color(if spec.required {
                                        rgb(0xe6edf3)
                                    } else {
                                        rgb(0x8b949e)
                                    })
                                    .child(label),
                            )
                            .child(self.render_input(
                                spec.key,
                                ActiveField::Biz(spec.key.to_string()),
                                &val,
                                spec.placeholder,
                                None,
                                cx,
                            ))
                    })),
            )
    }
}
