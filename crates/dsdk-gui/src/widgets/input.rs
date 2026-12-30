//! 通用单行文本输入框组件

use crate::state::{ActiveField, DsdkApp};
use gpui::*;

impl DsdkApp {
    pub fn render_input(
        &self,
        id: &'static str,
        field: ActiveField,
        value: &str,
        placeholder: &str,
        width_px: Option<f32>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_active = self.active_field.as_ref() == Some(&field);
        let is_placeholder = value.is_empty();
        let display = if is_placeholder {
            placeholder.to_string()
        } else {
            value.to_string()
        };

        let mut el = div()
            .id(id)
            .px_2()
            .py_1()
            .h(px(30.0))
            .flex()
            .items_center()
            .rounded_md()
            .bg(rgb(0x161b22))
            .border_1()
            .border_color(if is_active {
                rgb(0x58a6ff)
            } else {
                rgb(0x30363d)
            })
            .text_sm()
            .text_color(if is_placeholder {
                rgb(0x6e7681)
            } else {
                rgb(0xe6edf3)
            })
            .cursor_text()
            .overflow_hidden()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.active_field = Some(field.clone());
                this.bank_dropdown_open = false;
                this.bus_dropdown_open = false;
                window.focus(&this.focus_handle);
                cx.notify();
            }))
            .child(if is_active {
                format!("{}|", value)
            } else {
                display
            });

        if let Some(w) = width_px {
            el = el.w(px(w));
        } else {
            el = el.flex_1();
        }
        el
    }
}
