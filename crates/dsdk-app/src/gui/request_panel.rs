//! 左侧请求组包面板：银行/业务下拉、43B 报文头、动态业务表单与双向可编辑报文框

use crate::gui::DsdkClientApp;
use dsdk_core::{ALL_BUS_CODES, BANK_PRESETS, generate_bank_lsh, today_trade_date};
use eframe::egui;

impl DsdkClientApp {
    pub fn show_request_panel(&mut self, ctx: &egui::Context, is_sending: bool) {
        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(480.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let mut form_changed = false;
                    ui.add_space(4.0);
                    egui::Grid::new("bank_bus_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                        ui.label("选择银行:");
                        let bank_label = if let Some(code) = &self.custom_bank_code {
                            format!("{} - 自定义银行", code)
                        } else {
                            let b = &BANK_PRESETS[self.bank_idx];
                            format!("{} - {} ({})", b.code, b.name, b.org_code)
                        };
                        let prev_bank = self.bank_idx;
                        egui::ComboBox::from_id_salt("bank_combo")
                            .width(300.0)
                            .selected_text(bank_label)
                            .show_ui(ui, |ui| {
                                for (i, b) in BANK_PRESETS.iter().enumerate() {
                                    if ui
                                        .selectable_value(
                                            &mut self.bank_idx,
                                            i,
                                            format!("{} - {} ({})", b.code, b.name, b.org_code),
                                        )
                                        .clicked()
                                    {
                                        self.custom_bank_code = None;
                                        form_changed = true;
                                    }
                                }
                            });
                        if self.bank_idx != prev_bank {
                            form_changed = true;
                        }
                        ui.end_row();

                        ui.label("选择业务:");
                        let prev_bus = self.bus_code;
                        egui::ComboBox::from_id_salt("bus_combo")
                            .width(300.0)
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
                        ui.end_row();
                    });

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.strong("报文头公共参数 (43B)");
                        if ui.button("刷新流水/日期").clicked() {
                            self.bank_lsh = generate_bank_lsh();
                            self.trade_date = today_trade_date();
                            form_changed = true;
                        }
                    });
                    egui::Grid::new("header_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                        ui.label("20位流水号:");
                        if ui.add(egui::TextEdit::singleline(&mut self.bank_lsh).desired_width(300.0)).changed() {
                            form_changed = true;
                        }
                        ui.end_row();
                        ui.label("交易日期 / 账户类型:");
                        ui.horizontal(|ui| {
                            if ui.add(egui::TextEdit::singleline(&mut self.trade_date).desired_width(110.0)).changed() {
                                form_changed = true;
                            }
                            ui.label("类型:");
                            if ui.add(egui::TextEdit::singleline(&mut self.account_type).desired_width(50.0)).changed() {
                                form_changed = true;
                            }
                        });
                        ui.end_row();
                    });

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.strong(format!("业务参数（{} - {}）", self.bus_code.code(), self.bus_code.name()));
                        ui.colored_label(egui::Color32::from_rgb(248, 81, 73), "* 必填");
                        ui.colored_label(egui::Color32::from_rgb(139, 148, 158), "其余选填");
                    });
                    ui.add_space(4.0);
                    egui::Grid::new("biz_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                        for spec in self.bus_code.fields() {
                            ui.horizontal(|ui| {
                                if spec.required {
                                    ui.colored_label(egui::Color32::from_rgb(248, 81, 73), "*");
                                    ui.label(spec.label);
                                } else {
                                    ui.label(spec.label);
                                    ui.colored_label(egui::Color32::from_rgb(139, 148, 158), "(选填)");
                                }
                            });
                            let entry = self.biz_values.entry(spec.key.to_string()).or_default();
                            if ui.add(egui::TextEdit::singleline(entry).hint_text(spec.placeholder).desired_width(270.0)).changed() {
                                form_changed = true;
                            }
                            ui.end_row();
                        }
                    });
                    if form_changed {
                        self.sync_packet_from_form();
                    }

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.strong("组装报文（可直接输入或粘贴外部报文，自动校验并回填）");
                    });
                    match &self.current_packet {
                        Ok(pkt) => {
                            ui.colored_label(
                                egui::Color32::from_rgb(63, 185, 80),
                                format!("✓ 校验通过 | 总长 {} B (头 43B + 数据 {}B GBK)", pkt.total_bytes, pkt.body_bytes),
                            );
                        }
                        Err(err) => {
                            ui.colored_label(egui::Color32::from_rgb(248, 81, 73), format!("✗ {}", err));
                        }
                    }

                    let raw_resp = ui.add(
                        egui::TextEdit::multiline(&mut self.raw_packet_input)
                            .hint_text("可直接粘贴完整报文，如 120090009202612025787603320261202|0050000XJ1003389")
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                    if raw_resp.changed() {
                        self.sync_form_from_raw_packet();
                    }

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let btn_text = if is_sending {
                            "正在发送..."
                        } else if self.confirm_write_pending {
                            "⚠ 确认发送 [写库操作]"
                        } else {
                            "发送 TCP 报文"
                        };
                        let send_btn = egui::Button::new(btn_text).min_size(egui::vec2(160.0, 32.0));
                        if ui.add_enabled(!is_sending && self.current_packet.is_ok(), send_btn).clicked() {
                            self.trigger_send(ctx);
                        }
                        if ui.button("修正包长").clicked() {
                            self.fix_raw_packet_length();
                        }
                        if ui.button("复制报文").clicked() {
                            ctx.copy_text(self.raw_packet_input.clone());
                            self.toast = "已复制请求报文到剪贴板".into();
                        }
                    });
                });
            });
    }
}
