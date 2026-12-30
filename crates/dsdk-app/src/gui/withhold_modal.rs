//! PC 端批量代扣回盘文件生成弹框：导入送盘、自动识别银行、建行 SM4-GCM 解密/加密与回盘导出

use crate::gui::file_dialog::{pick_open_send_file, pick_save_return_file};
use crate::gui::ui_kit;
use crate::gui::withhold_table::render_paginated_table;
use dsdk_core::{
    ALL_WITHHOLD_BANKS, RETURN_STATUS_PRESETS, WithholdBank, WithholdDocument,
    detect_bank_from_filename, generate_return_bytes, looks_like_hex_cipher, parse_send_file,
    return_status_label,
};
use eframe::egui;
use std::path::Path;

pub struct WithholdModalState {
    pub open: bool,
    pub bank: WithholdBank,
    pub sm4_key: String,
    pub source_path: String,
    pub batch_status: String,
    pub filter_query: String,
    pub page: usize,
    pub doc: Option<WithholdDocument>,
    pub message: String,
    pub is_error: bool,
}

impl Default for WithholdModalState {
    fn default() -> Self {
        Self {
            open: false,
            bank: WithholdBank::Rcb,
            sm4_key: std::env::var("DSDK_CCB_SM4_GCM_KEY").unwrap_or_default(),
            source_path: String::new(),
            batch_status: "2000".into(),
            filter_query: String::new(),
            page: 0,
            doc: None,
            message: "请选择银行并导入送盘文件（SC*.TXT，支持按文件名/密文自动识别银行）".into(),
            is_error: false,
        }
    }
}

impl WithholdModalState {
    fn load_from_path(&mut self, auto_detect_bank: bool) {
        let p = self.source_path.trim().to_string();
        if p.is_empty() {
            return self.set_err("请先选择或输入送盘文件路径");
        }
        let file_name = Path::new(&p)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&p)
            .to_string();
        let bytes = match std::fs::read(&p) {
            Ok(b) => b,
            Err(e) => return self.set_err(&format!("读取送盘文件失败: {}", e)),
        };
        if auto_detect_bank {
            if let Some(detected) = detect_bank_from_filename(&file_name) {
                self.bank = detected;
            } else if looks_like_hex_cipher(&bytes) {
                self.bank = WithholdBank::Ccb;
            }
        }
        let key_opt = if self.sm4_key.trim().is_empty() {
            None
        } else {
            Some(self.sm4_key.as_str())
        };
        match parse_send_file(self.bank, &file_name, &bytes, key_opt) {
            Ok(doc) => {
                let count = doc.rows.len();
                let ret_name = doc.suggested_return_name.clone();
                let enc_hint = if doc.source_encrypted {
                    "（已 SM4-GCM 解密显示，导出将自动加密）"
                } else {
                    ""
                };
                self.doc = Some(doc);
                self.page = 0;
                self.is_error = false;
                self.message = format!(
                    "✓ [{}] 已加载 {} 户{}，建议回盘文件：{}",
                    self.bank.display_label(),
                    count,
                    enc_hint,
                    ret_name
                );
            }
            Err(e) => {
                self.doc = None;
                self.set_err(&e.to_string());
            }
        }
    }

    fn export_return_file(&mut self) {
        let Some(doc) = &self.doc else {
            return self.set_err("请先导入送盘文件");
        };
        let Some(target) = pick_save_return_file(&doc.suggested_return_name) else {
            return;
        };
        let key_opt = if self.sm4_key.trim().is_empty() {
            None
        } else {
            Some(self.sm4_key.as_str())
        };
        match generate_return_bytes(doc, key_opt) {
            Ok(bytes) => match std::fs::write(&target, &bytes) {
                Ok(()) => {
                    let (total, ok, fail) = doc.count_summary();
                    let enc = if doc.bank == WithholdBank::Ccb && key_opt.is_some() {
                        "SM4-GCM 加密"
                    } else {
                        "GBK"
                    };
                    self.is_error = false;
                    self.message = format!(
                        "✓ 已生成回盘文件（{}）: {}（{} 字节 | 共 {} 户，成功 {}，失败 {}）",
                        enc,
                        target.display(),
                        bytes.len(),
                        total,
                        ok,
                        fail
                    );
                }
                Err(e) => self.set_err(&format!("保存回盘文件失败: {}", e)),
            },
            Err(e) => self.set_err(&e.to_string()),
        }
    }

    fn set_err(&mut self, msg: &str) {
        self.is_error = true;
        self.message = format!("✗ {}", msg);
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let p = ui_kit::palette(ctx.style().visuals.dark_mode);
        let mut open = self.open;
        egui::Window::new("批量代扣回盘文件生成")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([980.0, 600.0])
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_strong))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                self.render_toolbar(ui);
                ui.add_space(8.0);
                self.render_batch_bar(ui);
                ui.add_space(8.0);
                if let Some(doc) = &mut self.doc {
                    render_paginated_table(ui, doc, &mut self.filter_query, &mut self.page);
                } else {
                    egui::Frame::new()
                        .fill(p.surface_alt)
                        .stroke(egui::Stroke::new(1.0_f32, p.border))
                        .corner_radius(egui::CornerRadius::same(10))
                        .inner_margin(egui::Margin::same(24))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("尚未导入送盘文件")
                                        .size(14.0)
                                        .strong()
                                        .color(p.text),
                                );
                                ui.label(
                                    egui::RichText::new("点击上方「选择送盘文件…」导入 SC*.TXT 后，即可在此逐户调整回盘状态并导出。")
                                        .size(12.0)
                                        .color(p.text_muted),
                                );
                            });
                        });
                }
            });
        self.open = open;
    }

    fn render_toolbar(&mut self, ui: &mut egui::Ui) {
        let p = ui_kit::palette(ui.visuals().dark_mode);
        ui_kit::card(ui, |ui| {
            let prev_bank = self.bank;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("代扣银行")
                        .size(12.0)
                        .color(p.text_muted),
                );
                egui::ComboBox::from_id_salt("wh_bank_combo")
                    .width(190.0)
                    .selected_text(self.bank.display_label())
                    .show_ui(ui, |ui| {
                        for &b in ALL_WITHHOLD_BANKS {
                            ui.selectable_value(&mut self.bank, b, b.display_label());
                        }
                    });
                ui_kit::badge(ui, self.bank.format_desc(), p.info, p.info_soft);
            });
            if self.bank != prev_bank {
                if self.source_path.trim().is_empty() {
                    self.doc = None;
                    self.page = 0;
                    self.is_error = false;
                    self.message = format!(
                        "已切换为 {}，请选择对应银行送盘文件",
                        self.bank.display_label()
                    );
                } else {
                    self.load_from_path(false);
                }
            }
            if self.bank == WithholdBank::Ccb {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("建行 SM4-GCM 密钥 (32位Hex)")
                            .size(12.0)
                            .color(p.text_muted),
                    );
                    let r = ui.add(ui_kit::text_edit(
                        &mut self.sm4_key,
                        "填入 32 位 Hex 密钥（解密送盘并加密回盘）",
                        360.0,
                    ));
                    if ui_kit::secondary_button(ui, "解密并加载").clicked()
                        || (r.changed()
                            && self.sm4_key.trim().len() == 32
                            && !self.source_path.trim().is_empty())
                    {
                        self.load_from_path(false);
                    }
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui_kit::secondary_button(ui, "选择送盘文件…").clicked()
                    && let Some(path) = pick_open_send_file()
                {
                    self.source_path = path.display().to_string();
                    self.load_from_path(true);
                }
                ui.add(ui_kit::text_edit(
                    &mut self.source_path,
                    "送盘文件路径 (SC*.TXT)",
                    480.0,
                ));
                if ui_kit::secondary_button(ui, "加载 / 刷新").clicked() {
                    self.load_from_path(false);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui_kit::primary_button(ui, "生成并保存回盘文件…", self.doc.is_some())
                        .clicked()
                    {
                        self.export_return_file();
                    }
                });
            });
            ui.add_space(8.0);
            let (fg, bg) = if self.is_error {
                (p.danger, p.danger_soft)
            } else if self.doc.is_some() {
                (p.success, p.success_soft)
            } else {
                (p.text_muted, p.surface_alt)
            };
            egui::Frame::new()
                .fill(bg)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(&self.message).size(12.0).color(fg));
                });
        });
    }

    fn render_batch_bar(&mut self, ui: &mut egui::Ui) {
        let p = ui_kit::palette(ui.visuals().dark_mode);
        let Some(doc) = &mut self.doc else { return };
        let (total, ok, fail) = doc.count_summary();
        let mut batch_err: Option<String> = None;
        ui_kit::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui_kit::badge(ui, &format!("共 {} 户", total), p.text, p.surface_alt);
                ui_kit::badge(ui, &format!("成功 {}", ok), p.success, p.success_soft);
                ui_kit::badge(ui, &format!("失败 {}", fail), p.danger, p.danger_soft);
                ui.separator();
                if ui_kit::ghost_button(ui, "全部成功 2000").clicked() {
                    let _ = doc.apply_batch_status("2000");
                }
                if ui_kit::ghost_button(ui, "全部余额不足 2041").clicked() {
                    let _ = doc.apply_batch_status("2041");
                }
                if ui_kit::ghost_button(ui, "全部未作代扣 2099").clicked() {
                    let _ = doc.apply_batch_status("2099");
                }
                ui.separator();
                egui::ComboBox::from_id_salt("wh_batch_status")
                    .width(190.0)
                    .selected_text(format!(
                        "{} - {}",
                        self.batch_status,
                        return_status_label(&self.batch_status)
                    ))
                    .show_ui(ui, |ui| {
                        for s in RETURN_STATUS_PRESETS {
                            ui.selectable_value(
                                &mut self.batch_status,
                                s.code.to_string(),
                                format!("{} - {}", s.code, s.label),
                            );
                        }
                    });
                if ui_kit::primary_button(ui, "批量应用到全部", true).clicked()
                    && let Err(e) = doc.apply_batch_status(&self.batch_status)
                {
                    batch_err = Some(e.to_string());
                }
            });
        });
        if let Some(e) = batch_err {
            self.is_error = true;
            self.message = format!("✗ {}", e);
        }
    }
}
