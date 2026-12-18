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
    paint_cached_rgba_thumbnail_dims(
        ui,
        rect,
        uv,
        cache_salt,
        tex_prefix,
        key_id,
        size,
        size,
        rasterize,
    );
}

/// Uploads and renders a cached rectangular RGBA texture inside `rect` using `egui` linear filtering.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_cached_rgba_thumbnail_dims(
    ui: &egui::Ui,
    rect: Rect,
    uv: Rect,
    cache_salt: &'static str,
    tex_prefix: &'static str,
    key_id: &'static str,
    width: usize,
    height: usize,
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
            let image = ColorImage::from_rgba_unmultiplied([width, height], &rgba);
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
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl PixelCanvas {
    pub fn new(size: usize) -> Self {
        Self::new_rect(size, size)
    }

    pub fn new_rect(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; width * height * 4],
        }
    }

    pub fn fill_bilinear_gradient(
        &mut self,
        tl: [u8; 3],
        tr: [u8; 3],
        bl: [u8; 3],
        br: [u8; 3],
    ) {
        let dx_denom = (self.width.saturating_sub(1)).max(1) as f32;
        let dy_denom = (self.height.saturating_sub(1)).max(1) as f32;
        for y in 0..self.height {
            let ty = y as f32 / dy_denom;
            let lr = lerp_u8(tl[0], bl[0], ty);
            let lg = lerp_u8(tl[1], bl[1], ty);
            let lb = lerp_u8(tl[2], bl[2], ty);
            let rr = lerp_u8(tr[0], br[0], ty);
            let rg = lerp_u8(tr[1], br[1], ty);
            let rb = lerp_u8(tr[2], br[2], ty);
            for x in 0..self.width {
                let tx = x as f32 / dx_denom;
                let idx = (y * self.width + x) * 4;
                self.rgba[idx] = lerp_u8(lr, rr, tx);
                self.rgba[idx + 1] = lerp_u8(lg, rg, tx);
                self.rgba[idx + 2] = lerp_u8(lb, rb, tx);
                self.rgba[idx + 3] = 255;
            }
        }
    }

    pub fn fill_vertical_gradient(&mut self, top: [u8; 3], bottom: [u8; 3]) {
        let denom = (self.height.saturating_sub(1)).max(1) as f32;
        for y in 0..self.height {
            let t = y as f32 / denom;
            let r = lerp_u8(top[0], bottom[0], t);
            let g = lerp_u8(top[1], bottom[1], t);
            let b = lerp_u8(top[2], bottom[2], t);
            for x in 0..self.width {
                let idx = (y * self.width + x) * 4;
                self.rgba[idx] = r;
                self.rgba[idx + 1] = g;
                self.rgba[idx + 2] = b;
                self.rgba[idx + 3] = 255;
            }
        }
    }

    pub fn blend_pixel(&mut self, x: usize, y: usize, col: [u8; 3], alpha: f32) {
        if x >= self.width || y >= self.height || alpha <= 0.001 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let idx = (y * self.width + x) * 4;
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
        let wf = self.width as f32;
        let hf = self.height as f32;
        let x0 = ((cx - radius) * wf).floor().max(0.0) as usize;
        let x1 = ((cx + radius) * wf).ceil().min(wf - 1.0) as usize;
        let y0 = ((cy - radius) * hf).floor().max(0.0) as usize;
        let y1 = ((cy + radius) * hf).ceil().min(hf - 1.0) as usize;
        let r = radius.max(0.001);
        for y in y0..=y1 {
            let py = (y as f32 + 0.5) / hf;
            for x in x0..=x1 {
                let px = (x as f32 + 0.5) / wf;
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
        let wf = self.width as f32;
        let hf = self.height as f32;
        let bound = rx.max(ry) + edge_soft.max(0.02) + 0.02;
        let x0 = ((cx - bound) * wf).floor().max(0.0) as usize;
        let x1 = ((cx + bound) * wf).ceil().min(wf - 1.0) as usize;
        let y0 = ((cy - bound) * hf).floor().max(0.0) as usize;
        let y1 = ((cy + bound) * hf).ceil().min(hf - 1.0) as usize;
        let (sin_a, cos_a) = angle_rad.sin_cos();
        let inv_rx = 1.0 / rx.max(0.001);
        let inv_ry = 1.0 / ry.max(0.001);
        for y in y0..=y1 {
            let dy = (y as f32 + 0.5) / hf - cy;
            for x in x0..=x1 {
                let dx = (x as f32 + 0.5) / wf - cx;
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
        let wf = self.width as f32;
        let hf = self.height as f32;
        let x0 = ((cx - rx - 2.0) * wf).floor().max(0.0) as usize;
        let x1 = ((cx + rx + 2.0) * wf).ceil().min(wf - 1.0) as usize;
        let y0 = ((cy - ry - 2.0) * hf).floor().max(0.0) as usize;
        let y1 = ((cy + ry + 2.0) * hf).ceil().min(hf - 1.0) as usize;
        for y in y0..=y1 {
            let ny = ((y as f32 + 0.5) / hf - cy) / ry.max(0.001);
            for x in x0..=x1 {
                let nx = ((x as f32 + 0.5) / wf - cx) / rx.max(0.001);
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
        let wf = self.width as f32;
        let hf = self.height as f32;
        let px0 = (x0 * wf).floor().clamp(0.0, wf) as usize;
        let px1 = (x1 * wf).ceil().clamp(0.0, wf) as usize;
        let py0 = (y0 * hf).floor().clamp(0.0, hf) as usize;
        let py1 = (y1 * hf).ceil().clamp(0.0, hf) as usize;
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
        let wf = self.width as f32;
        let hf = self.height as f32;
        let ref_dim = wf.min(hf);
        let r_px = (radius_norm * ref_dim).max(0.75);
        let pad_x = (r_px / wf) + 0.02;
        let pad_y = (r_px / hf) + 0.02;
        let min_x = ((x0.min(x1) - pad_x) * wf).floor().max(0.0) as usize;
        let max_x = ((x0.max(x1) + pad_x) * wf).ceil().min(wf - 1.0) as usize;
        let min_y = ((y0.min(y1) - pad_y) * hf).floor().max(0.0) as usize;
        let max_y = ((y0.max(y1) + pad_y) * hf).ceil().min(hf - 1.0) as usize;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len2 = (dx * dx + dy * dy).max(1e-6);

        for y in min_y..=max_y {
            let py = (y as f32 + 0.5) / hf;
            for x in min_x..=max_x {
                let px = (x as f32 + 0.5) / wf;
                let t = (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0);
                let dist_px = ((px - (x0 + t * dx)) * wf).hypot((py - (y0 + t * dy)) * hf);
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
        for y in 0..self.height {
            let gy = ((y as f32 + 0.5) % step) - step * 0.5;
            for x in 0..self.width {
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
        for y in 0..self.height {
            for x in 0..self.width {
                let rx = x.saturating_sub(shift_px);
                let bx = (x + shift_px).min(self.width.saturating_sub(1));
                let idx = (y * self.width + x) * 4;
                let r_src = orig[(y * self.width + rx) * 4];
                let b_src = orig[(y * self.width + bx) * 4 + 2];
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
        for y in 0..self.height {
            for x in 0..self.width {
                let h = ((x as u32).wrapping_mul(374_761_393))
                    ^ ((y as u32).wrapping_mul(668_265_263))
                    ^ 0x9E37_79B9;
                let mixed = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
                let delta = ((mixed >> 24) as i16 % span) - amplitude;
                let idx = (y * self.width + x) * 4;
                self.rgba[idx] = (i16::from(self.rgba[idx]) + delta).clamp(0, 255) as u8;
                self.rgba[idx + 1] = (i16::from(self.rgba[idx + 1]) + delta).clamp(0, 255) as u8;
                self.rgba[idx + 2] = (i16::from(self.rgba[idx + 2]) + delta).clamp(0, 255) as u8;
            }
        }
    }

    pub fn apply_bottom_vignette(&mut self, max_darken: f32) {
        let start_y = (self.height as f32 * 0.68) as usize;
        let span = (self.height.saturating_sub(start_y)).max(1) as f32;
        for y in start_y..self.height {
            let t = (y - start_y) as f32 / span;
            let dark = t * t * max_darken;
            for x in 0..self.width {
                self.blend_pixel(x, y, [8, 10, 12], dark);
            }
        }
    }

    pub fn apply_rounded_corners(&mut self, radius: f32) {
        let r = radius.max(2.0);
        let wf = self.width as f32;
        let hf = self.height as f32;
        for y in 0..self.height {
            let py = y as f32 + 0.5;
            for x in 0..self.width {
                let px = x as f32 + 0.5;
                let cx = px.clamp(r, wf - r);
                let cy = py.clamp(r, hf - r);
                let dist = (px - cx).hypot(py - cy);
                let idx = (y * self.width + x) * 4 + 3;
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
