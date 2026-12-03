//! 帮助菜单：语言切换、文档、源码和关于。

use eframe::egui::{Rect, Ui};

use crate::config::pointer::NavAction;
use crate::i18n::{self, Language};
use crate::ui::theme;

use super::widgets::{RowKind, main_panel, menu_row, option_row, popup_panel, row_rect};
use super::{MenuAction, MenuState, OPTION_INSET, ROW_INSET, Submenu};

pub(super) fn draw_help(
    ui: &mut Ui,
    state: &mut MenuState,
    panels: &mut Vec<Rect>,
    language: Language,
) -> Option<MenuAction> {
    let text = i18n::strings(language);
    let panel = main_panel(ui, panels, NavAction::ALL.len() + 1);

    // 语言行固定放在最上面，和下面的文档/源码/关于分开。
    let language_rect = row_rect(panel, 0, ROW_INSET);
    let response = menu_row(
        ui,
        language_rect,
        text.language,
        RowKind::Group,
        true,
        ("language", 0),
    );
    theme::list_separator(ui.painter(), language_rect);
    if response.clicked() {
        state.toggle_submenu(Submenu::Language);
    }

    for (index, command) in NavAction::ALL.into_iter().enumerate() {
        let rect = row_rect(panel, index + 1, ROW_INSET);
        let response = menu_row(
            ui,
            rect,
            i18n::nav_action_label(language, command),
            RowKind::Action,
            true,
            ("help", index),
        );
        if index + 1 < NavAction::ALL.len() {
            theme::list_separator(ui.painter(), rect);
        }
        if response.clicked() {
            return Some(MenuAction::Command(command));
        }
    }

    if state.submenu == Some(Submenu::Language) {
        return draw_language_panel(ui, panels, language_rect, language);
    }
    None
}

fn draw_language_panel(
    ui: &mut Ui,
    panels: &mut Vec<Rect>,
    anchor: Rect,
    language: Language,
) -> Option<MenuAction> {
    let panel = popup_panel(ui, panels, anchor, Language::ALL.len());

    for (index, option) in Language::ALL.iter().enumerate() {
        let rect = row_rect(panel, index, OPTION_INSET);
        let response = option_row(
            ui,
            rect,
            option.native_name(),
            *option == language,
            true,
            ("language-option", index),
        );
        if response.clicked() {
            return Some(MenuAction::Language(*option));
        }
    }
    None
}
