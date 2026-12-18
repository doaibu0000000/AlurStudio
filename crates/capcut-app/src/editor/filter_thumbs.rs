//! Pure-Rust supersampled RGBA thumbnail generator and texture cache
//! for CapCut 10.0 Panel 1 `Filters` preview cards.

use std::collections::HashMap;

use eframe::egui::{self, Color32, ColorImage, Rect, TextureHandle, TextureOptions};
use timeline::{FilterColorGradeKind, FilterItemSpec, FilterThumbScene};

const THUMB_SIZE: usize = 144;

#[derive(Clone, Default)]
struct FilterThumbCache {
    textures: HashMap<&'static str, TextureHandle>,
}

fn cache_id() -> egui::Id {
    egui::Id::NULL.with("ed_filter_thumb_cache")
}

/// Renders the cached 144x144 RGBA raster thumbnail for a `FilterItemSpec` inside `rect`.
pub(super) fn paint_filter_raster_thumbnail(
    ui: &egui::Ui,
    rect: Rect,
    spec: &FilterItemSpec,
    uv: Rect,
) {
    if !rect.is_positive() {
        return;
    }
    let ctx = ui.ctx();
    let tex_id = {
        let mut cache = ctx
            .data(|d| d.get_temp::<FilterThumbCache>(cache_id()))
            .unwrap_or_default();
        let tex = cache.textures.entry(spec.id).or_insert_with(|| {
            let rgba = rasterize_filter_thumb_rgba(spec, THUMB_SIZE);
            let image = ColorImage::from_rgba_unmultiplied([THUMB_SIZE, THUMB_SIZE], &rgba);
            ctx.load_texture(format!("ed_flt_thumb_{}", spec.id), image, TextureOptions::LINEAR)
        });
        let id = tex.id();
        ctx.data_mut(|d| d.insert_temp(cache_id(), cache));
        id
    };
    ui.painter().image(tex_id, rect, uv, Color32::WHITE);
}

/// Builds a square RGBA thumbnail buffer (`size * size * 4`) with rounded corners
/// matching CapCut 10.0 `Filters` aesthetic previews.
pub(super) fn rasterize_filter_thumb_rgba(spec: &FilterItemSpec, size: usize) -> Vec<u8> {
    let mut canvas = PixelCanvas::new(size);
    match spec.thumb_scene() {
        FilterThumbScene::StudioTealPortrait => paint_studio_teal_portrait(&mut canvas),
        FilterThumbScene::RetroInnSign => paint_retro_inn_sign(&mut canvas),
        FilterThumbScene::DvBlueFashion => paint_dv_blue_fashion(&mut canvas),
        FilterThumbScene::CoastalSunhat => paint_coastal_sunhat(&mut canvas),
        FilterThumbScene::NoirFedoraPortrait => paint_noir_fedora_portrait(&mut canvas),
        FilterThumbScene::SunlitRippleFade => paint_sunlit_ripple_fade(&mut canvas),
        FilterThumbScene::CanyonSky => paint_canyon_sky(&mut canvas),
        FilterThumbScene::PalmTwilight => paint_palm_twilight(&mut canvas),
        FilterThumbScene::CarWindowCoast => paint_car_window_coast(&mut canvas),
        FilterThumbScene::ChristmasWarm
        | FilterThumbScene::NewYearSpark
        | FilterThumbScene::FoodEditorial
        | FilterThumbScene::NightNeonStreet
        | FilterThumbScene::SunsetHorizon
        | FilterThumbScene::MonochromePortrait
        | FilterThumbScene::RetroFilmCafe
        | FilterThumbScene::Clean4KPortrait
        | FilterThumbScene::GenericGrade => {
            paint_color_grade_scene(&mut canvas, spec.grade, spec.bg_rgb, spec.tint_rgb);
        }
    }
    canvas.apply_bottom_vignette(0.24);
    canvas.apply_subtle_film_grain(match spec.grade {
        FilterColorGradeKind::VintageGrain | FilterColorGradeKind::RetroCcd => 5,
        _ => 2,
    });
    canvas.apply_rounded_corners(size as f32 * 0.072);
    canvas.rgba
}

struct PixelCanvas {
    size: usize,
    rgba: Vec<u8>,
}

impl PixelCanvas {
    fn new(size: usize) -> Self {
        Self {
            size,
            rgba: vec![0; size * size * 4],
        }
    }

    fn fill_bilinear_gradient(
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

    fn blend_radial_glow(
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
    fn blend_rotated_ellipse(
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

    fn apply_subtle_film_grain(&mut self, amplitude: i16) {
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

    fn fill_vertical_gradient(&mut self, top: [u8; 3], bottom: [u8; 3]) {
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

    fn blend_pixel(&mut self, x: usize, y: usize, col: [u8; 3], alpha: f32) {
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

    fn blend_ellipse(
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

    fn fill_norm_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, col: [u8; 3], alpha: f32) {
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

    fn blend_segment(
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

    fn apply_bottom_vignette(&mut self, max_darken: f32) {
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

    fn apply_rounded_corners(&mut self, radius: f32) {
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
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (f32::from(a) + (f32::from(b) - f32::from(a)) * t.clamp(0.0, 1.0))
        .round()
        .clamp(0.0, 255.0) as u8
}

/// CapCut 10.0 `Cyber Horror`: cool pale teal-mint studio backdrop with dark jacket portrait.
fn paint_studio_teal_portrait(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([92, 122, 114], [148, 178, 168]);
    // Soft studio key glow around center-left
    c.blend_ellipse(0.46, 0.36, 0.44, 0.42, 0.35, [186, 212, 202], 0.55);
    // Dark winter coat shoulders + collar
    c.blend_ellipse(0.48, 1.02, 0.48, 0.36, 0.05, [18, 22, 24], 1.0);
    c.blend_ellipse(0.48, 0.68, 0.22, 0.14, 0.06, [30, 38, 38], 0.92);
    // Neck & face oval
    c.blend_ellipse(0.48, 0.52, 0.10, 0.16, 0.04, [174, 152, 140], 1.0);
    c.blend_ellipse(0.48, 0.29, 0.22, 0.25, 0.06, [72, 48, 42], 0.95);
    c.blend_ellipse(0.48, 0.32, 0.16, 0.20, 0.05, [214, 186, 172], 1.0);
    // Cool teal desaturated portrait grading & crisp brow/cheekbone shadow
    c.blend_ellipse(0.42, 0.29, 0.035, 0.022, 0.04, [64, 58, 56], 0.65);
    c.blend_ellipse(0.54, 0.29, 0.035, 0.022, 0.04, [64, 58, 56], 0.65);
    c.blend_ellipse(0.48, 0.41, 0.045, 0.020, 0.04, [134, 86, 82], 0.72);
    // Subtle dark collar highlights
    c.blend_segment(0.32, 0.70, 0.46, 0.96, 0.025, [36, 46, 46], 0.9);
    c.blend_segment(0.64, 0.70, 0.50, 0.96, 0.025, [36, 46, 46], 0.9);
}

/// CapCut 10.0 `Hardwood Record`: overcast faded coastal sky, towering palm fronds & warm vintage `INN` motel marquee.
fn paint_retro_inn_sign(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([168, 174, 178], [134, 138, 140]);
    c.blend_ellipse(0.5, 0.48, 0.55, 0.30, 0.45, [196, 198, 194], 0.35);
    // Signpost pole rising up into palm crown
    c.blend_segment(0.52, 0.16, 0.52, 0.98, 0.022, [74, 62, 54], 1.0);
    // Warm cream motel marquee boards (`INN`)
    c.fill_norm_rect(0.28, 0.46, 0.76, 0.62, [218, 206, 184], 0.96);
    c.fill_norm_rect(0.18, 0.66, 0.84, 0.75, [206, 192, 168], 0.94);
    // Warm retro rust-ochre border & center emblem
    c.blend_ellipse(0.52, 0.54, 0.16, 0.055, 0.05, [186, 118, 62], 0.92);
    c.fill_norm_rect(0.32, 0.51, 0.72, 0.54, [154, 92, 48], 0.55);
    // Tropical palm crown top-center
    c.blend_ellipse(0.51, 0.18, 0.12, 0.09, 0.08, [48, 42, 32], 0.95);
    for (dx, dy) in [
        (-0.22, -0.06),
        (-0.18, 0.09),
        (0.22, -0.05),
        (0.18, 0.10),
        (0.02, -0.14),
    ] {
        c.blend_segment(0.51, 0.16, 0.51 + dx, 0.16 + dy, 0.028, [54, 48, 36], 0.88);
    }
}

/// CapCut 10.0 `Old DV`: high-contrast cool cobalt/blue 90s flash editorial fashion frame.
fn paint_dv_blue_fashion(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([168, 204, 242], [68, 114, 174]);
    c.blend_ellipse(0.18, 0.24, 0.34, 0.38, 0.22, [232, 244, 255], 0.75);
    // Windblown silver-navy hair + tilted fashion portrait
    c.blend_ellipse(0.54, 0.28, 0.26, 0.24, 0.09, [28, 42, 72], 0.92);
    c.blend_ellipse(0.55, 0.26, 0.15, 0.17, 0.06, [186, 212, 242], 0.96);
    c.blend_ellipse(0.52, 0.24, 0.05, 0.04, 0.05, [76, 108, 162], 0.55);
    // Cool cobalt torso & dark slip dress silhouette
    c.blend_ellipse(0.46, 0.76, 0.24, 0.34, 0.06, [122, 164, 218], 0.95);
    c.blend_ellipse(0.46, 0.86, 0.24, 0.26, 0.05, [18, 28, 48], 0.96);
    c.blend_segment(0.32, 0.58, 0.44, 0.78, 0.018, [16, 24, 42], 0.95);
}

/// CapCut 10.0 `Airy Cool`: cyan ocean waves, cream beach sand, and wide-brim straw sunhat portrait.
fn paint_coastal_sunhat(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([142, 198, 222], [110, 168, 194]);
    // White coastal wave foam band
    c.fill_norm_rect(0.0, 0.36, 1.0, 0.42, [224, 240, 246], 0.68);
    // Sunlit sandy beach foreground
    c.fill_norm_rect(0.0, 0.42, 1.0, 1.0, [218, 212, 196], 0.96);
    c.blend_ellipse(0.5, 0.72, 0.62, 0.32, 0.40, [238, 232, 218], 0.55);
    // Lounging shoulder/arm & swimwear contour
    c.blend_ellipse(0.46, 0.72, 0.28, 0.16, 0.06, [198, 152, 126], 0.95);
    c.blend_ellipse(0.52, 0.70, 0.12, 0.10, 0.05, [76, 56, 44], 0.78);
    // Cream straw hat brim + darker braided crown + shaded face
    c.blend_ellipse(0.38, 0.44, 0.26, 0.13, 0.05, [232, 218, 182], 0.98);
    c.blend_ellipse(0.39, 0.36, 0.13, 0.09, 0.05, [212, 192, 150], 0.96);
    c.blend_ellipse(0.36, 0.54, 0.11, 0.10, 0.05, [192, 148, 124], 0.98);
    c.blend_ellipse(0.32, 0.54, 0.06, 0.09, 0.06, [44, 34, 30], 0.85);
}

/// CapCut 10.0 `Pulp Retro Film`: warm umber cinema backdrop, fedora hat, and moody amber suit portrait.
fn paint_noir_fedora_portrait(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([116, 52, 32], [148, 72, 38]);
    // Distant dark dusk horizon band
    c.fill_norm_rect(0.0, 0.56, 1.0, 1.0, [48, 24, 16], 0.88);
    // Crisp charcoal suit torso & notched lapels
    c.blend_ellipse(0.50, 0.96, 0.40, 0.38, 0.05, [22, 14, 12], 0.98);
    c.blend_segment(0.36, 0.62, 0.48, 0.94, 0.025, [12, 8, 8], 0.95);
    c.blend_segment(0.64, 0.62, 0.52, 0.94, 0.025, [12, 8, 8], 0.95);
    c.blend_ellipse(0.50, 0.64, 0.07, 0.12, 0.04, [156, 94, 64], 0.95);
    // Moodily lit face + iconic wide-brim fedora
    c.blend_ellipse(0.50, 0.42, 0.13, 0.16, 0.05, [168, 102, 68], 0.96);
    c.blend_ellipse(0.55, 0.44, 0.08, 0.13, 0.07, [52, 26, 18], 0.62);
    c.blend_ellipse(0.50, 0.29, 0.28, 0.055, 0.04, [24, 15, 13], 0.98);
    c.blend_ellipse(0.50, 0.20, 0.14, 0.11, 0.05, [28, 18, 15], 0.98);
}

/// CapCut 10.0 `CCD Fade`: soft matte sunlit water ripples with lifted analog beige highlights.
fn paint_sunlit_ripple_fade(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([142, 146, 142], [116, 122, 120]);
    // Soft sun-bleached ocean glints
    for (rx, ry, rw) in [
        (0.22, 0.24, 0.06),
        (0.74, 0.30, 0.05),
        (0.80, 0.64, 0.07),
        (0.18, 0.72, 0.06),
    ] {
        c.blend_ellipse(rx, ry, rw, 0.025, 0.06, [228, 224, 212], 0.68);
    }
    // Tilted backlit beach portrait catching warm CCD fade light
    c.blend_ellipse(0.56, 0.76, 0.28, 0.28, 0.07, [164, 138, 120], 0.94);
    c.blend_ellipse(0.56, 0.46, 0.16, 0.16, 0.06, [186, 154, 134], 0.96);
    c.blend_ellipse(0.46, 0.56, 0.16, 0.18, 0.08, [86, 70, 58], 0.85);
}

/// CapCut 10.0 `Aqua Film`: vibrant sapphire sky with white cumulus clouds over silhouetted desert rocks.
fn paint_canyon_sky(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([28, 114, 214], [96, 184, 240]);
    c.blend_ellipse(0.68, 0.52, 0.34, 0.18, 0.16, [240, 246, 255], 0.88);
    c.blend_ellipse(0.48, 0.60, 0.26, 0.14, 0.18, [228, 238, 250], 0.78);
    // Warm sunlit desert canyon wall left-bottom + dark boulder silhouette
    c.blend_ellipse(0.20, 0.86, 0.32, 0.34, 0.06, [118, 86, 56], 0.96);
    c.blend_ellipse(0.64, 0.94, 0.42, 0.20, 0.05, [34, 28, 24], 0.98);
}

/// CapCut 10.0 `Palm Dusk`: moody muted taupe-slate twilight with silhouetted tropical palm crown.
fn paint_palm_twilight(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([112, 102, 106], [62, 56, 62]);
    c.blend_ellipse(0.42, 0.42, 0.42, 0.28, 0.35, [154, 146, 146], 0.42);
    c.blend_segment(0.56, 0.48, 0.66, 0.98, 0.026, [34, 28, 30], 0.95);
    c.blend_ellipse(0.56, 0.44, 0.18, 0.14, 0.12, [40, 34, 36], 0.92);
    for (dx, dy) in [
        (-0.26, -0.06),
        (-0.22, 0.12),
        (0.26, -0.08),
        (0.24, 0.12),
        (0.02, -0.18),
    ] {
        c.blend_segment(0.56, 0.44, 0.56 + dx, 0.44 + dy, 0.032, [34, 28, 30], 0.88);
    }
}

/// CapCut 10.0 `Coastal Drive`: dark car window frame opening onto vibrant blue palm beach sky.
fn paint_car_window_coast(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([52, 152, 224], [142, 214, 248]);
    // Distant turquoise coast horizon + cloud bank
    c.blend_ellipse(0.68, 0.86, 0.44, 0.16, 0.22, [216, 242, 252], 0.72);
    // Fringing palm leaves upper right
    for (dx, dy) in [(-0.22, 0.12), (-0.16, 0.26), (-0.06, 0.32)] {
        c.blend_segment(0.96, 0.18, 0.96 + dx, 0.18 + dy, 0.030, [24, 58, 38], 0.92);
    }
    // Glossy dark car window A-pillar frame on left & top
    c.fill_norm_rect(0.0, 0.0, 0.22, 1.0, [20, 22, 26], 0.98);
    c.fill_norm_rect(0.0, 0.0, 1.0, 0.12, [22, 24, 28], 0.96);
    c.blend_ellipse(0.28, 0.38, 0.18, 0.48, 0.04, [24, 26, 30], 0.96);
    // Car mirror housing silhouette bottom left
    c.blend_ellipse(0.32, 0.88, 0.16, 0.16, 0.04, [16, 18, 22], 0.98);
}

fn paint_color_grade_scene(
    c: &mut PixelCanvas,
    grade: FilterColorGradeKind,
    bg_rgb: [u8; 3],
    tint_rgb: [u8; 3],
) {
    c.fill_bilinear_gradient(tint_rgb, bg_rgb, bg_rgb, tint_rgb);
    match grade {
        FilterColorGradeKind::Monochrome | FilterColorGradeKind::DigitalNoir => {
            c.fill_norm_rect(0.5, 0.0, 1.0, 1.0, [28, 30, 34], 0.72);
            c.blend_rotated_ellipse(0.50, 0.84, 0.34, 0.30, 0.08, 0.05, [22, 24, 28], 0.95);
            c.blend_ellipse(0.48, 0.38, 0.16, 0.20, 0.06, [212, 214, 220], 0.92);
        }
        FilterColorGradeKind::NightNeon => {
            for (bx, bw, bh) in [(0.16, 0.18, 0.56), (0.42, 0.20, 0.72), (0.70, 0.18, 0.50)] {
                c.fill_norm_rect(bx, 1.0 - bh, bx + bw, 1.0, [14, 18, 26], 0.95);
            }
            c.blend_segment(0.08, 0.54, 0.92, 0.54, 0.022, tint_rgb, 0.90);
            c.blend_radial_glow(0.50, 0.54, 0.38, tint_rgb, 0.52);
        }
        FilterColorGradeKind::WarmSun | FilterColorGradeKind::WarmCream => {
            c.blend_radial_glow(0.30, 0.26, 0.52, [252, 236, 198], 0.76);
            c.fill_norm_rect(0.0, 0.64, 1.0, 1.0, [74, 52, 38], 0.56);
            c.blend_ellipse(0.52, 0.54, 0.18, 0.22, 0.08, [228, 196, 174], 0.82);
        }
        FilterColorGradeKind::Early2000s | FilterColorGradeKind::FlashStudio => {
            c.blend_radial_glow(0.46, 0.36, 0.48, [252, 240, 248], 0.70);
            c.blend_ellipse(0.50, 0.78, 0.30, 0.30, 0.06, [34, 34, 42], 0.88);
            c.blend_ellipse(0.50, 0.40, 0.15, 0.19, 0.05, [238, 208, 196], 0.95);
        }
        _ => {
            c.blend_radial_glow(0.48, 0.34, 0.48, tint_rgb, 0.50);
            c.fill_norm_rect(0.0, 0.68, 1.0, 1.0, bg_rgb, 0.42);
            c.blend_ellipse(0.50, 0.82, 0.32, 0.28, 0.05, [28, 32, 38], 0.85);
            c.blend_ellipse(0.50, 0.42, 0.15, 0.19, 0.05, [218, 188, 172], 0.92);
        }
    }
}
