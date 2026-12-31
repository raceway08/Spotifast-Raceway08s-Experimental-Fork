//! Full-window TV player, separate from the lyrics display.

use egui::{Align, Color32, UiBuilder, Vec2, vec2};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::Action;
use crate::theme::{self, Icon};

use super::widgets::{SliderEvent, thin_slider};

const WINDOW_STATE: &str = "spotifast-tv-mode";

#[derive(Clone, Copy)]
struct WindowRestore {
    fullscreen: bool,
    maximized: bool,
}

pub(super) fn active(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp::<WindowRestore>(egui::Id::unique(WINDOW_STATE)))
        .is_some()
}

pub(super) fn toggle(app: &App, ctx: &egui::Context) {
    if active(ctx) {
        exit(ctx);
        return;
    }
    if app.lyrics_fullscreen.is_some() {
        return;
    }
    let (fullscreen, maximized) = ctx.input(|input| {
        (
            input.viewport().fullscreen.unwrap_or(false),
            input.viewport().maximized.unwrap_or(false),
        )
    });
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::unique(WINDOW_STATE),
            WindowRestore {
                fullscreen,
                maximized,
            },
        );
    });
    #[cfg(windows)]
    if !fullscreen && maximized {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
}

pub(super) fn exit(ctx: &egui::Context) {
    let restore = ctx.data(|data| data.get_temp::<WindowRestore>(egui::Id::unique(WINDOW_STATE)));
    ctx.data_mut(|data| data.remove::<WindowRestore>(egui::Id::unique(WINDOW_STATE)));
    if let Some(restore) = restore {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(restore.fullscreen));
        if restore.maximized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
    }
}

pub(super) fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let rect = ui.max_rect();
    let now = app.now_playing();
    let artwork_url = now
        .as_ref()
        .and_then(|now| now.art_url.clone().or(now.art_small.clone()));
    if app.settings.album_art_background {
        let artwork_colours = app
            .now_playing_palette()
            .map(|colours| colours.to_vec())
            .unwrap_or_default();
        let artwork = artwork_url.as_deref().and_then(|uri| {
            app.lyrics_backdrop
                .texture(ui.ctx(), app.backend.art(), Some(uri))
                .cloned()
        });
        let animate = !app.motion.reduced()
            && artwork.is_some()
            && now.as_ref().is_some_and(|now| now.playing);
        super::lucid::paint_background(
            ui,
            rect,
            &palette,
            &artwork_colours,
            artwork.as_ref(),
            animate,
        );
    } else {
        ui.painter().rect_filled(rect, 0.0, palette.window);
    }
    ui.painter().rect_filled(
        rect,
        0.0,
        if palette.dark {
            Color32::from_black_alpha(54)
        } else {
            Color32::from_black_alpha(34)
        },
    );

    let margin = (rect.width().min(rect.height()) * 0.055).clamp(20.0, 64.0);
    let body_rect = rect.shrink2(vec2(margin, margin * 0.7));
    let mut body = ui.new_child(
        UiBuilder::new()
            .max_rect(body_rect)
            .layout(egui::Layout::top_down(Align::Center)),
    );

    ui.painter().text(
        egui::pos2(rect.left() + margin, rect.top() + margin * 0.45),
        egui::Align2::LEFT_CENTER,
        gettext(app.locale, "TV MODE"),
        theme::bold(13.0),
        Color32::from_white_alpha(220),
    );

    let art_side = (rect.height() * 0.48)
        .min(rect.width() * 0.46)
        .clamp(190.0, 540.0);
    let content_height = art_side + 250.0;
    body.add_space(((body.available_height() - content_height) * 0.5).max(8.0));
    if let Some(url) = artwork_url.as_deref() {
        body.add(egui::Image::new(url).fit_to_exact_size(Vec2::splat(art_side)));
        body.add_space(18.0);
    } else {
        theme::icon(
            &mut body,
            Icon::Music,
            art_side.min(96.0),
            Color32::from_white_alpha(180),
        );
        body.add_space(18.0);
    }

    if let Some(now) = now.as_ref() {
        body.add(
            egui::Label::new(
                egui::RichText::new(&now.title)
                    .font(theme::bold(38.0))
                    .color(Color32::WHITE),
            )
            .halign(Align::Center)
            .wrap(),
        );
        let artists = now
            .artists
            .iter()
            .map(|artist| artist.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        body.add(
            egui::Label::new(
                egui::RichText::new(if artists.is_empty() {
                    now.subtitle.as_str()
                } else {
                    &artists
                })
                .font(theme::regular(22.0))
                .color(Color32::from_white_alpha(220)),
            )
            .halign(Align::Center)
            .wrap(),
        );

        if now.duration_ms > 0 {
            body.add_space(18.0);
            let position = app
                .seek_preview
                .unwrap_or(now.position_ms as f32 / now.duration_ms as f32)
                .clamp(0.0, 1.0);
            match thin_slider(
                &mut body,
                &palette,
                egui::Id::unique("tv-mode-progress"),
                &gettext(app.locale, "Playback position"),
                position,
                (body_rect.width() * 0.62).clamp(260.0, 760.0),
                Some(0.01),
            ) {
                SliderEvent::Dragging(value) => app.seek_preview = Some(value),
                SliderEvent::Committed(value) => {
                    app.seek_preview = None;
                    app.actions
                        .push(Action::Seek((value * now.duration_ms as f32) as u32));
                }
                SliderEvent::None => {}
            }
        }

        body.add_space(18.0);
        let enabled = now.can_control || app.is_connected();
        body.add_enabled_ui(enabled, |ui| {
            ui.horizontal_centered(|ui| {
                if theme::icon_button(
                    ui,
                    Icon::SkipBackFilled,
                    30.0,
                    Color32::WHITE,
                    Color32::WHITE,
                    &gettext(app.locale, "Previous"),
                )
                .clicked()
                {
                    app.actions.push(Action::Previous);
                }
                ui.add_space(22.0);
                let play_icon = if now.playing {
                    Icon::PauseFilled
                } else {
                    Icon::PlayFilled
                };
                if theme::icon_button(
                    ui,
                    play_icon,
                    40.0,
                    Color32::WHITE,
                    Color32::WHITE,
                    &if now.playing {
                        gettext(app.locale, "Pause")
                    } else {
                        gettext(app.locale, "Play")
                    },
                )
                .clicked()
                {
                    app.actions.push(Action::TogglePlay);
                }
                ui.add_space(22.0);
                if theme::icon_button(
                    ui,
                    Icon::SkipForwardFilled,
                    30.0,
                    Color32::WHITE,
                    Color32::WHITE,
                    &gettext(app.locale, "Next"),
                )
                .clicked()
                {
                    app.actions.push(Action::Next);
                }
            });
        });
    } else {
        body.add(
            egui::Label::new(
                egui::RichText::new(gettext(app.locale, "Nothing is playing"))
                    .font(theme::bold(32.0))
                    .color(Color32::WHITE),
            )
            .halign(Align::Center),
        );
    }

    body.add_space(14.0);
    body.add_space(24.0);
    body.label(
        egui::RichText::new(gettext(app.locale, "Press T or Esc to leave TV mode"))
            .font(theme::regular(14.0))
            .color(Color32::from_white_alpha(205)),
    );
}
