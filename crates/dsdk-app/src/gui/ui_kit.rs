//! 统一视觉规范：深色/浅色配色、全局 egui 样式与通用控件（卡片、徽章、按钮、分段控件）

use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Margin, Response, RichText, Stroke, Ui, Vec2,
};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_fg: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub info: Color32,
    pub info_soft: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: Color32::from_rgb(8, 13, 19),
            panel: Color32::from_rgb(14, 22, 31),
            surface: Color32::from_rgb(19, 30, 42),
            surface_alt: Color32::from_rgb(26, 40, 55),
            surface_hover: Color32::from_rgb(34, 52, 71),
            border: Color32::from_rgb(31, 46, 62),
            border_strong: Color32::from_rgb(46, 64, 83),
            text: Color32::from_rgb(233, 239, 246),
            text_muted: Color32::from_rgb(168, 184, 201),
            text_faint: Color32::from_rgb(125, 145, 166),
            accent: Color32::from_rgb(53, 214, 193),
            accent_soft: Color32::from_rgba_unmultiplied(53, 214, 193, 26),
            accent_fg: Color32::from_rgb(3, 33, 31),
            success: Color32::from_rgb(69, 214, 155),
            success_soft: Color32::from_rgba_unmultiplied(69, 214, 155, 26),
            warning: Color32::from_rgb(243, 181, 74),
            warning_soft: Color32::from_rgba_unmultiplied(243, 181, 74, 26),
            danger: Color32::from_rgb(255, 123, 123),
            danger_soft: Color32::from_rgba_unmultiplied(255, 123, 123, 24),
            info: Color32::from_rgb(111, 179, 255),
            info_soft: Color32::from_rgba_unmultiplied(111, 179, 255, 26),
        }
    } else {
        Palette {
            bg: Color32::from_rgb(238, 242, 246),
            panel: Color32::from_rgb(255, 255, 255),
            surface: Color32::from_rgb(255, 255, 255),
            surface_alt: Color32::from_rgb(245, 248, 250),
            surface_hover: Color32::from_rgb(233, 239, 244),
            border: Color32::from_rgb(216, 225, 233),
            border_strong: Color32::from_rgb(188, 201, 213),
            text: Color32::from_rgb(14, 26, 36),
            text_muted: Color32::from_rgb(69, 88, 107),
            text_faint: Color32::from_rgb(94, 114, 134),
            accent: Color32::from_rgb(15, 118, 110),
            accent_soft: Color32::from_rgba_unmultiplied(15, 118, 110, 20),
            accent_fg: Color32::from_rgb(255, 255, 255),
            success: Color32::from_rgb(11, 122, 85),
            success_soft: Color32::from_rgba_unmultiplied(11, 122, 85, 20),
            warning: Color32::from_rgb(138, 86, 0),
            warning_soft: Color32::from_rgba_unmultiplied(180, 83, 9, 20),
            danger: Color32::from_rgb(180, 35, 42),
            danger_soft: Color32::from_rgba_unmultiplied(190, 47, 53, 18),
            info: Color32::from_rgb(29, 95, 209),
            info_soft: Color32::from_rgba_unmultiplied(29, 95, 209, 20),
        }
    }
}

pub fn pal(ui: &Ui) -> Palette {
    palette(ui.visuals().dark_mode)
}

pub fn apply_app_style(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.spacing.interact_size = Vec2::new(36.0, 30.0);
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating = true;
    style.spacing.menu_margin = Margin::same(6);
    style.spacing.window_margin = Margin::same(0);
    style.visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let v = &mut style.visuals;
    v.panel_fill = p.bg;
    v.window_fill = p.panel;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = p.surface_alt;
    v.faint_bg_color = p.surface_alt;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 110 } else { 45 }),
    };

    let set = |w: &mut egui::style::WidgetVisuals,
               bg: Color32,
               weak: Color32,
               border: Color32,
               fg: Color32| {
        w.bg_fill = bg;
        w.weak_bg_fill = weak;
        w.bg_stroke = Stroke::new(1.0_f32, border);
        w.fg_stroke = Stroke::new(1.0_f32, fg);
        w.corner_radius = CornerRadius::same(8);
        w.expansion = 0.0;
    };
    set(
        &mut v.widgets.noninteractive,
        p.surface,
        p.surface,
        p.border,
        p.text,
    );
    set(
        &mut v.widgets.inactive,
        p.surface_alt,
        p.surface_alt,
        p.border,
        p.text,
    );
    set(
        &mut v.widgets.hovered,
        p.surface_hover,
        p.surface_hover,
        p.border_strong,
        p.text,
    );
    set(
        &mut v.widgets.active,
        p.accent_soft,
        p.accent_soft,
        p.accent,
        p.text,
    );
    set(
        &mut v.widgets.open,
        p.surface_hover,
        p.surface_hover,
        p.border_strong,
        p.text,
    );
    ctx.set_style(style);
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let p = pal(ui);
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
        .show(ui, add)
}

pub fn card_tinted<R>(
    ui: &mut Ui,
    fill: Color32,
    border: Color32,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
        .show(ui, add)
}

pub fn section_title(ui: &mut Ui, title: &str, hint: Option<&str>) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(3.0, 14.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(2), p.accent);
        ui.label(RichText::new(title).size(14.0).strong().color(p.text));
        if let Some(h) = hint {
            ui.label(RichText::new(h).size(11.5).color(p.text_faint));
        }
    });
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).strong().color(fg));
        })
        .response
}

pub fn chip(ui: &mut Ui, text: &str) -> Response {
    let p = pal(ui);
    Frame::new()
        .fill(p.surface_alt)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(p.text_muted));
        })
        .response
}

fn button_with(
    ui: &mut Ui,
    text: &str,
    fill: Color32,
    fg: Color32,
    stroke: Stroke,
    min_size: Vec2,
) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(13.0).strong().color(fg))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(8))
            .min_size(min_size),
    )
}

pub fn primary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let p = pal(ui);
    let min = Vec2::new(0.0, 34.0);
    if enabled {
        button_with(ui, text, p.accent, p.accent_fg, Stroke::NONE, min)
    } else {
        ui.add_enabled(
            false,
            egui::Button::new(RichText::new(text).size(13.0).strong().color(p.text_faint))
                .fill(p.surface_alt)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(8))
                .min_size(min),
        )
    }
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    let p = pal(ui);
    button_with(
        ui,
        text,
        p.surface_alt,
        p.text,
        Stroke::new(1.0_f32, p.border),
        Vec2::new(0.0, 30.0),
    )
}

pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    let p = pal(ui);
    button_with(
        ui,
        text,
        Color32::TRANSPARENT,
        p.text_muted,
        Stroke::NONE,
        Vec2::new(0.0, 28.0),
    )
}

pub fn field_label(ui: &mut Ui, label: &str, required: bool) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if required {
            ui.label(RichText::new("*").size(12.5).color(p.danger).strong());
        }
        ui.label(RichText::new(label).size(12.5).color(p.text_muted));
        if !required {
            ui.label(RichText::new("选填").size(10.5).color(p.text_faint));
        }
    });
}

pub fn section_legend(ui: &mut Ui) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(RichText::new("*").color(p.danger).strong());
        ui.label(RichText::new("必填").size(11.5).color(p.text_muted));
        ui.add_space(4.0);
        ui.label(RichText::new("其余选填").size(11.5).color(p.text_faint));
    });
}

pub fn status_dot(ui: &mut Ui, color: Color32, label: &str) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        ui.label(RichText::new(label).size(11.5).color(p.text_muted));
    });
}

/// 单行输入框（统一样式由全局 visuals 控制）
pub fn text_edit<'a>(value: &'a mut String, hint: &str, width: f32) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(value)
        .hint_text(RichText::new(hint).color(Color32::from_rgb(120, 134, 152)))
        .desired_width(width)
        .margin(Margin::symmetric(9, 6))
        .vertical_align(Align::Center)
}
