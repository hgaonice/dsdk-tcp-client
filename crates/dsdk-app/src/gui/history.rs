//! 发送历史：本地持久化、右栏展示与点击回填（自动刷新流水号/日期，不自动重发）

use crate::gui::ui_kit;
use crate::gui::{DsdkClientApp, SendState};
use chrono::Local;
use dsdk_core::{generate_bank_lsh, today_trade_date};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Instant;

pub const MAX_HISTORY: usize = 100;
pub const DEFAULT_COLLAPSED_ROWS: usize = 5;

/// 一次发送结束后的历史记录（回盘任务的状态/密钥不进入历史）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub time: String,
    pub host: String,
    pub port: u16,
    pub bus_code: String,
    pub bank_code: String,
    pub request_text: String,
    pub msg_code: String,
    pub success: bool,
    pub elapsed_ms: u64,
}

/// 已触发但尚未收尾的发送（用于后台线程完成后落历史）
#[derive(Debug, Clone)]
pub struct PendingSend {
    pub host: String,
    pub port: u16,
    pub bus_code: String,
    pub bank_code: String,
    pub request_text: String,
    pub started: Instant,
}

pub fn load_history_from(path: &Path) -> Result<Vec<HistoryEntry>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|e| format!("发送历史文件损坏（{}）: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("读取发送历史失败（{}）: {e}", path.display())),
    }
}

pub fn save_history_to(path: &Path, entries: &[HistoryEntry]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("创建历史目录失败（{}）: {e}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(entries).map_err(|e| format!("序列化历史失败: {e}"))?;
    std::fs::write(path, text).map_err(|e| format!("写入历史失败（{}）: {e}", path.display()))
}

/// 追加一条历史并按环形上限裁剪为最近 `max` 条
pub fn push_history(entries: &mut Vec<HistoryEntry>, entry: HistoryEntry, max: usize) {
    entries.push(entry);
    if entries.len() > max {
        let overflow = entries.len() - max;
        entries.drain(0..overflow);
    }
}

impl DsdkClientApp {
    /// 发送结束（成功或失败）后写入历史并落盘
    pub fn record_finished_send(&mut self, state: &SendState) {
        let path = Self::history_path();
        self.record_finished_send_to(state, &path);
    }

    fn record_finished_send_to(&mut self, state: &SendState, path: &Path) {
        let Some(pending) = self.pending_send.take() else {
            return;
        };
        let (msg_code, success, elapsed_ms) = match state {
            SendState::Done(Ok(resp)) => {
                (resp.msg_code.clone(), resp.success, resp.elapsed_ms as u64)
            }
            SendState::Done(Err(_)) => (
                String::new(),
                false,
                pending.started.elapsed().as_millis() as u64,
            ),
            _ => return,
        };
        let entry = HistoryEntry {
            time: Local::now().format("%H:%M:%S").to_string(),
            host: pending.host,
            port: pending.port,
            bus_code: pending.bus_code,
            bank_code: pending.bank_code,
            request_text: pending.request_text,
            msg_code,
            success,
            elapsed_ms,
        };
        push_history(&mut self.history, entry, MAX_HISTORY);
        if let Err(err) = save_history_to(path, &self.history) {
            self.toast = format!("⚠ {err}");
        }
    }

    /// 点击历史行：回填左侧表单并刷新流水号/日期，不自动发送
    pub fn apply_history_entry(&mut self, entry: &HistoryEntry) {
        self.raw_packet_input = entry.request_text.clone();
        self.sync_form_from_raw_packet();
        if self.current_packet.is_err() {
            self.toast = format!(
                "⚠ 历史报文回填失败: {}",
                self.current_packet
                    .as_ref()
                    .err()
                    .cloned()
                    .unwrap_or_default()
            );
            return;
        }
        self.bank_lsh = generate_bank_lsh();
        self.trade_date = today_trade_date();
        self.sync_packet_from_form();
        self.toast = "已回填历史请求并刷新流水号/日期（未自动发送）".into();
    }

    pub fn show_history_section(&mut self, ui: &mut egui::Ui) {
        let p = ui_kit::palette(self.theme_dark);
        let count = self.history.len().min(MAX_HISTORY);
        let total = self.history.len();
        let recent_start = total.saturating_sub(MAX_HISTORY);
        let limit = if self.history_show_all {
            MAX_HISTORY
        } else {
            DEFAULT_COLLAPSED_ROWS
        };
        let rows: Vec<(usize, HistoryEntry)> = self.history[recent_start..]
            .iter()
            .enumerate()
            .rev()
            .take(limit)
            .map(|(i, e)| (recent_start + i, e.clone()))
            .collect();
        let mut clicked: Option<usize> = None;
        ui_kit::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui_kit::section_title(
                    ui,
                    "发送历史",
                    Some(&format!("最近 {} 条 / 共 {} 条", count, total)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if total > recent_start + DEFAULT_COLLAPSED_ROWS {
                        let text = if self.history_show_all {
                            "收起"
                        } else {
                            "查看全部"
                        };
                        if ui_kit::ghost_button(ui, text).clicked() {
                            self.history_show_all = !self.history_show_all;
                        }
                    }
                });
            });
            ui.add_space(6.0);
            if self.history.is_empty() {
                ui.label(
                    egui::RichText::new("暂无发送记录（每次发送结束，含失败，都会记录在这里）")
                        .size(12.0)
                        .color(p.text_faint),
                );
                return;
            }
            for (idx, entry) in &rows {
                let (dot, status_text) = if entry.success {
                    (p.success, "成功")
                } else {
                    (p.danger, "失败")
                };
                let resp = egui::Frame::new()
                    .fill(p.surface_alt)
                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect.center(), 3.5, dot);
                            ui.label(
                                egui::RichText::new(&entry.time)
                                    .size(12.0)
                                    .strong()
                                    .color(p.text),
                            );
                            ui_kit::badge(ui, &entry.bank_code, p.info, p.info_soft);
                            ui_kit::badge(
                                ui,
                                &format!("业务 {}", entry.bus_code),
                                p.accent,
                                p.accent_soft,
                            );
                            let code = if entry.msg_code.is_empty() {
                                "-"
                            } else {
                                entry.msg_code.as_str()
                            };
                            ui.label(
                                egui::RichText::new(format!("结果码 {}", code))
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                            ui.label(
                                egui::RichText::new(status_text)
                                    .size(12.0)
                                    .strong()
                                    .color(dot),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{} ms", entry.elapsed_ms))
                                            .size(11.5)
                                            .color(p.text_faint),
                                    );
                                },
                            );
                        });
                    });
                let click = ui
                    .interact(
                        resp.response.rect,
                        ui.id().with(("hist_row", *idx)),
                        egui::Sense::click(),
                    )
                    .on_hover_text("点击回填到左侧（会自动刷新流水号/日期，不自动发送）");
                if click.clicked() {
                    clicked = Some(*idx);
                }
            }
        });
        if let Some(i) = clicked
            && let Some(entry) = self.history.get(i).cloned()
        {
            self.apply_history_entry(&entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entry(n: usize) -> HistoryEntry {
        HistoryEntry {
            time: "12:00:00".into(),
            host: "127.0.0.1".into(),
            port: 18808,
            bus_code: "12".into(),
            bank_code: "009".into(),
            request_text: format!("req-{n}"),
            msg_code: "000".into(),
            success: true,
            elapsed_ms: 10,
        }
    }

    fn temp_path(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "dsdk_hist_test_{}_{}_{}",
            tag,
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        dir.join("history.json")
    }

    #[test]
    fn push_history_keeps_ring_limit() {
        let mut entries = Vec::new();
        for i in 0..105 {
            push_history(&mut entries, sample_entry(i), MAX_HISTORY);
        }
        assert_eq!(entries.len(), MAX_HISTORY);
        assert_eq!(entries.first().unwrap().request_text, "req-5");
        assert_eq!(entries.last().unwrap().request_text, "req-104");
    }

    #[test]
    fn save_and_reload_history_roundtrip() {
        let path = temp_path("roundtrip");
        let entries = vec![sample_entry(1), sample_entry(2)];
        save_history_to(&path, &entries).unwrap();
        assert_eq!(load_history_from(&path).unwrap(), entries);
        std::fs::remove_dir_all(path.parent().unwrap()).ok();
    }

    #[test]
    fn missing_history_is_empty_and_corrupt_is_error() {
        let path = temp_path("missing");
        assert!(load_history_from(&path).unwrap().is_empty());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "not-json").unwrap();
        assert!(load_history_from(&path).is_err());
        std::fs::remove_dir_all(path.parent().unwrap()).ok();
    }

    #[test]
    fn history_fill_refreshes_lsh_and_date_but_keeps_fields() {
        let mut app = DsdkClientApp::initial();
        app.history.clear();
        let args = dsdk_core::BuildRequest {
            bus_code: app.bus_code,
            bank_code: app.active_bank_code(),
            bank_lsh: "20260101000000123456".into(),
            trade_date: "20260101".into(),
            separator: app.separator,
            account_type: app.account_type.clone(),
            fields: app.biz_values.clone(),
        };
        let packet = dsdk_core::build_packet(&args).unwrap();
        let entry = HistoryEntry {
            time: "09:00:00".into(),
            host: "127.0.0.1".into(),
            port: 18808,
            bus_code: app.bus_code.code().into(),
            bank_code: args.bank_code.clone(),
            request_text: packet.full_text.clone(),
            msg_code: "000".into(),
            success: true,
            elapsed_ms: 5,
        };
        app.apply_history_entry(&entry);
        assert!(app.current_packet.is_ok());
        assert_ne!(app.bank_lsh, "20260101000000123456");
        assert_eq!(app.bank_lsh.len(), 20);
        assert_eq!(app.trade_date, today_trade_date());
        let new_pkt = app.current_packet.as_ref().unwrap();
        assert_eq!(new_pkt.header.bank_lsh, app.bank_lsh);
        assert_eq!(new_pkt.header.trade_date, app.trade_date);
        assert_eq!(new_pkt.header.bus_code, "12");
        assert_eq!(new_pkt.header.bank_code, "009");
    }

    #[test]
    fn record_finished_send_appends_on_success_and_error() {
        let mut app = DsdkClientApp::initial();
        app.history.clear();
        app.pending_send = Some(PendingSend {
            host: "127.0.0.1".into(),
            port: 18808,
            bus_code: "12".into(),
            bank_code: "009".into(),
            request_text: "req".into(),
            started: Instant::now(),
        });
        let resp = dsdk_core::ParsedResponse {
            success: true,
            msg_code: "000".into(),
            msg_desc: "成功".into(),
            protocol_ok: true,
            protocol_warnings: Vec::new(),
            header: dsdk_core::DsdkHeader {
                bus_code: "12".into(),
                bank_code: "009".into(),
                bank_lsh: "20260101000000123456".into(),
                trade_date: "20260101".into(),
                separator: '|',
                package_len: 43,
                msg_code: "000".into(),
                account_type: "XJ".into(),
            },
            summary_fields: Vec::new(),
            detail_columns: Vec::new(),
            detail_rows: Vec::new(),
            raw_text: String::new(),
            raw_hex: String::new(),
            total_bytes: 0,
            elapsed_ms: 12,
        };
        let path = temp_path("record");
        app.record_finished_send_to(&SendState::Done(Ok(Box::new(resp))), &path);
        assert_eq!(app.history.len(), 1);
        assert_eq!(app.history[0].msg_code, "000");
        assert!(app.history[0].success);
        assert_eq!(app.history[0].elapsed_ms, 12);

        app.pending_send = Some(PendingSend {
            host: "127.0.0.1".into(),
            port: 18808,
            bus_code: "12".into(),
            bank_code: "009".into(),
            request_text: "req2".into(),
            started: Instant::now(),
        });
        let before_len = app.history.len();
        app.record_finished_send_to(&SendState::Done(Err("timeout".into())), &path);
        assert_eq!(app.history.len(), before_len + 1);
        let last = app.history.last().unwrap();
        assert!(!last.success);
        assert!(last.msg_code.is_empty());
        assert_eq!(load_history_from(&path).unwrap(), app.history);
        std::fs::remove_dir_all(path.parent().unwrap()).ok();
    }
}
