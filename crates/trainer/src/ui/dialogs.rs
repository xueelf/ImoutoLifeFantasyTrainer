//! 输入、关于、错误和超时弹窗。

use eframe::egui::{
    self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
};

use crate::config;
use crate::config::pointer::FieldId;
use crate::i18n::{self, Language};
use crate::services::updates::UpdateStatus;
use crate::services::win32;
use crate::ui::theme;

pub struct PromptState {
    pub field: FieldId,
    value: String,
    error: Option<String>,
    focus_on_open: bool,
}

impl PromptState {
    pub fn new(field: FieldId, current: i32) -> Self {
        Self {
            field,
            value: current.to_string(),
            error: None,
            focus_on_open: true,
        }
    }

    fn parse(&self, language: Language) -> Result<i32, String> {
        let text = i18n::strings(language);
        let value = self
            .value
            .trim()
            .parse()
            .map_err(|_| text.integer_error.to_owned())?;
        let (min, max) = self.field.bounds();
        if (min..=max).contains(&value) {
            Ok(value)
        } else {
            Err(text
                .value_out_of_range
                .replacen("{}", &min.to_string(), 1)
                .replacen("{}", &max.to_string(), 1))
        }
    }
}

pub enum PromptResult {
    None,
    Submit(i32),
    Cancel,
}

pub fn draw_prompt(
    ui: &mut Ui,
    state: &mut PromptState,
    current: i32,
    language: Language,
) -> PromptResult {
    let text = i18n::strings(language);
    draw_scrim(ui, "prompt-scrim");
    let card = Rect::from_min_size(Pos2::new(100.0, 124.0), Vec2::new(360.0, 190.0));
    draw_card(ui, card);
    let caption = i18n::field_label(language, state.field);
    let close = draw_title(
        ui,
        card,
        &text.edit_title.replace("{}", caption),
        "prompt-close",
    );
    ui.painter().text(
        Pos2::new(card.left() + 18.0, card.top() + 48.0),
        Align2::LEFT_TOP,
        text.new_value,
        theme::font(12.0),
        theme::INK,
    );

    let field = Rect::from_min_size(
        Pos2::new(card.left() + 18.0, card.top() + 66.0),
        Vec2::new(card.width() - 36.0, 36.0),
    );
    ui.painter().rect(
        field,
        egui::CornerRadius::from(4.0),
        Color32::WHITE,
        Stroke::new(1.5, theme::INK),
        StrokeKind::Inside,
    );
    let response = ui.put(
        field.shrink2(Vec2::new(6.0, 2.0)),
        egui::TextEdit::singleline(&mut state.value)
            .font(theme::mono(16.0))
            .text_color(theme::INK)
            .frame(egui::Frame::NONE)
            .align(Align2::LEFT_CENTER)
            .desired_width(f32::INFINITY),
    );
    if state.focus_on_open {
        response.request_focus();
        state.focus_on_open = false;
    }
    if response.changed() {
        state.error = None;
    }

    ui.painter().text(
        Pos2::new(card.left() + 18.0, card.top() + 112.0),
        Align2::LEFT_TOP,
        text.current_value.replace("{}", &current.to_string()),
        theme::font(10.0),
        theme::MUTED,
    );
    ui.painter().text(
        Pos2::new(card.right() - 18.0, card.top() + 112.0),
        Align2::RIGHT_TOP,
        state.error.as_deref().unwrap_or(text.integer_hint),
        theme::font(10.0),
        if state.error.is_some() {
            theme::INK
        } else {
            theme::MUTED
        },
    );

    let cancel = theme::button(
        ui,
        Rect::from_min_size(
            Pos2::new(card.right() - 182.0, card.top() + 142.0),
            Vec2::new(76.0, 30.0),
        ),
        text.cancel,
        false,
        ui.scope_id().with("prompt-cancel"),
    );
    let submit = theme::button(
        ui,
        Rect::from_min_size(
            Pos2::new(card.right() - 94.0, card.top() + 142.0),
            Vec2::new(76.0, 30.0),
        ),
        text.ok,
        true,
        ui.scope_id().with("prompt-submit"),
    );

    let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
    let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
    if cancel.clicked() || escape || close {
        return PromptResult::Cancel;
    }
    if submit.clicked() || (enter && !response.has_focus()) {
        match state.parse(language) {
            Ok(value) => return PromptResult::Submit(value),
            Err(message) => {
                state.error = Some(message);
                response.request_focus();
            }
        }
    }

    PromptResult::None
}

#[derive(Debug, PartialEq, Eq)]
pub enum AboutAction {
    None,
    Close,
    Check,
    OpenRelease,
}

pub fn draw_about(
    ui: &mut Ui,
    icon: Option<&TextureHandle>,
    language: Language,
    status: &UpdateStatus,
) -> AboutAction {
    let text = i18n::strings(language);
    draw_scrim(ui, "about-scrim");
    let card = Rect::from_min_size(Pos2::new(70.0, 26.0), Vec2::new(420.0, 388.0));
    draw_card(ui, card);
    let close = draw_title(ui, card, text.about, "about-close");

    let icon_rect = Rect::from_min_size(
        Pos2::new(card.left() + 18.0, card.top() + 48.0),
        Vec2::splat(36.0),
    );
    if let Some(icon) = icon {
        ui.put(
            icon_rect,
            egui::Image::new(icon).fit_to_exact_size(Vec2::splat(36.0)),
        );
    } else {
        ui.painter().rect(
            icon_rect,
            egui::CornerRadius::from(4.0),
            Color32::WHITE,
            Stroke::new(1.0, theme::INK),
            StrokeKind::Inside,
        );
    }
    ui.painter().text(
        Pos2::new(icon_rect.right() + 10.0, icon_rect.top() + 2.0),
        Align2::LEFT_TOP,
        text.title,
        theme::font(14.0),
        theme::INK,
    );
    ui.painter().text(
        Pos2::new(icon_rect.right() + 12.0, icon_rect.top() + 20.0),
        Align2::LEFT_TOP,
        format!("{} · {}", text.about_powered, text.license),
        theme::font(10.0),
        theme::MUTED,
    );

    let update_row = Rect::from_min_max(
        Pos2::new(card.left() + 18.0, card.top() + 92.0),
        Pos2::new(card.right() - 18.0, card.top() + 116.0),
    );
    let update_action = draw_update_row(ui, update_row, text, status);

    ui.painter().text(
        Pos2::new(card.left() + 18.0, card.top() + 124.0),
        Align2::LEFT_TOP,
        text.tech_stack,
        theme::font(10.0),
        theme::MUTED,
    );

    let list_rect = Rect::from_min_max(
        Pos2::new(card.left() + 18.0, card.top() + 140.0),
        Pos2::new(card.right() - 18.0, card.top() + 308.0),
    );
    ui.painter().rect_stroke(
        list_rect,
        egui::CornerRadius::from(0.0),
        Stroke::new(1.0, theme::LINE),
        StrokeKind::Inside,
    );
    let list_inner = list_rect.shrink(6.0);
    // 技术栈列表可滚动，点击任意一行用系统浏览器打开项目主页。
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(list_inner)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt("about-tech-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for item in config::TECH_STACK {
                        let (rect, response) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 26.0),
                            Sense::CLICK,
                        );
                        if response.hovered() {
                            ui.painter().rect_filled(rect, 0.0, theme::SCREEN_TONE);
                        }
                        let font = theme::font(10.0);
                        ui.painter().text(
                            Pos2::new(rect.left() + 2.0, rect.top() + 2.0),
                            Align2::LEFT_TOP,
                            item.name,
                            font.clone(),
                            theme::INK,
                        );
                        ui.painter().text(
                            Pos2::new(rect.right() - 2.0, rect.top() + 2.0),
                            Align2::RIGHT_TOP,
                            item.license,
                            font.clone(),
                            theme::MUTED,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 2.0, rect.top() + 14.0),
                            Align2::LEFT_TOP,
                            item.copyright,
                            font.clone(),
                            theme::MUTED,
                        );
                        if response.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if response.clicked() {
                            win32::open_url(item.url);
                        }
                    }
                });
        },
    );

    ui.painter().text(
        Pos2::new(card.left() + 18.0, card.top() + 320.0),
        Align2::LEFT_TOP,
        text.copyright,
        theme::font(10.0),
        theme::MUTED,
    );

    let button = theme::button(
        ui,
        Rect::from_min_size(
            Pos2::new(card.right() - 94.0, card.top() + 340.0),
            Vec2::new(76.0, 30.0),
        ),
        text.close,
        true,
        ui.scope_id().with("about-confirm"),
    );
    let dismiss = ui
        .input(|input| input.key_pressed(egui::Key::Escape) || input.key_pressed(egui::Key::Enter));
    if close || button.clicked() || dismiss {
        AboutAction::Close
    } else {
        update_action
    }
}

fn draw_update_row(
    ui: &mut Ui,
    row: Rect,
    text: &i18n::Strings,
    status: &UpdateStatus,
) -> AboutAction {
    let check = Some((text.check_updates, AboutAction::Check));
    let (message, button) = match status {
        UpdateStatus::Idle => (String::new(), check),
        UpdateStatus::Checking => (text.checking_updates.to_owned(), None),
        UpdateStatus::Current => (text.up_to_date.to_owned(), check),
        UpdateStatus::Available(tag) => (
            text.update_available.replace("{}", tag),
            Some((text.view_release, AboutAction::OpenRelease)),
        ),
        UpdateStatus::Failed => (text.update_failed.to_owned(), check),
    };

    let version = ui.painter().text(
        row.left_center(),
        Align2::LEFT_CENTER,
        config::VERSION_LABEL,
        theme::mono(12.0),
        theme::INK,
    );
    ui.painter().text(
        version.right_center() + Vec2::new(10.0, 0.0),
        Align2::LEFT_CENTER,
        message,
        theme::font(12.0),
        theme::MUTED,
    );
    if let Some((label, action)) = button {
        let width = theme::measure(ui, label, theme::font(12.0)).x + 20.0;
        let rect = Rect::from_min_max(Pos2::new(row.right() - width, row.top()), row.max);
        if theme::button(ui, rect, label, false, ui.scope_id().with("about-update")).clicked() {
            return action;
        }
    }
    AboutAction::None
}

pub fn draw_error(ui: &mut Ui, message: &str, language: Language) -> bool {
    let text = i18n::strings(language);
    draw_notice_shell(
        ui,
        language,
        "error",
        text.error_prefix,
        |ui, icon_center| {
            ui.painter().text(
                icon_center,
                Align2::CENTER_CENTER,
                "!",
                theme::mono(16.0),
                theme::INK,
            );
        },
        |ui, card| {
            ui.put(
                Rect::from_min_max(
                    Pos2::new(card.left() + 62.0, card.top() + 74.0),
                    Pos2::new(card.right() - 20.0, card.top() + 116.0),
                ),
                egui::Label::new(
                    egui::RichText::new(message)
                        .font(theme::font(10.0))
                        .color(theme::MUTED),
                )
                .sense(Sense::hover())
                .wrap(),
            );
        },
    )
}

pub fn draw_timeout(ui: &mut Ui, language: Language) -> bool {
    let text = i18n::strings(language);
    draw_notice_shell(
        ui,
        language,
        "timeout",
        text.timeout_message,
        |ui, icon_center| {
            ui.painter().line_segment(
                [icon_center, icon_center + Vec2::new(0.0, -12.0)],
                Stroke::new(2.0, theme::INK),
            );
            ui.painter().line_segment(
                [icon_center, icon_center + Vec2::new(8.0, 4.0)],
                Stroke::new(2.0, theme::INK),
            );
        },
        |ui, card| {
            ui.painter().text(
                Pos2::new(card.left() + 62.0, card.top() + 80.0),
                Align2::LEFT_TOP,
                text.timeout_hint,
                theme::font(10.0),
                theme::MUTED,
            );
        },
    )
}

fn draw_notice_shell(
    ui: &mut Ui,
    language: Language,
    id_prefix: &str,
    heading: &str,
    draw_icon: impl FnOnce(&mut Ui, Pos2),
    draw_body: impl FnOnce(&mut Ui, Rect),
) -> bool {
    let text = i18n::strings(language);
    draw_scrim(ui, &format!("{id_prefix}-scrim"));
    let card = Rect::from_min_size(Pos2::new(100.0, 124.0), Vec2::new(360.0, 190.0));
    draw_card(ui, card);
    let close = draw_title(ui, card, text.notice, &format!("{id_prefix}-close"));

    let icon_center = Pos2::new(card.left() + 34.0, card.top() + 80.0);
    ui.painter()
        .circle_stroke(icon_center, 18.0, Stroke::new(2.0, theme::INK));
    draw_icon(ui, icon_center);

    ui.painter().text(
        Pos2::new(card.left() + 62.0, card.top() + 56.0),
        Align2::LEFT_TOP,
        heading,
        theme::font(12.0),
        theme::INK,
    );
    draw_body(ui, card);

    let button = theme::button(
        ui,
        Rect::from_min_size(
            Pos2::new(card.right() - 94.0, card.top() + 142.0),
            Vec2::new(76.0, 30.0),
        ),
        text.ok,
        true,
        ui.scope_id().with((id_prefix, "confirm")),
    );
    let dismiss = ui
        .input(|input| input.key_pressed(egui::Key::Escape) || input.key_pressed(egui::Key::Enter));
    close || button.clicked() || dismiss
}

fn draw_scrim(ui: &mut Ui, id: &str) {
    let full = ui.max_rect();
    ui.painter().rect_filled(
        full,
        0.0,
        Color32::from_rgba_unmultiplied(253, 252, 248, 184),
    );
    ui.interact(full, ui.scope_id().with(id), Sense::CLICK);
}

fn draw_card(ui: &mut Ui, rect: Rect) {
    theme::panel(
        ui.painter(),
        rect,
        Color32::from_rgba_unmultiplied(27, 27, 27, 35),
    );
    theme::tape(
        ui.painter(),
        Pos2::new(rect.center().x, rect.top()),
        Vec2::new(58.0, 16.0),
        -2.0_f32.to_radians(),
    );
}

fn draw_title(ui: &mut Ui, card: Rect, title: &str, id: &str) -> bool {
    ui.painter().text(
        Pos2::new(card.left() + 18.0, card.top() + 14.0),
        Align2::LEFT_TOP,
        title,
        theme::font(18.0),
        theme::INK,
    );
    let close_rect = Rect::from_min_size(
        Pos2::new(card.right() - 34.0, card.top() + 10.0),
        Vec2::splat(18.0),
    );
    let response = ui.interact(close_rect, ui.scope_id().with(id), Sense::CLICK);
    ui.painter().text(
        close_rect.center(),
        Align2::CENTER_CENTER,
        "×",
        theme::mono(12.0),
        theme::MUTED,
    );
    if response.hovered() {
        ui.painter()
            .circle_stroke(close_rect.center(), 10.0, Stroke::new(1.0, theme::LINE));
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_input(key: Option<egui::Key>) -> egui::RawInput {
        let mut input = egui::RawInput::default();
        if let Some(key) = key {
            input.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
        input
    }

    fn frame(
        ctx: &egui::Context,
        prompt: &mut PromptState,
        key: Option<egui::Key>,
    ) -> PromptResult {
        let mut result = PromptResult::None;
        let mut output = ctx.run_ui(key_input(key), |ui| {
            result = draw_prompt(ui, prompt, 17, Language::En);
        });
        output.textures_delta.clear();
        result
    }

    #[test]
    fn about_handles_dismiss_keys_without_focusing_its_links_or_buttons() {
        let ctx = egui::Context::default();
        for (key, action) in [
            (None, AboutAction::None),
            (Some(egui::Key::Tab), AboutAction::None),
            (Some(egui::Key::Space), AboutAction::None),
            (Some(egui::Key::Enter), AboutAction::Close),
            (Some(egui::Key::Escape), AboutAction::Close),
        ] {
            let mut output = ctx.run_ui(key_input(key), |ui| {
                assert_eq!(
                    draw_about(ui, None, Language::En, &UpdateStatus::Idle),
                    action
                );
                assert!(ui.memory(|memory| memory.focused().is_none()));
            });
            output.textures_delta.clear();
        }
    }

    #[test]
    fn about_update_button_checks_retries_and_opens_the_available_release() {
        let ctx = egui::Context::default();
        let pos = egui::pos2(454.0, 130.0);
        for (status, expected) in [
            (UpdateStatus::Idle, AboutAction::Check),
            (UpdateStatus::Checking, AboutAction::None),
            (UpdateStatus::Failed, AboutAction::Check),
            (UpdateStatus::Current, AboutAction::Check),
            (
                UpdateStatus::Available("v2.1.0".into()),
                AboutAction::OpenRelease,
            ),
        ] {
            let mut action = AboutAction::None;
            for pressed in [None, Some(true), Some(false)] {
                let mut input = egui::RawInput::default();
                if let Some(pressed) = pressed {
                    input.events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                let mut output = ctx.run_ui(input, |ui| {
                    action = draw_about(ui, None, Language::En, &status);
                });
                output.textures_delta.clear();
            }
            assert_eq!(action, expected);
        }
    }

    #[test]
    fn enter_submits_a_newly_opened_prompt() {
        let ctx = egui::Context::default();
        let mut prompt = PromptState::new(FieldId::TimeHour, 17);
        frame(&ctx, &mut prompt, None);
        assert!(matches!(
            frame(&ctx, &mut prompt, Some(egui::Key::Enter)),
            PromptResult::Submit(17)
        ));
    }

    #[test]
    fn tab_cannot_select_cancel_in_the_prompt() {
        let ctx = egui::Context::default();
        let mut prompt = PromptState::new(FieldId::TimeHour, 17);
        frame(&ctx, &mut prompt, None);
        frame(&ctx, &mut prompt, Some(egui::Key::Tab));
        frame(&ctx, &mut prompt, None);
        assert!(matches!(
            frame(&ctx, &mut prompt, Some(egui::Key::Enter)),
            PromptResult::Submit(17)
        ));
    }

    #[test]
    fn prompt_accepts_only_integers_within_field_bounds() {
        let mut prompt = PromptState::new(FieldId::TimeHour, 0);
        for invalid in ["-1", "24", "2.5", ""] {
            prompt.value = invalid.to_owned();
            assert!(prompt.parse(Language::Zh).is_err());
        }
        for (input, expected) in [("0", 0), (" 23 ", 23)] {
            prompt.value = input.to_owned();
            assert_eq!(prompt.parse(Language::Zh), Ok(expected));
        }
    }
}
