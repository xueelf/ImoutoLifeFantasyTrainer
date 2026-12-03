//! 菜单行、选项行和面板的共用绘制组件。

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use crate::config::pointer::{FieldId, MenuValues};
use crate::i18n::{self, Language};
use crate::ui::theme;

use super::{
    BODY_BOTTOM, LABEL_VALUE_GAP, MENU_GAP, MENU_ROW_HEIGHT, MENU_WIDTH, MENU_X, MENU_Y,
    OPTION_FONT_SIZE, OPTION_LABEL_X, OPTION_RADIO_X, ROW_TEXT_INSET,
};

pub(super) enum RowKind {
    Group,
    Prompt(String),
    Check(bool),
    Action,
}

pub(super) fn row_rect(panel: Rect, index: usize, inset: f32) -> Rect {
    Rect::from_min_size(
        egui::pos2(
            panel.left() + inset,
            panel.top() + index as f32 * MENU_ROW_HEIGHT,
        ),
        Vec2::new(panel.width() - 2.0 * inset, MENU_ROW_HEIGHT),
    )
}

pub(super) fn menu_row(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    kind: RowKind,
    enabled: bool,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> egui::Response {
    // 禁用行只保留 hover，避免误触。
    let response = ui.interact(
        rect,
        ui.scope_id().with(("menu-row", id)),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let color = if enabled { theme::INK } else { theme::MUTED };
    let mut label_x = rect.left() + ROW_TEXT_INSET;
    if let RowKind::Check(checked) = kind {
        let box_rect = Rect::from_min_size(
            egui::pos2(rect.left() + ROW_TEXT_INSET, rect.center().y - 8.0),
            Vec2::splat(16.0),
        );
        ui.painter().rect(
            box_rect,
            CornerRadius::from(2.0),
            if checked { theme::INK } else { Color32::WHITE },
            Stroke::new(1.5, theme::INK),
            StrokeKind::Inside,
        );
        if checked {
            ui.painter().line_segment(
                [
                    egui::pos2(box_rect.left() + 2.0, box_rect.center().y),
                    egui::pos2(box_rect.left() + 4.5, box_rect.bottom() - 2.5),
                ],
                Stroke::new(1.2, theme::PAPER),
            );
            ui.painter().line_segment(
                [
                    egui::pos2(box_rect.left() + 4.5, box_rect.bottom() - 2.5),
                    egui::pos2(box_rect.right() - 2.0, box_rect.top() + 2.5),
                ],
                Stroke::new(1.2, theme::PAPER),
            );
        }
        label_x += 22.0;
    }
    let label_rect = ui.painter().text(
        egui::pos2(label_x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::font(14.0),
        color,
    );

    match kind {
        RowKind::Prompt(value) => {
            let galley = ui.painter().layout_no_wrap(value, theme::font(14.0), color);
            let x = (label_rect.right() + LABEL_VALUE_GAP)
                .min(rect.right() - ROW_TEXT_INSET - galley.size().x);
            let pos = egui::pos2(x, rect.center().y - galley.size().y * 0.5);
            ui.painter().galley(pos, galley, color);
        }
        RowKind::Group => {
            ui.painter().text(
                egui::pos2(rect.right() - ROW_TEXT_INSET, rect.center().y),
                Align2::RIGHT_CENTER,
                "›",
                theme::mono(12.0),
                theme::MUTED,
            );
        }
        RowKind::Action => {
            ui.painter().text(
                egui::pos2(rect.right() - ROW_TEXT_INSET, rect.center().y),
                Align2::RIGHT_CENTER,
                "↗",
                theme::mono(12.0),
                theme::MUTED,
            );
        }
        RowKind::Check(_) => {}
    }

    if enabled && response.hovered() {
        theme::screentone(ui.painter(), rect);
    }
    response.on_hover_cursor(if enabled {
        egui::CursorIcon::PointingHand
    } else {
        egui::CursorIcon::Default
    })
}

pub(crate) fn option_row(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    selected: bool,
    enabled: bool,
    id: impl std::hash::Hash + std::fmt::Debug,
) -> egui::Response {
    let response = ui.interact(
        rect,
        ui.scope_id().with(("menu-option", id)),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let color = if enabled { theme::INK } else { theme::MUTED };
    let center = egui::pos2(rect.left() + OPTION_RADIO_X, rect.center().y);
    ui.painter()
        .circle_stroke(center, 5.5, Stroke::new(1.1, color));
    if selected {
        ui.painter().circle_filled(center, 4.0, color);
    }
    ui.painter().text(
        egui::pos2(rect.left() + OPTION_LABEL_X, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::font(OPTION_FONT_SIZE),
        color,
    );
    if response.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::screentone(ui.painter(), rect);
    }
    response
}

pub(crate) fn panel_height(rows: usize) -> f32 {
    rows as f32 * MENU_ROW_HEIGHT
}

pub(crate) fn panel_shell_plain(ui: &mut Ui, panels: &mut Vec<Rect>, rect: Rect) -> Rect {
    theme::panel(ui.painter(), rect, 12.0, Vec2::new(4.0, 4.0));
    panels.push(rect);
    rect
}

pub(crate) fn main_panel(ui: &mut Ui, panels: &mut Vec<Rect>, rows: usize) -> Rect {
    let rect = Rect::from_min_size(
        egui::pos2(MENU_X, MENU_Y),
        Vec2::new(MENU_WIDTH, panel_height(rows)),
    );
    panel_shell_plain(ui, panels, rect)
}

pub(crate) fn popup_panel(ui: &mut Ui, panels: &mut Vec<Rect>, anchor: Rect, rows: usize) -> Rect {
    let height = panel_height(rows);
    // 下拉面板贴在右侧，并按底部剩余空间向上收，避免超出内容区。
    let max_y = BODY_BOTTOM - height - 2.0;
    let y = (anchor.top() - 10.0).clamp(MENU_Y, max_y.max(MENU_Y));
    let x = panels[0].right() + MENU_GAP;
    let rect = Rect::from_min_size(egui::pos2(x, y), Vec2::new(MENU_WIDTH, height));
    panel_shell_plain(ui, panels, rect)
}

pub(crate) fn draw_inline_value(
    ui: &Ui,
    x: f32,
    y: f32,
    label: &str,
    value: &str,
    value_color: Color32,
) {
    let label_rect = ui.painter().text(
        egui::pos2(x, y),
        Align2::LEFT_CENTER,
        label,
        theme::font(12.0),
        theme::MUTED,
    );
    ui.painter().text(
        egui::pos2(label_rect.right() + LABEL_VALUE_GAP, y),
        Align2::LEFT_CENTER,
        value,
        theme::font(14.0),
        value_color,
    );
}

pub(crate) fn draw_section_title(ui: &mut Ui, panel: Rect, y: f32, title: &str, meta: &str) {
    ui.painter().text(
        egui::pos2(panel.left() + 16.0, y + 4.0),
        Align2::LEFT_CENTER,
        title,
        theme::font(14.0),
        theme::INK,
    );
    ui.painter().text(
        egui::pos2(panel.right() - 10.0, y + 4.0),
        Align2::RIGHT_CENTER,
        meta,
        theme::mono(10.0),
        theme::MUTED,
    );
    ui.painter().line_segment(
        [
            egui::pos2(panel.left() + 16.0, y + 14.0),
            egui::pos2(panel.right() - 10.0, y + 14.0),
        ],
        Stroke::new(1.0, theme::LINE),
    );
}

pub(crate) fn dotted_underline(ui: &Ui, x0: f32, x1: f32, y: f32) {
    let mut x = x0;
    while x < x1 {
        let end = (x + 4.0).min(x1);
        ui.painter().line_segment(
            [egui::pos2(x, y), egui::pos2(end, y)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(27, 27, 27, 80)),
        );
        x += 6.0;
    }
}

pub(crate) fn field_value(language: Language, field: FieldId, values: &MenuValues) -> String {
    let value = values.get(field);
    i18n::option_label(language, field, value)
        .map(str::to_owned)
        .unwrap_or_else(|| field.format_value(value))
}
