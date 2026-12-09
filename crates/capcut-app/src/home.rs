use capcut_core::account::AccountSummary;
use capcut_core::nav::SidebarNavItem;
use capcut_core::theme::{LayoutMetrics, Palette};
use eframe::egui::{
    self,
    text::{LayoutJob, TextFormat},
    Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Response, Sense,
    Stroke, Vec2,
};

use crate::app::{
    rgb, BODY_FONT_FAMILY, HERO_FONT_FAMILY, ITALIC_HERO_FONT_FAMILY, MEDIUM_FONT_FAMILY,
};
use crate::icons;

/// Interactive state for the Home workspace content (Omni Agent prompt, carousel, Projects toolbar).
#[derive(Debug, Default)]
pub struct HomeWorkspaceState {
    pub omni_prompt: String,
    pub suite_offset: usize,
    pub project_search_open: bool,
    pub project_search_query: String,
    pub project_view_grid: bool,
    pub trash_active: bool,
    pub project_sync_active: bool,
    pub last_status_hint: Option<String>,
}

/// Embedded thumbnail textures for the "AI-powered creative suite" carousel cards.
pub struct SuiteTextures {
    pub video_generation: Option<egui::TextureHandle>,
    pub video_studio: Option<egui::TextureHandle>,
    pub design_studio: Option<egui::TextureHandle>,
}

const CREATOR_GITHUB_URL: &str = "https://github.com/doaibu0000000";
const CREATOR_SPONSOR_URL: &str = "https://github.com/sponsors/doaibu0000000";

/// Renders the home workspace: left sidebar card, navigation items, footer widgets,
/// pinned `+ Create project` banner, and scrollable Home content.
#[allow(clippy::too_many_arguments)]
pub fn show_workspace(
    ui: &mut egui::Ui,
    account: &mut AccountSummary,
    active_nav: &mut SidebarNavItem,
    more_tools_expanded: &mut bool,
    spaces_expanded: &mut bool,
    promo_slide: &mut usize,
    home_state: &mut HomeWorkspaceState,
    suite_textures: &SuiteTextures,
    avatar: Option<&egui::TextureHandle>,
) {
    let area = ui.available_rect_before_wrap();
    let card_rect = show_sidebar_profile_card(ui, area, account, avatar);
    let footer_top = show_sidebar_footer(ui, area, card_rect, promo_slide);
    show_sidebar_nav(
        ui,
        card_rect,
        footer_top,
        active_nav,
        more_tools_expanded,
        spaces_expanded,
    );
    let banner_rect = show_create_project_banner(ui, area);
    show_main_home_content(ui, area, banner_rect, home_state, suite_textures);
}

fn show_sidebar_nav(
    ui: &mut egui::Ui,
    card_rect: Rect,
    footer_top: f32,
    active_nav: &mut SidebarNavItem,
    more_tools_expanded: &mut bool,
    spaces_expanded: &mut bool,
) {
    let nav_top = (card_rect.max.y + 24.0).round();
    let nav_bottom = (footer_top - 10.0).max(nav_top + 40.0).round();
    let nav_viewport = Rect::from_min_max(
        Pos2::new(card_rect.min.x, nav_top),
        Pos2::new(card_rect.max.x, nav_bottom),
    );

    let item_h = 32.0;
    let item_gap = 12.0;

    // Precompute total scrollable content height so `ScrollArea` has exact bounds.
    let mut content_h = (SidebarNavItem::ALL.len() as f32) * (item_h + item_gap)
        + 12.0 // divider 1 top offset
        + 29.0 // "Create with AI" header offset
        + 17.0 // gap to AI_TOOLS
        + (SidebarNavItem::AI_TOOLS.len() as f32) * (item_h + item_gap)
        + item_h; // "More tools" row
    if *more_tools_expanded {
        content_h += 8.0
            + (SidebarNavItem::MORE_TOOLS.len() as f32) * item_h
            + ((SidebarNavItem::MORE_TOOLS.len() - 1) as f32) * item_gap;
    }
    content_h += item_gap
        + 12.0 // divider 2 top offset
        + 29.0 // "Management" header offset
        + 17.0 // gap to MANAGEMENT
        + (SidebarNavItem::MANAGEMENT.len() as f32) * (item_h + item_gap)
        + item_h; // "Spaces" row
    if *spaces_expanded {
        content_h += 8.0
            + (SidebarNavItem::SPACES.len() as f32) * item_h
            + ((SidebarNavItem::SPACES.len() - 1) as f32) * item_gap;
    }
    content_h += 12.0; // bottom breathing room inside scroll viewport

    ui.scope_builder(egui::UiBuilder::new().max_rect(nav_viewport), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("sidebar_nav_scroll")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                let (content_rect, _) = ui.allocate_exact_size(
                    Vec2::new(card_rect.width(), content_h),
                    Sense::hover(),
                );
                let mut top = content_rect.min.y.round();

                for item in SidebarNavItem::ALL {
                    let item_rect = Rect::from_min_size(
                        Pos2::new(content_rect.min.x, top),
                        Vec2::new(content_rect.width(), item_h),
                    );
                    paint_sidebar_nav_item(ui, item_rect, item, active_nav);
                    top += item_h + item_gap;
                }

                let divider_y = (top + 12.0).round();
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(content_rect.min.x, divider_y),
                        Vec2::new(content_rect.width(), 1.25),
                    ),
                    CornerRadius::ZERO,
                    Color32::from_rgb(48, 54, 54),
                );

                let header_y = (divider_y + 29.0).round();
                ui.painter().text(
                    Pos2::new(content_rect.min.x, header_y),
                    Align2::LEFT_CENTER,
                    "Create with AI",
                    FontId::new(10.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
                    Color32::from_rgb(145, 148, 148),
                );

                top = (header_y + 17.0).round();
                for item in SidebarNavItem::AI_TOOLS {
                    let item_rect = Rect::from_min_size(
                        Pos2::new(content_rect.min.x, top),
                        Vec2::new(content_rect.width(), item_h),
                    );
                    paint_sidebar_nav_item(ui, item_rect, item, active_nav);
                    top += item_h + item_gap;
                }

                let more_rect = Rect::from_min_size(
                    Pos2::new(content_rect.min.x, top),
                    Vec2::new(content_rect.width(), item_h),
                );
                paint_expandable_row(
                    ui,
                    more_rect,
                    "sidebar_nav_more_tools",
                    "More tools",
                    more_tools_expanded,
                    |painter, icon_center| {
                        icons::draw_more_tools_icon(
                            painter,
                            Rect::from_center_size(icon_center, Vec2::new(14.0, 14.0)),
                            Color32::from_rgb(228, 228, 228),
                        );
                    },
                );
                top += item_h;

                if *more_tools_expanded {
                    let mut sub_top = (more_rect.max.y + 8.0).round();
                    let sub_left = content_rect.min.x + 26.0;
                    let sub_width = content_rect.width() - 26.0;
                    let sub_height = (SidebarNavItem::MORE_TOOLS.len() as f32) * item_h
                        + ((SidebarNavItem::MORE_TOOLS.len() - 1) as f32) * item_gap;
                    let line_x = (more_rect.min.x + 18.0).round();
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(line_x, sub_top + 2.0),
                            Vec2::new(1.0, sub_height - 4.0),
                        ),
                        CornerRadius::ZERO,
                        Color32::from_rgb(48, 54, 54),
                    );
                    for item in SidebarNavItem::MORE_TOOLS {
                        let sub_rect = Rect::from_min_size(
                            Pos2::new(sub_left, sub_top),
                            Vec2::new(sub_width, item_h),
                        );
                        paint_sidebar_nav_item(ui, sub_rect, item, active_nav);
                        sub_top += item_h + item_gap;
                    }
                    top = more_rect.max.y + 8.0 + sub_height;
                }

                top += item_gap;
                let mgmt_divider_y = (top + 12.0).round();
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(content_rect.min.x, mgmt_divider_y),
                        Vec2::new(content_rect.width(), 1.25),
                    ),
                    CornerRadius::ZERO,
                    Color32::from_rgb(48, 54, 54),
                );

                let mgmt_header_y = (mgmt_divider_y + 29.0).round();
                ui.painter().text(
                    Pos2::new(content_rect.min.x, mgmt_header_y),
                    Align2::LEFT_CENTER,
                    "Management",
                    FontId::new(10.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
                    Color32::from_rgb(145, 148, 148),
                );

                top = (mgmt_header_y + 17.0).round();
                for item in SidebarNavItem::MANAGEMENT {
                    let item_rect = Rect::from_min_size(
                        Pos2::new(content_rect.min.x, top),
                        Vec2::new(content_rect.width(), item_h),
                    );
                    paint_sidebar_nav_item(ui, item_rect, item, active_nav);
                    top += item_h + item_gap;
                }

                let spaces_rect = Rect::from_min_size(
                    Pos2::new(content_rect.min.x, top),
                    Vec2::new(content_rect.width(), item_h),
                );
                paint_expandable_row(
                    ui,
                    spaces_rect,
                    "sidebar_nav_spaces",
                    "Spaces",
                    spaces_expanded,
                    |painter, icon_center| {
                        icons::draw_spaces_icon(
                            painter,
                            Rect::from_center_size(icon_center, Vec2::new(15.0, 13.0)),
                            Color32::from_rgb(228, 228, 228),
                        );
                    },
                );

                if *spaces_expanded {
                    let mut sub_top = (spaces_rect.max.y + 8.0).round();
                    let sub_left = content_rect.min.x + 26.0;
                    let sub_width = content_rect.width() - 26.0;
                    let sub_height = (SidebarNavItem::SPACES.len() as f32) * item_h
                        + ((SidebarNavItem::SPACES.len() - 1) as f32) * item_gap;
                    let line_x = (spaces_rect.min.x + 18.0).round();
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(line_x, sub_top + 2.0),
                            Vec2::new(1.0, (sub_height - 4.0).max(8.0)),
                        ),
                        CornerRadius::ZERO,
                        Color32::from_rgb(48, 54, 54),
                    );
                    for item in SidebarNavItem::SPACES {
                        let sub_rect = Rect::from_min_size(
                            Pos2::new(sub_left, sub_top),
                            Vec2::new(sub_width, item_h),
                        );
                        paint_sidebar_nav_item(ui, sub_rect, item, active_nav);
                        sub_top += item_h + item_gap;
                    }
                }
            });
    });

    // Subtle bottom fade over the scrollable nav viewport so clipped items transition smoothly.
    let fade_rect = Rect::from_min_max(
        Pos2::new(nav_viewport.min.x, (nav_viewport.max.y - 16.0).max(nav_viewport.min.y)),
        nav_viewport.max,
    );
    let mut fade_mesh = egui::Mesh::default();
    let idx = fade_mesh.vertices.len() as u32;
    let clear = Color32::from_rgba_unmultiplied(9, 9, 9, 0);
    let solid = Color32::from_rgb(9, 9, 9);
    fade_mesh.colored_vertex(fade_rect.left_top(), clear);
    fade_mesh.colored_vertex(fade_rect.right_top(), clear);
    fade_mesh.colored_vertex(fade_rect.right_bottom(), solid);
    fade_mesh.colored_vertex(fade_rect.left_bottom(), solid);
    fade_mesh.add_triangle(idx, idx + 1, idx + 2);
    fade_mesh.add_triangle(idx, idx + 2, idx + 3);
    ui.painter().add(egui::Shape::mesh(fade_mesh));
}

fn paint_expandable_row(
    ui: &mut egui::Ui,
    row_rect: Rect,
    id_salt: &str,
    label: &str,
    expanded: &mut bool,
    draw_icon: impl FnOnce(&egui::Painter, Pos2),
) {
    let resp = ui.interact(row_rect, egui::Id::NULL.with(id_salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            row_rect,
            CornerRadius::same(6),
            Color32::from_rgb(16, 26, 28),
        );
    }
    let icon_center = Pos2::new((row_rect.min.x + 18.0).round(), row_rect.center().y.round());
    draw_icon(ui.painter(), icon_center);
    ui.painter().text(
        Pos2::new((row_rect.min.x + 36.0).round(), row_rect.center().y.round()),
        Align2::LEFT_CENTER,
        label,
        FontId::new(11.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
        Color32::from_rgb(204, 208, 208),
    );
    if resp.clicked() {
        *expanded = !*expanded;
    }

    let caret_center = Pos2::new((row_rect.max.x - 16.0).round(), row_rect.center().y.round());
    let caret_pts = if *expanded {
        vec![
            Pos2::new(caret_center.x, caret_center.y - 2.5),
            Pos2::new(caret_center.x + 4.0, caret_center.y + 2.0),
            Pos2::new(caret_center.x - 4.0, caret_center.y + 2.0),
        ]
    } else {
        vec![
            Pos2::new(caret_center.x - 4.0, caret_center.y - 2.0),
            Pos2::new(caret_center.x + 4.0, caret_center.y - 2.0),
            Pos2::new(caret_center.x, caret_center.y + 2.5),
        ]
    };
    ui.painter().add(egui::Shape::convex_polygon(
        caret_pts,
        Color32::from_rgb(104, 108, 108),
        egui::Stroke::NONE,
    ));
}

/// Renders the pinned bottom sidebar footer ("Invite friends" button + promo plugin banner).
/// Returns the top Y coordinate of the footer block so the scrollable nav stays above it.
fn show_sidebar_footer(
    ui: &mut egui::Ui,
    area: Rect,
    card_rect: Rect,
    promo_slide: &mut usize,
) -> f32 {
    let invite_h = 40.0;
    let footer_gap = 10.0;
    let banner_h = 80.0;
    let bottom_pad = 14.0;
    let footer_top = (area.max.y - bottom_pad - banner_h - footer_gap - invite_h).round();

    // 1. "Invite friends" bordered card with floating orange "New" badge.
    let invite_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x, footer_top),
        Vec2::new(card_rect.width(), invite_h),
    );
    let invite_resp = ui.interact(
        invite_rect,
        egui::Id::NULL.with("sidebar_invite_friends"),
        Sense::click(),
    );
    let invite_bg = if invite_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(16, 26, 28)
    } else {
        Color32::from_rgb(9, 9, 9)
    };
    ui.painter().rect(
        invite_rect,
        CornerRadius::same(6),
        invite_bg,
        Stroke::new(1.0, Color32::from_rgb(36, 38, 38)),
        egui::StrokeKind::Inside,
    );
    let plane_center = Pos2::new(
        (invite_rect.min.x + 22.0).round(),
        invite_rect.center().y.round(),
    );
    icons::draw_invite_friends_icon(
        ui.painter(),
        Rect::from_center_size(plane_center, Vec2::new(14.0, 14.0)),
        Color32::from_rgb(230, 232, 232),
    );
    ui.painter().text(
        Pos2::new(
            (invite_rect.min.x + 39.0).round(),
            (invite_rect.center().y + 1.0).round(),
        ),
        Align2::LEFT_CENTER,
        "Invite friends",
        FontId::new(12.0, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(240, 242, 242),
    );

    let badge_rect = Rect::from_min_size(
        Pos2::new(
            (invite_rect.min.x + 100.0).round(),
            (invite_rect.min.y + 3.0).round(),
        ),
        Vec2::new(29.0, 13.5),
    );
    ui.painter().rect_filled(
        badge_rect,
        CornerRadius::same(7),
        Color32::from_rgb(255, 169, 2),
    );
    ui.painter().text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        "New",
        FontId::new(8.8, FontFamily::Name(HERO_FONT_FAMILY.into())),
        Color32::from_rgb(16, 16, 16),
    );
    if invite_resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(CREATOR_GITHUB_URL));
    }

    // 2. Cyan-blue promotional plugin banner card.
    let banner_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x, (invite_rect.max.y + footer_gap).round()),
        Vec2::new(card_rect.width(), banner_h),
    );
    let banner_resp = ui.interact(
        banner_rect,
        egui::Id::NULL.with("sidebar_promo_banner"),
        Sense::click(),
    );
    if banner_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if banner_resp.clicked() {
        *promo_slide = (*promo_slide + 1) % 2;
    }

    paint_rounded_gradient_card(
        ui.painter(),
        banner_rect,
        8.0,
        Color32::from_rgb(0, 152, 218),
        Color32::from_rgb(0, 180, 224),
        Color32::from_rgb(0, 132, 198),
        Color32::from_rgb(0, 162, 210),
    );

    // Subtle decorative UI preview on the upper-right of the banner.
    let pill_rect = Rect::from_min_size(
        Pos2::new(banner_rect.max.x - 66.0, banner_rect.min.y + 7.0),
        Vec2::new(58.0, 12.0),
    );
    ui.painter().rect(
        pill_rect,
        CornerRadius::same(6),
        Color32::from_rgba_unmultiplied(185, 238, 252, 52),
        Stroke::new(0.8, Color32::from_rgba_unmultiplied(220, 248, 255, 110)),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        pill_rect.center(),
        Align2::CENTER_CENTER,
        if *promo_slide == 0 {
            "Cinematic travel"
        } else {
            "Auto edit flow"
        },
        FontId::new(6.2, FontFamily::Name(BODY_FONT_FAMILY.into())),
        Color32::from_rgba_unmultiplied(236, 252, 255, 235),
    );
    ui.painter().text(
        Pos2::new(banner_rect.max.x - 8.0, banner_rect.min.y + 24.0),
        Align2::RIGHT_CENTER,
        "Thinking...",
        FontId::new(6.0, FontFamily::Name(BODY_FONT_FAMILY.into())),
        Color32::from_rgba_unmultiplied(210, 246, 255, 185),
    );

    // 3 tiny preview thumbnail cards on the right side of the banner.
    let thumb_colors = [
        Color32::from_rgb(206, 156, 146),
        Color32::from_rgb(174, 188, 196),
        Color32::from_rgb(198, 174, 160),
    ];
    let strip_rect = Rect::from_min_size(
        Pos2::new(banner_rect.max.x - 78.0, banner_rect.min.y + 31.0),
        Vec2::new(72.0, 17.0),
    );
    ui.painter().rect_filled(
        strip_rect,
        CornerRadius::same(3),
        Color32::from_rgba_unmultiplied(235, 250, 255, 175),
    );
    for (i, col) in thumb_colors.iter().enumerate() {
        let tx = strip_rect.min.x + 2.0 + (i as f32) * 23.0;
        let thumb = Rect::from_min_size(Pos2::new(tx, strip_rect.min.y + 2.0), Vec2::new(21.0, 13.0));
        ui.painter().rect_filled(thumb, CornerRadius::same(2), *col);
    }

    let (title, subtitle) = if *promo_slide == 0 {
        ("AlurStudio plugin", "For ChatGPT")
    } else {
        ("AI Video Studio", "Smart templates")
    };
    ui.painter().text(
        Pos2::new(banner_rect.min.x + 9.0, banner_rect.max.y - 26.0),
        Align2::LEFT_CENTER,
        title,
        FontId::new(12.2, FontFamily::Name(HERO_FONT_FAMILY.into())),
        Color32::from_rgb(100, 248, 255),
    );
    ui.painter().text(
        Pos2::new(banner_rect.min.x + 9.0, banner_rect.max.y - 13.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::new(8.8, FontFamily::Name(BODY_FONT_FAMILY.into())),
        Color32::from_rgb(188, 245, 255),
    );

    // Carousel indicator dots at bottom center.
    let dot_y = banner_rect.max.y - 5.5;
    for i in 0..2 {
        let dx = if i == 0 { -3.5 } else { 3.5 };
        let dot_color = if *promo_slide == i {
            Color32::from_rgba_unmultiplied(230, 252, 255, 225)
        } else {
            Color32::from_rgba_unmultiplied(200, 245, 255, 90)
        };
        ui.painter()
            .circle_filled(Pos2::new(banner_rect.center().x + dx, dot_y), 1.8, dot_color);
    }

    footer_top
}

fn paint_rounded_gradient_card(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    tl: Color32,
    tr: Color32,
    bl: Color32,
    br: Color32,
) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let corner_centers = [
        (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0_f32, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.min.x + r, rect.min.y + r), std::f32::consts::PI, std::f32::consts::PI * 1.5),
        (Pos2::new(rect.max.x - r, rect.min.y + r), std::f32::consts::PI * 1.5, std::f32::consts::TAU),
    ];
    let steps = 6;
    let mut ring = Vec::with_capacity(4 * (steps + 1));
    for (c, a0, a1) in corner_centers {
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let a = a0 + (a1 - a0) * t;
            ring.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
        }
    }

    let sample = |p: Pos2| -> Color32 {
        let tx = ((p.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
        let ty = ((p.y - rect.min.y) / rect.height().max(1.0)).clamp(0.0, 1.0);
        let lerp_u8 = |a: u8, b: u8, t: f32| -> f32 { a as f32 + (b as f32 - a as f32) * t };
        let top_r = lerp_u8(tl.r(), tr.r(), tx);
        let top_g = lerp_u8(tl.g(), tr.g(), tx);
        let top_b = lerp_u8(tl.b(), tr.b(), tx);
        let bot_r = lerp_u8(bl.r(), br.r(), tx);
        let bot_g = lerp_u8(bl.g(), br.g(), tx);
        let bot_b = lerp_u8(bl.b(), br.b(), tx);
        Color32::from_rgb(
            (top_r + (bot_r - top_r) * ty).round() as u8,
            (top_g + (bot_g - top_g) * ty).round() as u8,
            (top_b + (bot_b - top_b) * ty).round() as u8,
        )
    };

    let mut mesh = egui::Mesh::default();
    let center = rect.center();
    mesh.colored_vertex(center, sample(center));
    for &p in &ring {
        mesh.colored_vertex(p, sample(p));
    }
    let n = ring.len() as u32;
    for i in 0..n {
        let next = (i + 1) % n;
        mesh.add_triangle(0, 1 + i, 1 + next);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_sidebar_nav_item(
    ui: &mut egui::Ui,
    item_rect: Rect,
    item: SidebarNavItem,
    active_nav: &mut SidebarNavItem,
) {
    let resp = ui.interact(
        item_rect,
        egui::Id::NULL.with(("sidebar_nav", item.label())),
        Sense::click(),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let is_active = *active_nav == item;
    let row_bg = if is_active {
        let fill = if resp.hovered() {
            Color32::from_rgb(26, 39, 41)
        } else {
            Color32::from_rgb(20, 30, 32)
        };
        ui.painter()
            .rect_filled(item_rect, CornerRadius::same(6), fill);
        fill
    } else if resp.hovered() {
        let fill = Color32::from_rgb(16, 26, 28);
        ui.painter()
            .rect_filled(item_rect, CornerRadius::same(6), fill);
        fill
    } else {
        rgb(Palette::BG_WINDOW)
    };

    let icon_fg = if is_active {
        Color32::WHITE
    } else {
        Color32::from_rgb(248, 250, 250)
    };
    let text_fg = if is_active {
        Color32::from_rgb(228, 232, 232)
    } else {
        Color32::from_rgb(204, 208, 208)
    };
    let icon_center = Pos2::new(
        (item_rect.min.x + 18.0).round(),
        item_rect.center().y.round(),
    );
    match item {
        SidebarNavItem::Home => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(12.2, 14.2));
            icons::draw_home_nav_icon(ui.painter(), icon_rect, icon_fg, row_bg, is_active);
        }
        SidebarNavItem::Templates => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(14.0, 14.0));
            icons::draw_templates_nav_icon(ui.painter(), icon_rect, icon_fg, is_active);
        }
        SidebarNavItem::VideoStudio => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(15.0, 15.0));
            icons::draw_video_studio_icon(ui.painter(), icon_rect, icon_fg);
        }
        SidebarNavItem::DesignStudio => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(15.0, 15.0));
            icons::draw_design_studio_icon(ui.painter(), icon_rect, icon_fg);
        }
        SidebarNavItem::CreateWithAi => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(14.0, 14.0));
            icons::draw_create_with_ai_sub_icon(ui.painter(), icon_rect, icon_fg);
        }
        SidebarNavItem::MarketingTools => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(14.0, 14.0));
            icons::draw_marketing_tools_icon(ui.painter(), icon_rect, icon_fg, row_bg);
        }
        SidebarNavItem::Library => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(14.5, 13.0));
            icons::draw_library_icon(ui.painter(), icon_rect, icon_fg);
        }
        SidebarNavItem::PersonalSpace => {
            let icon_rect = Rect::from_center_size(icon_center, Vec2::new(14.5, 12.5));
            icons::draw_spaces_icon(ui.painter(), icon_rect, icon_fg);
        }
    }

    ui.painter().text(
        Pos2::new(
            (item_rect.min.x + 36.0).round(),
            item_rect.center().y.round(),
        ),
        Align2::LEFT_CENTER,
        item.label(),
        FontId::new(11.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
        text_fg,
    );

    if resp.clicked() {
        *active_nav = item;
    }
}

fn show_sidebar_profile_card(
    ui: &mut egui::Ui,
    area: Rect,
    account: &mut AccountSummary,
    avatar: Option<&egui::TextureHandle>,
) -> Rect {
    let left = (area.min.x + LayoutMetrics::SIDEBAR_CARD_LEFT_PADDING).round();
    let top = area.min.y.round();
    let card_rect = Rect::from_min_size(
        Pos2::new(left, top),
        Vec2::new(
            LayoutMetrics::SIDEBAR_CARD_WIDTH,
            LayoutMetrics::SIDEBAR_CARD_HEIGHT,
        ),
    );

    let header_height = 49.0;
    let header_rect = Rect::from_min_max(
        card_rect.min,
        Pos2::new(card_rect.max.x, card_rect.min.y + header_height),
    );
    let body_rect = Rect::from_min_max(
        Pos2::new(card_rect.min.x, header_rect.max.y),
        card_rect.max,
    );

    let painter = ui.painter();
    painter.rect_filled(
        header_rect,
        CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        },
        rgb(Palette::CARD_HEADER_BG),
    );
    painter.rect_filled(
        body_rect,
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: 8,
            se: 8,
        },
        rgb(Palette::CARD_BODY_BG),
    );

    // Upper section: 32×32 circular avatar, name + user ID, and 24×24 account-switch circle.
    let avatar_radius = 16.0;
    let avatar_center = Pos2::new(
        (header_rect.min.x + 10.0 + avatar_radius).round(),
        header_rect.center().y.round(),
    );
    if let Some(tex) = avatar {
        let avatar_rect = Rect::from_center_size(avatar_center, Vec2::splat(avatar_radius * 2.0));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex.id(), avatar_rect, uv, Color32::WHITE);
    } else {
        icons::draw_fallback_avatar(painter, avatar_center, avatar_radius);
    }

    let text_left = (avatar_center.x + avatar_radius + 9.0).round();
    let name_color = Color32::from_rgb(246, 249, 248);
    let mut name_job = LayoutJob::single_section(
        account.display_name.clone(),
        TextFormat {
            font_id: FontId::new(11.0, FontFamily::Name(HERO_FONT_FAMILY.into())),
            color: name_color,
            extra_letter_spacing: 0.2,
            ..Default::default()
        },
    );
    name_job.wrap.max_width = f32::INFINITY;
    let name_galley = ui.painter().layout_job(name_job);
    painter.galley(
        Pos2::new(
            text_left,
            (header_rect.center().y - 8.5 - name_galley.size().y * 0.5).round(),
        ),
        name_galley,
        name_color,
    );
    painter.text(
        Pos2::new(text_left, (header_rect.center().y + 6.5).round()),
        Align2::LEFT_CENTER,
        &account.user_id,
        FontId::new(9.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
        rgb(Palette::TEXT_MUTED),
    );

    let switch_radius = 12.0;
    let switch_center = Pos2::new(
        (header_rect.max.x - 10.0 - switch_radius).round(),
        header_rect.center().y.round(),
    );
    let switch_rect = Rect::from_center_size(switch_center, Vec2::splat(switch_radius * 2.0));
    let switch_resp = ui.interact(
        switch_rect,
        egui::Id::NULL.with("sidebar_switch_account_btn"),
        Sense::click(),
    );
    if switch_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let switch_fill = if switch_resp.hovered() {
        Color32::from_rgb(74, 76, 80)
    } else {
        rgb(Palette::CARD_SWITCH_BG)
    };
    ui.painter()
        .circle_filled(switch_center, switch_radius, switch_fill);
    icons::draw_switch_account_icon(
        ui.painter(),
        switch_center,
        Color32::from_rgb(224, 226, 228),
    );
    if switch_resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(CREATOR_GITHUB_URL));
    }

    // Lower Pro section: metallic diamond + "Pro", status copy, and "Join Pro" button.
    let pad_x = 10.0;
    let content_left = (body_rect.min.x + pad_x).round();
    let diamond_rect = Rect::from_min_size(
        Pos2::new(content_left + 1.0, (body_rect.min.y + 11.5).round()),
        Vec2::new(14.0, 9.5),
    );
    icons::draw_pro_diamond_icon(ui.painter(), diamond_rect);

    ui.painter().text(
        Pos2::new((diamond_rect.max.x + 5.0).round(), diamond_rect.center().y.round()),
        Align2::LEFT_CENTER,
        &account.plan_label,
        FontId::new(11.2, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(248, 250, 250),
    );

    let status_color = Color32::from_rgb(134, 140, 136);
    let mut status_job = LayoutJob::single_section(
        account.status_message.clone(),
        TextFormat {
            font_id: FontId::new(9.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
            color: status_color,
            line_height: Some(12.5),
            extra_letter_spacing: 0.15,
            ..Default::default()
        },
    );
    status_job.wrap.max_width = body_rect.width() - pad_x * 2.0;
    let status_galley = ui.painter().layout_job(status_job);
    ui.painter().galley(
        Pos2::new(content_left, (diamond_rect.max.y + 5.5).round()),
        status_galley,
        status_color,
    );

    let btn_row_rect = Rect::from_min_max(
        Pos2::new(content_left, (body_rect.max.y - 10.0 - 24.0).round()),
        Pos2::new(
            (body_rect.max.x - pad_x).round(),
            (body_rect.max.y - 10.0).round(),
        ),
    );
    let btn_gap = 6.0;
    let half_w = ((btn_row_rect.width() - btn_gap) * 0.5).floor();
    let follow_rect = Rect::from_min_max(
        btn_row_rect.min,
        Pos2::new(btn_row_rect.min.x + half_w, btn_row_rect.max.y),
    );
    let sponsor_rect = Rect::from_min_max(
        Pos2::new(follow_rect.max.x + btn_gap, btn_row_rect.min.y),
        btn_row_rect.max,
    );

    let follow_resp = paint_sidebar_action_button(ui, follow_rect, "sidebar_follow_btn");
    let btn_text_color = Color32::from_rgb(210, 218, 216);
    let btn_font = FontId::new(10.2, FontFamily::Name(MEDIUM_FONT_FAMILY.into()));
    ui.painter().text(
        follow_rect.center(),
        Align2::CENTER_CENTER,
        account.follow_label(),
        btn_font.clone(),
        btn_text_color,
    );
    if follow_resp.clicked() {
        account.toggle_follow();
    }

    let sponsor_resp = paint_sidebar_action_button(ui, sponsor_rect, "sidebar_sponsor_btn");
    let mut sponsor_job = LayoutJob::single_section(
        account.sponsor_label.clone(),
        TextFormat {
            font_id: btn_font,
            color: btn_text_color,
            ..Default::default()
        },
    );
    sponsor_job.wrap.max_width = f32::INFINITY;
    let sponsor_galley = ui.painter().layout_job(sponsor_job);
    let heart_w = 10.0;
    let icon_gap = 5.0;
    let content_w = heart_w + icon_gap + sponsor_galley.size().x;
    let start_x = (sponsor_rect.center().x - content_w * 0.5).round();
    let heart_center = Pos2::new(start_x + heart_w * 0.5, sponsor_rect.center().y.round());
    icons::draw_heart_outline_icon(
        ui.painter(),
        heart_center,
        Color32::from_rgb(219, 97, 162),
    );
    ui.painter().galley(
        Pos2::new(
            (start_x + heart_w + icon_gap).round(),
            (sponsor_rect.center().y - sponsor_galley.size().y * 0.5 - 0.5).round(),
        ),
        sponsor_galley,
        btn_text_color,
    );
    if sponsor_resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(CREATOR_SPONSOR_URL));
    }
    card_rect
}

fn paint_sidebar_action_button(ui: &mut egui::Ui, rect: Rect, id_key: &str) -> Response {
    let resp = ui.interact(rect, egui::Id::NULL.with(id_key), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fill = if resp.hovered() {
        rgb(Palette::CARD_BUTTON_HOVER_BG)
    } else {
        rgb(Palette::CARD_BUTTON_BG)
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(5), fill);
    resp
}

/// Renders CapCut's hero `+ Create project` banner in the main workspace area and returns its rect.
fn show_create_project_banner(ui: &mut egui::Ui, area: Rect) -> Rect {
    let left = area.min.x + LayoutMetrics::HERO_CONTENT_LEFT;
    let right = (area.max.x - 62.0).max(left + 320.0);
    let top = area.min.y;
    let height = 148.0;
    let banner_rect = Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, top + height));

    let resp = ui.interact(
        banner_rect,
        egui::Id::NULL.with("create_project_hero_banner"),
        Sense::click(),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let hover_t = if resp.hovered() { 1.0 } else { 0.0 };
    paint_rounded_cyan_banner(ui.painter(), banner_rect, 8.0, hover_t);

    // Center lockup: dark tile with cyan `+` + Inter SemiBold "Create project"
    let label_color = Color32::from_rgb(1, 13, 13);
    let mut job = LayoutJob::single_section(
        "Create project".to_owned(),
        TextFormat {
            font_id: FontId::new(23.0, FontFamily::Name(HERO_FONT_FAMILY.into())),
            color: label_color,
            extra_letter_spacing: 0.45,
            ..Default::default()
        },
    );
    job.wrap.max_width = f32::INFINITY;
    let label_galley = ui.painter().layout_job(job);

    let icon_box_size = 28.0;
    let gap = 15.5;
    let total_w = icon_box_size + gap + label_galley.size().x;
    let start_x = (banner_rect.center().x - total_w * 0.5).round();
    let center_y = banner_rect.center().y.round();

    let box_rect = Rect::from_min_size(
        Pos2::new(start_x, (center_y - icon_box_size * 0.5).round()),
        Vec2::splat(icon_box_size),
    );
    ui.painter()
        .rect_filled(box_rect, CornerRadius::same(5), Color32::from_rgb(10, 29, 34));

    let c = box_rect.center();
    let plus_stroke = Stroke::new(2.4, Color32::from_rgb(108, 214, 232));
    ui.painter()
        .line_segment([Pos2::new(c.x - 6.0, c.y), Pos2::new(c.x + 6.0, c.y)], plus_stroke);
    ui.painter()
        .line_segment([Pos2::new(c.x, c.y - 6.0), Pos2::new(c.x, c.y + 6.0)], plus_stroke);

    let text_pos = Pos2::new(
        (box_rect.max.x + gap).round(),
        (center_y - label_galley.size().y * 0.5 - 1.5).round(),
    );
    ui.painter().galley(text_pos, label_galley, label_color);

    banner_rect
}

/// Renders the scrollable Home workspace below the pinned `+ Create project` banner:
/// 1) Omni Agent + 4 AI quick-action cards
/// 2) "AI-powered creative suite" carousel
/// 3) "Projects" toolbar + empty-state canvas
fn show_main_home_content(
    ui: &mut egui::Ui,
    area: Rect,
    banner_rect: Rect,
    state: &mut HomeWorkspaceState,
    suite_textures: &SuiteTextures,
) {
    let scroll_top = (banner_rect.max.y + 2.0).round();
    let scroll_viewport = Rect::from_min_max(
        Pos2::new(banner_rect.min.x, scroll_top),
        Pos2::new(banner_rect.max.x, area.max.y),
    );
    let content_w = scroll_viewport.width().max(320.0);

    let row1_top_pad = 18.0;
    let row1_h = 138.0;
    let suite_gap = 40.0;
    let suite_header_h = 26.0;
    let suite_card_h = 178.0;
    let projects_gap = 44.0;
    let projects_header_h = 30.0;
    let projects_empty_h = 210.0;
    let total_h = row1_top_pad
        + row1_h
        + suite_gap
        + suite_header_h
        + suite_card_h
        + projects_gap
        + projects_header_h
        + projects_empty_h;

    let scroll_output = ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_viewport), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("home_main_scroll")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                let (content_rect, _) =
                    ui.allocate_exact_size(Vec2::new(content_w, total_h), Sense::hover());

                let row1_rect = Rect::from_min_size(
                    Pos2::new(content_rect.min.x, (content_rect.min.y + row1_top_pad).round()),
                    Vec2::new(content_w, row1_h),
                );
                show_omni_and_quick_cards_row(ui, row1_rect, state);

                let suite_top = (row1_rect.max.y + suite_gap).round();
                let suite_rect = Rect::from_min_size(
                    Pos2::new(content_rect.min.x, suite_top),
                    Vec2::new(content_w, suite_header_h + suite_card_h),
                );
                show_creative_suite_section(ui, suite_rect, state, suite_textures);

                let projects_top = (suite_rect.max.y + projects_gap).round();
                let projects_rect = Rect::from_min_size(
                    Pos2::new(content_rect.min.x, projects_top),
                    Vec2::new(content_w, projects_header_h + projects_empty_h),
                );
                show_projects_section(ui, projects_rect, state);
            })
    });

    // Subtle top fade right underneath the pinned `+ Create project` banner when scrolled.
    if scroll_output.inner.state.clamped_offset().y > 2.0 {
        let fade_rect = Rect::from_min_max(
            scroll_viewport.min,
            Pos2::new(scroll_viewport.max.x, (scroll_viewport.min.y + 18.0).min(scroll_viewport.max.y)),
        );
        let mut mesh = egui::Mesh::default();
        let top_col = Color32::from_rgba_unmultiplied(6, 16, 19, 210);
        let bot_col = Color32::from_rgba_unmultiplied(6, 16, 19, 0);
        mesh.colored_vertex(fade_rect.left_top(), top_col);
        mesh.colored_vertex(fade_rect.right_top(), top_col);
        mesh.colored_vertex(fade_rect.right_bottom(), bot_col);
        mesh.colored_vertex(fade_rect.left_bottom(), bot_col);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(egui::Shape::mesh(mesh));
    }
}

fn show_omni_and_quick_cards_row(
    ui: &mut egui::Ui,
    row_rect: Rect,
    state: &mut HomeWorkspaceState,
) {
    let omni_w = (row_rect.width() * 0.436).round().max(260.0);
    let omni_gap = 18.0;
    let omni_rect = Rect::from_min_size(row_rect.min, Vec2::new(omni_w, row_rect.height()));

    // 1. Omni Agent teal gradient card
    paint_rounded_gradient_card(
        ui.painter(),
        omni_rect,
        10.0,
        Color32::from_rgb(3, 80, 96),
        Color32::from_rgb(4, 52, 62),
        Color32::from_rgb(1, 89, 103),
        Color32::from_rgb(6, 58, 71),
    );
    ui.painter().rect_stroke(
        omni_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 220, 232, 24)),
        egui::StrokeKind::Inside,
    );

    // Header: cyan orbital mark + "Omni Agent" + outlined amber "New" pill
    let icon_rect = Rect::from_min_size(
        Pos2::new((omni_rect.min.x + 15.0).round(), (omni_rect.min.y + 13.0).round()),
        Vec2::splat(16.0),
    );
    icons::draw_omni_agent_icon(ui.painter(), icon_rect);
    ui.painter().text(
        Pos2::new((icon_rect.max.x + 8.0).round(), icon_rect.center().y.round()),
        Align2::LEFT_CENTER,
        "Omni Agent",
        FontId::new(12.2, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(230, 246, 248),
    );
    let new_pill = Rect::from_min_size(
        Pos2::new((omni_rect.max.x - 45.0).round(), (omni_rect.min.y + 13.0).round()),
        Vec2::new(31.0, 16.0),
    );
    ui.painter().rect(
        new_pill,
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(218, 152, 46, 18),
        Stroke::new(1.0, Color32::from_rgb(208, 146, 46)),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        new_pill.center(),
        Align2::CENTER_CENTER,
        "New",
        FontId::new(9.2, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(232, 168, 56),
    );

    // Italic display tagline: "Create and edit in one flow"
    ui.painter().text(
        Pos2::new((omni_rect.min.x + 16.0).round(), (omni_rect.min.y + 52.0).round()),
        Align2::LEFT_CENTER,
        "Create and edit in one flow",
        FontId::new(16.5, FontFamily::Name(ITALIC_HERO_FONT_FAMILY.into())),
        Color32::from_rgb(242, 250, 252),
    );

    // Interactive prompt input bar + circular upward-arrow submit button
    let input_rect = Rect::from_min_max(
        Pos2::new((omni_rect.min.x + 14.0).round(), (omni_rect.max.y - 54.0).round()),
        Pos2::new((omni_rect.max.x - 14.0).round(), (omni_rect.max.y - 12.0).round()),
    );
    ui.painter().rect_filled(
        input_rect,
        CornerRadius::same(7),
        Color32::from_rgba_unmultiplied(195, 236, 244, 30),
    );

    let submit_center = Pos2::new((input_rect.max.x - 20.0).round(), input_rect.center().y.round());
    let submit_radius = 12.0;
    let submit_rect = Rect::from_center_size(submit_center, Vec2::splat(submit_radius * 2.0));
    let submit_resp = ui.interact(
        submit_rect,
        egui::Id::NULL.with("omni_agent_submit"),
        Sense::click(),
    );
    if submit_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let text_edit_rect = Rect::from_min_max(
        Pos2::new(input_rect.min.x + 11.0, input_rect.min.y + 9.0),
        Pos2::new(submit_rect.min.x - 8.0, input_rect.max.y - 8.0),
    );
    let mut submitted = submit_resp.clicked();
    ui.scope_builder(egui::UiBuilder::new().max_rect(text_edit_rect), |ui| {
        let edit_resp = ui.add(
            egui::TextEdit::singleline(&mut state.omni_prompt)
                .frame(egui::Frame::NONE)
                .desired_width(text_edit_rect.width())
                .font(FontId::new(11.8, FontFamily::Name(BODY_FONT_FAMILY.into())))
                .text_color(Color32::from_rgb(236, 248, 250))
                .hint_text(
                    egui::RichText::new("Describe your idea or task")
                        .color(Color32::from_rgb(122, 168, 176))
                        .font(FontId::new(11.8, FontFamily::Name(BODY_FONT_FAMILY.into()))),
                ),
        );
        if edit_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            submitted = true;
        }
    });
    if submitted && !state.omni_prompt.trim().is_empty() {
        state.last_status_hint = Some(format!("Omni Agent: {}", state.omni_prompt.trim()));
        state.omni_prompt.clear();
    }

    let has_prompt = !state.omni_prompt.trim().is_empty();
    let submit_bg = if has_prompt {
        Color32::from_rgb(44, 214, 232)
    } else if submit_resp.hovered() {
        Color32::from_rgba_unmultiplied(195, 236, 244, 82)
    } else {
        Color32::from_rgba_unmultiplied(180, 224, 232, 60)
    };
    let arrow_col = if has_prompt {
        Color32::from_rgb(6, 24, 28)
    } else {
        Color32::from_rgb(38, 86, 96)
    };
    ui.painter().circle_filled(submit_center, submit_radius, submit_bg);
    let arrow_stroke = Stroke::new(1.6, arrow_col);
    ui.painter().line_segment(
        [
            Pos2::new(submit_center.x, submit_center.y + 4.5),
            Pos2::new(submit_center.x, submit_center.y - 4.5),
        ],
        arrow_stroke,
    );
    ui.painter().add(egui::Shape::line(
        vec![
            Pos2::new(submit_center.x - 3.6, submit_center.y - 1.0),
            Pos2::new(submit_center.x, submit_center.y - 4.8),
            Pos2::new(submit_center.x + 3.6, submit_center.y - 1.0),
        ],
        arrow_stroke,
    ));

    // 2. Four AI quick-action cards to the right of Omni Agent
    let cards_left = (omni_rect.max.x + omni_gap).round();
    let cards_total_w = (row_rect.max.x - cards_left).max(200.0);
    let card_gap = 14.0;
    let card_w = ((cards_total_w - card_gap * 3.0) / 4.0).floor();

    struct QuickCardSpec {
        id: &'static str,
        title: &'static str,
        desc: &'static str,
        hover_desc: &'static str,
        badge: Option<&'static str>,
    }
    let quick_cards = [
        QuickCardSpec {
            id: "quick_ai_video",
            title: "AI video",
            desc: "Set ideas into\nmotion",
            hover_desc: "Go cinematic in 1080p",
            badge: Some("Ha..."),
        },
        QuickCardSpec {
            id: "quick_ai_image",
            title: "AI image",
            desc: "Turn ideas into\nimagery",
            hover_desc: "Create in any style",
            badge: None,
        },
        QuickCardSpec {
            id: "quick_extend_video",
            title: "Extend vi...",
            desc: "Seamlessly\nextend any ...",
            hover_desc: "Drag end, add next",
            badge: None,
        },
        QuickCardSpec {
            id: "quick_ai_edit",
            title: "AI edit",
            desc: "Edit clips by\ndescribing it",
            hover_desc: "Add, remove, change",
            badge: None,
        },
    ];

    for (idx, card) in quick_cards.iter().enumerate() {
        let x = cards_left + (idx as f32) * (card_w + card_gap);
        let w = if idx == 3 {
            (row_rect.max.x - x).max(card_w)
        } else {
            card_w
        };
        let rect = Rect::from_min_size(Pos2::new(x, row_rect.min.y), Vec2::new(w, row_rect.height()));
        let resp = ui.interact(rect, egui::Id::NULL.with(card.id), Sense::click());
        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.last_status_hint = Some(card.title.to_owned());
        }

        let card_bg = if hovered {
            Color32::from_rgb(24, 34, 37)
        } else {
            Color32::from_rgb(16, 23, 25)
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(10),
            card_bg,
            Stroke::new(1.0, Color32::from_rgb(24, 33, 36)),
            egui::StrokeKind::Inside,
        );

        // Top-left icon tile
        let tile = Rect::from_min_size(
            Pos2::new((rect.min.x + 12.0).round(), (rect.min.y + 14.0).round()),
            Vec2::splat(30.0),
        );
        ui.painter().rect_filled(
            tile,
            CornerRadius::same(7),
            if hovered {
                Color32::from_rgb(32, 46, 50)
            } else {
                Color32::from_rgb(24, 34, 37)
            },
        );
        let glyph_rect = Rect::from_center_size(tile.center(), Vec2::splat(16.0));
        let glyph_col = Color32::from_rgb(228, 234, 236);
        match idx {
            0 => icons::draw_ai_video_icon(ui.painter(), glyph_rect, glyph_col),
            1 => icons::draw_design_studio_icon(ui.painter(), glyph_rect, glyph_col),
            2 => icons::draw_extend_video_icon(ui.painter(), glyph_rect, glyph_col),
            _ => icons::draw_ai_edit_icon(ui.painter(), glyph_rect, glyph_col),
        }

        // Optional top-right amber pill badge (e.g. "Ha..." on AI video)
        if let Some(badge) = card.badge {
            let pill = Rect::from_min_size(
                Pos2::new((rect.max.x - 38.0).round(), (rect.min.y + 8.0).round()),
                Vec2::new(32.0, 15.0),
            );
            ui.painter().rect(
                pill,
                CornerRadius::same(7),
                Color32::from_rgba_unmultiplied(218, 152, 46, 20),
                Stroke::new(1.0, Color32::from_rgb(198, 138, 42)),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                pill.center(),
                Align2::CENTER_CENTER,
                badge,
                FontId::new(8.8, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
                Color32::from_rgb(232, 168, 56),
            );
        }

        // Title + 2-line description
        ui.painter().text(
            Pos2::new((rect.min.x + 12.0).round(), (rect.min.y + 72.0).round()),
            Align2::LEFT_CENTER,
            card.title,
            FontId::new(12.0, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
            Color32::from_rgb(234, 238, 240),
        );
        let desc_text = if hovered { card.hover_desc } else { card.desc };
        let desc_galley = ui.painter().layout(
            desc_text.to_owned(),
            FontId::new(10.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
            Color32::from_rgb(122, 130, 134),
            (rect.width() - 22.0).max(40.0),
        );
        ui.painter().galley(
            Pos2::new((rect.min.x + 12.0).round(), (rect.min.y + 87.0).round()),
            desc_galley,
            Color32::from_rgb(122, 130, 134),
        );
    }
}

fn show_creative_suite_section(
    ui: &mut egui::Ui,
    section_rect: Rect,
    state: &mut HomeWorkspaceState,
    suite_textures: &SuiteTextures,
) {
    ui.painter().text(
        Pos2::new(section_rect.min.x, (section_rect.min.y + 8.0).round()),
        Align2::LEFT_CENTER,
        "AI-powered creative suite",
        FontId::new(14.0, FontFamily::Name(HERO_FONT_FAMILY.into())),
        Color32::from_rgb(236, 240, 242),
    );

    let cards_top = (section_rect.min.y + 26.0).round();
    let card_h = (section_rect.max.y - cards_top).max(140.0);
    let card_gap = 18.0;
    let card_w = ((section_rect.width() - card_gap * 2.0) / 3.0).floor();
    let thumb_h = 118.0;

    struct SuiteCardSpec<'a> {
        id: &'static str,
        title: &'static str,
        subtitle: &'static str,
        texture: Option<&'a egui::TextureHandle>,
        fallback_colors: (Color32, Color32),
    }

    let all_cards = [
        SuiteCardSpec {
            id: "suite_video_generation",
            title: "Video generation",
            subtitle: "Seedance 2.5 & HappyWan available",
            texture: suite_textures.video_generation.as_ref(),
            fallback_colors: (Color32::from_rgb(38, 72, 68), Color32::from_rgb(16, 36, 40)),
        },
        SuiteCardSpec {
            id: "suite_video_studio",
            title: "Video Studio",
            subtitle: "Create sounds, voiceovers, dubbing, and more.",
            texture: suite_textures.video_studio.as_ref(),
            fallback_colors: (Color32::from_rgb(10, 126, 224), Color32::from_rgb(48, 178, 242)),
        },
        SuiteCardSpec {
            id: "suite_design_studio",
            title: "Design Studio",
            subtitle: "Bring your imagination to life in the easiest way.",
            texture: suite_textures.design_studio.as_ref(),
            fallback_colors: (Color32::from_rgb(82, 206, 244), Color32::from_rgb(46, 152, 210)),
        },
        SuiteCardSpec {
            id: "suite_enhance_quality",
            title: "Enhance quality",
            subtitle: "Personalized clarity, powered by smart AI.",
            texture: suite_textures.video_generation.as_ref(),
            fallback_colors: (Color32::from_rgb(24, 90, 118), Color32::from_rgb(14, 48, 66)),
        },
    ];

    let max_offset = all_cards.len().saturating_sub(3);
    state.suite_offset = state.suite_offset.min(max_offset);

    for slot in 0..3 {
        let card = &all_cards[state.suite_offset + slot];
        let x = section_rect.min.x + (slot as f32) * (card_w + card_gap);
        let w = if slot == 2 {
            (section_rect.max.x - x).max(card_w)
        } else {
            card_w
        };
        let card_rect = Rect::from_min_size(Pos2::new(x, cards_top), Vec2::new(w, card_h));
        let resp = ui.interact(card_rect, egui::Id::NULL.with((card.id, slot)), Sense::click());
        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.last_status_hint = Some(card.title.to_owned());
        }

        // Card container
        let footer_bg = if hovered {
            Color32::from_rgb(26, 28, 30)
        } else {
            Color32::from_rgb(19, 19, 20)
        };
        ui.painter().rect_filled(card_rect, CornerRadius::same(8), footer_bg);

        // Top thumbnail artwork
        let thumb_rect = Rect::from_min_size(card_rect.min, Vec2::new(card_rect.width(), thumb_h));
        if let Some(tex) = card.texture {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            ui.painter().image(tex.id(), thumb_rect, uv, Color32::WHITE);
        } else {
            paint_rounded_gradient_card(
                ui.painter(),
                thumb_rect,
                8.0,
                card.fallback_colors.0,
                card.fallback_colors.1,
                card.fallback_colors.0,
                card.fallback_colors.1,
            );
        }

        // Footer title + subtitle
        ui.painter().text(
            Pos2::new((card_rect.min.x + 12.0).round(), (thumb_rect.max.y + 18.0).round()),
            Align2::LEFT_CENTER,
            card.title,
            FontId::new(12.0, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
            Color32::from_rgb(232, 236, 238),
        );
        let sub_galley = ui.painter().layout(
            card.subtitle.to_owned(),
            FontId::new(10.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
            Color32::from_rgb(122, 126, 128),
            (card_rect.width() - 24.0).max(80.0),
        );
        ui.painter().galley(
            Pos2::new((card_rect.min.x + 12.0).round(), (thumb_rect.max.y + 30.0).round()),
            sub_galley,
            Color32::from_rgb(122, 126, 128),
        );
    }

    // Right-edge soft fade + circular '>' next button (matching CapCut's carousel overlay)
    if state.suite_offset < max_offset {
        let fade_rect = Rect::from_min_max(
            Pos2::new(section_rect.max.x - 42.0, cards_top),
            Pos2::new(section_rect.max.x, cards_top + card_h),
        );
        let mut fade = egui::Mesh::default();
        let clear = Color32::from_rgba_unmultiplied(9, 9, 9, 0);
        let dark = Color32::from_rgba_unmultiplied(9, 9, 9, 200);
        fade.colored_vertex(fade_rect.left_top(), clear);
        fade.colored_vertex(fade_rect.right_top(), dark);
        fade.colored_vertex(fade_rect.right_bottom(), dark);
        fade.colored_vertex(fade_rect.left_bottom(), clear);
        fade.add_triangle(0, 1, 2);
        fade.add_triangle(0, 2, 3);
        ui.painter().add(egui::Shape::mesh(fade));

        let next_center = Pos2::new((section_rect.max.x - 16.0).round(), (cards_top + thumb_h * 0.72).round());
        let next_rect = Rect::from_center_size(next_center, Vec2::splat(28.0));
        let next_resp = ui.interact(next_rect, egui::Id::NULL.with("suite_carousel_next"), Sense::click());
        if next_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if next_resp.clicked() {
            state.suite_offset = (state.suite_offset + 1).min(max_offset);
        }
        ui.painter().circle_filled(
            next_center,
            14.0,
            if next_resp.hovered() {
                Color32::from_rgba_unmultiplied(68, 74, 80, 235)
            } else {
                Color32::from_rgba_unmultiplied(46, 52, 56, 215)
            },
        );
        ui.painter().add(egui::Shape::line(
            vec![
                Pos2::new(next_center.x - 2.5, next_center.y - 4.5),
                Pos2::new(next_center.x + 2.5, next_center.y),
                Pos2::new(next_center.x - 2.5, next_center.y + 4.5),
            ],
            Stroke::new(1.6, Color32::from_rgb(220, 224, 228)),
        ));
    }

    // Left '<' button when scrolled forward
    if state.suite_offset > 0 {
        let prev_center = Pos2::new((section_rect.min.x + 16.0).round(), (cards_top + thumb_h * 0.72).round());
        let prev_rect = Rect::from_center_size(prev_center, Vec2::splat(28.0));
        let prev_resp = ui.interact(prev_rect, egui::Id::NULL.with("suite_carousel_prev"), Sense::click());
        if prev_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if prev_resp.clicked() {
            state.suite_offset = state.suite_offset.saturating_sub(1);
        }
        ui.painter().circle_filled(
            prev_center,
            14.0,
            if prev_resp.hovered() {
                Color32::from_rgba_unmultiplied(68, 74, 80, 235)
            } else {
                Color32::from_rgba_unmultiplied(46, 52, 56, 215)
            },
        );
        ui.painter().add(egui::Shape::line(
            vec![
                Pos2::new(prev_center.x + 2.5, prev_center.y - 4.5),
                Pos2::new(prev_center.x - 2.5, prev_center.y),
                Pos2::new(prev_center.x + 2.5, prev_center.y + 4.5),
            ],
            Stroke::new(1.6, Color32::from_rgb(220, 224, 228)),
        ));
    }
}

fn show_projects_section(ui: &mut egui::Ui, section_rect: Rect, state: &mut HomeWorkspaceState) {
    let header_center_y = (section_rect.min.y + 14.0).round();
    ui.painter().text(
        Pos2::new(section_rect.min.x, header_center_y),
        Align2::LEFT_CENTER,
        if state.trash_active { "Trash" } else { "Projects" },
        FontId::new(15.0, FontFamily::Name(HERO_FONT_FAMILY.into())),
        Color32::from_rgb(240, 242, 244),
    );

    // Right-aligned Projects toolbar: [Search] [Grid ▾] [Trash] [Project sync]
    let btn_h = 26.0;
    let btn_top = (header_center_y - btn_h * 0.5).round();
    let gap = 8.0;

    let sync_w = 100.0;
    let sync_rect = Rect::from_min_size(Pos2::new(section_rect.max.x - sync_w, btn_top), Vec2::new(sync_w, btn_h));
    let sync_resp = paint_projects_toolbar_btn(ui, sync_rect, "projects_btn_sync", state.project_sync_active);
    if sync_resp.clicked() {
        state.project_sync_active = !state.project_sync_active;
    }
    icons::draw_project_sync_icon(
        ui.painter(),
        Rect::from_center_size(Pos2::new(sync_rect.min.x + 15.0, sync_rect.center().y), Vec2::new(14.0, 12.0)),
        if state.project_sync_active {
            Color32::from_rgb(66, 224, 242)
        } else {
            Color32::from_rgb(218, 220, 224)
        },
    );
    ui.painter().text(
        Pos2::new(sync_rect.min.x + 27.0, sync_rect.center().y),
        Align2::LEFT_CENTER,
        "Project sync",
        FontId::new(11.0, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(220, 222, 226),
    );

    let trash_w = 64.0;
    let trash_rect = Rect::from_min_size(Pos2::new(sync_rect.min.x - gap - trash_w, btn_top), Vec2::new(trash_w, btn_h));
    let trash_resp = paint_projects_toolbar_btn(ui, trash_rect, "projects_btn_trash", state.trash_active);
    if trash_resp.clicked() {
        state.trash_active = !state.trash_active;
    }
    icons::draw_trash_icon(
        ui.painter(),
        Rect::from_center_size(Pos2::new(trash_rect.min.x + 14.0, trash_rect.center().y), Vec2::splat(13.0)),
        Color32::from_rgb(218, 220, 224),
    );
    ui.painter().text(
        Pos2::new(trash_rect.min.x + 25.0, trash_rect.center().y),
        Align2::LEFT_CENTER,
        "Trash",
        FontId::new(11.0, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(220, 222, 226),
    );

    let view_w = 40.0;
    let view_rect = Rect::from_min_size(Pos2::new(trash_rect.min.x - gap - view_w, btn_top), Vec2::new(view_w, btn_h));
    let view_resp = paint_projects_toolbar_btn(ui, view_rect, "projects_btn_view", false);
    if view_resp.clicked() {
        state.project_view_grid = !state.project_view_grid;
    }
    icons::draw_grid_view_icon(
        ui.painter(),
        Rect::from_center_size(Pos2::new(view_rect.min.x + 13.0, view_rect.center().y), Vec2::splat(12.5)),
        Color32::from_rgb(218, 220, 224),
    );
    let caret_c = Pos2::new(view_rect.max.x - 10.0, view_rect.center().y);
    ui.painter().add(egui::Shape::line(
        vec![
            Pos2::new(caret_c.x - 3.0, caret_c.y - 1.5),
            Pos2::new(caret_c.x, caret_c.y + 1.8),
            Pos2::new(caret_c.x + 3.0, caret_c.y - 1.5),
        ],
        Stroke::new(1.3, Color32::from_rgb(176, 180, 184)),
    ));

    let search_w = if state.project_search_open { 148.0 } else { 26.0 };
    let search_rect = Rect::from_min_size(Pos2::new(view_rect.min.x - gap - search_w, btn_top), Vec2::new(search_w, btn_h));
    let search_resp = paint_projects_toolbar_btn(ui, search_rect, "projects_btn_search", state.project_search_open);
    icons::draw_search_icon(
        ui.painter(),
        Rect::from_center_size(Pos2::new(search_rect.min.x + 13.0, search_rect.center().y), Vec2::splat(13.0)),
        Color32::from_rgb(218, 220, 224),
    );
    if state.project_search_open {
        let edit_rect = Rect::from_min_max(
            Pos2::new(search_rect.min.x + 24.0, search_rect.min.y + 4.0),
            Pos2::new(search_rect.max.x - 6.0, search_rect.max.y - 4.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
            let edit = ui.add(
                egui::TextEdit::singleline(&mut state.project_search_query)
                    .frame(egui::Frame::NONE)
                    .desired_width(edit_rect.width())
                    .font(FontId::new(11.0, FontFamily::Name(BODY_FONT_FAMILY.into())))
                    .text_color(Color32::from_rgb(232, 234, 236))
                    .hint_text("Search projects"),
            );
            if edit.lost_focus() && state.project_search_query.is_empty() {
                state.project_search_open = false;
            }
        });
    } else if search_resp.clicked() {
        state.project_search_open = true;
    }

    // Centered empty-state graphic + message
    let empty_icon_center = Pos2::new(section_rect.center().x.round(), (section_rect.min.y + 104.0).round());
    icons::draw_empty_projects_icon(
        ui.painter(),
        Rect::from_center_size(empty_icon_center, Vec2::new(56.0, 50.0)),
        Color32::from_rgb(104, 106, 110),
    );
    let empty_msg = if state.trash_active {
        "Deleted projects stay in Trash for 30 days before permanent removal."
    } else if !state.project_search_query.trim().is_empty() {
        "No projects match your search query."
    } else {
        "Project edited will be saved automatically. Start creating your own videos!"
    };
    ui.painter().text(
        Pos2::new(section_rect.center().x.round(), (empty_icon_center.y + 48.0).round()),
        Align2::CENTER_CENTER,
        empty_msg,
        FontId::new(11.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
        Color32::from_rgb(138, 140, 142),
    );
}

fn paint_projects_toolbar_btn(
    ui: &mut egui::Ui,
    rect: Rect,
    id_salt: &str,
    active: bool,
) -> Response {
    let resp = ui.interact(rect, egui::Id::NULL.with(id_salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if active {
        Color32::from_rgb(28, 52, 58)
    } else if resp.hovered() {
        Color32::from_rgb(52, 52, 58)
    } else {
        Color32::from_rgb(39, 39, 43)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
    resp
}

fn paint_rounded_cyan_banner(painter: &egui::Painter, rect: Rect, radius: f32, hover_t: f32) {
    let cols: usize = 36;
    let rows: usize = 12;
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let hover_r = 8.0 * hover_t;
    let hover_g = 21.0 * hover_t;
    let hover_b = 24.0 * hover_t;

    // CapCut banner gradient: bright aqua left -> vivid electric cyan mid -> diagonal light beam -> teal right
    let sample_color = |p: Pos2| -> Color32 {
        let u = ((p.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
        let v = ((p.y - rect.min.y) / rect.height().max(1.0)).clamp(0.0, 1.0);

        let (base_r, base_g, base_b) = if u <= 0.08 {
            let t = (u / 0.08).clamp(0.0, 1.0);
            (
                142.0 * (1.0 - t) + 88.0 * t,
                216.0 * (1.0 - t) + 210.0 * t,
                226.0 * (1.0 - t) + 225.0 * t,
            )
        } else if u <= 0.58 {
            let t = ((u - 0.08) / 0.50).clamp(0.0, 1.0);
            (
                88.0 * (1.0 - t) + 4.0 * t,
                210.0 * (1.0 - t) + 185.0 * t,
                225.0 * (1.0 - t) + 221.0 * t,
            )
        } else {
            let t = ((u - 0.58) / 0.42).clamp(0.0, 1.0);
            (
                4.0 * (1.0 - t) + 42.0 * t,
                185.0 * (1.0 - t) + 180.0 * t,
                221.0 * (1.0 - t) + 201.0 * t,
            )
        };

        let beam_center = 0.56 + 0.19 * v;
        let beam_half_width = 0.31 - 0.15 * v;
        let dist = ((u - beam_center) / beam_half_width).abs().clamp(0.0, 1.0);
        let s_dist = dist * dist * (3.0 - 2.0 * dist);
        let glow = (1.0 - s_dist) * (1.0 - 0.78 * v);

        Color32::from_rgb(
            (base_r + glow * 142.0 + hover_r).clamp(0.0, 255.0) as u8,
            (base_g + glow * 32.0 + hover_g).clamp(0.0, 255.0) as u8,
            (base_b + glow * 14.0 + hover_b).clamp(0.0, 255.0) as u8,
        )
    };

    // Subdivide the inner rectangle [min + r .. max - r] plus clean outer edge bands & corner fans
    let mut mesh = egui::Mesh::default();
    let inner_min_x = rect.min.x + r;
    let inner_max_x = (rect.max.x - r).max(inner_min_x + 1.0);
    let inner_min_y = rect.min.y + r;
    let inner_max_y = (rect.max.y - r).max(inner_min_y + 1.0);

    let x_stops: Vec<f32> = std::iter::once(rect.min.x)
        .chain((0..=cols).map(|i| inner_min_x + (inner_max_x - inner_min_x) * (i as f32 / cols as f32)))
        .chain(std::iter::once(rect.max.x))
        .collect();
    let y_stops: Vec<f32> = std::iter::once(rect.min.y)
        .chain((0..=rows).map(|i| inner_min_y + (inner_max_y - inner_min_y) * (i as f32 / rows as f32)))
        .chain(std::iter::once(rect.max.y))
        .collect();

    let total_cols = x_stops.len();
    let total_rows = y_stops.len();
    for &y in &y_stops {
        for &x in &x_stops {
            let pos = Pos2::new(x, y);
            mesh.colored_vertex(pos, sample_color(pos));
        }
    }

    let stride = total_cols as u32;
    for iy in 0..(total_rows - 1) as u32 {
        for ix in 0..(total_cols - 1) as u32 {
            // Skip the 4 corner cells so we replace them with smooth circular fans
            let is_corner_cell = (ix == 0 || ix == (total_cols - 2) as u32)
                && (iy == 0 || iy == (total_rows - 2) as u32);
            if is_corner_cell {
                continue;
            }
            let a = iy * stride + ix;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            mesh.add_triangle(a, b, d);
            mesh.add_triangle(a, d, c);
        }
    }

    // Add crisp circular triangle fans for all 4 rounded corners
    let corner_defs = [
        (Pos2::new(inner_max_x, inner_min_y), -std::f32::consts::FRAC_PI_2, 0.0),
        (Pos2::new(inner_max_x, inner_max_y), 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(inner_min_x, inner_max_y), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(inner_min_x, inner_min_y), std::f32::consts::PI, std::f32::consts::PI * 1.5),
    ];
    let steps = 12usize;
    for (pivot, a0, a1) in corner_defs {
        let p_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(pivot, sample_color(pivot));
        for s in 0..steps {
            let t0 = a0 + (a1 - a0) * (s as f32 / steps as f32);
            let t1 = a0 + (a1 - a0) * ((s + 1) as f32 / steps as f32);
            let pt0 = Pos2::new(pivot.x + r * t0.cos(), pivot.y + r * t0.sin());
            let pt1 = Pos2::new(pivot.x + r * t1.cos(), pivot.y + r * t1.sin());
            let i0 = mesh.vertices.len() as u32;
            mesh.colored_vertex(pt0, sample_color(pt0));
            let i1 = mesh.vertices.len() as u32;
            mesh.colored_vertex(pt1, sample_color(pt1));
            mesh.add_triangle(p_idx, i0, i1);
        }
    }

    painter.add(egui::Shape::mesh(mesh));
}
