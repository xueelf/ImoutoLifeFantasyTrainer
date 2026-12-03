//! 道具菜单：一级分组和二级编辑面板。

use eframe::egui::{Rect, Ui};

use crate::config::pointer::{ItemGroup, MenuValues};
use crate::i18n::{self, Language};
use crate::ui::theme;

use super::widgets::{RowKind, field_value, main_panel, menu_row, popup_panel, row_rect};
use super::{MenuAction, MenuState, ROW_INSET, Submenu};

pub(super) fn draw_items(
    ui: &mut Ui,
    values: &MenuValues,
    state: &mut MenuState,
    panels: &mut Vec<Rect>,
    language: Language,
) -> Option<MenuAction> {
    let panel = main_panel(ui, panels, ItemGroup::ALL.len());

    let mut selected = None;
    for (index, group) in ItemGroup::ALL.into_iter().enumerate() {
        let rect = row_rect(panel, index, ROW_INSET);
        let response = menu_row(
            ui,
            rect,
            i18n::item_group_label(language, group),
            RowKind::Group,
            true,
            ("item-group", index),
        );
        if index + 1 < ItemGroup::ALL.len() {
            theme::list_separator(ui.painter(), rect);
        }
        if response.clicked() {
            state.toggle_submenu(Submenu::Items(group));
        }
        if state.submenu == Some(Submenu::Items(group)) {
            selected = Some((group, rect));
        }
    }

    if let Some((group, anchor)) = selected {
        let fields = group.fields();
        let sub = popup_panel(ui, panels, anchor, fields.len());

        for (index, &field) in fields.iter().enumerate() {
            let rect = row_rect(sub, index, ROW_INSET);
            let current = values.get(field);
            let (kind, action) = if field.is_check() {
                (
                    RowKind::Check(current > 0),
                    MenuAction::Check {
                        field,
                        checked: current <= 0,
                    },
                )
            } else {
                (
                    RowKind::Prompt(field_value(language, field, values)),
                    MenuAction::Prompt(field),
                )
            };
            let enabled = !field.is_read_only();
            let response = menu_row(
                ui,
                rect,
                i18n::field_label(language, field),
                kind,
                enabled,
                field,
            );
            if index + 1 < fields.len() {
                theme::list_separator(ui.painter(), rect);
            }
            if response.clicked() && enabled {
                return Some(action);
            }
        }
    }

    None
}
