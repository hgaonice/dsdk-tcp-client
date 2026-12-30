//! 银行下拉选择（002/004/006/008/009/010）与 12-24 业务下拉选择

use crate::state::DsdkApp;
use dsdk_core::{ALL_BUS_CODES, BANK_PRESETS, generate_bank_lsh};
use gpui::prelude::FluentBuilder;
use gpui::*;

impl DsdkApp {
    pub fn render_bank_bus_selectors(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().text_color(rgb(0x8b949e)).child("选择银行"))
            .child(
                div()
                    .id("bank-select-btn")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(rgb(0x30363d))
                    .text_sm()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.bank_dropdown_open = !this.bank_dropdown_open;
                        this.bus_dropdown_open = false;
                        cx.notify();
                    }))
                    .child(format!(
                        "{} - {} ({})   ▾",
                        self.current_bank().code,
                        self.current_bank().name,
                        self.current_bank().org_code
                    )),
            )
            .when(self.bank_dropdown_open, |parent| {
                parent.child(
                    div()
                        .flex()
                        .flex_col()
                        .rounded_md()
                        .bg(rgb(0x161b22))
                        .border_1()
                        .border_color(rgb(0x58a6ff))
                        .children(BANK_PRESETS.iter().enumerate().map(|(idx, bank)| {
                            div()
                                .id(("bank-opt", idx))
                                .px_3()
                                .py_1()
                                .text_sm()
                                .cursor_pointer()
                                .bg(if idx == self.bank_idx {
                                    rgb(0x1f6feb)
                                } else {
                                    rgb(0x161b22)
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.bank_idx = idx;
                                    this.bank_dropdown_open = false;
                                    cx.notify();
                                }))
                                .child(format!("{} - {} ({})", bank.code, bank.name, bank.org_code))
                        })),
                )
            })
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x8b949e))
                    .mt_1()
                    .child("选择业务 (12-24)"),
            )
            .child(
                div()
                    .id("bus-select-btn")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x161b22))
                    .border_1()
                    .border_color(if self.bus_code.is_write() {
                        rgb(0xd29922)
                    } else {
                        rgb(0x30363d)
                    })
                    .text_sm()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.bus_dropdown_open = !this.bus_dropdown_open;
                        this.bank_dropdown_open = false;
                        cx.notify();
                    }))
                    .child(format!("{}   ▾", self.bus_code.display_label())),
            )
            .when(self.bus_dropdown_open, |parent| {
                parent.child(
                    div()
                        .flex()
                        .flex_col()
                        .rounded_md()
                        .bg(rgb(0x161b22))
                        .border_1()
                        .border_color(rgb(0x58a6ff))
                        .children(ALL_BUS_CODES.iter().enumerate().map(|(idx, &bc)| {
                            div()
                                .id(("bus-opt", idx))
                                .px_3()
                                .py_1()
                                .text_sm()
                                .cursor_pointer()
                                .bg(if bc == self.bus_code {
                                    rgb(0x1f6feb)
                                } else {
                                    rgb(0x161b22)
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.bus_code = bc;
                                    this.bus_dropdown_open = false;
                                    this.bank_lsh = generate_bank_lsh();
                                    this.reset_biz_defaults();
                                    cx.notify();
                                }))
                                .child(bc.display_label())
                        })),
                )
            })
    }
}
