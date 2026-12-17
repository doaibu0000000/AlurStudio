//! Pure-Rust transparent RGBA PNG generator and vector card artwork renderer
//! for CapCut 10.0 `Stickers`, `Shapes`, `GIPHY`, and `AI generated` stickers.

use std::path::{Path, PathBuf};

use capcut_core::editor::EditorPalette;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Stroke, Vec2};
use timeline::{EditorWorkspaceState, StickerShapeKind, StickerVisualMotif};

use crate::app::rgb;

use super::{media_import, EditorUiState};

fn sticker_cache_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("alurstudio_sticker_cache");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    let (mut s1, mut s2) = (1u32, 0u32);
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}

fn push_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(payload);
    let mut crc_buf = Vec::with_capacity(4 + payload.len());
    crc_buf.extend_from_slice(tag);
    crc_buf.extend_from_slice(payload);
    out.extend_from_slice(&crc32_ieee(&crc_buf).to_be_bytes());
}

/// Encodes `rgba` (`width * height * 4` bytes) into a standard transparent PNG file.
pub(super) fn write_rgba_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> bool {
    let row_bytes = (width as usize) * 4;
    if rgba.len() != row_bytes * (height as usize) || width == 0 || height == 0 {
        return false;
    }
    let mut raw = Vec::with_capacity((1 + row_bytes) * (height as usize));
    for y in 0..(height as usize) {
        raw.push(0); // Filter type 0 (None)
        let start = y * row_bytes;
        raw.extend_from_slice(&rgba[start..start + row_bytes]);
    }

    // Valid zlib stream using uncompressed DEFLATE stored blocks (<= 65535 bytes each).
    let mut zlib = Vec::with_capacity(raw.len() + 32);
    zlib.push(0x78);
    zlib.push(0x01);
    let mut offset = 0usize;
    while offset < raw.len() {
        let remain = raw.len() - offset;
        let blk_len = remain.min(65_535);
        let is_final = if offset + blk_len >= raw.len() { 1u8 } else { 0u8 };
        zlib.push(is_final);
        let len16 = blk_len as u16;
        zlib.extend_from_slice(&len16.to_le_bytes());
        zlib.extend_from_slice(&(!len16).to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + blk_len]);
        offset += blk_len;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 128);
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    push_png_chunk(&mut png, b"IHDR", &ihdr);
    push_png_chunk(&mut png, b"IDAT", &zlib);
    push_png_chunk(&mut png, b"IEND", &[]);
    std::fs::write(path, &png).is_ok()
}

struct RgbaCanvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl RgbaCanvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![0u8; w * h * 4],
        }
    }

    fn blend_pixel(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let idx = ((y as usize) * self.w + (x as usize)) * 4;
        let sa = f32::from(rgba[3]) / 255.0;
        let inv = 1.0 - sa;
        self.px[idx] = (f32::from(rgba[0]) * sa + f32::from(self.px[idx]) * inv) as u8;
        self.px[idx + 1] = (f32::from(rgba[1]) * sa + f32::from(self.px[idx + 1]) * inv) as u8;
        self.px[idx + 2] = (f32::from(rgba[2]) * sa + f32::from(self.px[idx + 2]) * inv) as u8;
        let out_a = (sa + (f32::from(self.px[idx + 3]) / 255.0) * inv).min(1.0);
        self.px[idx + 3] = (out_a * 255.0).round() as u8;
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, rgba: [u8; 4]) {
        let min_x = (cx - r - 1.0).floor() as i32;
        let max_x = (cx + r + 1.0).ceil() as i32;
        let min_y = (cy - r - 1.0).floor() as i32;
        let max_y = (cy + r + 1.0).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let d = ((x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy)) - r;
                if d <= 0.5 {
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    self.blend_pixel(
                        x,
                        y,
                        [rgba[0], rgba[1], rgba[2], (f32::from(rgba[3]) * cov) as u8],
                    );
                }
            }
        }
    }

    fn fill_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rgba: [u8; 4]) {
        for y in (y0.floor() as i32)..=(y1.ceil() as i32) {
            for x in (x0.floor() as i32)..=(x1.ceil() as i32) {
                self.blend_pixel(x, y, rgba);
            }
        }
    }

    fn draw_segment(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, rgba: [u8; 4]) {
        let dist = (x1 - x0).hypot(y1 - y0).max(1.0);
        let steps = (dist * 2.0).ceil() as usize;
        for i in 0..=steps {
            let t = (i as f32) / (steps as f32);
            let px = x0 + (x1 - x0) * t;
            let py = y0 + (y1 - y0) * t;
            self.fill_circle(px, py, radius, rgba);
        }
    }

    fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, stroke_half: f32, rgba: [u8; 4]) {
        let outer = r + stroke_half + 1.0;
        let min_x = (cx - outer).floor() as i32;
        let max_x = (cx + outer).ceil() as i32;
        let min_y = (cy - outer).floor() as i32;
        let max_y = (cy + outer).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let d = ((x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) - r).abs() - stroke_half;
                if d <= 0.5 {
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    self.blend_pixel(
                        x,
                        y,
                        [rgba[0], rgba[1], rgba[2], (f32::from(rgba[3]) * cov) as u8],
                    );
                }
            }
        }
    }
}

fn rasterize_sticker_rgba(size: usize, motif: StickerVisualMotif, accent: [u8; 3]) -> Vec<u8> {
    let mut c = RgbaCanvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    let col = [accent[0], accent[1], accent[2], 255];
    let white = [255, 255, 255, 255];
    let dark = [28, 28, 34, 255];

    match motif {
        StickerVisualMotif::ShapeOutline(shape) => {
            let sw = s * 0.025;
            match shape {
                StickerShapeKind::Square => {
                    let pad = s * 0.22;
                    c.draw_segment(pad, pad, s - pad, pad, sw, col);
                    c.draw_segment(s - pad, pad, s - pad, s - pad, sw, col);
                    c.draw_segment(s - pad, s - pad, pad, s - pad, sw, col);
                    c.draw_segment(pad, s - pad, pad, pad, sw, col);
                }
                StickerShapeKind::Circle => c.stroke_circle(cx, cy, s * 0.28, sw, col),
                StickerShapeKind::Triangle => {
                    let p0 = (cx, s * 0.20);
                    let p1 = (s * 0.80, s * 0.78);
                    let p2 = (s * 0.20, s * 0.78);
                    c.draw_segment(p0.0, p0.1, p1.0, p1.1, sw, col);
                    c.draw_segment(p1.0, p1.1, p2.0, p2.1, sw, col);
                    c.draw_segment(p2.0, p2.1, p0.0, p0.1, sw, col);
                }
                StickerShapeKind::Parallelogram => {
                    c.draw_segment(s * 0.28, s * 0.26, s * 0.82, s * 0.26, sw, col);
                    c.draw_segment(s * 0.82, s * 0.26, s * 0.72, s * 0.74, sw, col);
                    c.draw_segment(s * 0.72, s * 0.74, s * 0.18, s * 0.74, sw, col);
                    c.draw_segment(s * 0.18, s * 0.74, s * 0.28, s * 0.26, sw, col);
                }
                StickerShapeKind::Trapezoid => {
                    c.draw_segment(s * 0.30, s * 0.26, s * 0.70, s * 0.26, sw, col);
                    c.draw_segment(s * 0.70, s * 0.26, s * 0.82, s * 0.74, sw, col);
                    c.draw_segment(s * 0.82, s * 0.74, s * 0.18, s * 0.74, sw, col);
                    c.draw_segment(s * 0.18, s * 0.74, s * 0.30, s * 0.26, sw, col);
                }
                StickerShapeKind::Line => {
                    c.draw_segment(s * 0.16, cy, s * 0.84, cy, sw * 1.1, col);
                }
                StickerShapeKind::Arrow => {
                    c.draw_segment(s * 0.18, cy, s * 0.78, cy, sw, col);
                    c.draw_segment(s * 0.58, s * 0.32, s * 0.80, cy, sw, col);
                    c.draw_segment(s * 0.58, s * 0.68, s * 0.80, cy, sw, col);
                }
                StickerShapeKind::AnchorBox => {
                    let pad = s * 0.24;
                    c.draw_segment(pad, pad, s - pad, pad, sw, col);
                    c.draw_segment(s - pad, pad, s - pad, s - pad, sw, col);
                    c.draw_segment(s - pad, s - pad, pad, s - pad, sw, col);
                    c.draw_segment(pad, s - pad, pad, pad, sw, col);
                    c.fill_circle(cx + s * 0.14, cy + s * 0.14, s * 0.08, col);
                }
            }
        }
        StickerVisualMotif::HeartSparkle => {
            c.fill_circle(cx - s * 0.13, cy - s * 0.06, s * 0.16, col);
            c.fill_circle(cx + s * 0.13, cy - s * 0.06, s * 0.16, col);
            c.draw_segment(cx - s * 0.22, cy + s * 0.02, cx, cy + s * 0.28, s * 0.11, col);
            c.draw_segment(cx + s * 0.22, cy + s * 0.02, cx, cy + s * 0.28, s * 0.11, col);
        }
        StickerVisualMotif::PanahArrow => {
            c.draw_segment(s * 0.14, cy, s * 0.82, cy, s * 0.055, col);
            c.draw_segment(s * 0.54, s * 0.24, s * 0.84, cy, s * 0.055, col);
            c.draw_segment(s * 0.54, s * 0.76, s * 0.84, cy, s * 0.055, col);
        }
        StickerVisualMotif::EqualizerBars => {
            let heights = [0.28, 0.54, 0.40, 0.64, 0.48, 0.30];
            let bw = s * 0.07;
            let gap = s * 0.03;
            let total = (heights.len() as f32) * (bw + gap) - gap;
            let sx = cx - total * 0.5;
            for (i, &h_r) in heights.iter().enumerate() {
                let x0 = sx + (i as f32) * (bw + gap);
                let bh = s * h_r;
                c.fill_rect(x0, s * 0.80 - bh, x0 + bw, s * 0.80, col);
            }
        }
        StickerVisualMotif::CupcakeCherry => {
            c.fill_rect(cx - s * 0.20, cy + s * 0.06, cx + s * 0.20, cy + s * 0.32, [218, 152, 86, 255]);
            c.fill_circle(cx, cy - s * 0.04, s * 0.22, col);
            c.fill_circle(cx, cy - s * 0.26, s * 0.07, [238, 48, 72, 255]);
        }
        _ => {
            c.fill_circle(cx, cy, s * 0.30, col);
            c.fill_circle(cx - s * 0.09, cy - s * 0.05, s * 0.04, dark);
            c.fill_circle(cx + s * 0.09, cy - s * 0.05, s * 0.04, dark);
            c.stroke_circle(cx, cy, s * 0.32, s * 0.02, white);
        }
    }
    c.px
}

/// Generates or reuses a cached transparent 160x160 PNG sticker file on disk.
pub(super) fn ensure_sticker_png(
    id: &str,
    motif: StickerVisualMotif,
    accent_rgb: [u8; 3],
) -> Option<(String, u32, u32)> {
    let size = 160u32;
    let png_path = sticker_cache_dir().join(format!("{id}.png"));
    if !png_path.is_file() {
        let rgba = rasterize_sticker_rgba(size as usize, motif, accent_rgb);
        if !write_rgba_png(&png_path, size, size, &rgba) {
            return None;
        }
    }
    Some((png_path.to_string_lossy().replace('\\', "/"), size, size))
}

/// Inserts a sticker PNG file onto the timeline overlay track (`track_index >= 1`)
/// at the active playhead and updates Player preview cache.
#[allow(clippy::too_many_arguments)]
pub(super) fn insert_sticker_png_to_overlay_track(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    path: String,
    file_name: String,
    duration_secs: f64,
    width: u32,
    height: u32,
    toast_title: &str,
    now: f64,
) {
    let was_empty = state.timeline_clips.is_empty();
    let ts = media_import::local_time_hms();
    if state
        .add_sticker_overlay_clip(
            path,
            file_name,
            duration_secs,
            width,
            height,
            state.timeline_playhead_secs,
            ts,
        )
        .is_some()
    {
        if was_empty {
            let (vp_w, left_m) = ui_state.timeline_viewport_metrics();
            state.zoom_for_first_clip_in_empty_timeline(vp_w, left_m);
            ui_state.timeline_scroll_x = 0.0;
        }
        ui_state.reset_player_cache();
        ui_state.show_toast(format!("Added sticker \"{toast_title}\" to track"), now);
    }
}

/// Paints crisp vector artwork inside a panel sticker preview card (`72×72` / `82×82`).
pub(super) fn paint_sticker_card_artwork(
    painter: &egui::Painter,
    rect: Rect,
    motif: StickerVisualMotif,
    accent_rgb: [u8; 3],
) {
    let col = Color32::from_rgb(accent_rgb[0], accent_rgb[1], accent_rgb[2]);
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.30;
    let st = Stroke::new(1.7, col);

    match motif {
        StickerVisualMotif::ShapeOutline(shape) => match shape {
            StickerShapeKind::Square => {
                painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(r * 1.9)), CornerRadius::ZERO, st, egui::StrokeKind::Inside);
            }
            StickerShapeKind::Circle => {
                painter.circle_stroke(c, r, st);
            }
            StickerShapeKind::Triangle => {
                let p0 = Pos2::new(c.x, c.y - r);
                let p1 = Pos2::new(c.x + r * 0.95, c.y + r * 0.8);
                let p2 = Pos2::new(c.x - r * 0.95, c.y + r * 0.8);
                painter.line_segment([p0, p1], st);
                painter.line_segment([p1, p2], st);
                painter.line_segment([p2, p0], st);
            }
            StickerShapeKind::Parallelogram => {
                let a = Pos2::new(c.x - r * 0.65, c.y - r * 0.72);
                let b = Pos2::new(c.x + r * 0.95, c.y - r * 0.72);
                let d = Pos2::new(c.x + r * 0.65, c.y + r * 0.72);
                let e = Pos2::new(c.x - r * 0.95, c.y + r * 0.72);
                painter.line_segment([a, b], st);
                painter.line_segment([b, d], st);
                painter.line_segment([d, e], st);
                painter.line_segment([e, a], st);
            }
            StickerShapeKind::Trapezoid => {
                let a = Pos2::new(c.x - r * 0.55, c.y - r * 0.72);
                let b = Pos2::new(c.x + r * 0.55, c.y - r * 0.72);
                let d = Pos2::new(c.x + r * 0.95, c.y + r * 0.72);
                let e = Pos2::new(c.x - r * 0.95, c.y + r * 0.72);
                painter.line_segment([a, b], st);
                painter.line_segment([b, d], st);
                painter.line_segment([d, e], st);
                painter.line_segment([e, a], st);
            }
            StickerShapeKind::Line => {
                painter.line_segment([Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)], st);
            }
            StickerShapeKind::Arrow => {
                painter.line_segment([Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)], st);
                painter.line_segment([Pos2::new(c.x + r * 0.35, c.y - r * 0.55), Pos2::new(c.x + r, c.y)], st);
                painter.line_segment([Pos2::new(c.x + r * 0.35, c.y + r * 0.55), Pos2::new(c.x + r, c.y)], st);
            }
            StickerShapeKind::AnchorBox => {
                painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(r * 1.65)), CornerRadius::ZERO, st, egui::StrokeKind::Inside);
                painter.circle_filled(Pos2::new(c.x + r * 0.5, c.y + r * 0.5), 3.0, rgb(EditorPalette::BRAND_CYAN));
            }
        },
        StickerVisualMotif::EqualizerBars => {
            let heights = [0.35_f32, 0.7, 0.5, 0.85, 0.6, 0.4];
            let bw = 4.0_f32;
            let gap = 2.0_f32;
            let sx = c.x - (heights.len() as f32 * (bw + gap) - gap) * 0.5;
            for (i, &h) in heights.iter().enumerate() {
                let bx = sx + (i as f32) * (bw + gap);
                let bh = r * 1.6 * h;
                painter.rect_filled(Rect::from_min_size(Pos2::new(bx, c.y + r * 0.8 - bh), Vec2::new(bw, bh)), CornerRadius::same(1), col);
            }
        }
        StickerVisualMotif::PanahArrow => {
            let thick = Stroke::new(3.0, col);
            painter.line_segment([Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)], thick);
            painter.line_segment([Pos2::new(c.x + r * 0.2, c.y - r * 0.65), Pos2::new(c.x + r, c.y)], thick);
            painter.line_segment([Pos2::new(c.x + r * 0.2, c.y + r * 0.65), Pos2::new(c.x + r, c.y)], thick);
        }
        StickerVisualMotif::ShopNowTag => {
            let pill = Rect::from_center_size(c, Vec2::new(r * 2.3, r * 0.95));
            painter.rect_filled(pill, CornerRadius::same(6), col);
            painter.text(pill.center(), Align2::CENTER_CENTER, "Shop Now", FontId::new(9.0, FontFamily::Proportional), Color32::WHITE);
        }
        StickerVisualMotif::NeonSubscribe => {
            let pill = Rect::from_center_size(c, Vec2::new(r * 2.3, r * 0.95));
            painter.rect_filled(pill, CornerRadius::same(10), col);
            painter.text(pill.center(), Align2::CENTER_CENTER, "Subscribe", FontId::new(8.5, FontFamily::Proportional), Color32::WHITE);
        }
        StickerVisualMotif::HeartSparkle => {
            painter.circle_filled(Pos2::new(c.x - r * 0.35, c.y - r * 0.18), r * 0.48, col);
            painter.circle_filled(Pos2::new(c.x + r * 0.35, c.y - r * 0.18), r * 0.48, col);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - r * 0.78, c.y - r * 0.02),
                    Pos2::new(c.x + r * 0.78, c.y - r * 0.02),
                    Pos2::new(c.x, c.y + r * 0.85),
                ],
                col,
                Stroke::NONE,
            ));
        }
        _ => {
            painter.circle_filled(c, r * 0.82, col);
            let sym = match motif {
                StickerVisualMotif::GiftRibbon => "🎁",
                StickerVisualMotif::CherryBlossom => "❀",
                StickerVisualMotif::EmojiChef => "☺",
                StickerVisualMotif::Snowflake => "❄",
                StickerVisualMotif::WeatherSun => "☀",
                StickerVisualMotif::WeatherCloud => "☁",
                StickerVisualMotif::CupcakeCherry => "🧁",
                StickerVisualMotif::AnimalPuppy | StickerVisualMotif::AnimalCat => "🐾",
                StickerVisualMotif::MusicNote => "♪",
                _ => "✦",
            };
            painter.text(c, Align2::CENTER_CENTER, sym, FontId::new(15.0, FontFamily::Proportional), Color32::from_rgb(0x18, 0x18, 0x1E));
        }
    }
}
