//! 主窗口布局拼装：顶部连接栏 + 左侧组包面板 + 右侧回包解析面板

use crate::state::{DsdkApp, SendState};
use gpui::*;

impl Render for DsdkApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preview = self.build_current_packet();
        let send_state = self.send_state.lock().unwrap().clone();
        let is_sending = matches!(send_state, SendState::Sending);

        div()
            .id("root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0d1117))
            .text_color(rgb(0xe6edf3))
            .child(self.render_top_bar(cx))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .overflow_hidden()
                    .child(
                        div()
                            .id("left-panel")
                            .w(px(470.0))
                            .h_full()
                            .p_4()
                            .border_r_1()
                            .border_color(rgb(0x30363d))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .overflow_y_scroll()
                            .child(self.render_bank_bus_selectors(cx))
                            .child(self.render_header_and_biz_form(cx))
                            .child(self.render_preview_and_actions(&preview, is_sending, cx)),
                    )
                    .child(self.render_response_panel(send_state, cx)),
            )
    }
}
