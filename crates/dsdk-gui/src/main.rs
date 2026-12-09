//! 银行 TCP (DsDk) 报文调试 PC 客户端（Rust GPUI 原生版入口）

mod actions;
mod state;
mod view;
mod widgets;

use gpui::*;
use state::DsdkApp;

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1160.0), px(760.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("DsDk 银行 TCP 报文调试客户端 (4.x 12-24)".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(DsdkApp::new),
        )
        .expect("failed to open GPUI window");
        cx.activate(true);
    });
}
