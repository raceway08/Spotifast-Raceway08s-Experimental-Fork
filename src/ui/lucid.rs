//! Lucid-inspired artwork colour and background treatments.

use std::time::Duration;

use egui::{Color32, Id, Mesh, Pos2, Rect, Vec2, pos2, vec2};

/// Internal page background treatment. The current-cover mode is the
/// default experience; other modes remain available for reuse by the TV view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LucidBackground {
    Off,
    Ambient,
    Gradient,
    Artwork,
}

use crate::theme::{self, Palette};

const ACCENT_FADE: f32 = 0.55;
const SEGMENTS: usize = 24;
const RINGS: usize = 7;

/// Make the cover's leading colour the active interface accent while keeping
/// text and selected controls readable in both light and dark themes.
pub(super) fn apply_art_accent(
    ctx: &egui::Context,
    base: Palette,
    target: Option<Color32>,
    reduced_motion: bool,
    translucent_surfaces: bool,
) -> Palette {
    let art_target = target.map(|colour| accessible_accent(colour, base.dark));
    let target = art_target.unwrap_or(base.accent);
    let channel = |axis: &'static str, value: u8| {
        if reduced_motion {
            value
        } else {
            ctx.animate_value_with_time(
                Id::new(("lucid-accent", axis)),
                f32::from(value),
                ACCENT_FADE,
            )
            .round()
            .clamp(0.0, 255.0) as u8
        }
    };
    let animated = Color32::from_rgb(
        channel("red", target.r()),
        channel("green", target.g()),
        channel("blue", target.b()),
    );
    // Preserve the selected theme's own accent when no artwork tint is
    // available, while still easing back to it when the current track ends.
    let accent = if art_target.is_some() {
        accessible_accent(animated, base.dark)
    } else {
        animated
    };

    let mut palette = base;
    palette.accent = accent;
    if art_target.is_some() {
        palette.accent_hover = if base.dark {
            accent.lerp_to_gamma(Color32::WHITE, 0.10)
        } else {
            accent.lerp_to_gamma(Color32::BLACK, 0.10)
        };
        palette.on_accent = if contrast_ratio(accent, Color32::WHITE)
            >= contrast_ratio(accent, Color32::BLACK)
        {
            Color32::WHITE
        } else {
            Color32::BLACK
        };
    }

    if translucent_surfaces {
        // Let the blurred cover show through while keeping text and controls
        // on high-contrast surfaces.
        palette.window = with_alpha(palette.window, 174);
        palette.panel = with_alpha(palette.panel, 202);
        palette.surface = with_alpha(palette.surface, 218);
        palette.surface_hover = with_alpha(palette.surface_hover, 230);
        palette.surface_active = with_alpha(palette.surface_active, 238);
        palette.overlay = with_alpha(palette.overlay, 246);
    }

    let id = Id::new("lucid-applied-palette");
    if ctx.data(|data| data.get_temp::<Palette>(id)) != Some(palette) {
        theme::apply(ctx, &palette);
        ctx.data_mut(|data| data.insert_temp(id, palette));
    }
    palette
}

fn accessible_accent(colour: Color32, dark: bool) -> Color32 {
    let mut hsva = egui::ecolor::Hsva::from(colour);
    hsva.s = hsva.s.clamp(0.45, 0.84);
    hsva.v = if dark { 0.92 } else { 0.72 };
    let mut adjusted = Color32::from(hsva);
    let target = if dark { 0.40 } else { 0.18 };
    for _ in 0..32 {
        let luminance = relative_luminance(adjusted);
        if (dark && luminance >= target) || (!dark && luminance <= target) {
            break;
        }
        adjusted = adjusted.lerp_to_gamma(
            if dark { Color32::WHITE } else { Color32::BLACK },
            0.06,
        );
    }
    adjusted
}

fn relative_luminance(colour: Color32) -> f32 {
    let linear = egui::Rgba::from(colour);
    0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
}

fn contrast_ratio(first: Color32, second: Color32) -> f32 {
    let a = relative_luminance(first);
    let b = relative_luminance(second);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn with_alpha(colour: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(colour.r(), colour.g(), colour.b(), alpha)
}

/// Paint the chosen background behind the current page. Cover processing is
/// delegated to LyricsBackdrop, which already fetches artwork off the UI
/// thread and retains the previous cover while a new one loads.
pub(super) fn paint_background(
    ui: &egui::Ui,
    rect: Rect,
    palette: &Palette,
    art_colours: &[[u8; 3]],
    mode: LucidBackground,
    artwork: Option<&egui::TextureHandle>,
    reduced_motion: bool,
) {
    if mode == LucidBackground::Off || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }

    let colours = background_colours(art_colours, palette.accent);
    match mode {
        LucidBackground::Off => return,
        LucidBackground::Gradient => {
            let tint = |rgb: [u8; 3]| {
                Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], if palette.dark { 64 } else { 38 })
            };
            let mut mesh = Mesh::default();
            mesh.colored_vertex(rect.left_top(), tint(colours[0]));
            mesh.colored_vertex(rect.right_top(), tint(colours[1]));
            mesh.colored_vertex(rect.right_bottom(), tint(colours[2]));
            mesh.colored_vertex(rect.left_bottom(), tint(colours[1]));
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            ui.painter().with_clip_rect(rect).add(egui::Shape::mesh(mesh));
        }
        LucidBackground::Artwork => {
            if let Some(texture) = artwork {
                let time = ui.input(|input| input.time) as f32;
                let phase = if reduced_motion { 0.0 } else { time * 0.035 };
                let overscan = (rect.width().max(rect.height()) * 0.07).max(24.0);
                let image_rect = rect
                    .expand(overscan)
                    .translate(vec2(phase.sin() * 14.0, (phase * 0.8).cos() * 12.0));
                ui.painter().with_clip_rect(rect).image(
                    texture.id(),
                    image_rect,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::from_white_alpha(188),
                );
                ui.painter().rect_filled(
                    rect,
                    0.0,
                    if palette.dark {
                        Color32::from_black_alpha(116)
                    } else {
                        Color32::from_white_alpha(142)
                    },
                );
            } else {
                paint_ambient(ui, rect, colours, palette.dark, reduced_motion);
            }
        }
        LucidBackground::Ambient => {
            paint_ambient(ui, rect, colours, palette.dark, reduced_motion);
        }
    }

    if !reduced_motion {
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
}

fn background_colours(art: &[[u8; 3]], fallback: Color32) -> [[u8; 3]; 3] {
    if !art.is_empty() {
        return [art[0], art[art.len().min(2) - 1], art[art.len().min(3) - 1]];
    }
    let base = egui::ecolor::Hsva::from(fallback);
    std::array::from_fn(|index| {
        let mut hue = base;
        hue.h = (hue.h + index as f32 * 0.16).fract();
        let colour = Color32::from(hue);
        [colour.r(), colour.g(), colour.b()]
    })
}

fn paint_ambient(
    ui: &egui::Ui,
    rect: Rect,
    colours: [[u8; 3]; 3],
    dark: bool,
    reduced_motion: bool,
) {
    let time = ui.input(|input| input.time) as f32;
    let phase = if reduced_motion { 0.0 } else { time * 0.15 };
    let width = rect.width();
    let height = rect.height();
    let centres = [
        pos2(
            rect.left() + width * (0.25 + phase.sin() * 0.07),
            rect.top() + height * (0.34 + (phase * 0.8).cos() * 0.08),
        ),
        pos2(
            rect.left() + width * (0.76 + (phase * 0.7 + 1.7).sin() * 0.08),
            rect.top() + height * (0.47 + (phase * 0.6).sin() * 0.08),
        ),
        pos2(
            rect.left() + width * (0.5 + (phase * 0.55 + 3.1).cos() * 0.09),
            rect.top() + height * (0.86 + (phase * 0.7 + 1.1).sin() * 0.06),
        ),
    ];
    let radii = [
        vec2(width * 0.52, height * 0.62),
        vec2(width * 0.48, height * 0.56),
        vec2(width * 0.56, height * 0.48),
    ];
    let opacity = if dark { 54 } else { 32 };
    let mut mesh = Mesh::default();
    for index in 0..3 {
        let [r, g, b] = colours[index];
        radial_glow(
            &mut mesh,
            centres[index],
            radii[index],
            Color32::from_rgb(r, g, b),
            opacity,
        );
    }
    ui.painter().with_clip_rect(rect).add(egui::Shape::mesh(mesh));
}

fn radial_glow(mesh: &mut Mesh, centre: Pos2, radius: Vec2, colour: Color32, opacity: u8) {
    let centre_index = mesh.vertices.len() as u32;
    mesh.colored_vertex(
        centre,
        Color32::from_rgba_unmultiplied(colour.r(), colour.g(), colour.b(), opacity),
    );
    let mut starts = Vec::with_capacity(RINGS);
    for ring in 1..=RINGS {
        let amount = ring as f32 / RINGS as f32;
        let alpha = (f32::from(opacity) * (1.0 - amount).powi(2)).round() as u8;
        let start = mesh.vertices.len() as u32;
        starts.push(start);
        for segment in 0..SEGMENTS {
            let angle = std::f32::consts::TAU * segment as f32 / SEGMENTS as f32;
            mesh.colored_vertex(
                pos2(
                    centre.x + angle.cos() * radius.x * amount,
                    centre.y + angle.sin() * radius.y * amount,
                ),
                Color32::from_rgba_unmultiplied(colour.r(), colour.g(), colour.b(), alpha),
            );
        }
    }
    for segment in 0..SEGMENTS {
        let next = (segment + 1) % SEGMENTS;
        mesh.add_triangle(centre_index, starts[0] + segment as u32, starts[0] + next as u32);
    }
    for ring in 1..RINGS {
        let inner = starts[ring - 1];
        let outer = starts[ring];
        for segment in 0..SEGMENTS {
            let next = (segment + 1) % SEGMENTS;
            let a = inner + segment as u32;
            let b = inner + next as u32;
            let c = outer + segment as u32;
            let d = outer + next as u32;
            mesh.add_triangle(a, c, b);
            mesh.add_triangle(b, c, d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_accent_has_contrasting_foreground_in_both_themes() {
        for dark in [true, false] {
            let accent = accessible_accent(Color32::from_rgb(18, 28, 210), dark);
            let foreground = if contrast_ratio(accent, Color32::WHITE)
                >= contrast_ratio(accent, Color32::BLACK)
            {
                Color32::WHITE
            } else {
                Color32::BLACK
            };
            assert!(contrast_ratio(accent, foreground) >= 4.5);
        }
    }

    #[test]
    fn background_colours_fall_back_to_distinct_hues() {
        let colours = background_colours(&[], Color32::from_rgb(40, 120, 220));
        assert_ne!(colours[0], colours[1]);
        assert_ne!(colours[1], colours[2]);
    }
}
