//! 应用状态定义与报文构建辅助方法

use dsdk_core::{
    BANK_PRESETS, BankPreset, BuildRequest, BuiltPacket, BusCode, ParsedResponse, Separator,
    build_packet, generate_bank_lsh, today_trade_date,
};
use gpui::{Context, FocusHandle};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// 当前聚焦的输入框标识
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveField {
    Host,
    Port,
    Timeout,
    BankLsh,
    TradeDate,
    AccountType,
    Biz(String),
}

/// 后台发送结果状态
#[derive(Debug, Clone)]
pub enum SendState {
    Idle,
    Sending,
    Done(Result<Box<ParsedResponse>, String>),
}

/// 主应用视图状态
pub struct DsdkApp {
    pub focus_handle: FocusHandle,
    pub active_field: Option<ActiveField>,
    pub host: String,
    pub port: String,
    pub timeout_sec: String,
    pub separator: Separator,
    pub bank_idx: usize,
    pub bus_code: BusCode,
    pub bank_dropdown_open: bool,
    pub bus_dropdown_open: bool,
    pub bank_lsh: String,
    pub trade_date: String,
    pub account_type: String,
    pub biz_values: HashMap<String, String>,
    pub confirm_write_pending: bool,
    pub send_state: Arc<Mutex<SendState>>,
    pub last_packet: Option<BuiltPacket>,
    pub status_toast: Option<String>,
}

impl DsdkApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut app = Self {
            focus_handle: cx.focus_handle(),
            active_field: Some(ActiveField::Biz("clientCode".into())),
            host: "127.0.0.1".into(),
            port: "18808".into(),
            timeout_sec: "30".into(),
            separator: Separator::Pipe,
            bank_idx: 3, // 默认 009 农商银行
            bus_code: BusCode::ChargeQuery,
            bank_dropdown_open: false,
            bus_dropdown_open: false,
            bank_lsh: generate_bank_lsh(),
            trade_date: today_trade_date(),
            account_type: "XJ".into(),
            biz_values: HashMap::new(),
            confirm_write_pending: false,
            send_state: Arc::new(Mutex::new(SendState::Idle)),
            last_packet: None,
            status_toast: None,
        };
        app.reset_biz_defaults();
        app.biz_values.insert("clientCode".into(), "1003389".into());
        app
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

    pub fn current_bank(&self) -> &'static BankPreset {
        &BANK_PRESETS[self.bank_idx]
    }

    pub fn build_current_packet(&self) -> Result<BuiltPacket, String> {
        let req = BuildRequest {
            bus_code: self.bus_code,
            bank_code: self.current_bank().code.to_string(),
            bank_lsh: self.bank_lsh.clone(),
            trade_date: self.trade_date.clone(),
            separator: self.separator,
            account_type: self.account_type.clone(),
            fields: self.biz_values.clone(),
        };
        build_packet(&req).map_err(|e| e.to_string())
    }
}
