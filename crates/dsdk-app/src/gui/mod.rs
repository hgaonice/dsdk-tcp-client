//! PC 图形客户端状态、中文字体加载与入口（`dsdk` 无参启动）

mod actions;
mod file_dialog;
mod request_panel;
mod response_panel;
mod top_bar;
mod withhold_modal;
mod withhold_table;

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
}

impl DsdkClientApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_chinese_fonts(&cc.egui_ctx);
        let mut app = Self {
            host: "127.0.0.1".into(),
            port: "18808".into(),
            timeout_sec: "30".into(),
            separator: Separator::Pipe,
            bank_idx: 3, // 默认 009 农商银行
            custom_bank_code: None,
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
        };
        app.reset_biz_defaults();
        app.biz_values.insert("clientCode".into(), "1003389".into());
        app.sync_packet_from_form();
        app
    }

    pub fn active_bank_code(&self) -> String {
        self.custom_bank_code
            .clone()
            .unwrap_or_else(|| BANK_PRESETS[self.bank_idx].code.to_string())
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
    for path in [r"C:\Windows\Fonts\msyh.ttc", r"C:\Windows\Fonts\simhei.ttf", r"C:\Windows\Fonts\simsun.ttc"] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("zh_cn".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "zh_cn".to_owned());
            fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "zh_cn".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

impl eframe::App for DsdkClientApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let send_state = self.send_state.lock().unwrap().clone();
        let is_sending = matches!(send_state, SendState::Sending);

        self.show_top_bar(ctx);
        self.show_request_panel(ctx, is_sending);
        self.show_response_panel(ctx, send_state);
        self.withhold_modal.show(ctx);
    }
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160.0, 740.0])
            .with_title("DsDk 银行 TCP 报文调试客户端 (4.x 12-24)"),
        ..Default::default()
    };
    eframe::run_native(
        "DsDk 银行 TCP 报文调试客户端",
        options,
        Box::new(|cc| Ok(Box::new(DsdkClientApp::new(cc)))),
    )
}
