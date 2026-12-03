//! 启动动画：等待游戏时轮播 logo，超时后由主界面提示退出。

use eframe::egui::{self, Color32, TextureHandle, Ui};
use std::time::{Duration, Instant};

use crate::i18n::{self, Language};
use crate::services::assets::AssetService;

pub struct SplashState {
    pub active: bool,
    textures: Vec<TextureHandle>,
    started: Instant,
}

impl SplashState {
    pub fn new(ctx: &egui::Context, assets: &AssetService) -> Self {
        let textures = assets
            .logos()
            .into_iter()
            .enumerate()
            .filter_map(|(index, bytes)| {
                let image = assets.load_color_image(bytes).ok()?;
                Some(ctx.load_texture(
                    format!("splash-{index}"),
                    image,
                    egui::TextureOptions::LINEAR,
                ))
            })
            .collect();

        Self {
            active: true,
            textures,
            started: Instant::now(),
        }
    }

    pub fn stop(&mut self) {
        self.active = false;
    }

    pub fn tick(&mut self, allow_timeout: bool) -> bool {
        if self.active && allow_timeout && self.started.elapsed() >= Duration::from_secs(30) {
            self.stop();
            return true;
        }
        false
    }

    pub fn draw(&self, ui: &mut Ui, language: Language) -> bool {
        let text = i18n::strings(language);
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, Color32::BLACK);

        if !self.textures.is_empty() {
            let index = self.started.elapsed().as_secs() % self.textures.len() as u64;
            let texture = &self.textures[index as usize];
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::centered_and_justified(
                        egui::Direction::TopDown,
                    )),
                |ui| {
                    ui.add(
                        egui::Image::new(texture)
                            .max_size(rect.size() * 0.785)
                            .maintain_aspect_ratio(true),
                    );
                },
            );
        }

        ui.painter().text(
            egui::pos2(rect.center().x, rect.bottom() - 26.0),
            egui::Align2::CENTER_CENTER,
            text.splash_praying,
            crate::ui::theme::font(12.0),
            Color32::from_rgb(216, 212, 201),
        );

        let close_rect = egui::Rect::from_min_size(
            egui::pos2(rect.right() - 60.0, rect.top() + 10.0),
            egui::vec2(36.0, 36.0),
        );
        let close = ui.interact(
            close_rect,
            ui.scope_id().with("splash-close"),
            egui::Sense::click(),
        );
        let close_center = egui::pos2(close_rect.right() - 8.0, close_rect.center().y);
        let color = if close.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(216, 212, 201)
        };
        for (dx, dy) in [(-8.0, -8.0), (-8.0, 8.0)] {
            ui.painter().line_segment(
                [
                    close_center + egui::vec2(dx, dy),
                    close_center + egui::vec2(-dx, -dy),
                ],
                egui::Stroke::new(2.0, color),
            );
        }
        let close = close.on_hover_text(text.close);

        let drag = ui.interact(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(rect.width() - 70.0, 46.0)),
            ui.scope_id().with("splash-drag"),
            egui::Sense::drag(),
        );
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        close.clicked() || ui.input(|input| input.key_pressed(egui::Key::Escape))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delayed_first_frame_still_times_out_once() {
        let mut splash = SplashState {
            active: true,
            textures: Vec::new(),
            started: Instant::now() - Duration::from_secs(31),
        };
        assert!(!splash.tick(false));
        assert!(splash.tick(true));
        assert!(!splash.tick(true));
    }
}
