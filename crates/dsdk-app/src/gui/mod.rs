//! PC 图形客户端状态、中文字体加载与入口（`dsdk` 无参启动）

mod actions;
mod file_dialog;
mod history;
mod request_panel;
mod response_panel;
mod top_bar;
mod ui_kit;
mod withhold_modal;
mod withhold_table;

use history::{HistoryEntry, PendingSend};
use std::path::PathBuf;
use top_bar::EnvironmentPreset;

use dsdk_core::{
    BANK_PRESETS, BuiltPacket, BusCode, ParsedResponse, Separator, generate_bank_lsh,
    today_trade_date,
};
use eframe::egui;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub enum SendState {
    Idle,
    Sending,
    Done(Result<Box<ParsedResponse>, String>),
}

pub struct DsdkClientApp {
    pub host: String,
    pub port: String,
    pub timeout_sec: String,
    pub separator: Separator,
    pub bank_idx: usize,
    pub custom_bank_code: Option<String>,
    pub bank_custom_mode: bool,
    pub custom_bank_input: String,
    pub bus_code: BusCode,
    pub bank_lsh: String,
    pub trade_date: String,
    pub account_type: String,
    pub biz_values: HashMap<String, String>,
    pub raw_packet_input: String,
    pub current_packet: Result<BuiltPacket, String>,
    pub confirm_write_pending: bool,
    pub send_state: Arc<Mutex<SendState>>,
    pub toast: String,
    pub withhold_modal: withhold_modal::WithholdModalState,
    pub environments: Vec<EnvironmentPreset>,
    pub env_name_input: String,
    pub env_save_open: bool,
    pub history: Vec<HistoryEntry>,
    pub history_show_all: bool,
    pub pending_send: Option<PendingSend>,
    pub theme_dark: bool,
    pub response_tab: u8,
}

/// 本地数据目录：`%APPDATA%\dsdk-tcp-client`，无 APPDATA 时退回当前目录
pub(crate) fn app_data_dir() -> PathBuf {
    match std::env::var_os("APPDATA") {
        Some(v) if !v.is_empty() => PathBuf::from(v).join("dsdk-tcp-client"),
        _ => std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(".dsdk-tcp-client"),
    }
}

impl DsdkClientApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_chinese_fonts(&cc.egui_ctx);
        ui_kit::apply_app_style(&cc.egui_ctx, true);
        Self::initial()
    }

    fn initial() -> Self {
        let env_path = app_data_dir().join("environments.json");
        let (environments, env_warn) = match top_bar::load_environments_from(&env_path) {
            Ok(list) => (list, None),
            Err(err) => (top_bar::default_environments(), Some(err)),
        };
        let hist_path = app_data_dir().join("history.json");
        let (history, hist_warn) = match history::load_history_from(&hist_path) {
            Ok(list) => (list, None),
            Err(err) => (Vec::new(), Some(err)),
        };
        let warnings: Vec<String> = [env_warn, hist_warn].into_iter().flatten().collect();
        let mut app = Self {
            host: "127.0.0.1".into(),
            port: "18808".into(),
            timeout_sec: "30".into(),
            separator: Separator::Pipe,
            bank_idx: 4, // 默认 009 农商银行（BANK_PRESETS 已含 006 兴业，位于 3 之后）
            custom_bank_code: None,
            bank_custom_mode: false,
            custom_bank_input: String::new(),
            bus_code: BusCode::ChargeQuery,
            bank_lsh: generate_bank_lsh(),
            trade_date: today_trade_date(),
            account_type: "XJ".into(),
            biz_values: HashMap::new(),
            raw_packet_input: String::new(),
            current_packet: Err(String::new()),
            confirm_write_pending: false,
            send_state: Arc::new(Mutex::new(SendState::Idle)),
            toast: String::new(),
            withhold_modal: withhold_modal::WithholdModalState::default(),
            environments,
            env_name_input: String::new(),
            env_save_open: false,
            history,
            history_show_all: false,
            pending_send: None,
            theme_dark: true,
            response_tab: 0,
        };
        app.reset_biz_defaults();
        app.biz_values.insert("clientCode".into(), "1003389".into());
        app.sync_packet_from_form();
        if !warnings.is_empty() {
            app.toast = format!("⚠ {}", warnings.join("; "));
        }
        app
    }

    pub fn active_bank_code(&self) -> String {
        self.custom_bank_code
            .clone()
            .unwrap_or_else(|| BANK_PRESETS[self.bank_idx].code.to_string())
    }

    pub fn environments_path() -> PathBuf {
        app_data_dir().join("environments.json")
    }

    pub fn history_path() -> PathBuf {
        app_data_dir().join("history.json")
    }

    pub fn show_toast(&mut self, ctx: &egui::Context) {
        if self.toast.is_empty() {
            return;
        }
        let p = ui_kit::palette(self.theme_dark);
        let mut clear = false;
        egui::Area::new(egui::Id::new("app_toast"))
            .anchor(egui::Align2::RIGHT_BOTTOM, [-18.0, -18.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_strong))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(if self.theme_dark {
                            90
                        } else {
                            35
                        }),
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&self.toast).size(12.5).color(p.text));
                            if ui_kit::ghost_button(ui, "✕").clicked() {
                                clear = true;
                            }
                        });
                    });
            });
        if clear {
            self.toast.clear();
        }
    }

    pub fn reset_biz_defaults(&mut self) {
        self.biz_values.clear();
        for spec in self.bus_code.fields() {
            let val = if spec.key == "checkDate" {
                today_trade_date()
            } else {
                spec.default_value.to_string()
            };
            self.biz_values.insert(spec.key.to_string(), val);
        }
        self.confirm_write_pending = false;
    }
}

fn setup_chinese_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for path in [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "zh_cn".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "zh_cn".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "zh_cn".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

impl eframe::App for DsdkClientApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.style().visuals.dark_mode != self.theme_dark {
            ui_kit::apply_app_style(ctx, self.theme_dark);
        }
        let send_state = self.send_state.lock().unwrap().clone();
        let is_sending = matches!(send_state, SendState::Sending);
        if self.pending_send.is_some() && matches!(send_state, SendState::Done(_)) {
            self.record_finished_send(&send_state);
        }

        self.show_top_bar(ctx);
        self.show_request_panel(ctx, is_sending);
        self.show_response_panel(ctx, send_state);
        self.withhold_modal.show(ctx);
        self.show_toast(ctx);
    }
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 500.0])
            .with_min_inner_size([820.0, 460.0])
            .with_position([10.0, 10.0])
            .with_title("DsDk 银行 TCP 报文调试客户端 (4.x 12-24)"),
        ..Default::default()
    };
    eframe::run_native(
        "DsDk 银行 TCP 报文调试客户端",
        options,
        Box::new(|cc| Ok(Box::new(DsdkClientApp::new(cc)))),
    )
}
