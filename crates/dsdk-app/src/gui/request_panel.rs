//! 左侧请求组包面板：银行/业务下拉、43B 报文头、动态业务表单与双向可编辑报文框

use crate::gui::DsdkClientApp;
use crate::gui::ui_kit;
use dsdk_core::{ALL_BUS_CODES, BANK_PRESETS, generate_bank_lsh, today_trade_date};
use eframe::egui;

impl DsdkClientApp {
    pub fn show_request_panel(&mut self, ctx: &egui::Context, is_sending: bool) {
        let p = ui_kit::palette(self.theme_dark);
        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(420.0)
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(12, 10)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut form_changed = false;

                        // 请求配置卡片
                        ui_kit::card(ui, |ui| {
                            ui_kit::section_title(ui, "请求配置", Some("银行与业务"));
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("银行").size(12.0).color(p.text_muted));
                            if self.bank_custom_mode {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(ui_kit::text_edit(&mut self.custom_bank_input, "099", 74.0))
                                        .changed()
                                    {
                                        form_changed = true;
                                    }
                                    if !crate::gui::actions::is_valid_custom_bank_code(&self.custom_bank_input) {
                                        ui.label(
                                            egui::RichText::new("需 3 位数字 0-9")
                                                .size(11.5)
                                                .color(p.danger),
                                        );
                                    }
                                    if ui_kit::ghost_button(ui, "返回预设").clicked() {
                                        self.bank_custom_mode = false;
                                        self.custom_bank_input.clear();
                                        self.custom_bank_code = None;
                                        form_changed = true;
                                    }
                                });
                            } else {
                                let bank_label = if let Some(code) = &self.custom_bank_code {
                                    format!("{} · 自定义银行", code)
                                } else {
                                    let b = &BANK_PRESETS[self.bank_idx];
                                    format!("{} · {}  ({})", b.code, b.name, b.org_code)
                                };
                                let prev_bank = self.bank_idx;
                                egui::ComboBox::from_id_salt("bank_combo")
                                    .width(ui.available_width())
                                    .selected_text(bank_label)
                                    .show_ui(ui, |ui| {
                                        for (i, b) in BANK_PRESETS.iter().enumerate() {
                                            if ui
                                                .selectable_value(
                                                    &mut self.bank_idx,
                                                    i,
                                                    format!("{} · {}  ({})", b.code, b.name, b.org_code),
                                                )
                                                .clicked()
                                            {
                                                self.custom_bank_code = None;
                                                form_changed = true;
                                            }
                                        }
                                        if ui.selectable_label(false, "自定义 3 位码…").clicked() {
                                            self.bank_custom_mode = true;
                                            self.custom_bank_input.clear();
                                            self.custom_bank_code = None;
                                            form_changed = true;
                                        }
                                    });
                                if self.bank_idx != prev_bank {
                                    form_changed = true;
                                }
                            }

                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("业务").size(12.0).color(p.text_muted));
                            let prev_bus = self.bus_code;
                            egui::ComboBox::from_id_salt("bus_combo")
                                .width(ui.available_width())
                                .selected_text(self.bus_code.display_label())
                                .show_ui(ui, |ui| {
                                    for &bc in ALL_BUS_CODES {
                                        ui.selectable_value(&mut self.bus_code, bc, bc.display_label());
                                    }
                                });
                            if self.bus_code != prev_bus {
                                self.bank_lsh = generate_bank_lsh();
                                self.reset_biz_defaults();
                                form_changed = true;
                            }
                        });

                        ui.add_space(8.0);

                        // 报文头卡片
                        ui_kit::card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui_kit::section_title(ui, "报文头", Some("43B 公共参数"));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui_kit::ghost_button(ui, "↻ 刷新流水/日期").clicked() {
                                        self.bank_lsh = generate_bank_lsh();
                                        self.trade_date = today_trade_date();
                                        form_changed = true;
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            egui::Grid::new("header_grid")
                                .num_columns(2)
                                .spacing([10.0, 8.0])
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new("20位流水号").size(12.0).color(p.text_muted));
                                    if ui
                                        .add(ui_kit::text_edit(&mut self.bank_lsh, "20 位 ASCII", 280.0))
                                        .changed()
                                    {
                                        form_changed = true;
                                    }
                                    ui.end_row();
                                    ui.label(egui::RichText::new("交易日期").size(12.0).color(p.text_muted));
                                    if ui
                                        .add(ui_kit::text_edit(&mut self.trade_date, "YYYYMMDD", 130.0))
                                        .changed()
                                    {
                                        form_changed = true;
                                    }
                                    ui.end_row();
                                    ui.label(egui::RichText::new("账户类型").size(12.0).color(p.text_muted));
                                    if ui
                                        .add(ui_kit::text_edit(&mut self.account_type, "XJ", 80.0))
                                        .changed()
                                    {
                                        form_changed = true;
                                    }
                                    ui.end_row();
                                });
                        });

                        ui.add_space(8.0);

                        // 业务参数卡片
                        ui_kit::card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui_kit::section_title(
                                    ui,
                                    &format!("业务参数 · {} {}", self.bus_code.code(), self.bus_code.name()),
                                    None,
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui_kit::section_legend(ui);
                                });
                            });
                            ui.add_space(6.0);
                            egui::Grid::new("biz_grid")
                                .num_columns(2)
                                .spacing([10.0, 8.0])
                                .show(ui, |ui| {
                                    for spec in self.bus_code.fields() {
                                        ui_kit::field_label(ui, spec.label, spec.required);
                                        let entry = self
                                            .biz_values
                                            .entry(spec.key.to_string())
                                            .or_default();
                                        if ui
                                            .add(ui_kit::text_edit(entry, spec.placeholder, 270.0))
                                            .changed()
                                        {
                                            form_changed = true;
                                        }
                                        ui.end_row();
                                    }
                                });
                        });

                        if form_changed {
                            self.sync_packet_from_form();
                        }

                        ui.add_space(8.0);

                        // 报文预览卡片
                        ui_kit::card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui_kit::section_title(ui, "原始报文", Some("可直接粘贴 / 编辑"));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    match &self.current_packet {
                                        Ok(pkt) => {
                                            ui_kit::badge(
                                                ui,
                                                &format!("✓ 校验通过 · {} B", pkt.total_bytes),
                                                p.success,
                                                p.success_soft,
                                            );
                                        }
                                        Err(_) => {
                                            ui_kit::badge(ui, "✗ 校验失败", p.danger, p.danger_soft);
                                        }
                                    }
                                });
                            });
                            if let Ok(pkt) = &self.current_packet {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "头 43B + 业务 {}B (GBK)",
                                        pkt.body_bytes
                                    ))
                                    .size(11.0)
                                    .color(p.text_faint),
                                );
                            } else if let Err(err) = &self.current_packet {
                                ui.label(egui::RichText::new(err).size(11.5).color(p.danger));
                            }
                            ui.add_space(4.0);
                            let raw_resp = ui.add(
                                egui::TextEdit::multiline(&mut self.raw_packet_input)
                                    .hint_text("可直接粘贴完整报文，如 120090009202612025787603320261202|0050000XJ1003389")
                                    .desired_rows(4)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(9, 8)),
                            );
                            if raw_resp.changed() {
                                self.sync_form_from_raw_packet();
                            }
                            if let Ok(pkt) = &self.current_packet {
                                let gbk_hex = pkt.gbk_hex.clone();
                                egui::CollapsingHeader::new(
                                    egui::RichText::new("查看 GBK Hex").size(12.0).color(p.text_muted),
                                )
                                .default_open(false)
                                .show(ui, |ui| {
                                    let mut hex = gbk_hex;
                                    ui.add(
                                        egui::TextEdit::multiline(&mut hex)
                                            .font(egui::TextStyle::Monospace)
                                            .desired_rows(2)
                                            .desired_width(f32::INFINITY),
                                    );
                                });
                            }
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if ui_kit::secondary_button(ui, "修正包长").clicked() {
                                    self.fix_raw_packet_length();
                                }
                                if ui_kit::ghost_button(ui, "复制报文").clicked() {
                                    ctx.copy_text(self.raw_packet_input.clone());
                                    self.toast = "已复制请求报文到剪贴板".into();
                                }
                            });
                            ui.add_space(4.0);
                            let btn_text = if is_sending {
                                "正在发送..."
                            } else if self.confirm_write_pending {
                                "⚠ 确认发送 · 写库操作"
                            } else {
                                "发送 TCP 报文  →"
                            };
                            let enabled = !is_sending && self.current_packet.is_ok();
                            let fill = if self.confirm_write_pending { p.warning } else if enabled { p.accent } else { p.surface_alt };
                            let fg = if enabled || self.confirm_write_pending { p.accent_fg } else { p.text_faint };
                            let btn = egui::Button::new(
                                egui::RichText::new(btn_text).size(13.5).strong().color(fg),
                            )
                            .fill(fill)
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(9))
                            .min_size(egui::vec2(ui.available_width(), 36.0));
                            if ui.add_enabled(enabled || self.confirm_write_pending, btn).clicked() {
                                self.trigger_send(ctx);
                            }
                        });
                    });
            });
    }
}
