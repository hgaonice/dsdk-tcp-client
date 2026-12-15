//! PC 端批量代扣回盘文件生成弹框：导入送盘、自动识别银行、建行 SM4-GCM 解密/加密与回盘导出

use crate::gui::file_dialog::{pick_open_send_file, pick_save_return_file};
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
        let file_name = Path::new(&p).file_name().and_then(|s| s.to_str()).unwrap_or(&p).to_string();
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
        let key_opt = if self.sm4_key.trim().is_empty() { None } else { Some(self.sm4_key.as_str()) };
        match parse_send_file(self.bank, &file_name, &bytes, key_opt) {
            Ok(doc) => {
                let count = doc.rows.len();
                let ret_name = doc.suggested_return_name.clone();
                let enc_hint = if doc.source_encrypted { "（已 SM4-GCM 解密显示，导出将自动加密）" } else { "" };
                self.doc = Some(doc);
                self.page = 0;
                self.is_error = false;
                self.message = format!(
                    "✓ [{}] 已加载 {} 户{}，建议回盘文件：{}",
                    self.bank.display_label(), count, enc_hint, ret_name
                );
            }
            Err(e) => {
                self.doc = None;
                self.set_err(&e.to_string());
            }
        }
    }

    fn export_return_file(&mut self) {
        let Some(doc) = &self.doc else { return self.set_err("请先导入送盘文件") };
        let Some(target) = pick_save_return_file(&doc.suggested_return_name) else { return };
        let key_opt = if self.sm4_key.trim().is_empty() { None } else { Some(self.sm4_key.as_str()) };
        match generate_return_bytes(doc, key_opt) {
            Ok(bytes) => match std::fs::write(&target, &bytes) {
                Ok(()) => {
                    let (total, ok, fail) = doc.count_summary();
                    let enc = if doc.bank == WithholdBank::Ccb && key_opt.is_some() { "SM4-GCM 加密" } else { "GBK" };
                    self.is_error = false;
                    self.message = format!(
                        "✓ 已生成回盘文件（{}）: {}（{} 字节 | 共 {} 户，成功 {}，失败 {}）",
                        enc, target.display(), bytes.len(), total, ok, fail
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
        if !self.open { return; }
        let mut open = self.open;
        egui::Window::new("批量代扣回盘文件生成")
            .open(&mut open)
            .default_size([1080.0, 640.0])
            .resizable(true)
            .show(ctx, |ui| {
                self.render_toolbar(ui);
                ui.separator();
                self.render_batch_bar(ui);
                ui.separator();
                if let Some(doc) = &mut self.doc {
                    render_paginated_table(ui, doc, &mut self.filter_query, &mut self.page);
                } else {
                    ui.label("尚未导入送盘文件，点击上方「选择送盘文件...」导入后即可在此逐户调整回盘状态。");
                }
            });
        self.open = open;
    }

    fn render_toolbar(&mut self, ui: &mut egui::Ui) {
        let prev_bank = self.bank;
        ui.horizontal_wrapped(|ui| {
            ui.label("代扣银行:");
            egui::ComboBox::from_id_salt("wh_bank_combo")
                .width(150.0)
                .selected_text(self.bank.display_label())
                .show_ui(ui, |ui| {
                    for &b in ALL_WITHHOLD_BANKS {
                        ui.selectable_value(&mut self.bank, b, b.display_label());
                    }
                });
            ui.colored_label(egui::Color32::from_rgb(139, 148, 158), self.bank.format_desc());
        });
        if self.bank != prev_bank {
            if self.source_path.trim().is_empty() {
                self.doc = None;
                self.page = 0;
                self.is_error = false;
                self.message = format!("已切换为 {}，请选择对应银行送盘文件", self.bank.display_label());
            } else {
                self.load_from_path(false);
            }
        }
        if self.bank == WithholdBank::Ccb {
            ui.horizontal(|ui| {
                ui.label("建行 SM4-GCM 密钥 (32位Hex):");
                let r = ui.add(egui::TextEdit::singleline(&mut self.sm4_key).hint_text("填入 32 位 Hex 密钥（解密送盘并加密回盘）").desired_width(300.0));
                if ui.button("解密并加载").clicked() || (r.changed() && self.sm4_key.trim().len() == 32 && !self.source_path.trim().is_empty()) {
                    self.load_from_path(false);
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.button("选择送盘文件...").clicked() && let Some(path) = pick_open_send_file() {
                self.source_path = path.display().to_string();
                self.load_from_path(true);
            }
            ui.add(egui::TextEdit::singleline(&mut self.source_path).hint_text("送盘文件路径 (SC*.TXT)").desired_width(500.0));
            if ui.button("加载/刷新").clicked() { self.load_from_path(false); }
            if ui.add_enabled(self.doc.is_some(), egui::Button::new("生成并保存回盘文件...")).clicked() {
                self.export_return_file();
            }
        });
        let color = if self.is_error { egui::Color32::from_rgb(248, 81, 73) } else { egui::Color32::from_rgb(63, 185, 80) };
        ui.colored_label(color, &self.message);
    }

    fn render_batch_bar(&mut self, ui: &mut egui::Ui) {
        let Some(doc) = &mut self.doc else { return };
        let (total, ok, fail) = doc.count_summary();
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("共 {} 户 | 成功: {} | 失败: {}", total, ok, fail));
            ui.separator();
            if ui.button("全部成功 (2000)").clicked() { doc.apply_batch_status("2000"); }
            if ui.button("全部余额不足 (2041)").clicked() { doc.apply_batch_status("2041"); }
            if ui.button("全部未作代扣 (2099)").clicked() { doc.apply_batch_status("2099"); }
            ui.separator();
            egui::ComboBox::from_id_salt("wh_batch_status")
                .width(190.0)
                .selected_text(format!("{} - {}", self.batch_status, return_status_label(&self.batch_status)))
                .show_ui(ui, |ui| {
                    for s in RETURN_STATUS_PRESETS {
                        ui.selectable_value(&mut self.batch_status, s.code.to_string(), format!("{} - {}", s.code, s.label));
                    }
                });
            if ui.button("批量应用到全部").clicked() { doc.apply_batch_status(&self.batch_status); }
        });
    }
}
