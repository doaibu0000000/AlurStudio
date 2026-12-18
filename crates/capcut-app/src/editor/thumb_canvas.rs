//! Pure-Rust supersampled RGBA drawing primitives shared by `Filters` and `Effects`
//! `144x144` thumbnail generators.

use std::collections::HashMap;

use eframe::egui::{self, Color32, ColorImage, Rect, TextureHandle, TextureOptions};

/// Linearly interpolates between two `u8` channel values by `t in [0.0, 1.0]`.
pub(super) fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (f32::from(a) + (f32::from(b) - f32::from(a)) * t.clamp(0.0, 1.0))
        .round()
        .clamp(0.0, 255.0) as u8
}

/// Shared per-panel texture cache for 144x144 generated RGBA card thumbnails.
#[derive(Clone, Default)]
struct ThumbTextureCache {
    textures: HashMap<&'static str, TextureHandle>,
}

/// Uploads and renders a cached square RGBA texture inside `rect` using `egui` linear filtering.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_cached_rgba_thumbnail(
    ui: &egui::Ui,
    rect: Rect,
    uv: Rect,
    cache_salt: &'static str,
    tex_prefix: &'static str,
    key_id: &'static str,
    size: usize,
    rasterize: impl FnOnce() -> Vec<u8>,
) {
    if !rect.is_positive() {
        return;
    }
    let ctx = ui.ctx();
    let cache_id = egui::Id::NULL.with(cache_salt);
    let tex_id = {
        let mut cache = ctx
            .data(|d| d.get_temp::<ThumbTextureCache>(cache_id))
            .unwrap_or_default();
        let tex = cache.textures.entry(key_id).or_insert_with(|| {
            let rgba = rasterize();
            let image = ColorImage::from_rgba_unmultiplied([size, size], &rgba);
            ctx.load_texture(format!("{tex_prefix}{key_id}"), image, TextureOptions::LINEAR)
        });
        let id = tex.id();
        ctx.data_mut(|d| d.insert_temp(cache_id, cache));
        id
    };
    ui.painter().image(tex_id, rect, uv, Color32::WHITE);
}

/// Offscreen RGBA pixel buffer with antialiased normalized coordinates (`[0.0, 1.0]`).
pub(super) struct PixelCanvas {
    pub size: usize,
    pub rgba: Vec<u8>,
}

impl PixelCanvas {
    pub fn new(size: usize) -> Self {
        Self {
            size,
            rgba: vec![0; size * size * 4],
        }
    }

    pub fn fill_bilinear_gradient(
        &mut self,
        tl: [u8; 3],
        tr: [u8; 3],
        bl: [u8; 3],
        br: [u8; 3],
    ) {
        let denom = (self.size.saturating_sub(1)).max(1) as f32;
        for y in 0..self.size {
            let ty = y as f32 / denom;
            let lr = lerp_u8(tl[0], bl[0], ty);
            let lg = lerp_u8(tl[1], bl[1], ty);
            let lb = lerp_u8(tl[2], bl[2], ty);
            let rr = lerp_u8(tr[0], br[0], ty);
            let rg = lerp_u8(tr[1], br[1], ty);
            let rb = lerp_u8(tr[2], br[2], ty);
            for x in 0..self.size {
                let tx = x as f32 / denom;
                let idx = (y * self.size + x) * 4;
                self.rgba[idx] = lerp_u8(lr, rr, tx);
                self.rgba[idx + 1] = lerp_u8(lg, rg, tx);
                self.rgba[idx + 2] = lerp_u8(lb, rb, tx);
                self.rgba[idx + 3] = 255;
            }
        }
    }

    pub fn fill_vertical_gradient(&mut self, top: [u8; 3], bottom: [u8; 3]) {
        let denom = (self.size.saturating_sub(1)).max(1) as f32;
        for y in 0..self.size {
            let t = y as f32 / denom;
            let r = lerp_u8(top[0], bottom[0], t);
            let g = lerp_u8(top[1], bottom[1], t);
            let b = lerp_u8(top[2], bottom[2], t);
            for x in 0..self.size {
                let idx = (y * self.size + x) * 4;
                self.rgba[idx] = r;
                self.rgba[idx + 1] = g;
                self.rgba[idx + 2] = b;
                self.rgba[idx + 3] = 255;
            }
        }
    }

    pub fn blend_pixel(&mut self, x: usize, y: usize, col: [u8; 3], alpha: f32) {
        if x >= self.size || y >= self.size || alpha <= 0.001 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let idx = (y * self.size + x) * 4;
        self.rgba[idx] = lerp_u8(self.rgba[idx], col[0], a);
        self.rgba[idx + 1] = lerp_u8(self.rgba[idx + 1], col[1], a);
        self.rgba[idx + 2] = lerp_u8(self.rgba[idx + 2], col[2], a);
        self.rgba[idx + 3] = 255;
    }

    pub fn blend_radial_glow(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        col: [u8; 3],
        peak_alpha: f32,
    ) {
        let s = self.size as f32;
        let x0 = ((cx - radius) * s).floor().max(0.0) as usize;
        let x1 = ((cx + radius) * s).ceil().min(s - 1.0) as usize;
        let y0 = ((cy - radius) * s).floor().max(0.0) as usize;
        let y1 = ((cy + radius) * s).ceil().min(s - 1.0) as usize;
        let r = radius.max(0.001);
        for y in y0..=y1 {
            let py = (y as f32 + 0.5) / s;
            for x in x0..=x1 {
                let px = (x as f32 + 0.5) / s;
                let d = ((px - cx).hypot(py - cy) / r).clamp(0.0, 1.0);
                if d < 1.0 {
                    let falloff = (1.0 - d * d) * (1.0 - d);
                    self.blend_pixel(x, y, col, falloff * peak_alpha);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn blend_rotated_ellipse(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        angle_rad: f32,
        edge_soft: f32,
        col: [u8; 3],
        alpha: f32,
    ) {
        let s = self.size as f32;
        let bound = rx.max(ry) + edge_soft.max(0.02) + 0.02;
        let x0 = ((cx - bound) * s).floor().max(0.0) as usize;
        let x1 = ((cx + bound) * s).ceil().min(s - 1.0) as usize;
        let y0 = ((cy - bound) * s).floor().max(0.0) as usize;
        let y1 = ((cy + bound) * s).ceil().min(s - 1.0) as usize;
        let (sin_a, cos_a) = angle_rad.sin_cos();
        let inv_rx = 1.0 / rx.max(0.001);
        let inv_ry = 1.0 / ry.max(0.001);
        for y in y0..=y1 {
            let dy = (y as f32 + 0.5) / s - cy;
            for x in x0..=x1 {
                let dx = (x as f32 + 0.5) / s - cx;
                let nx = (dx * cos_a + dy * sin_a) * inv_rx;
                let ny = (-dx * sin_a + dy * cos_a) * inv_ry;
                let d = (nx * nx + ny * ny).sqrt();
                if d <= 1.0 + edge_soft {
                    let cov = if edge_soft <= 0.001 {
                        if d <= 1.0 { 1.0 } else { 0.0 }
                    } else {
                        ((1.0 + edge_soft - d) / (2.0 * edge_soft)).clamp(0.0, 1.0)
                    };
                    self.blend_pixel(x, y, col, cov * alpha);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn blend_ellipse(
        &mut self,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        edge_soft: f32,
        col: [u8; 3],
        alpha: f32,
    ) {
        let s = self.size as f32;
        let x0 = ((cx - rx - 2.0) * s).floor().max(0.0) as usize;
        let x1 = ((cx + rx + 2.0) * s).ceil().min(s - 1.0) as usize;
        let y0 = ((cy - ry - 2.0) * s).floor().max(0.0) as usize;
        let y1 = ((cy + ry + 2.0) * s).ceil().min(s - 1.0) as usize;
        for y in y0..=y1 {
            let ny = ((y as f32 + 0.5) / s - cy) / ry.max(0.001);
            for x in x0..=x1 {
                let nx = ((x as f32 + 0.5) / s - cx) / rx.max(0.001);
                let d = (nx * nx + ny * ny).sqrt();
                if d <= 1.0 + edge_soft {
                    let cov = if edge_soft <= 0.001 {
                        if d <= 1.0 { 1.0 } else { 0.0 }
                    } else {
                        ((1.0 + edge_soft - d) / (2.0 * edge_soft)).clamp(0.0, 1.0)
                    };
                    self.blend_pixel(x, y, col, cov * alpha);
                }
            }
        }
    }

    pub fn fill_norm_rect(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        col: [u8; 3],
        alpha: f32,
    ) {
        let s = self.size as f32;
        let px0 = (x0 * s).floor().clamp(0.0, s) as usize;
        let px1 = (x1 * s).ceil().clamp(0.0, s) as usize;
        let py0 = (y0 * s).floor().clamp(0.0, s) as usize;
        let py1 = (y1 * s).ceil().clamp(0.0, s) as usize;
        for y in py0..py1 {
            for x in px0..px1 {
                self.blend_pixel(x, y, col, alpha);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn blend_segment(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        radius_norm: f32,
        col: [u8; 3],
        alpha: f32,
    ) {
        let s = self.size as f32;
        let r_px = (radius_norm * s).max(0.75);
        let pad = (r_px / s) + 0.02;
        let min_x = ((x0.min(x1) - pad) * s).floor().max(0.0) as usize;
        let max_x = ((x0.max(x1) + pad) * s).ceil().min(s - 1.0) as usize;
        let min_y = ((y0.min(y1) - pad) * s).floor().max(0.0) as usize;
        let max_y = ((y0.max(y1) + pad) * s).ceil().min(s - 1.0) as usize;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len2 = (dx * dx + dy * dy).max(1e-6);

        for y in min_y..=max_y {
            let py = (y as f32 + 0.5) / s;
            for x in min_x..=max_x {
                let px = (x as f32 + 0.5) / s;
                let t = (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0);
                let dist_px = ((px - (x0 + t * dx)).hypot(py - (y0 + t * dy))) * s;
                let cov = ((r_px + 0.7 - dist_px) / 1.4).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(x, y, col, cov * alpha);
                }
            }
        }
    }

    pub fn apply_halftone_dot_grid(
        &mut self,
        spacing_px: f32,
        dot_radius_px: f32,
        col: [u8; 3],
        alpha: f32,
    ) {
        let step = spacing_px.max(3.0);
        for y in 0..self.size {
            let gy = ((y as f32 + 0.5) % step) - step * 0.5;
            for x in 0..self.size {
                let gx = ((x as f32 + 0.5) % step) - step * 0.5;
                let dist = gx.hypot(gy);
                if dist <= dot_radius_px + 0.6 {
                    let cov = ((dot_radius_px + 0.6 - dist) / 1.2).clamp(0.0, 1.0);
                    self.blend_pixel(x, y, col, cov * alpha);
                }
            }
        }
    }

    pub fn apply_rgb_edge_split(&mut self, shift_px: usize, mix: f32) {
        if shift_px == 0 || mix <= 0.001 {
            return;
        }
        let orig = self.rgba.clone();
        let m = mix.clamp(0.0, 1.0);
        for y in 0..self.size {
            for x in 0..self.size {
                let rx = x.saturating_sub(shift_px);
                let bx = (x + shift_px).min(self.size.saturating_sub(1));
                let idx = (y * self.size + x) * 4;
                let r_src = orig[(y * self.size + rx) * 4];
                let b_src = orig[(y * self.size + bx) * 4 + 2];
                self.rgba[idx] = lerp_u8(orig[idx], r_src, m);
                self.rgba[idx + 2] = lerp_u8(orig[idx + 2], b_src, m);
            }
        }
    }

    pub fn apply_subtle_film_grain(&mut self, amplitude: i16) {
        if amplitude <= 0 {
            return;
        }
        let span = amplitude * 2 + 1;
        for y in 0..self.size {
            for x in 0..self.size {
                let h = ((x as u32).wrapping_mul(374_761_393))
                    ^ ((y as u32).wrapping_mul(668_265_263))
                    ^ 0x9E37_79B9;
                let mixed = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
                let delta = ((mixed >> 24) as i16 % span) - amplitude;
                let idx = (y * self.size + x) * 4;
                self.rgba[idx] = (i16::from(self.rgba[idx]) + delta).clamp(0, 255) as u8;
                self.rgba[idx + 1] = (i16::from(self.rgba[idx + 1]) + delta).clamp(0, 255) as u8;
                self.rgba[idx + 2] = (i16::from(self.rgba[idx + 2]) + delta).clamp(0, 255) as u8;
            }
        }
    }

    pub fn apply_bottom_vignette(&mut self, max_darken: f32) {
        let start_y = (self.size as f32 * 0.68) as usize;
        let span = (self.size.saturating_sub(start_y)).max(1) as f32;
        for y in start_y..self.size {
            let t = (y - start_y) as f32 / span;
            let dark = t * t * max_darken;
            for x in 0..self.size {
                self.blend_pixel(x, y, [8, 10, 12], dark);
            }
        }
    }

    pub fn apply_rounded_corners(&mut self, radius: f32) {
        let r = radius.max(2.0);
        let s = self.size as f32;
        for y in 0..self.size {
            let py = y as f32 + 0.5;
            for x in 0..self.size {
                let px = x as f32 + 0.5;
                let cx = px.clamp(r, s - r);
                let cy = py.clamp(r, s - r);
                let dist = (px - cx).hypot(py - cy);
                let idx = (y * self.size + x) * 4 + 3;
                if dist > r + 0.7 {
                    self.rgba[idx] = 0;
                } else if dist > r - 0.7 {
                    let cov = ((r + 0.7 - dist) / 1.4).clamp(0.0, 1.0);
                    self.rgba[idx] = (f32::from(self.rgba[idx]) * cov).round() as u8;
                }
            }
        }
    }

    pub fn draw_bitmap_word(
        &mut self,
        word: &str,
        center_x: f32,
        center_y: f32,
        cell_norm: f32,
        col: [u8; 3],
        alpha: f32,
    ) {
        let glyphs: Vec<&[&str; 5]> = word
            .chars()
            .filter_map(|ch| match ch {
                'I' => Some(&["###", " # ", " # ", " # ", "###"]),
                'N' => Some(&["# #", "###", "###", "###", "# #"]),
                '4' => Some(&["# #", "# #", "###", "  #", "  #"]),
                'K' => Some(&["# #", "## ", "#  ", "## ", "# #"]),
                _ => None,
            })
            .collect();
        if glyphs.is_empty() {
            return;
        }
        let step = cell_norm * 4.2;
        let total_w = (glyphs.len() as f32) * step - cell_norm * 1.2;
        let start_x = center_x - total_w * 0.5;
        let start_y = center_y - cell_norm * 2.5;
        for (gi, rows) in glyphs.iter().enumerate() {
            let gx = start_x + (gi as f32) * step;
            for (ry, row) in rows.iter().enumerate() {
                for (rx, ch) in row.chars().enumerate() {
                    if ch == '#' {
                        let x0 = gx + (rx as f32) * cell_norm;
                        let y0 = start_y + (ry as f32) * cell_norm;
                        self.fill_norm_rect(x0, y0, x0 + cell_norm, y0 + cell_norm, col, alpha);
                    }
                }
            }
        }
    }
}
