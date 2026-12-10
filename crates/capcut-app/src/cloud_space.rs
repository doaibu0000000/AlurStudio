//! CapCut Desktop 9.9 Cloud Space sign-in view (`My Space`) reconstructed via REA.
//!
//! Reproduces `HomePageNotLoginAnimation.qml` (`cloud_not_login.json`, 240×240, 60 fps,
//! 6.0s seamless loop) plus exact REA typography and `#00c1cd` action button geometry.

use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, TextureHandle, TextureOptions, Vec2};

use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::svg_icons::{rasterize_linear_rect, DrawOp};

const ANIM_DURATION_SECS: f64 = 361.0 / 60.0;
const CREATOR_SIGNIN_URL: &str = "https://github.com/doaibu0000000";

// Layer 7 (7% frosted card fill) + Layer 6 (card border + cyan cloud & dashed arc), 72×86
const CENTER_CARD_OPS: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M65 15.5L56.5 6.9C54.8 5.2 52.6 4.3 50.2 4.3L13.3 4.3C8.4 4.3 4.4 8.3 4.4 13.2L4.4 72.7C4.4 77.6 8.4 81.6 13.3 81.6L58.8 81.6C63.7 81.6 67.7 77.6 67.7 72.7L67.7 21.8C67.6 19.5 66.7 17.2 65 15.5Z", color: Color32::from_rgba_premultiplied(18, 18, 18, 18) },
    DrawOp::FillNonZero { path: "M65.05 15.55L56.54 6.99C54.87 5.31 52.59 4.36 50.22 4.36L13.27 4.36C8.35 4.36 4.36 8.35 4.36 13.27L4.36 72.73C4.36 77.65 8.35 81.64 13.27 81.64L36 81.64L36 80L13.27 80C9.26 80 6 76.74 6 72.73L6 13.27C6 9.26 9.26 6 13.27 6L50.22 6C52.16 6 54.02 6.77 55.38 8.15L63.89 16.7C65.24 18.07 66 19.91 66 21.83L66 72.73C66 76.74 62.74 80 58.73 80L36 80L36 81.64L58.73 81.64C63.65 81.64 67.64 77.65 67.64 72.73L67.64 21.83C67.64 19.48 66.71 17.22 65.05 15.55Z", color: Color32::from_rgb(57, 57, 58) },
    DrawOp::FillNonZero { path: "M36 30.7C40.1 30.7 43.6 33.6 44.4 37.4C48.2 38.3 51.1 41.7 51.1 45.8C51.1 50.6 47.2 54.5 42.4 54.5L42.3 54.5L29.5 54.5L29.4 54.5C24.6 54.5 20.7 50.6 20.7 45.8C20.7 41.7 23.6 38.2 27.4 37.4C28.4 33.6 31.9 30.7 36 30.7Z", color: Color32::from_rgb(0, 77, 82) },
    DrawOp::FillNonZero { path: "M36.6 40.7L36 40.2C35.8 40.5 35.6 40.7 35.4 41L36.1 41.5C36.2 41.1 36.4 40.9 36.6 40.7Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M34.9 47.8L34.1 48C34.2 48.3 34.3 48.7 34.4 49L35.1 48.7C35 48.4 34.9 48.1 34.9 47.8Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M35.5 49.5L34.8 49.9C35 50.2 35.1 50.5 35.3 50.8L36 50.3C35.8 50.1 35.7 49.8 35.5 49.5Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M36.8 39.4L37.3 40C37.5 39.8 37.8 39.6 38.1 39.4L37.6 38.7C37.3 38.9 37 39.2 36.8 39.4Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M36 51.6C36.2 51.9 36.5 52.1 36.7 52.3L37.2 51.7C37 51.5 36.7 51.3 36.5 51L36 51.6Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M40.5 37.5L40.7 38.3C41 38.2 41.3 38.2 41.6 38.1L41.5 37.3C41.1 37.3 40.8 37.4 40.5 37.5Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M34.6 45.9L33.8 45.9C33.8 46.2 33.8 46.6 33.9 46.9L34.7 46.8C34.7 46.5 34.6 46.2 34.6 45.9Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M35.5 42.2L34.8 41.8C34.6 42.1 34.5 42.4 34.4 42.8L35.1 43.1C35.3 42.8 35.4 42.5 35.5 42.2Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M38.5 38.2L38.9 38.9C39.2 38.8 39.5 38.6 39.8 38.5L39.5 37.7C39.1 37.9 38.8 38 38.5 38.2Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M34.9 44L34.1 43.8C34 44.1 34 44.5 33.9 44.8L34.7 44.9C34.7 44.6 34.8 44.3 34.9 44Z", color: Color32::from_rgb(0, 193, 205) },
    DrawOp::FillNonZero { path: "M44.45 37.45C43.56 33.61 40.12 30.73 36 30.73C31.88 30.73 28.44 33.61 27.55 37.45C23.7 38.34 20.83 41.78 20.83 45.9C20.83 50.69 24.71 54.57 29.5 54.57C29.53 54.57 29.56 54.57 29.59 54.57L34.48 54.57L34.48 52.57L29.5 52.57C25.82 52.57 22.83 49.58 22.83 45.9C22.83 42.74 25.04 40.08 28 39.4L29.22 39.12L29.5 37.9C30.18 34.94 32.84 32.73 36 32.73C39.16 32.73 41.82 34.94 42.5 37.9L42.78 39.12L44 39.4C46.96 40.08 49.17 42.74 49.17 45.9C49.17 49.58 46.18 52.57 42.5 52.57L34.46 52.57L34.46 54.57L42.41 54.57C42.44 54.57 42.47 54.57 42.5 54.57C47.29 54.57 51.17 50.69 51.17 45.9C51.17 41.78 48.3 38.34 44.45 37.45Z", color: Color32::from_rgb(0, 193, 205) },
];

// Layer 1: bottom-left desktop tower (40×60, local origin offset (-20, -30))
const TOWER_OPS: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M32.33 45.62L32.33 47.26C32.33 47.72 31.96 48.08 31.51 48.08L29.86 48.08C29.41 48.08 29.04 47.72 29.04 47.26L29.04 45.62C29.04 45.16 29.41 44.8 29.86 44.8L31.51 44.8C31.96 44.8 32.33 45.16 32.33 45.62Z", color: Color32::from_rgb(57, 57, 58) },
    DrawOp::FillNonZero { path: "M32.33 15.21L32.33 18.5C32.33 18.95 31.96 19.32 31.51 19.32L8.49 19.32C8.04 19.32 7.67 18.95 7.67 18.5L7.67 15.21C7.67 14.75 8.04 14.39 8.49 14.39L31.51 14.39C31.96 14.39 32.33 14.75 32.33 15.21Z", color: Color32::from_rgb(57, 57, 58) },
    DrawOp::FillNonZero { path: "M32.33 9.45L32.33 11.1C32.33 11.55 31.96 11.92 31.51 11.92L8.49 11.92C8.04 11.92 7.67 11.55 7.67 11.1L7.67 9.45C7.67 9 8.04 8.63 8.49 8.63L31.51 8.63C31.96 8.63 32.33 9 32.33 9.45Z", color: Color32::from_rgb(57, 57, 58) },
    DrawOp::FillNonZero { path: "M31.51 49.73C31.96 49.73 32.33 50.09 32.33 50.55C32.33 51 31.96 51.37 31.51 51.37L29.86 51.37C29.41 51.37 29.04 51 29.04 50.55C29.04 50.09 29.41 49.73 29.86 49.73L31.51 49.73Z", color: Color32::from_rgb(57, 57, 58) },
    DrawOp::Stroke { path: "M6.85 4.52L33.15 4.52C34.51 4.52 35.62 5.63 35.62 6.99L35.62 53.02C35.62 54.38 34.51 55.48 33.15 55.48L6.85 55.48C5.49 55.48 4.38 54.38 4.38 53.02L4.38 6.99C4.38 5.63 5.49 4.52 6.85 4.52Z", width: 1.644, color: Color32::from_rgb(57, 57, 58) },
];
const TOWER_TRAJ: &[(f32, f32)] = &[(49.71, 176.56), (49.52, 176.56), (49.46, 176.57), (49.53, 176.57), (49.75, 176.57), (50.10, 176.55), (50.58, 176.53), (51.17, 176.50), (51.86, 176.46), (52.64, 176.41), (53.49, 176.34), (54.38, 176.25), (55.29, 176.15), (56.20, 176.04), (57.09, 175.90), (57.94, 175.75), (58.72, 175.59), (59.41, 175.41), (59.99, 175.22), (60.44, 175.02), (60.75, 174.82), (60.91, 174.63), (60.89, 174.44), (60.71, 174.27), (60.36, 174.13), (59.83, 174.02), (59.16, 173.96), (58.38, 173.94), (57.53, 173.97), (56.59, 174.09), (55.60, 174.31), (54.56, 174.67), (53.50, 175.14), (52.45, 175.58), (51.44, 175.98), (50.50, 176.31)];

// Layer 2: bottom-right pointer arrow (36×36, local origin offset (-19, -19))
const CURSOR_OPS: &[DrawOp] = &[
    DrawOp::Stroke { path: "M31.51 14.15L7.3 4.79C5.73 4.18 4.18 5.73 4.79 7.29L14.15 31.51C15.04 33.8 18.21 33.99 19.37 31.82L23.71 23.71L31.83 19.37C34 18.21 33.8 15.04 31.51 14.15Z", width: 2.000, color: Color32::from_rgb(57, 57, 58) },
];
const CURSOR_TRAJ: &[(f32, f32)] = &[(168.47, 172.24), (169.06, 171.91), (169.64, 171.62), (170.20, 171.37), (170.75, 171.16), (171.27, 170.99), (171.76, 170.85), (172.21, 170.76), (172.62, 170.70), (172.98, 170.67), (173.30, 170.68), (173.56, 170.72), (173.78, 170.79), (173.94, 170.88), (174.05, 171.00), (174.10, 171.13), (174.10, 171.29), (174.04, 171.46), (173.94, 171.65), (173.78, 171.84), (173.58, 172.03), (173.34, 172.23), (173.05, 172.43), (172.73, 172.62), (172.38, 172.79), (172.01, 172.95), (171.63, 173.08), (171.24, 173.18), (170.85, 173.25), (170.47, 173.27), (170.11, 173.25), (169.75, 173.20), (169.43, 173.09), (169.12, 172.94), (168.86, 172.75), (168.63, 172.50)];

// Layer 3: right laptop (74×52, local origin offset (-37, -26))
const LAPTOP_OPS: &[DrawOp] = &[
    DrawOp::Stroke { path: "M4.12 44.04C4.12 43.61 4.47 43.26 4.9 43.26L27.69 43.26C28.02 43.26 28.35 43.33 28.66 43.47C29.57 43.87 30.56 44.08 31.56 44.08L37 44.08L42.44 44.08C43.44 44.08 44.43 43.87 45.34 43.47C45.65 43.33 45.97 43.26 46.31 43.26L69.09 43.26C69.53 43.26 69.88 43.61 69.88 44.04L69.88 45.05C69.88 46.33 68.84 47.37 67.56 47.37L6.44 47.37C5.16 47.37 4.12 46.33 4.12 45.05L4.12 44.04Z", width: 1.644, color: Color32::from_rgb(57, 57, 58) },
    DrawOp::Stroke { path: "M65.77 42.44L65.77 9.56C65.77 6.84 63.56 4.63 60.83 4.63L13.16 4.63C10.44 4.63 8.23 6.84 8.23 9.56L8.23 42.44", width: 1.644, color: Color32::from_rgb(57, 57, 58) },
];
const LAPTOP_TRAJ: &[(f32, f32)] = &[(202.90, 103.73), (203.29, 104.15), (203.56, 104.61), (203.71, 105.11), (203.73, 105.64), (203.64, 106.20), (203.44, 106.77), (203.14, 107.35), (202.75, 107.93), (202.29, 108.50), (201.76, 109.05), (201.18, 109.58), (200.56, 110.06), (199.92, 110.50), (199.28, 110.89), (198.64, 111.22), (198.03, 111.48), (197.45, 111.67), (196.92, 111.78), (196.46, 111.80), (196.07, 111.75), (195.77, 111.61), (195.57, 111.39), (195.46, 111.09), (195.46, 110.72), (195.58, 110.29), (195.81, 109.80), (196.14, 109.26), (196.59, 108.70), (197.14, 108.12), (197.77, 107.56), (198.49, 107.01), (199.29, 106.40), (200.16, 105.75), (201.08, 105.07), (202.04, 104.36)];

// Layer 4: top smartphone (32×50, local origin offset (-16, -25))
const PHONE_OPS: &[DrawOp] = &[
    DrawOp::FillNonZero { path: "M19.99 41.03C20.44 41.03 20.81 41.39 20.81 41.85C20.81 42.3 20.44 42.67 19.99 42.67L12.01 42.67C11.55 42.67 11.19 42.3 11.19 41.85C11.19 41.39 11.55 41.03 12.01 41.03L19.99 41.03Z", color: Color32::from_rgb(57, 57, 58) },
    DrawOp::Stroke { path: "M4.49 8.97C4.49 6.7 6.33 4.86 8.6 4.86L23.4 4.86C25.67 4.86 27.51 6.7 27.51 8.97L27.51 41.03C27.51 43.3 25.67 45.14 23.4 45.14L8.6 45.14C6.33 45.14 4.49 43.3 4.49 41.03L4.49 8.97Z", width: 1.644, color: Color32::from_rgb(57, 57, 58) },
    DrawOp::Stroke { path: "M10.55 4.71L12.12 7.32C12.41 7.81 12.95 8.12 13.53 8.12L17.36 8.12L18.47 8.12C19.05 8.12 19.59 7.81 19.88 7.32L21.45 4.71", width: 1.644, color: Color32::from_rgb(57, 57, 58) },
];
const PHONE_TRAJ: &[(f32, f32)] = &[(147.72, 38.63), (147.16, 40.13), (146.56, 41.56), (145.94, 42.89), (145.30, 44.11), (144.67, 45.21), (144.05, 46.18), (143.46, 47.02), (142.91, 47.72), (142.42, 48.30), (141.98, 48.75), (141.63, 49.05), (141.36, 49.16), (141.18, 49.09), (141.10, 48.82), (141.15, 48.39), (141.34, 47.82), (141.65, 47.13), (142.06, 46.34), (142.56, 45.47), (143.11, 44.55), (143.71, 43.59), (144.33, 42.62), (144.96, 41.66), (145.58, 40.72), (146.18, 39.84), (146.74, 39.04), (147.24, 38.33), (147.68, 37.73), (148.04, 37.25), (148.31, 36.93), (148.48, 36.77), (148.55, 36.77), (148.51, 36.97), (148.35, 37.35), (148.07, 37.93)];

// Layer 5: left tablet (46×54, local origin offset (-23, -27))
const TABLET_OPS: &[DrawOp] = &[
    DrawOp::Stroke { path: "M8.21 4.4L37.8 4.4C40.07 4.4 41.91 6.24 41.91 8.51L41.91 45.49C41.91 47.76 40.07 49.6 37.8 49.6L8.21 49.6C5.94 49.6 4.1 47.76 4.1 45.49L4.1 8.51C4.1 6.24 5.94 4.4 8.21 4.4Z", width: 1.644, color: Color32::from_rgb(57, 57, 58) },
    DrawOp::FillNonZero { path: "M35.14 43.26L35.14 44.9C35.14 45.36 34.78 45.72 34.32 45.72L11.69 45.72C11.23 45.72 10.87 45.36 10.87 44.9L10.87 43.26C10.87 42.8 11.23 42.44 11.69 42.44L34.32 42.44C34.78 42.44 35.14 42.8 35.14 43.26Z", color: Color32::from_rgb(57, 57, 58) },
    DrawOp::FillNonZero { path: "M23.01 6.87C23.69 6.87 24.23 7.42 24.23 8.1C24.23 8.78 23.69 9.33 23.01 9.33C22.33 9.33 21.77 8.78 21.77 8.1C21.77 7.42 22.33 6.87 23.01 6.87Z", color: Color32::from_rgb(57, 57, 58) },
];
const TABLET_TRAJ: &[(f32, f32)] = &[(43.73, 97.11), (44.27, 96.51), (44.90, 95.71), (45.60, 94.73), (46.35, 93.58), (47.14, 92.30), (47.95, 90.91), (48.77, 89.45), (49.58, 87.95), (50.36, 86.44), (51.10, 84.96), (51.79, 83.55), (52.41, 82.23), (52.96, 81.05), (53.41, 80.03), (53.76, 79.19), (54.00, 78.58), (54.12, 78.20), (54.12, 78.07), (54.00, 78.21), (53.74, 78.61), (53.36, 79.29), (52.86, 80.22), (52.23, 81.40), (51.49, 82.79), (50.69, 84.34), (49.84, 85.96), (48.96, 87.61), (48.06, 89.24), (47.13, 90.79), (46.19, 92.20), (45.35, 93.45), (44.67, 94.54), (44.17, 95.47), (43.84, 96.22), (43.70, 96.77)];

struct FloatingLayerSpec {
    id: &'static str,
    vb_w: f32,
    vb_h: f32,
    offset_x: f32,
    offset_y: f32,
    ops: &'static [DrawOp],
    traj: &'static [(f32, f32)],
}

const FLOATING_LAYERS: [FloatingLayerSpec; 5] = [
    FloatingLayerSpec { id: "cs_tower",  vb_w: 40.0, vb_h: 60.0, offset_x: -20.0, offset_y: -30.0, ops: TOWER_OPS,  traj: TOWER_TRAJ },
    FloatingLayerSpec { id: "cs_cursor", vb_w: 36.0, vb_h: 36.0, offset_x: -19.0, offset_y: -19.0, ops: CURSOR_OPS, traj: CURSOR_TRAJ },
    FloatingLayerSpec { id: "cs_laptop", vb_w: 74.0, vb_h: 52.0, offset_x: -37.0, offset_y: -26.0, ops: LAPTOP_OPS, traj: LAPTOP_TRAJ },
    FloatingLayerSpec { id: "cs_phone",  vb_w: 32.0, vb_h: 50.0, offset_x: -16.0, offset_y: -25.0, ops: PHONE_OPS,  traj: PHONE_TRAJ },
    FloatingLayerSpec { id: "cs_tablet", vb_w: 46.0, vb_h: 54.0, offset_x: -23.0, offset_y: -27.0, ops: TABLET_OPS, traj: TABLET_TRAJ },
];

/// Lazy-loaded 2× supersampled textures for the 240×240 Cloud Space floating illustration.
#[derive(Default)]
pub struct CloudSpaceTextures {
    center_card: Option<TextureHandle>,
    floating: Vec<TextureHandle>,
}

impl std::fmt::Debug for CloudSpaceTextures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CloudSpaceTextures")
            .field("loaded", &self.center_card.is_some())
            .finish()
    }
}

impl CloudSpaceTextures {
    fn ensure_loaded(&mut self, ctx: &egui::Context) {
        if self.center_card.is_some() {
            return;
        }
        // Rasterize at 2× logical resolution with LINEAR filtering for smooth subpixel 60fps glide.
        let center_img = rasterize_linear_rect(72.0, 86.0, 144, 172, CENTER_CARD_OPS);
        self.center_card = Some(ctx.load_texture(
            "cs_center_card",
            center_img,
            TextureOptions::LINEAR,
        ));
        self.floating = FLOATING_LAYERS
            .iter()
            .map(|spec| {
                let img = rasterize_linear_rect(
                    spec.vb_w,
                    spec.vb_h,
                    (spec.vb_w as usize) * 2,
                    (spec.vb_h as usize) * 2,
                    spec.ops,
                );
                ctx.load_texture(spec.id, img, TextureOptions::LINEAR)
            })
            .collect();
    }
}

/// Evaluates a periodic sampled Lottie trajectory at normalized loop phase `phase` in `[0, 1)`.
fn sample_periodic_traj(traj: &[(f32, f32)], phase: f32) -> Pos2 {
    let n = traj.len();
    if n == 0 {
        return Pos2::ZERO;
    }
    let f = phase.rem_euclid(1.0) * (n as f32);
    let i0 = (f.floor() as usize) % n;
    let i1 = (i0 + 1) % n;
    let t = f - f.floor();
    let (x0, y0) = traj[i0];
    let (x1, y1) = traj[i1];
    Pos2::new(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t)
}

/// Renders the exact CapCut Cloud Space (`My Space`) sign-in page inside the right main pane.
pub fn show_cloud_space_page(
    ui: &mut egui::Ui,
    area: Rect,
    textures: &mut CloudSpaceTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    textures.ensure_loaded(ui.ctx());
    ui.ctx().request_repaint();

    // Right main pane matching CapCut REA (`x = 216..1168`, content column `x = 232..1144`, cx = 688).
    let main_rect = Rect::from_min_max(
        Pos2::new(area.min.x + 216.0, area.min.y),
        area.max,
    );
    let cx = (main_rect.min.x + 16.0 + (main_rect.width() - 40.0) * 0.5).round();
    // Exact CapCut REA vertical placement at 1168×648: illus top = 187, button bottom = 516 (h = 329).
    let block_top = (main_rect.center().y - 329.0 * 0.5 + 6.0).max(main_rect.min.y + 16.0).round();
    let illus_origin = Pos2::new((cx - 120.0).round(), block_top);

    let now = ui.input(|i| i.time);
    let phase = ((now % ANIM_DURATION_SECS) / ANIM_DURATION_SECS) as f32;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let painter = ui.painter();

    // 1. Center frosted card + cyan cloud (`120, 120` anchor, offset `-36, -43`, size `72×86`).
    if let Some(center_tex) = &textures.center_card {
        let rect = Rect::from_min_size(
            Pos2::new(illus_origin.x + 120.0 - 36.0, illus_origin.y + 120.0 - 43.0),
            Vec2::new(72.0, 86.0),
        );
        painter.image(center_tex.id(), rect, uv, Color32::WHITE);
    }

    // 2. Five floating outline device sprites gliding along their exact CapCut Lottie trajectories.
    for (spec, tex) in FLOATING_LAYERS.iter().zip(textures.floating.iter()) {
        let p = sample_periodic_traj(spec.traj, phase);
        let rect = Rect::from_min_size(
            Pos2::new(
                illus_origin.x + p.x + spec.offset_x,
                illus_origin.y + p.y + spec.offset_y,
            ),
            Vec2::new(spec.vb_w, spec.vb_h),
        );
        painter.image(tex.id(), rect, uv, Color32::WHITE);
    }

    // 3. Title (`y = illus_top + 240`, `20px` CapCut Medium, `#e0e0e0`, centered).
    let title_y = (block_top + 240.0 + 11.5).round();
    let page_bg = Color32::from_rgb(9, 9, 9);
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(cx, title_y),
        "Edit your projects anytime, anywhere",
        20.0,
        CtWeight::Medium,
        Color32::from_rgb(224, 224, 224),
        page_bg,
    );

    // 4. Subtitle (`y = illus_top + 271`, `12px` CapCut Regular, `#949494`, centered).
    let sub_y = (block_top + 271.0 + 7.0).round();
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(cx, sub_y),
        "AlurStudio Cloud Space can store, share, and edit your projects anytime anywhere on phones, tablets, and computers",
        12.0,
        CtWeight::Regular,
        Color32::from_rgb(148, 148, 148),
        page_bg,
    );

    // 5. Cyan "Sign in now" button (`108×28`, `radius: 4`, `#00c1cd`, text `#fafafa` 11px Medium).
    let btn_rect = Rect::from_min_size(
        Pos2::new((cx - 54.0).round(), (block_top + 301.0).round()),
        Vec2::new(108.0, 28.0),
    );
    let btn_resp = ui.interact(
        btn_rect,
        egui::Id::NULL.with("cloud_space_sign_in_btn"),
        Sense::click(),
    );
    let btn_bg = if btn_resp.is_pointer_button_down_on() {
        Color32::from_rgb(0, 174, 186)
    } else if btn_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(18, 209, 221)
    } else {
        Color32::from_rgb(0, 193, 205) // exact CapCut REA `#00c1cd`
    };
    painter.rect_filled(btn_rect, CornerRadius::same(4), btn_bg);
    cleartype_text.paint_center_w(
        ui,
        btn_rect.center(),
        "Sign in now",
        11.0,
        CtWeight::Medium,
        Color32::from_rgb(250, 250, 250), // exact CapCut REA `#fafafa`
        btn_bg,
    );
    if btn_resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(CREATOR_SIGNIN_URL));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_space_vector_layers_rasterize_cleanly_with_cyan_cloud() {
        let center = rasterize_linear_rect(72.0, 86.0, 72, 86, CENTER_CARD_OPS);
        let cyan_pixels = center
            .pixels()
            .iter()
            .filter(|p| p.a() > 128 && p.g() > 140 && p.b() > 150 && p.r() < 40)
            .count();
        assert!(cyan_pixels > 40, "expected bright cyan cloud pixels in center card");

        for spec in FLOATING_LAYERS {
            let img = rasterize_linear_rect(
                spec.vb_w,
                spec.vb_h,
                spec.vb_w as usize,
                spec.vb_h as usize,
                spec.ops,
            );
            let alpha_sum: u64 = img.pixels().iter().map(|p| p.a() as u64).sum();
            assert!(alpha_sum > 2_000, "floating layer {} unexpectedly empty", spec.id);
        }
    }

    #[test]
    fn periodic_trajectory_wraps_smoothly() {
        let p0 = sample_periodic_traj(TOWER_TRAJ, 0.0);
        let p1 = sample_periodic_traj(TOWER_TRAJ, 1.0);
        assert!((p0.x - p1.x).abs() < 1e-4 && (p0.y - p1.y).abs() < 1e-4);
    }
}
