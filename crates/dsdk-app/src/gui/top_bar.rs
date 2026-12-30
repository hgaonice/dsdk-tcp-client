//! 顶部连接配置栏：IP、端口、超时、环境预设与分隔符切换

use crate::gui::DsdkClientApp;
use crate::gui::ui_kit;
use dsdk_core::Separator;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// 本地持久化的环境预设（`environments.json` 单条）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentPreset {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub timeout_sec: u64,
}

impl EnvironmentPreset {
    pub fn matches(&self, host: &str, port: &str, timeout_sec: &str) -> bool {
        self.host == host.trim()
            && port.trim().parse::<u16>().ok() == Some(self.port)
            && timeout_sec.trim().parse::<u64>().ok() == Some(self.timeout_sec)
    }
}

pub fn default_environments() -> Vec<EnvironmentPreset> {
    vec![
        EnvironmentPreset {
            name: "本地 18808".into(),
            host: "127.0.0.1".into(),
            port: 18808,
            timeout_sec: 30,
        },
        EnvironmentPreset {
            name: "本地 8888".into(),
            host: "127.0.0.1".into(),
            port: 8888,
            timeout_sec: 30,
        },
        EnvironmentPreset {
            name: "测试 10.172.0.25:8888".into(),
            host: "10.172.0.25".into(),
            port: 8888,
            timeout_sec: 30,
        },
        EnvironmentPreset {
            name: "工商 8802".into(),
            host: "127.0.0.1".into(),
            port: 8802,
            timeout_sec: 30,
        },
    ]
}

pub fn load_environments_from(path: &Path) -> Result<Vec<EnvironmentPreset>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|e| format!("环境预设文件损坏（{}）: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(default_environments()),
        Err(e) => Err(format!("读取环境预设失败（{}）: {e}", path.display())),
    }
}

pub fn save_environments_to(path: &Path, envs: &[EnvironmentPreset]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("创建预设目录失败（{}）: {e}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(envs).map_err(|e| format!("序列化预设失败: {e}"))?;
    std::fs::write(path, text).map_err(|e| format!("写入预设失败（{}）: {e}", path.display()))
}

impl DsdkClientApp {
    fn save_environments(&mut self, ok_msg: &str) {
        match save_environments_to(&Self::environments_path(), &self.environments) {
            Ok(()) => self.toast = ok_msg.to_string(),
            Err(err) => self.toast = format!("⚠ {err}"),
        }
    }

    pub fn show_top_bar(&mut self, ctx: &egui::Context) {
        let p = ui_kit::palette(self.theme_dark);
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(14, 9)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(rect, egui::CornerRadius::same(9), p.accent);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "D",
                            egui::FontId::proportional(17.0),
                            p.accent_fg,
                        );
                        ui.vertical(|ui| {
                            ui.add_space(-2.0);
                            ui.label(
                                egui::RichText::new("DsDk")
                                    .size(15.5)
                                    .strong()
                                    .color(p.text),
                            );
                            ui.label(
                                egui::RichText::new("银行 TCP 报文调试台 · 12-24")
                                    .size(10.0)
                                    .color(p.text_faint),
                            );
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_label = if self.theme_dark { "☀" } else { "☾" };
                        let theme_btn = ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(theme_label)
                                        .size(15.0)
                                        .color(p.text_muted),
                                )
                                .fill(egui::Color32::TRANSPARENT)
                                .stroke(egui::Stroke::new(1.0_f32, p.border))
                                .corner_radius(egui::CornerRadius::same(8))
                                .min_size(egui::vec2(32.0, 30.0)),
                            )
                            .on_hover_text("切换深色/浅色主题");
                        if theme_btn.clicked() {
                            self.theme_dark = !self.theme_dark;
                        }
                        if ui_kit::primary_button(ui, "⇄  批量回盘", true).clicked() {
                            if let Some(wb) =
                                dsdk_core::WithholdBank::from_code(&self.active_bank_code())
                            {
                                self.withhold_modal.bank = wb;
                            }
                            self.withhold_modal.open = true;
                        }
                    });
                });

                ui.add_space(6.0);
                egui::Frame::new()
                    .fill(p.surface_alt)
                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let current_label = self
                                .environments
                                .iter()
                                .find(|e| e.matches(&self.host, &self.port, &self.timeout_sec))
                                .map(|e| e.name.clone())
                                .unwrap_or_else(|| "自定义 (未保存)".to_string());
                            let envs = self.environments.clone();
                            let mut apply_idx: Option<usize> = None;
                            let mut delete_idx: Option<usize> = None;
                            egui::ComboBox::from_id_salt("env_combo")
                                .width(128.0)
                                .selected_text(current_label)
                                .show_ui(ui, |ui| {
                                    for (i, e) in envs.iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            let selected = e.matches(
                                                &self.host,
                                                &self.port,
                                                &self.timeout_sec,
                                            );
                                            if ui
                                                .selectable_label(
                                                    selected,
                                                    format!("{}  {}:{}", e.name, e.host, e.port),
                                                )
                                                .clicked()
                                            {
                                                apply_idx = Some(i);
                                            }
                                            if ui.small_button("×").clicked() {
                                                delete_idx = Some(i);
                                            }
                                        });
                                    }
                                    ui.separator();
                                    if ui.button("＋ 保存当前为预设…").clicked() {
                                        self.env_save_open = true;
                                        self.env_name_input.clear();
                                    }
                                });
                            if let Some(i) = apply_idx {
                                let e = &self.environments[i];
                                self.host = e.host.clone();
                                self.port = e.port.to_string();
                                self.timeout_sec = e.timeout_sec.to_string();
                                self.toast = format!("已切换到环境预设: {}", e.name);
                            }
                            if let Some(i) = delete_idx {
                                let removed = self.environments.remove(i);
                                self.save_environments(&format!(
                                    "已删除环境预设: {}",
                                    removed.name
                                ));
                            }

                            ui.label(egui::RichText::new("IP").size(11.0).color(p.text_faint));
                            ui.add(ui_kit::text_edit(&mut self.host, "127.0.0.1", 100.0));
                            ui.label(egui::RichText::new("端口").size(11.0).color(p.text_faint));
                            ui.add(ui_kit::text_edit(&mut self.port, "18808", 54.0));
                            ui.label(egui::RichText::new("超时s").size(11.0).color(p.text_faint));
                            ui.add(ui_kit::text_edit(&mut self.timeout_sec, "30", 38.0));

                            ui.add_space(2.0);
                            let prev_sep = self.separator;
                            egui::Frame::new()
                                .fill(p.surface)
                                .stroke(egui::Stroke::new(1.0_f32, p.border))
                                .corner_radius(egui::CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(2))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        for (sep, label) in [
                                            (Separator::Pipe, "| 竖线"),
                                            (Separator::Space, "空格"),
                                        ] {
                                            let selected = self.separator == sep;
                                            let btn = egui::Button::new(
                                                egui::RichText::new(label)
                                                    .size(11.5)
                                                    .strong()
                                                    .color(if selected {
                                                        p.accent
                                                    } else {
                                                        p.text_muted
                                                    }),
                                            )
                                            .fill(if selected {
                                                p.accent_soft
                                            } else {
                                                egui::Color32::TRANSPARENT
                                            })
                                            .stroke(egui::Stroke::NONE)
                                            .corner_radius(egui::CornerRadius::same(6))
                                            .min_size(egui::vec2(50.0, 26.0));
                                            if ui.add(btn).clicked() {
                                                self.separator = sep;
                                            }
                                        }
                                    });
                                });
                            if self.separator != prev_sep {
                                self.sync_packet_from_form();
                            }
                            ui_kit::status_dot(ui, p.accent, "就绪");
                        });
                    });

                if self.env_save_open {
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(p.surface_alt)
                        .stroke(egui::Stroke::new(1.0_f32, p.border))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("预设名称")
                                        .size(12.0)
                                        .color(p.text_muted),
                                );
                                ui.add(ui_kit::text_edit(
                                    &mut self.env_name_input,
                                    "例如：测试 8888",
                                    200.0,
                                ));
                                if ui_kit::primary_button(ui, "保存预设", true).clicked() {
                                    let name = self.env_name_input.trim().to_string();
                                    let port = self.port.trim().parse::<u16>();
                                    let timeout = self.timeout_sec.trim().parse::<u64>();
                                    let host = self.host.trim().to_string();
                                    if name.is_empty() {
                                        self.toast = "⚠ 预设名称不能为空".into();
                                    } else if host.is_empty() || !matches!(port, Ok(p) if p > 0) {
                                        self.toast = "⚠ 当前 IP/端口非法，无法保存预设".into();
                                    } else if !matches!(timeout, Ok(t) if t > 0) {
                                        self.toast = "⚠ 当前超时非法，无法保存预设".into();
                                    } else {
                                        let preset = EnvironmentPreset {
                                            name: name.clone(),
                                            host,
                                            port: port.unwrap_or_default(),
                                            timeout_sec: timeout.unwrap_or_default(),
                                        };
                                        if let Some(slot) =
                                            self.environments.iter_mut().find(|e| e.name == name)
                                        {
                                            *slot = preset;
                                        } else {
                                            self.environments.push(preset);
                                        }
                                        self.env_save_open = false;
                                        self.save_environments(&format!(
                                            "已保存环境预设: {}",
                                            name
                                        ));
                                    }
                                }
                                if ui_kit::ghost_button(ui, "取消").clicked() {
                                    self.env_save_open = false;
                                }
                            });
                        });
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "dsdk_env_test_{}_{}_{}",
            tag,
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_are_four_presets() {
        let envs = default_environments();
        assert_eq!(envs.len(), 4);
        assert!(envs.iter().any(|p| p.port == 18808));
        assert!(
            envs.iter()
                .any(|p| p.host == "10.172.0.25" && p.port == 8888)
        );
    }

    #[test]
    fn missing_file_loads_defaults() {
        let dir = temp_dir("missing");
        let path = dir.join("environments.json");
        let envs = load_environments_from(&path).unwrap();
        assert_eq!(envs, default_environments());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn save_and_reload_roundtrip() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("environments.json");
        let mut envs = default_environments();
        envs.push(EnvironmentPreset {
            name: "自定义 env".into(),
            host: "192.168.1.10".into(),
            port: 9999,
            timeout_sec: 12,
        });
        save_environments_to(&path, &envs).unwrap();
        assert_eq!(load_environments_from(&path).unwrap(), envs);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn empty_presets_stay_empty_after_reload() {
        let dir = temp_dir("empty");
        let path = dir.join("environments.json");
        save_environments_to(&path, &[]).unwrap();
        assert!(load_environments_from(&path).unwrap().is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn corrupt_file_returns_error() {
        let dir = temp_dir("corrupt");
        let path = dir.join("environments.json");
        std::fs::write(&path, "{not json").unwrap();
        assert!(load_environments_from(&path).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn preset_matches_host_port_timeout() {
        let p = default_environments().remove(0);
        assert!(p.matches("127.0.0.1", "18808", "30"));
        assert!(!p.matches("127.0.0.1", "18809", "30"));
        assert!(!p.matches("localhost", "18808", "30"));
        assert!(!p.matches("127.0.0.1", "18808", "20"));
    }
}
