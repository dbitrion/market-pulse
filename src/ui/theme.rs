use crate::models::{EntryLevel, Sphere};
use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Rect, Response,
    Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, Visuals,
};
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    SoftLight,
    SoftDark,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_canvas: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_card_selected: Color32,
    pub bg_subtle: Color32,
    pub bg_input: Color32,
    pub border: Color32,
    pub border_accent: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub warm: Color32,
    pub warm_soft: Color32,
    pub cool: Color32,
    pub cool_soft: Color32,
    pub ok: Color32,
    pub ok_soft: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
}

impl Palette {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::SoftLight => Self {
                bg_canvas: Color32::from_rgb(246, 245, 241),       // #F6F5F1 warm oat paper
                bg_card: Color32::from_rgb(255, 255, 255),         // #FFFFFF soft card
                bg_card_hover: Color32::from_rgb(248, 247, 243),   // #F8F7F3
                bg_card_selected: Color32::from_rgb(239, 245, 241),// #EFF5F1 soft sage wash
                bg_subtle: Color32::from_rgb(236, 234, 227),       // #ECEAE3 warm stone
                bg_input: Color32::from_rgb(255, 255, 255),
                border: Color32::from_rgb(229, 226, 217),          // #E5E2D9 hairline
                border_accent: Color32::from_rgb(122, 158, 140),   // #7A9E8C sage border
                text_primary: Color32::from_rgb(35, 34, 32),       // #232220 warm charcoal
                text_secondary: Color32::from_rgb(95, 91, 84),     // #5F5B54
                text_muted: Color32::from_rgb(142, 137, 128),      // #8E8980
                accent: Color32::from_rgb(68, 114, 94),            // #44725E calm sage
                accent_soft: Color32::from_rgb(226, 238, 232),     // #E2EEE8
                warm: Color32::from_rgb(176, 110, 72),             // #B06E48 warm clay
                warm_soft: Color32::from_rgb(247, 235, 227),       // #F7EBE3
                cool: Color32::from_rgb(76, 108, 138),             // #4C6C8A dusty blue
                cool_soft: Color32::from_rgb(228, 236, 243),       // #E4ECF3
                ok: Color32::from_rgb(66, 128, 96),                // #428060
                ok_soft: Color32::from_rgb(225, 240, 232),
                warn: Color32::from_rgb(176, 128, 56),             // #B08038
                warn_soft: Color32::from_rgb(248, 240, 224),
                danger: Color32::from_rgb(174, 84, 78),            // #AE544E
                danger_soft: Color32::from_rgb(247, 231, 230),
            },
            ThemeMode::SoftDark => Self {
                bg_canvas: Color32::from_rgb(24, 25, 28),          // #18191C warm obsidian
                bg_card: Color32::from_rgb(32, 34, 39),            // #202227 soft slate card
                bg_card_hover: Color32::from_rgb(38, 41, 47),      // #26292F
                bg_card_selected: Color32::from_rgb(33, 44, 40),   // #212C28 sage dusk
                bg_subtle: Color32::from_rgb(42, 45, 52),          // #2A2D34
                bg_input: Color32::from_rgb(28, 30, 35),
                border: Color32::from_rgb(49, 53, 62),             // #31353E
                border_accent: Color32::from_rgb(104, 152, 128),   // #689880
                text_primary: Color32::from_rgb(235, 233, 228),    // #EBE9E4
                text_secondary: Color32::from_rgb(168, 165, 158),  // #A8A59E
                text_muted: Color32::from_rgb(118, 116, 110),      // #76746E
                accent: Color32::from_rgb(122, 174, 148),          // #7AAE94 soft mint sage
                accent_soft: Color32::from_rgb(36, 52, 45),        // #24342D
                warm: Color32::from_rgb(212, 148, 108),            // #D4946C
                warm_soft: Color32::from_rgb(53, 40, 33),
                cool: Color32::from_rgb(130, 168, 204),            // #82A8CC
                cool_soft: Color32::from_rgb(33, 44, 56),
                ok: Color32::from_rgb(114, 174, 140),
                ok_soft: Color32::from_rgb(33, 50, 41),
                warn: Color32::from_rgb(208, 162, 92),
                warn_soft: Color32::from_rgb(52, 44, 30),
                danger: Color32::from_rgb(208, 118, 112),
                danger_soft: Color32::from_rgb(54, 34, 34),
            },
        }
    }

    pub fn sphere_colors(&self, sphere: Sphere, mode: ThemeMode) -> (Color32, Color32) {
        match mode {
            ThemeMode::SoftLight => match sphere {
                Sphere::DesignVisual => (Color32::from_rgb(156, 94, 72), Color32::from_rgb(246, 234, 228)),
                Sphere::VideoContent => (Color32::from_rgb(132, 92, 148), Color32::from_rgb(241, 234, 245)),
                Sphere::DataSql => (Color32::from_rgb(66, 108, 138), Color32::from_rgb(227, 236, 244)),
                Sphere::BotsAi => (Color32::from_rgb(64, 118, 96), Color32::from_rgb(225, 239, 233)),
                Sphere::WebApps => (Color32::from_rgb(82, 98, 142), Color32::from_rgb(230, 234, 245)),
                Sphere::DevOpsCloud => (Color32::from_rgb(56, 114, 120), Color32::from_rgb(224, 239, 241)),
                Sphere::Modeling3D => (Color32::from_rgb(144, 84, 116), Color32::from_rgb(245, 232, 239)),
                Sphere::QaTesting => (Color32::from_rgb(86, 118, 72), Color32::from_rgb(231, 240, 227)),
                Sphere::MarketingBiz => (Color32::from_rgb(158, 118, 52), Color32::from_rgb(247, 239, 223)),
                Sphere::Other => (Color32::from_rgb(112, 108, 100), Color32::from_rgb(236, 234, 227)),
            },
            ThemeMode::SoftDark => match sphere {
                Sphere::DesignVisual => (Color32::from_rgb(218, 152, 128), Color32::from_rgb(54, 39, 34)),
                Sphere::VideoContent => (Color32::from_rgb(194, 156, 212), Color32::from_rgb(48, 38, 54)),
                Sphere::DataSql => (Color32::from_rgb(132, 174, 208), Color32::from_rgb(33, 45, 56)),
                Sphere::BotsAi => (Color32::from_rgb(124, 180, 154), Color32::from_rgb(32, 48, 42)),
                Sphere::WebApps => (Color32::from_rgb(150, 166, 214), Color32::from_rgb(37, 42, 58)),
                Sphere::DevOpsCloud => (Color32::from_rgb(120, 184, 192), Color32::from_rgb(30, 48, 52)),
                Sphere::Modeling3D => (Color32::from_rgb(212, 148, 182), Color32::from_rgb(54, 36, 46)),
                Sphere::QaTesting => (Color32::from_rgb(152, 190, 134), Color32::from_rgb(38, 49, 34)),
                Sphere::MarketingBiz => (Color32::from_rgb(214, 174, 106), Color32::from_rgb(52, 44, 30)),
                Sphere::Other => (Color32::from_rgb(164, 160, 152), Color32::from_rgb(44, 46, 52)),
            },
        }
    }

    pub fn entry_colors(&self, level: EntryLevel) -> (Color32, Color32) {
        match level {
            EntryLevel::Low => (self.ok, self.ok_soft),
            EntryLevel::Medium => (self.cool, self.cool_soft),
            EntryLevel::High => (self.warm, self.warm_soft),
        }
    }
}

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let regular_candidates = [
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    ];
    let semibold_candidates = [
        "/usr/share/fonts/noto/NotoSans-Medium.ttf",
        "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ];
    let bold_candidates = [
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
    ];

    let load_first = |paths: &[&str]| -> Option<Arc<FontData>> {
        for p in paths {
            if Path::new(p).exists() {
                if let Ok(bytes) = std::fs::read(p) {
                    return Some(Arc::new(FontData::from_owned(bytes)));
                }
            }
        }
        None
    };

    if let Some(reg) = load_first(&regular_candidates) {
        fonts.font_data.insert("ui_regular".into(), reg);
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "ui_regular".into());
    }

    let mut semibold_chain = Vec::new();
    if let Some(sb) = load_first(&semibold_candidates) {
        fonts.font_data.insert("ui_semibold".into(), sb);
        semibold_chain.push("ui_semibold".into());
    }
    if let Some(default_prop) = fonts.families.get(&FontFamily::Proportional) {
        semibold_chain.extend(default_prop.iter().cloned());
    }
    fonts
        .families
        .insert(FontFamily::Name("semibold".into()), semibold_chain);

    let mut bold_chain = Vec::new();
    if let Some(b) = load_first(&bold_candidates) {
        fonts.font_data.insert("ui_bold".into(), b);
        bold_chain.push("ui_bold".into());
    }
    if let Some(default_prop) = fonts.families.get(&FontFamily::Proportional) {
        bold_chain.extend(default_prop.iter().cloned());
    }
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), bold_chain);

    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    let p = Palette::for_mode(mode);
    let mut visuals = match mode {
        ThemeMode::SoftLight => Visuals::light(),
        ThemeMode::SoftDark => Visuals::dark(),
    };

    visuals.window_fill = p.bg_canvas;
    visuals.panel_fill = p.bg_canvas;
    visuals.faint_bg_color = p.bg_subtle;
    visuals.extreme_bg_color = p.bg_input;
    visuals.override_text_color = Some(p.text_primary);
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    visuals.hyperlink_color = p.accent;

    visuals.widgets.noninteractive.bg_fill = p.bg_card;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_subtle;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

    visuals.widgets.inactive.bg_fill = p.bg_card;
    visuals.widgets.inactive.weak_bg_fill = p.bg_subtle;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_secondary);

    visuals.widgets.hovered.bg_fill = p.bg_card_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_subtle;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_accent);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.accent);

    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(12);

    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_inner_margin = 4.0;
        style.interaction.selectable_labels = false;

        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(19.0, FontFamily::Name("bold".into())),
        );
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(13.5, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(13.0, FontFamily::Name("semibold".into())));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::new(11.5, FontFamily::Proportional));
    });

    p
}

pub fn card_frame(p: &Palette, selected: bool, hovered: bool) -> egui::Frame {
    let fill = if selected {
        p.bg_card_selected
    } else if hovered {
        p.bg_card_hover
    } else {
        p.bg_card
    };
    let stroke = if selected {
        Stroke::new(1.25_f32, p.border_accent)
    } else {
        Stroke::new(1.0_f32, p.border)
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(16, 14))
}

pub fn surface_frame(p: &Palette, padding: Margin) -> egui::Frame {
    egui::Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(padding)
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).font(font_semibold(11.5)).color(fg));
        });
}

pub fn clickable_pill(
    ui: &mut Ui,
    text: &str,
    active: bool,
    fg_active: Color32,
    bg_active: Color32,
    p: &Palette,
) -> Response {
    let (fg, bg, stroke) = if active {
        (fg_active, bg_active, Stroke::new(1.0_f32, fg_active.gamma_multiply(0.45)))
    } else {
        (p.text_secondary, p.bg_card, Stroke::new(1.0_f32, p.border))
    };

    let btn = egui::Button::new(egui::RichText::new(text).font(font_semibold(12.0)).color(fg))
        .fill(bg)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(99))
        .min_size(Vec2::new(0.0, 28.0));

    ui.add(btn)
}

pub fn soft_button(ui: &mut Ui, text: &str, primary: bool, p: &Palette) -> Response {
    let (fg, bg, stroke) = if primary {
        (Color32::WHITE, p.accent, Stroke::NONE)
    } else {
        (p.text_primary, p.bg_card, Stroke::new(1.0_f32, p.border))
    };

    let btn = egui::Button::new(egui::RichText::new(text).font(font_semibold(12.5)).color(fg))
        .fill(bg)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(10))
        .min_size(Vec2::new(0.0, 32.0));

    ui.add(btn)
}

pub fn soft_progress_bar(ui: &mut Ui, fraction: f32, fill: Color32, track: Color32, height: f32) {
    let frac = fraction.clamp(0.0, 1.0);
    let desired = Vec2::new(ui.available_width().max(40.0), height);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let radius = CornerRadius::same((height / 2.0).ceil() as u8);

    ui.painter().rect_filled(rect, radius, track);
    if frac > 0.0 {
        let fill_w = (rect.width() * frac).max(height);
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w.min(rect.width()), height));
        ui.painter().rect_filled(fill_rect, radius, fill);
    }
}

pub fn status_dot(ui: &mut Ui, color: Color32, radius: f32) {
    let size = Vec2::splat(radius * 2.0 + 2.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().circle_filled(rect.center(), radius, color);
}

/// Crisp anti-aliased vector chevron (right when collapsed, down when expanded)
pub fn chevron(ui: &mut Ui, expanded: bool, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    let c = rect.center();
    let r = 4.0_f32;
    let pts = if expanded {
        vec![
            egui::pos2(c.x - r, c.y - r * 0.45),
            egui::pos2(c.x, c.y + r * 0.6),
            egui::pos2(c.x + r, c.y - r * 0.45),
        ]
    } else {
        vec![
            egui::pos2(c.x - r * 0.45, c.y - r),
            egui::pos2(c.x + r * 0.6, c.y),
            egui::pos2(c.x - r * 0.45, c.y + r),
        ]
    };
    ui.painter().add(egui::Shape::line(pts, Stroke::new(1.8_f32, color)));
}

pub fn subtle_divider(ui: &mut Ui, p: &Palette) {
    let desired = Vec2::new(ui.available_width().max(10.0), 1.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.border);
}

pub fn soft_metric_box(
    ui: &mut Ui,
    label: &str,
    value: &str,
    sub: &str,
    accent: Color32,
    p: &Palette,
) {
    egui::Frame::new()
        .fill(p.bg_canvas)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(label).size(11.0).color(p.text_muted));
            ui.add_space(2.0);
            ui.label(egui::RichText::new(value).font(font_bold(15.5)).color(accent));
            if !sub.is_empty() {
                ui.add_space(1.0);
                ui.label(egui::RichText::new(sub).size(11.0).color(p.text_secondary));
            }
        });
}

pub fn paint_card_highlight_border(ui: &Ui, rect: Rect, color: Color32) {
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.25_f32, color), StrokeKind::Inside);
}
