//! 顶部连接配置栏：IP、端口、超时、环境预设与分隔符切换

use crate::gui::DsdkClientApp;
use dsdk_core::Separator;
use eframe::egui;

impl DsdkClientApp {
    pub fn show_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong("DsDk 银行 TCP 调试器 (4.x 12-24)");
                ui.separator();
                ui.label("IP:");
                ui.add(egui::TextEdit::singleline(&mut self.host).desired_width(115.0));
                ui.label("端口:");
                ui.add(egui::TextEdit::singleline(&mut self.port).desired_width(58.0));
                ui.label("超时(s):");
                ui.add(egui::TextEdit::singleline(&mut self.timeout_sec).desired_width(38.0));
                if ui.button("本地 127.0.0.1:18808").clicked() {
                    self.host = "127.0.0.1".into();
                    self.port = "18808".into();
                }
                if ui.button("本地 127.0.0.1:8888").clicked() {
                    self.host = "127.0.0.1".into();
                    self.port = "8888".into();
                }
                ui.separator();
                let prev_sep = self.separator;
                egui::ComboBox::from_id_salt("sep_combo")
                    .selected_text(self.separator.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.separator, Separator::Pipe, Separator::Pipe.label());
                        ui.selectable_value(&mut self.separator, Separator::Space, Separator::Space.label());
                    });
                if self.separator != prev_sep {
                    self.sync_packet_from_form();
                }
                ui.separator();
                if ui.button("批量回盘生成").clicked() {
                    if let Some(wb) = dsdk_core::WithholdBank::from_code(&self.active_bank_code()) {
                        self.withhold_modal.bank = wb;
                    }
                    self.withhold_modal.open = true;
                }
            });
        });
    }
}
