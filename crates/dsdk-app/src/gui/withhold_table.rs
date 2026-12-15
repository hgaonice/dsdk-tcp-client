//! 批量代扣送盘表格：固定表头（垂直滚动不消失）+ 水平同步滚动 + 分页与关键字搜索

use dsdk_core::{RETURN_STATUS_PRESETS, SEND_COLUMNS, WithholdDocument, return_status_label};
use eframe::egui;

const PAGE_SIZE: usize = 100;
const ROW_H: f32 = 24.0;
const COL_NO_W: f32 = 46.0;
const COL_DATA_W: [f32; 10] = [110.0, 90.0, 62.0, 82.0, 82.0, 70.0, 160.0, 175.0, 145.0, 160.0];
const COL_ST_W: f32 = 175.0;

fn add_cell(ui: &mut egui::Ui, width: f32, text: impl Into<egui::WidgetText>) {
    ui.add_sized(
        [width, ROW_H],
        egui::Label::new(text).truncate().halign(egui::Align::LEFT),
    );
}

pub fn render_paginated_table(
    ui: &mut egui::Ui,
    doc: &mut WithholdDocument,
    filter_query: &mut String,
    page: &mut usize,
) {
    let kw = filter_query.trim().to_lowercase();
    let matched: Vec<usize> = doc
        .rows
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            kw.is_empty()
                || r.client_code.to_lowercase().contains(&kw)
                || r.account_name.to_lowercase().contains(&kw)
                || r.fee_id.to_lowercase().contains(&kw)
        })
        .map(|(i, _)| i)
        .collect();

    let total_matched = matched.len();
    let total_pages = total_matched.div_ceil(PAGE_SIZE).max(1);
    if *page >= total_pages {
        *page = total_pages - 1;
    }

    ui.horizontal_wrapped(|ui| {
        ui.label("搜索(户号/户名/流水号):");
        if ui.add(egui::TextEdit::singleline(filter_query).desired_width(180.0)).changed() {
            *page = 0;
        }
        if !filter_query.is_empty() && ui.button("清空").clicked() {
            filter_query.clear();
            *page = 0;
        }
        ui.separator();
        ui.label(format!(
            "匹配 {} 条 | 第 {}/{} 页（每页 {} 条）",
            total_matched,
            *page + 1,
            total_pages,
            PAGE_SIZE
        ));
        if ui.add_enabled(*page > 0, egui::Button::new("上一页")).clicked() {
            *page -= 1;
        }
        if ui.add_enabled(*page + 1 < total_pages, egui::Button::new("下一页")).clicked() {
            *page += 1;
        }
    });
    ui.add_space(4.0);

    let start = *page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(total_matched);
    let page_slice = &matched[start..end];

    // 按当前亮/暗色主题自适应表头与斑马纹配色，确保高对比度清晰可读
    let is_dark = ui.visuals().dark_mode;
    let header_bg = if is_dark {
        egui::Color32::from_rgb(45, 55, 72)
    } else {
        egui::Color32::from_rgb(226, 232, 240)
    };
    let header_fg = ui.visuals().strong_text_color();
    let header_stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    let stripe_bg = ui.visuals().faint_bg_color;

    // 外层水平滚动包裹「固定表头 + 内层垂直滚动数据区」，保证垂直滚动时表头始终固定在顶部
    egui::ScrollArea::horizontal().auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new()
            .fill(header_bg)
            .stroke(header_stroke)
            .inner_margin(egui::Margin::symmetric(6, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    add_cell(ui, COL_NO_W, egui::RichText::new("#").strong().color(header_fg));
                    for (col, &w) in SEND_COLUMNS.iter().zip(COL_DATA_W.iter()) {
                        add_cell(ui, w, egui::RichText::new(*col).strong().color(header_fg));
                    }
                    add_cell(ui, COL_ST_W, egui::RichText::new("回盘状态").strong().color(header_fg));
                });
            });
        ui.add_space(2.0);

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for (pos, &idx) in page_slice.iter().enumerate() {
                let row = &mut doc.rows[idx];
                let bg = if pos.is_multiple_of(2) {
                    egui::Color32::TRANSPARENT
                } else {
                    stripe_bg
                };
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(6, 2))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            add_cell(ui, COL_NO_W, row.row_no.to_string());
                            for (cell, &w) in row.cells().iter().zip(COL_DATA_W.iter()) {
                                add_cell(ui, w, *cell);
                            }
                            let cur_label = format!(
                                "{} - {}",
                                row.status_code,
                                return_status_label(&row.status_code)
                            );
                            egui::ComboBox::from_id_salt(("wh_row_st", row.row_no))
                                .width(COL_ST_W)
                                .selected_text(cur_label)
                                .show_ui(ui, |ui| {
                                    for s in RETURN_STATUS_PRESETS {
                                        ui.selectable_value(
                                            &mut row.status_code,
                                            s.code.to_string(),
                                            format!("{} - {}", s.code, s.label),
                                        );
                                    }
                                });
                        });
                    });
            }
        });
    });
}
