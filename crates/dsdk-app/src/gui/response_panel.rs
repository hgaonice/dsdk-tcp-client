//! 右侧服务端回包解析面板（状态卡片 + 主信息 KV + 明细表 + 原始回包）

use crate::gui::{DsdkClientApp, SendState};
use eframe::egui;

impl DsdkClientApp {
    pub fn show_response_panel(&mut self, ctx: &egui::Context, send_state: SendState) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong("服务端回包解析");
                if !self.toast.is_empty() {
                    ui.separator();
                    ui.label(&self.toast);
                }
            });
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| match send_state {
                SendState::Idle => {
                    ui.label("填写左侧参数后点击「发送 TCP 报文」，此处将展示成功/失败状态、错误原因、结构化业务字段与原始报文。");
                }
                SendState::Sending => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("正在连接前置机并等待 GBK 回包...");
                    });
                }
                SendState::Done(Err(err)) => {
                    ui.colored_label(egui::Color32::from_rgb(248, 81, 73), "✗ 发送 / 通信失败");
                    ui.label(err);
                }
                SendState::Done(Ok(resp)) => {
                    let color = if resp.success {
                        egui::Color32::from_rgb(63, 185, 80)
                    } else {
                        egui::Color32::from_rgb(248, 81, 73)
                    };
                    let title = if resp.success {
                        format!("✓ 成功 | 结果码 {} ({})", resp.msg_code, resp.msg_desc)
                    } else {
                        format!("✗ 失败 | 结果码 {} ({})", resp.msg_code, resp.msg_desc)
                    };
                    ui.colored_label(color, egui::RichText::new(title).size(16.0).strong());
                    ui.label(format!(
                        "耗时 {} ms | 回包 {} B | 业务={} 银行={} 账户类型={} 流水={}",
                        resp.elapsed_ms, resp.total_bytes, resp.header.bus_code,
                        resp.header.bank_code, resp.header.account_type, resp.header.bank_lsh
                    ));
                    if !resp.protocol_ok {
                        ui.colored_label(
                            egui::Color32::from_rgb(210, 153, 34),
                            format!("⚠ 协议校验告警: {}", resp.protocol_warnings.join("; ")),
                        );
                    }

                    if !resp.summary_fields.is_empty() {
                        ui.separator();
                        ui.strong("业务返回信息");
                        egui::Grid::new("resp_kv_grid").striped(true).num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                            for (k, v) in &resp.summary_fields {
                                ui.label(k);
                                ui.label(v);
                                ui.end_row();
                            }
                        });
                    }

                    if !resp.detail_rows.is_empty() {
                        ui.separator();
                        ui.strong(format!("明细列表（共 {} 条）", resp.detail_rows.len()));
                        egui::ScrollArea::horizontal().show(ui, |ui| {
                            egui::Grid::new("resp_detail_grid").striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                                for col in &resp.detail_columns { ui.strong(col); }
                                ui.end_row();
                                for row in &resp.detail_rows {
                                    for cell in row { ui.label(cell); }
                                    ui.end_row();
                                }
                            });
                        });
                    }

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.strong("原始回包 (GBK 解码)");
                        if ui.button("复制回包").clicked() {
                            ctx.copy_text(resp.raw_text.clone());
                            self.toast = "已复制回包原文到剪贴板".into();
                        }
                    });
                    let mut raw = resp.raw_text.clone();
                    ui.add(egui::TextEdit::multiline(&mut raw).desired_rows(3).desired_width(f32::INFINITY));
                }
            });
        });
    }
}
