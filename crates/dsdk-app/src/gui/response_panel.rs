//! 右侧服务端回包解析面板（状态卡片 + 主信息 KV + 明细表 + 原始回包）

use crate::gui::ui_kit;
use crate::gui::{DsdkClientApp, SendState};
use eframe::egui;

/// 去掉空格/换行分隔符，得到连续大写 Hex 串
pub fn compact_hex(hex_with_spaces: &str) -> String {
    hex_with_spaces
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

impl DsdkClientApp {
    pub fn show_response_panel(&mut self, ctx: &egui::Context, send_state: SendState) {
        let p = ui_kit::palette(self.theme_dark);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui_kit::section_title(ui, "回包解析", Some("结果 / 明细 / 原始报文 / 历史"));
                });
                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match send_state {
                            SendState::Idle => {
                                ui_kit::card(ui, |ui| {
                                    ui.add_space(18.0);
                                    ui.vertical_centered(|ui| {
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::vec2(56.0, 56.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(rect.center(), 28.0, p.accent_soft);
                                        ui.painter().text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "⇄",
                                            egui::FontId::proportional(24.0),
                                            p.accent,
                                        );
                                        ui.add_space(8.0);
                                        ui.label(
                                            egui::RichText::new("等待发送请求")
                                                .size(16.0)
                                                .strong()
                                                .color(p.text),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            egui::RichText::new("在左侧填写参数或粘贴报文，点击「发送 TCP 报文」后，这里将展示结果码、业务字段与明细表。")
                                                .size(12.0)
                                                .color(p.text_muted),
                                        );
                                        ui.add_space(10.0);
                                        ui.horizontal(|ui| {
                                            ui.add_space((ui.available_width() - 280.0).max(0.0) / 2.0);
                                            ui_kit::chip(ui, "① 选择银行与业务");
                                            ui_kit::chip(ui, "② 确认 43B 报文");
                                            ui_kit::chip(ui, "③ 发送并查看回包");
                                        });
                                    });
                                    ui.add_space(18.0);
                                });
                            }
                            SendState::Sending => {
                                ui_kit::card_tinted(ui, p.info_soft, p.border, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new("正在连接前置机并等待 GBK 回包…")
                                                    .size(13.5)
                                                    .strong()
                                                    .color(p.text),
                                            );
                                            ui.label(
                                                egui::RichText::new("裸 TCP 短连接 · 精确按 43B 头声明包长拆帧")
                                                    .size(11.5)
                                                    .color(p.text_muted),
                                            );
                                        });
                                    });
                                    ui.add_space(10.0);
                                    for w in [0.9, 0.65, 0.75] {
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width() * w, 10.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            rect,
                                            egui::CornerRadius::same(4),
                                            p.surface_hover,
                                        );
                                    }
                                });
                            }
                            SendState::Done(Err(err)) => {
                                ui_kit::card_tinted(ui, p.danger_soft, p.danger, |ui| {
                                    ui.horizontal(|ui| {
                                        ui_kit::badge(ui, "通信失败", p.danger, p.danger_soft);
                                        ui.label(
                                            egui::RichText::new("✗ 发送 / 通信失败")
                                                .size(14.5)
                                                .strong()
                                                .color(p.danger),
                                        );
                                    });
                                    ui.add_space(4.0);
                                    ui.label(egui::RichText::new(err).size(12.5).color(p.text));
                                });
                            }
                            SendState::Done(Ok(resp)) => {
                                let (status_color, status_soft, title, sub) = if resp.success {
                                    (
                                        p.success,
                                        p.success_soft,
                                        "处理成功",
                                        format!("结果码 {} · {}", resp.msg_code, resp.msg_desc),
                                    )
                                } else {
                                    (
                                        p.danger,
                                        p.danger_soft,
                                        "处理失败",
                                        format!("结果码 {} · {}", resp.msg_code, resp.msg_desc),
                                    )
                                };
                                ui_kit::card_tinted(ui, status_soft, status_color, |ui| {
                                    ui.horizontal(|ui| {
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::vec2(74.0, 48.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            rect,
                                            egui::CornerRadius::same(10),
                                            status_color,
                                        );
                                        ui.painter().text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            &resp.msg_code,
                                            egui::FontId::monospace(20.0),
                                            p.accent_fg,
                                        );
                                        ui.add_space(4.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(title)
                                                    .size(16.0)
                                                    .strong()
                                                    .color(status_color),
                                            );
                                            ui.label(
                                                egui::RichText::new(sub)
                                                    .size(12.0)
                                                    .color(p.text_muted),
                                            );
                                        });
                                    });
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui_kit::chip(ui, &format!("耗时 {} ms", resp.elapsed_ms));
                                        ui_kit::chip(ui, &format!("回包 {} B", resp.total_bytes));
                                        ui_kit::chip(ui, &format!("业务 {}", resp.header.bus_code));
                                        ui_kit::chip(ui, &format!("银行 {}", resp.header.bank_code));
                                        ui_kit::chip(ui, &format!("账户 {}", resp.header.account_type));
                                        ui_kit::chip(ui, &format!("流水 {}", resp.header.bank_lsh));
                                    });
                                });

                                if !resp.protocol_ok {
                                    ui.add_space(8.0);
                                    ui_kit::card_tinted(ui, p.warning_soft, p.warning, |ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "⚠ 协议校验告警：{}",
                                                resp.protocol_warnings.join("; ")
                                            ))
                                            .size(12.0)
                                            .color(p.warning),
                                        );
                                    });
                                }

                                if !resp.summary_fields.is_empty() {
                                    ui.add_space(8.0);
                                    ui_kit::card(ui, |ui| {
                                        ui_kit::section_title(ui, "业务返回信息", None);
                                        ui.add_space(6.0);
                                        egui::Grid::new("resp_kv_grid")
                                            .num_columns(4)
                                            .spacing([14.0, 8.0])
                                            .show(ui, |ui| {
                                                for (i, (k, v)) in resp.summary_fields.iter().enumerate() {
                                                    ui.label(
                                                        egui::RichText::new(k)
                                                            .size(12.0)
                                                            .color(p.text_muted),
                                                    );
                                                    ui.label(
                                                        egui::RichText::new(if v.is_empty() { "—" } else { v })
                                                            .size(12.5)
                                                            .strong()
                                                            .color(p.text),
                                                    );
                                                    if i % 2 == 1 {
                                                        ui.end_row();
                                                    }
                                                }
                                            });
                                    });
                                }

                                if !resp.detail_rows.is_empty() {
                                    ui.add_space(8.0);
                                    ui_kit::card(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui_kit::section_title(
                                                ui,
                                                &format!("明细列表（共 {} 条）", resp.detail_rows.len()),
                                                None,
                                            );
                                        });
                                        ui.add_space(6.0);
                                        egui::ScrollArea::horizontal()
                                            .id_salt("resp_detail_scroll")
                                            .auto_shrink([false, true])
                                            .show(ui, |ui| {
                                                egui::Grid::new("resp_detail_grid")
                                                    .striped(true)
                                                    .num_columns(resp.detail_columns.len().max(1))
                                                    .spacing([16.0, 7.0])
                                                    .show(ui, |ui| {
                                                        for col in &resp.detail_columns {
                                                            ui.label(
                                                                egui::RichText::new(col)
                                                                    .size(12.0)
                                                                    .strong()
                                                                    .color(p.text_muted),
                                                            );
                                                        }
                                                        ui.end_row();
                                                        for row in &resp.detail_rows {
                                                            for cell in row {
                                                                ui.label(
                                                                    egui::RichText::new(cell)
                                                                        .size(12.5)
                                                                        .color(p.text),
                                                                );
                                                            }
                                                            ui.end_row();
                                                        }
                                                    });
                                            });
                                    });
                                }

                                ui.add_space(8.0);
                                ui_kit::card(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui_kit::section_title(ui, "原始回包", Some("GBK 解码 / Hex"));
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let tab_btn = |ui: &mut egui::Ui, label: &str, selected: bool| {
                                                    let btn = egui::Button::new(
                                                        egui::RichText::new(label)
                                                            .size(12.0)
                                                            .strong()
                                                            .color(if selected { p.accent } else { p.text_muted }),
                                                    )
                                                    .fill(if selected { p.accent_soft } else { egui::Color32::TRANSPARENT })
                                                    .stroke(egui::Stroke::NONE)
                                                    .corner_radius(egui::CornerRadius::same(6))
                                                    .min_size(egui::vec2(74.0, 26.0));
                                                    ui.add(btn).clicked()
                                                };
                                                if tab_btn(ui, "Hex 视图", self.response_tab == 1) {
                                                    self.response_tab = 1;
                                                }
                                                if tab_btn(ui, "原始回包", self.response_tab == 0) {
                                                    self.response_tab = 0;
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);
                                    if self.response_tab == 0 {
                                        ui.horizontal(|ui| {
                                            if ui_kit::secondary_button(ui, "复制回包").clicked() {
                                                ctx.copy_text(resp.raw_text.clone());
                                                self.toast = "已复制回包原文到剪贴板".into();
                                            }
                                        });
                                        let mut raw = resp.raw_text.clone();
                                        ui.add(
                                            egui::TextEdit::multiline(&mut raw)
                                                .font(egui::TextStyle::Monospace)
                                                .desired_rows(4)
                                                .desired_width(f32::INFINITY)
                                                .margin(egui::Margin::symmetric(9, 8)),
                                        );
                                    } else {
                                        ui.horizontal(|ui| {
                                            if ui_kit::secondary_button(ui, "复制 Hex").clicked() {
                                                ctx.copy_text(compact_hex(&resp.raw_hex));
                                                self.toast = "已复制回包 Hex（无空格）到剪贴板".into();
                                            }
                                            if ui_kit::ghost_button(ui, "复制带空格").clicked() {
                                                ctx.copy_text(resp.raw_hex.clone());
                                                self.toast = "已复制回包 Hex（带空格）到剪贴板".into();
                                            }
                                        });
                                        let mut hex = resp.raw_hex.clone();
                                        ui.add(
                                            egui::TextEdit::multiline(&mut hex)
                                                .font(egui::TextStyle::Monospace)
                                                .desired_rows(4)
                                                .desired_width(f32::INFINITY)
                                                .margin(egui::Margin::symmetric(9, 8)),
                                        );
                                    }
                                });
                            }
                        }
                        ui.add_space(8.0);
                        self.show_history_section(ui);
                    });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::compact_hex;

    #[test]
    fn compact_hex_strips_spaces_and_newlines() {
        assert_eq!(compact_hex("31 32 0A"), "31320A");
        assert_eq!(compact_hex("31 32\n0A"), "31320A");
        assert_eq!(compact_hex(""), "");
    }
}
