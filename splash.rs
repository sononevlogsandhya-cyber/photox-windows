//! Photo X startup splash: a grey skeleton of the editor whose pieces appear one by one behind a
//! splash card with a status line and a progress bar, then fades out to the real editor.
//! Drawn on a foreground layer at the end of every frame until it is done; nothing else knows it.

use egui::{Align2, Color32, Context, FontId, Id, LayerId, Order, Painter, Rect, TextureHandle, TextureOptions, pos2, vec2};
use photocraft_codecs::{ChannelLayout, SampleType};

/// The 16:9 card image (`assets/brand/`).
const CARD_JPG: &[u8] = include_bytes!("../../../assets/brand/photox-card.jpg");

/// Seconds the progress bar takes, then the fade-out.
const TOTAL: f64 = 3.4;
const FADE: f64 = 0.5;

const MESSAGES: [&str; 8] = [
    "Starting Photo X...",
    "Initializing GPU renderer...",
    "Loading tools...",
    "Loading brushes and presets...",
    "Loading fonts...",
    "Preparing panels...",
    "Building workspace...",
    "Almost ready...",
];

#[derive(Clone)]
struct State {
    start: f64,
    done: bool,
    tex: Option<TextureHandle>,
}

fn decode_card() -> egui::ColorImage {
    let rgba = photocraft_codecs::decode(CARD_JPG).ok().map(|img| img.convert(ChannelLayout::Rgba, SampleType::U8));
    match rgba {
        Some(img) if img.data().len() == img.width() as usize * img.height() as usize * 4 => {
            egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.data())
        }
        _ => egui::ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// Draw the splash for this frame, if it is still running.
pub(crate) fn show(ctx: &Context) {
    let id = Id::new("photox-splash-state");
    let now = ctx.input(|i| i.time);
    let mut state = ctx.data(|d| d.get_temp::<State>(id)).unwrap_or(State { start: now, done: false, tex: None });
    if state.done {
        return;
    }
    let t = now - state.start;
    if t >= TOTAL + FADE {
        state.done = true;
        state.tex = None;
        ctx.data_mut(|d| d.insert_temp(id, state));
        return;
    }
    if state.tex.is_none() {
        state.tex = Some(ctx.load_texture("photox-splash-card", decode_card(), TextureOptions::LINEAR));
    }
    if let Some(tex) = state.tex.as_ref() {
        paint(ctx, tex, t);
    }
    ctx.data_mut(|d| d.insert_temp(id, state));
    ctx.request_repaint();
}

fn progress(t: f64) -> f32 {
    let x = (t / TOTAL).clamp(0.0, 1.0);
    (1.0 - (1.0 - x) * (1.0 - x)) as f32
}

fn rgb(r: u8, g: u8, b: u8, alpha: f32) -> Color32 {
    Color32::from_rgb(r, g, b).gamma_multiply(alpha.clamp(0.0, 1.0))
}

/// One skeleton piece: it appears when progress passes `at`, and a shine band sweeps over it.
fn bone(painter: &Painter, r: Rect, radius: f32, at: f32, base: [u8; 3], p: f32, shine_x: f32, fade: f32) {
    let a = ((p - at) / 0.07).clamp(0.0, 1.0) * fade;
    if a <= 0.0 {
        return;
    }
    let lift = ((1.0 - (r.center().x - shine_x).abs() / 180.0).max(0.0) * 28.0) as u8;
    let c = |v: u8| v.saturating_add(lift);
    painter.rect_filled(r, radius, rgb(c(base[0]), c(base[1]), c(base[2]), a));
}

fn skeleton(painter: &Painter, screen: Rect, p: f32, t: f64, fade: f32) {
    painter.rect_filled(screen, 0.0, rgb(0x17, 0x19, 0x1C, fade));
    let (l, top, w, h) = (screen.left(), screen.top(), screen.width(), screen.height());
    let shine_x = l + ((t * 0.7) % 1.0) as f32 * (w + 400.0) - 200.0;
    let r = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(pos2(l + x0, top + y0), pos2(l + x1, top + y1));
    let panel = [0x25, 0x28, 0x2D];
    let piece = [0x30, 0x34, 0x3A];

    // Menu bar and the menu names.
    bone(painter, r(0.0, 0.0, w, 32.0), 0.0, 0.0, [0x2E, 0x31, 0x36], p, shine_x, fade);
    let mut x = 12.0;
    for (i, mw) in [28.0_f32, 30.0, 44.0, 38.0, 36.0, 44.0, 38.0, 44.0, 36.0].iter().enumerate() {
        bone(painter, r(x, 11.0, x + mw, 21.0), 4.0, 0.02 + i as f32 * 0.012, piece, p, shine_x, fade);
        x += mw + 12.0;
    }
    // Options bar.
    bone(painter, r(0.0, 32.0, w, 64.0), 0.0, 0.10, panel, p, shine_x, fade);
    for i in 0..6 {
        let x0 = 12.0 + i as f32 * 34.0;
        bone(painter, r(x0, 38.0, x0 + 24.0, 58.0), 5.0, 0.12 + i as f32 * 0.015, piece, p, shine_x, fade);
    }
    bone(painter, r(240.0, 40.0, 330.0, 56.0), 7.0, 0.22, piece, p, shine_x, fade);
    bone(painter, r(342.0, 40.0, 400.0, 56.0), 7.0, 0.24, piece, p, shine_x, fade);
    // Left toolbar: the tools render in one by one.
    bone(painter, r(0.0, 64.0, 46.0, h), 0.0, 0.14, panel, p, shine_x, fade);
    let tools = (((h - 64.0 - 20.0) / 40.0) as i32).clamp(4, 14);
    for i in 0..tools {
        let y0 = 74.0 + i as f32 * 40.0;
        bone(painter, r(7.0, y0, 39.0, y0 + 32.0), 8.0, 0.20 + i as f32 * 0.04, piece, p, shine_x, fade);
    }
    // Right icon strip and the dock panels.
    let dock_w = (w * 0.22).min(230.0);
    bone(painter, r(w - 46.0, 64.0, w, h), 0.0, 0.18, panel, p, shine_x, fade);
    for i in 0..7 {
        let y0 = 76.0 + i as f32 * 46.0;
        if y0 + 32.0 > h {
            break;
        }
        bone(painter, r(w - 39.0, y0, w - 7.0, y0 + 32.0), 8.0, 0.30 + i as f32 * 0.04, piece, p, shine_x, fade);
    }
    let px = w - 46.0 - dock_w;
    bone(painter, r(px, 64.0, w - 46.0, h), 0.0, 0.30, panel, p, shine_x, fade);
    let block_h = (h - 80.0 - 24.0) / 3.0;
    for blk in 0..3 {
        let y0 = 78.0 + blk as f32 * (block_h + 6.0);
        if block_h < 60.0 {
            break;
        }
        let at = 0.50 + blk as f32 * 0.08;
        bone(painter, r(px + 12.0, y0, px + dock_w - 12.0, y0 + 14.0), 5.0, at, piece, p, shine_x, fade);
        for ln in 0..4 {
            let y1 = y0 + 26.0 + ln as f32 * 24.0;
            if y1 + 16.0 > y0 + block_h - 6.0 {
                break;
            }
            let lw = (dock_w - 24.0) * if ln % 2 == 0 { 1.0 } else { 0.7 };
            bone(painter, r(px + 12.0, y1, px + 12.0 + lw, y1 + 16.0), 6.0, at + 0.04 + ln as f32 * 0.02, [0x2B, 0x2E, 0x33], p, shine_x, fade);
        }
    }
    // Canvas area and the document.
    bone(painter, r(46.0, 64.0, px, h), 0.0, 0.16, [0x1E, 0x20, 0x24], p, shine_x, fade);
    let cw = (px - 46.0) * 0.66;
    let ch = (h - 64.0) * 0.62;
    let cx = 46.0 + ((px - 46.0) - cw) / 2.0;
    let cy = 64.0 + ((h - 64.0) - ch) / 2.0;
    bone(painter, r(cx, cy, cx + cw, cy + ch), 3.0, 0.62, [0x3A, 0x3E, 0x45], p, shine_x, fade);
    // Dim everything behind the card.
    painter.rect_filled(screen, 0.0, Color32::from_black_alpha(0x99).gamma_multiply(fade));
}

fn paint(ctx: &Context, tex: &TextureHandle, t: f64) {
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("photox-splash-layer")));
    let fade = if t > TOTAL { (1.0 - (t - TOTAL) / FADE).clamp(0.0, 1.0) as f32 } else { 1.0 };
    let p = progress(t);
    skeleton(&painter, screen, p, t, fade);

    // The card zooms in a little as it appears.
    let intro = (t / 0.35).clamp(0.0, 1.0) as f32;
    let alpha = intro * fade;
    let scale = 0.93 + 0.07 * (1.0 - (1.0 - intro) * (1.0 - intro));
    let strip_h = 40.0 * scale;
    let cw = ((screen.width() * 0.55).min((screen.height() * 0.82 - 40.0) * 16.0 / 9.0)).max(320.0) * scale;
    let ah = cw * 9.0 / 16.0;
    let card = Rect::from_center_size(screen.center(), vec2(cw, ah + strip_h));
    for i in 1..=6 {
        painter.rect_filled(card.expand(i as f32 * 5.0), 10.0 + i as f32 * 4.0, Color32::from_black_alpha(14).gamma_multiply(alpha));
    }
    painter.rect_filled(card, 6.0, rgb(0x0B, 0x12, 0x26, alpha));
    let art = Rect::from_min_size(card.min, vec2(cw, ah));
    painter.image(tex.id(), art, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(alpha));

    // Status strip: progress bar on top, status text left, percent right.
    let strip = Rect::from_min_size(art.left_bottom(), vec2(cw, strip_h));
    let track = Rect::from_min_size(strip.min, vec2(cw, 3.0));
    painter.rect_filled(track, 0.0, Color32::from_white_alpha(40).gamma_multiply(alpha));
    painter.rect_filled(Rect::from_min_size(strip.min, vec2(cw * p, 3.0)), 0.0, rgb(0x1E, 0xC8, 0xFF, alpha));
    let msg = if p >= 1.0 { "Ready" } else { MESSAGES[((p * MESSAGES.len() as f32) as usize).min(MESSAGES.len() - 1)] };
    let font = FontId::proportional(12.5 * scale);
    painter.text(pos2(strip.left() + 14.0, strip.center().y + 1.5), Align2::LEFT_CENTER, msg, font.clone(), rgb(0xDC, 0xE8, 0xFA, alpha));
    painter.text(
        pos2(strip.right() - 14.0, strip.center().y + 1.5),
        Align2::RIGHT_CENTER,
        format!("{}%", (p * 100.0).round() as i32),
        font,
        rgb(0x96, 0xDC, 0xFF, alpha),
    );
}
