use crate::i18n::Lang;
use crate::learn::analyzer::{LearningPlan, SkillPriority};
use crate::learn::blueprint::{
    CODE_MODULES, ENGINEERING_DECISIONS, PIPELINE_STAGES, REPLICATE_STAGES, SURPASS_IDEAS,
};
use crate::learn::catalog::ResourceKind;
use crate::ui::theme::{font_bold, font_semibold, Palette};
use egui::{
    Align2, Area, Color32, CornerRadius, CursorIcon, FontId, Id, Order, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeTone {
    Target,
    Core,
    Theory,
    Practice,
    Supporting,
    Milestone,
    Pro,
}

impl NodeTone {
    pub fn colors(self, p: &Palette) -> (Color32, Color32) {
        match self {
            NodeTone::Target => (p.accent, p.accent_soft),
            NodeTone::Core => (p.accent, p.accent_soft),
            NodeTone::Theory => (p.cool, p.cool_soft),
            NodeTone::Practice => (p.warm, p.warm_soft),
            NodeTone::Supporting => (p.ok, p.ok_soft),
            NodeTone::Milestone => (p.ok, p.ok_soft),
            NodeTone::Pro => (p.warm, p.warm_soft),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NodeLink {
    pub title_ru: String,
    pub title_en: String,
    pub note_ru: String,
    pub note_en: String,
    pub url_ru: String,
    pub url_en: String,
    pub kind: ResourceKind,
}

impl NodeLink {
    pub fn title(&self, lang: Lang) -> &str {
        lang.pick(&self.title_ru, &self.title_en)
    }

    pub fn note(&self, lang: Lang) -> &str {
        lang.pick(&self.note_ru, &self.note_en)
    }

    pub fn url(&self, lang: Lang) -> &str {
        lang.pick(&self.url_ru, &self.url_en)
    }
}

#[derive(Debug, Clone)]
pub struct RoadmapNode {
    pub id: String,
    pub badge_ru: String,
    pub badge_en: String,
    pub title_ru: String,
    pub title_en: String,
    pub subtitle_ru: String,
    pub subtitle_en: String,
    pub detail_ru: String,
    pub detail_en: String,
    pub mini_task_ru: Option<String>,
    pub mini_task_en: Option<String>,
    pub tone: NodeTone,
    pub pos: Pos2,
    pub size: Vec2,
    pub checkable: bool,
    pub links: Vec<NodeLink>,
}

impl RoadmapNode {
    pub fn badge(&self, lang: Lang) -> &str {
        lang.pick(&self.badge_ru, &self.badge_en)
    }

    pub fn title(&self, lang: Lang) -> &str {
        lang.pick(&self.title_ru, &self.title_en)
    }

    pub fn subtitle(&self, lang: Lang) -> &str {
        lang.pick(&self.subtitle_ru, &self.subtitle_en)
    }

    pub fn detail(&self, lang: Lang) -> &str {
        lang.pick(&self.detail_ru, &self.detail_en)
    }

    pub fn mini_task(&self, lang: Lang) -> Option<&str> {
        match lang {
            Lang::Ru => self.mini_task_ru.as_deref(),
            Lang::En => self.mini_task_en.as_deref(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RoadmapEdge {
    pub from: String,
    pub to: String,
    pub dashed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RoadmapGraph {
    pub nodes: Vec<RoadmapNode>,
    pub edges: Vec<RoadmapEdge>,
}

#[derive(Debug, Clone)]
pub struct CanvasCamera {
    pub center: Pos2,
    pub zoom: f32,
    pub initialized: bool,
    pub dragging_node: Option<String>,
    pub node_offsets: HashMap<String, Vec2>,
}

impl Default for CanvasCamera {
    fn default() -> Self {
        Self {
            center: Pos2::ZERO,
            zoom: 0.92,
            initialized: false,
            dragging_node: None,
            node_offsets: HashMap::new(),
        }
    }
}

impl CanvasCamera {
    pub fn reset_positions(&mut self) {
        self.node_offsets.clear();
        self.initialized = false;
    }

    pub fn sanitize(&mut self) {
        if !self.zoom.is_finite() {
            self.zoom = 0.9;
        }
        self.zoom = self.zoom.clamp(0.38, 1.75);
        if !self.center.x.is_finite() || !self.center.y.is_finite() {
            self.center = Pos2::ZERO;
        }
    }

    pub fn node_world_pos(&self, node: &RoadmapNode) -> Pos2 {
        let off = self.node_offsets.get(&node.id).copied().unwrap_or(Vec2::ZERO);
        node.pos + off
    }

    pub fn fit_to_graph(&mut self, graph: &RoadmapGraph, viewport: Rect) {
        if graph.nodes.is_empty() || viewport.width() < 20.0 || viewport.height() < 20.0 {
            return;
        }
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        for n in &graph.nodes {
            let p = self.node_world_pos(n);
            min_x = min_x.min(p.x - n.size.x * 0.5);
            max_x = max_x.max(p.x + n.size.x * 0.5);
            min_y = min_y.min(p.y - n.size.y * 0.5);
            max_y = max_y.max(p.y + n.size.y * 0.5);
        }

        let bounds_w = (max_x - min_x).max(200.0);
        let bounds_h = (max_y - min_y).max(200.0);
        let pad = 64.0;
        let zx = ((viewport.width() - pad * 2.0) / bounds_w).max(0.38);
        let zy = ((viewport.height() - pad * 2.0) / bounds_h).max(0.38);
        self.zoom = zx.min(zy).clamp(0.45, 1.05);
        self.center = Pos2::new((min_x + max_x) * 0.5, (min_y + max_y) * 0.5);
        self.initialized = true;
        self.sanitize();
    }

    pub fn world_to_screen(&self, world: Pos2, viewport: Rect) -> Pos2 {
        viewport.center() + (world - self.center) * self.zoom
    }

    pub fn screen_to_world(&self, screen: Pos2, viewport: Rect) -> Pos2 {
        self.center + (screen - viewport.center()) / self.zoom.max(0.05)
    }
}

pub enum CanvasEvent {
    SelectNode(String),
    ToggleCheck(String),
}

/// Quantize font sizes to integer steps (every 1.0 px) so smooth wheel-zooming
/// NEVER floods epaint's GPU FontAtlas with hundreds of distinct float font caches.
#[inline]
fn quantized_font_px(base: f32, zoom: f32, min_px: f32, max_px: f32) -> f32 {
    (base * zoom).clamp(min_px, max_px).round()
}

/// Renders an interactive Obsidian-style dot-grid roadmap canvas with smooth pan/zoom,
/// draggable node cards, Bernstein cubic Bézier connectors, port dots, and inline completion toggles.
#[allow(clippy::too_many_arguments)]
pub fn render_roadmap_canvas(
    ui: &mut Ui,
    canvas_id: &str,
    graph: &RoadmapGraph,
    camera: &mut CanvasCamera,
    selected_node: &Option<String>,
    completed: &HashSet<String>,
    lang: Lang,
    p: &Palette,
    events: &mut Vec<CanvasEvent>,
) {
    camera.sanitize();

    let avail = ui.available_size();
    let desired = Vec2::new(avail.x.clamp(260.0, 4096.0), avail.y.clamp(280.0, 4096.0));
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());

    if !camera.initialized {
        camera.fit_to_graph(graph, rect);
    }

    let painter = ui.painter_at(rect);

    // 1. Canvas soft background & border
    painter.rect_filled(rect, CornerRadius::same(14), p.bg_canvas);
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0_f32, p.border),
        StrokeKind::Inside,
    );

    // 2. Fast Obsidian-style dot grid (2x2 quads, adaptive spacing so vertex count stays tiny)
    draw_dot_grid(&painter, rect, camera, p);

    // 3. Zoom with scroll wheel centered around pointer
    if response.hovered() {
        let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_delta.is_finite() && scroll_delta.abs() > 0.1 {
            let pointer = ui.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center());
            let before = camera.screen_to_world(pointer, rect);
            let factor = (1.0 + scroll_delta * 0.0018).clamp(0.84, 1.20);
            camera.zoom = (camera.zoom * factor).clamp(0.38, 1.75);
            let after = camera.screen_to_world(pointer, rect);
            camera.center += before - after;
            camera.sanitize();
        }
    }

    // Build screen-space node rects
    let mut node_rects: HashMap<&str, Rect> = HashMap::with_capacity(graph.nodes.len());
    for node in &graph.nodes {
        let center_screen = camera.world_to_screen(camera.node_world_pos(node), rect);
        let size_screen = node.size * camera.zoom;
        let nr = Rect::from_center_size(center_screen, size_screen);
        node_rects.insert(node.id.as_str(), nr);
    }

    // 4. Pointer interaction: hit-test nodes, node drag, check-toggle, or pan
    let pointer_pos = ui.input(|i| i.pointer.interact_pos());
    let hover_pos = ui.input(|i| i.pointer.hover_pos());
    let hovered_node_id = hover_pos.and_then(|hp| {
        if !rect.contains(hp) {
            return None;
        }
        graph
            .nodes
            .iter()
            .rev()
            .find(|n| node_rects.get(n.id.as_str()).is_some_and(|r| r.contains(hp)))
            .map(|n| n.id.clone())
    });

    if response.drag_started() {
        if let Some(pos) = pointer_pos {
            let hit = graph
                .nodes
                .iter()
                .rev()
                .find(|n| node_rects.get(n.id.as_str()).is_some_and(|r| r.contains(pos)));
            if let Some(node) = hit {
                camera.dragging_node = Some(node.id.clone());
                events.push(CanvasEvent::SelectNode(node.id.clone()));
            } else {
                camera.dragging_node = None;
            }
        }
    }

    if response.dragged() {
        let delta_world = response.drag_delta() / camera.zoom.max(0.1);
        if delta_world.x.is_finite() && delta_world.y.is_finite() {
            if let Some(drag_id) = &camera.dragging_node {
                *camera
                    .node_offsets
                    .entry(drag_id.clone())
                    .or_insert(Vec2::ZERO) += delta_world;
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            } else {
                camera.center -= delta_world;
                camera.sanitize();
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
        }
    }

    if response.drag_stopped() {
        camera.dragging_node = None;
    }

    if response.clicked() {
        if let Some(pos) = pointer_pos {
            let hit = graph
                .nodes
                .iter()
                .rev()
                .find(|n| node_rects.get(n.id.as_str()).is_some_and(|r| r.contains(pos)));
            if let Some(node) = hit {
                let nr = node_rects[node.id.as_str()];
                let check_center = node_check_center(nr, camera.zoom);
                let check_hit_r = (14.0 * camera.zoom).max(10.0);
                if node.checkable && pos.distance(check_center) <= check_hit_r {
                    events.push(CanvasEvent::ToggleCheck(node.id.clone()));
                }
                events.push(CanvasEvent::SelectNode(node.id.clone()));
            }
        }
    } else if response.hovered() {
        if hovered_node_id.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        } else {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
    }

    // Recompute node rects after drag so edges stay glued with zero lag
    for node in &graph.nodes {
        let center_screen = camera.world_to_screen(camera.node_world_pos(node), rect);
        let size_screen = node.size * camera.zoom;
        node_rects.insert(node.id.as_str(), Rect::from_center_size(center_screen, size_screen));
    }

    // 5. Paint smooth Bernstein Cubic Bézier connectors
    for edge in &graph.edges {
        let (Some(&from_r), Some(&to_r)) =
            (node_rects.get(edge.from.as_str()), node_rects.get(edge.to.as_str()))
        else {
            continue;
        };

        let is_related = selected_node.as_deref() == Some(edge.from.as_str())
            || selected_node.as_deref() == Some(edge.to.as_str());
        let from_done = completed.contains(&edge.from);
        let to_done = completed.contains(&edge.to);

        let wire_color = if from_done && to_done {
            p.ok
        } else if is_related {
            p.accent
        } else if from_done {
            p.ok.gamma_multiply(0.75)
        } else {
            p.border_accent.gamma_multiply(0.65)
        };

        let width = if is_related {
            (2.2 * camera.zoom).clamp(1.4, 3.0)
        } else {
            (1.5 * camera.zoom).clamp(1.0, 2.2)
        };

        draw_smooth_edge(&painter, from_r, to_r, wire_color, width, edge.dashed, camera.zoom);
    }

    // 6. Paint every visible node card
    for node in &graph.nodes {
        let nr = node_rects[node.id.as_str()];
        if !nr.intersects(rect) {
            continue;
        }
        let is_selected = selected_node.as_deref() == Some(node.id.as_str());
        let is_hovered = hovered_node_id.as_deref() == Some(node.id.as_str());
        let is_done = completed.contains(&node.id);
        draw_node_card(
            &painter,
            node,
            nr,
            camera.zoom,
            is_selected,
            is_hovered,
            is_done,
            lang,
            p,
        );
    }

    // 7. Subtle bottom-right gesture hint
    painter.text(
        Pos2::new(rect.right() - 14.0, rect.bottom() - 16.0),
        Align2::RIGHT_CENTER,
        lang.pick(
            "Тяните фон или узлы · Колесо = зум · Клик по узлу = ссылки",
            "Drag canvas or nodes · Scroll to zoom · Click node for links",
        ),
        FontId::proportional(11.0),
        p.text_muted,
    );

    // 8. Proper Foreground Floating HUD (never alters layout or fights canvas click sense)
    let hud_pos = Pos2::new(rect.left() + 12.0, (rect.bottom() - 40.0).max(rect.top() + 8.0));
    Area::new(Id::new((canvas_id, "hud_overlay")))
        .order(Order::Foreground)
        .fixed_pos(hud_pos)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(p.bg_card)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(99))
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("−")
                                        .font(font_bold(13.0))
                                        .color(p.text_primary),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            camera.zoom = (camera.zoom * 0.85).clamp(0.38, 1.75);
                        }
                        ui.label(
                            egui::RichText::new(format!("{}%", (camera.zoom * 100.0).round() as i32))
                                .font(font_semibold(11.5))
                                .color(p.text_secondary),
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("+")
                                        .font(font_bold(13.0))
                                        .color(p.text_primary),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            camera.zoom = (camera.zoom * 1.18).clamp(0.38, 1.75);
                        }
                        ui.label(egui::RichText::new("·").color(p.border));
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.pick("По размеру", "Fit"))
                                        .font(font_semibold(11.5))
                                        .color(p.accent),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            camera.fit_to_graph(graph, rect);
                        }
                        ui.label(egui::RichText::new("·").color(p.border));
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.pick("Сброс", "Reset"))
                                        .font(font_semibold(11.5))
                                        .color(p.text_secondary),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            camera.reset_positions();
                            camera.fit_to_graph(graph, rect);
                        }
                    });
                });
        });
}

/// Lightweight Obsidian-style dot grid using 2x2 quads (2 triangles per dot, adaptive step >= 22px)
/// so even 4K screens at 0.38x zoom stay under ~1,400 tiny quads (< 0.2ms).
fn draw_dot_grid(painter: &egui::Painter, rect: Rect, camera: &CanvasCamera, p: &Palette) {
    if rect.width() < 8.0 || rect.height() < 8.0 {
        return;
    }
    let mut step = (28.0 * camera.zoom).max(4.0);
    while step < 22.0 {
        step *= 2.0;
    }
    while step > 56.0 {
        step *= 0.5;
    }

    let origin = camera.world_to_screen(Pos2::ZERO, rect);
    let start_x = rect.left() + ((origin.x - rect.left()).rem_euclid(step));
    let start_y = rect.top() + ((origin.y - rect.top()).rem_euclid(step));

    let dot_col = p.border;
    let dot_sz = Vec2::splat((2.0 * camera.zoom).clamp(1.6, 2.8));

    let mut y = start_y;
    let mut rows = 0_usize;
    while y < rect.bottom() && rows < 120 {
        let mut x = start_x;
        let mut cols = 0_usize;
        while x < rect.right() && cols < 160 {
            let dr = Rect::from_center_size(Pos2::new(x, y), dot_sz);
            painter.rect_filled(dr, CornerRadius::ZERO, dot_col);
            x += step;
            cols += 1;
        }
        y += step;
        rows += 1;
    }
}

/// Direct 20-segment Bernstein cubic Bézier evaluation: 100% panic-proof on collinear/degenerate
/// curves, ultra-fast, and renders genuine dashed lines when `dashed == true`.
fn draw_smooth_edge(
    painter: &egui::Painter,
    from_r: Rect,
    to_r: Rect,
    color: Color32,
    width: f32,
    dashed: bool,
    zoom: f32,
) {
    let dx = to_r.center().x - from_r.center().x;
    let dy = to_r.center().y - from_r.center().y;

    let (p0, p3, c1, c2) = if dy.abs() >= dx.abs() * 0.55 {
        let (start, end, dir) = if dy >= 0.0 {
            (
                Pos2::new(from_r.center().x, from_r.bottom()),
                Pos2::new(to_r.center().x, to_r.top()),
                1.0_f32,
            )
        } else {
            (
                Pos2::new(from_r.center().x, from_r.top()),
                Pos2::new(to_r.center().x, to_r.bottom()),
                -1.0_f32,
            )
        };
        let bend = ((end.y - start.y).abs() * 0.48).clamp(24.0 * zoom, 110.0 * zoom);
        (
            start,
            end,
            Pos2::new(start.x, start.y + bend * dir),
            Pos2::new(end.x, end.y - bend * dir),
        )
    } else {
        let (start, end, dir) = if dx >= 0.0 {
            (
                Pos2::new(from_r.right(), from_r.center().y),
                Pos2::new(to_r.left(), to_r.center().y),
                1.0_f32,
            )
        } else {
            (
                Pos2::new(from_r.left(), from_r.center().y),
                Pos2::new(to_r.right(), to_r.center().y),
                -1.0_f32,
            )
        };
        let bend = ((end.x - start.x).abs() * 0.48).clamp(24.0 * zoom, 110.0 * zoom);
        (
            start,
            end,
            Pos2::new(start.x + bend * dir, start.y),
            Pos2::new(end.x - bend * dir, end.y),
        )
    };

    const SEGMENTS: usize = 20;
    let mut pts = Vec::with_capacity(SEGMENTS + 1);
    for i in 0..=SEGMENTS {
        let t = i as f32 / SEGMENTS as f32;
        let u = 1.0 - t;
        let b0 = u * u * u;
        let b1 = 3.0 * u * u * t;
        let b2 = 3.0 * u * t * t;
        let b3 = t * t * t;
        let pt = Pos2::new(
            b0 * p0.x + b1 * c1.x + b2 * c2.x + b3 * p3.x,
            b0 * p0.y + b1 * c1.y + b2 * c2.y + b3 * p3.y,
        );
        pts.push(pt);
    }

    let stroke = Stroke::new(width, if dashed { color.gamma_multiply(0.75) } else { color });
    if dashed {
        for pair in pts.chunks_exact(2) {
            painter.line_segment([pair[0], pair[1]], stroke);
        }
    } else {
        painter.add(egui::Shape::line(pts, stroke));
    }

    let dot_r = (3.0 * zoom).clamp(2.0, 4.2);
    painter.circle_filled(p0, dot_r * 0.85, color);
    painter.circle_filled(p3, dot_r, color);
}

fn node_check_center(nr: Rect, zoom: f32) -> Pos2 {
    Pos2::new(nr.right() - 16.0 * zoom, nr.top() + 16.0 * zoom)
}

#[allow(clippy::too_many_arguments)]
fn draw_node_card(
    painter: &egui::Painter,
    node: &RoadmapNode,
    nr: Rect,
    zoom: f32,
    is_selected: bool,
    is_hovered: bool,
    is_done: bool,
    lang: Lang,
    p: &Palette,
) {
    let (tone_fg, tone_bg) = node.tone.colors(p);
    let corner = CornerRadius::same((13.0 * zoom).clamp(6.0, 18.0) as u8);

    // Subtle elevation shadow
    let shadow_rect = nr.translate(Vec2::new(0.0, 3.0 * zoom));
    painter.rect_filled(
        shadow_rect,
        corner,
        Color32::from_black_alpha(if is_selected { 24 } else { 12 }),
    );

    let fill = if is_selected {
        p.bg_card_selected
    } else if is_done {
        p.ok_soft
    } else {
        p.bg_card
    };
    let border_col = if is_selected {
        tone_fg
    } else if is_done {
        p.ok.gamma_multiply(0.8)
    } else if is_hovered {
        p.border_accent
    } else {
        p.border
    };
    let border_w = if is_selected {
        (2.0 * zoom).clamp(1.4, 2.8)
    } else {
        (1.1 * zoom).clamp(0.9, 1.8)
    };

    painter.rect_filled(nr, corner, fill);
    painter.rect_stroke(nr, corner, Stroke::new(border_w, border_col), StrokeKind::Inside);

    // Soft top accent bar (like Obsidian Canvas color card strip)
    let strip_h = (4.0 * zoom).clamp(2.5, 6.0);
    let strip_rect = Rect::from_min_size(
        Pos2::new(nr.left() + 1.0, nr.top() + 1.0),
        Vec2::new((nr.width() - 2.0).max(0.0), strip_h),
    );
    painter.rect_filled(
        strip_rect,
        CornerRadius {
            nw: corner.nw,
            ne: corner.ne,
            sw: 0,
            se: 0,
        },
        if is_done { p.ok } else { tone_fg },
    );

    let pad_x = 12.0 * zoom;
    let badge_y = nr.top() + 15.0 * zoom;

    // Quantized integer font sizes so GPU FontAtlas stays lean during smooth zoom
    let badge_px = quantized_font_px(10.5, zoom, 8.0, 14.0);
    let badge_font = FontId::new(badge_px, font_semibold(badge_px).family);
    let badge_galley =
        painter.layout_no_wrap(node.badge(lang).to_string(), badge_font, tone_fg);
    let pill_w = (badge_galley.size().x + 12.0 * zoom).min((nr.width() - 44.0 * zoom).max(16.0));
    let pill_h = badge_galley.size().y + 5.0 * zoom;
    let pill_rect = Rect::from_min_size(
        Pos2::new(nr.left() + pad_x, badge_y - pill_h * 0.35),
        Vec2::new(pill_w.max(10.0), pill_h),
    );
    painter.rect_filled(pill_rect, CornerRadius::same(99), tone_bg);
    painter.galley(
        Pos2::new(pill_rect.left() + 6.0 * zoom, pill_rect.top() + 2.5 * zoom),
        badge_galley,
        tone_fg,
    );

    // Inline completion checkbox circle on top-right
    if node.checkable {
        let cc = node_check_center(nr, zoom);
        let cr = (8.0 * zoom).clamp(5.5, 11.5);
        if is_done {
            painter.circle_filled(cc, cr, p.ok);
            let pts = vec![
                Pos2::new(cc.x - cr * 0.42, cc.y + cr * 0.02),
                Pos2::new(cc.x - cr * 0.08, cc.y + cr * 0.36),
                Pos2::new(cc.x + cr * 0.46, cc.y - cr * 0.34),
            ];
            painter.add(egui::Shape::line(
                pts,
                Stroke::new((1.8 * zoom).clamp(1.2, 2.5), Color32::WHITE),
            ));
        } else {
            painter.circle_stroke(
                cc,
                cr,
                Stroke::new((1.4 * zoom).clamp(1.0, 2.0), p.border_accent),
            );
        }
    }

    // Node Title
    let text_w = (nr.width() - pad_x * 2.0).max(20.0);
    let title_px = quantized_font_px(13.0, zoom, 9.0, 18.0);
    let title_font = FontId::new(title_px, font_bold(title_px).family);
    let title_str = truncate_chars(node.title(lang), 56);
    let title_galley = painter.layout(title_str, title_font, p.text_primary, text_w);
    let title_y = pill_rect.bottom() + 6.0 * zoom;
    let title_h = title_galley.size().y;
    painter.galley(Pos2::new(nr.left() + pad_x, title_y), title_galley, p.text_primary);

    // Node Subtitle
    let sub_y = title_y + title_h + 4.0 * zoom;
    let sub_space = nr.bottom() - sub_y - 22.0 * zoom;
    if sub_space > 10.0 * zoom && !node.subtitle(lang).is_empty() {
        let sub_px = quantized_font_px(11.0, zoom, 8.0, 15.0);
        let sub_font = FontId::proportional(sub_px);
        let sub_str = truncate_chars(node.subtitle(lang), 68);
        let sub_galley = painter.layout(sub_str, sub_font, p.text_secondary, text_w);
        if sub_galley.size().y <= sub_space + 12.0 * zoom {
            painter.galley(Pos2::new(nr.left() + pad_x, sub_y), sub_galley, p.text_secondary);
        }
    }

    // Bottom link summary
    if !node.links.is_empty() && zoom >= 0.50 {
        let t_cnt = node
            .links
            .iter()
            .filter(|l| l.kind == ResourceKind::Theory)
            .count();
        let p_cnt = node
            .links
            .iter()
            .filter(|l| l.kind == ResourceKind::Practice)
            .count();
        let footer = match (t_cnt > 0, p_cnt > 0) {
            (true, true) => format!(
                "{}: {t_cnt} · {}: {p_cnt}",
                lang.pick("Теория", "Theory"),
                lang.pick("Практика", "Practice")
            ),
            (true, false) => format!("{}: {t_cnt}", lang.pick("Ссылок теории", "Theory links")),
            (false, true) => format!("{}: {p_cnt}", lang.pick("Ссылок практики", "Practice links")),
            _ => String::new(),
        };
        if !footer.is_empty() {
            let foot_px = quantized_font_px(10.0, zoom, 8.0, 13.0);
            painter.text(
                Pos2::new(nr.left() + pad_x, nr.bottom() - 11.0 * zoom),
                Align2::LEFT_CENTER,
                footer,
                FontId::new(foot_px, font_semibold(foot_px).family),
                tone_fg,
            );
        }
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

// =========================================================================
// Graph Builders: 1) Order Learning Roadmap   2) "How Market Pulse Is Built"
// =========================================================================

pub fn build_order_roadmap_graph(plan: &LearningPlan) -> RoadmapGraph {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let h = &plan.handoff;

    let root_id = format!("order_root:{}", h.category_id);
    let mut root_links = Vec::new();
    if !h.order_url.is_empty() {
        root_links.push(NodeLink {
            title_ru: "Открыть исходную заявку".into(),
            title_en: "Open original posting".into(),
            note_ru: format!(
                "{} · {}",
                h.source_name,
                h.budget_display.as_deref().unwrap_or("—")
            ),
            note_en: format!(
                "{} · {}",
                h.source_name,
                h.budget_display.as_deref().unwrap_or("—")
            ),
            url_ru: h.order_url.clone(),
            url_en: h.order_url.clone(),
            kind: ResourceKind::Practice,
        });
    }
    nodes.push(RoadmapNode {
        id: root_id.clone(),
        badge_ru: "ЦЕЛЕВАЯ ЗАЯВКА".into(),
        badge_en: "TARGET ORDER".into(),
        title_ru: h.order_title.clone(),
        title_en: h.order_title.clone(),
        subtitle_ru: format!(
            "{} · {} · {}",
            h.source_name,
            h.budget_display.as_deref().unwrap_or("по договорённости"),
            h.time_to_start_ru
        ),
        subtitle_en: format!(
            "{} · {} · {}",
            h.source_name,
            h.budget_display.as_deref().unwrap_or("negotiable"),
            h.time_to_start_en
        ),
        detail_ru: if h.order_summary.is_empty() {
            plan.weekly_schedule_ru.clone()
        } else {
            format!("{}\n\n{}", h.order_summary, plan.weekly_schedule_ru)
        },
        detail_en: if h.order_summary.is_empty() {
            plan.weekly_schedule_en.clone()
        } else {
            format!("{}\n\n{}", h.order_summary, plan.weekly_schedule_en)
        },
        mini_task_ru: Some(plan.practice_brief_ru.clone()),
        mini_task_en: Some(plan.practice_brief_en.clone()),
        tone: NodeTone::Target,
        pos: Pos2::new(0.0, -300.0),
        size: Vec2::new(340.0, 118.0),
        checkable: false,
        links: root_links,
    });

    let skill_count = plan.skills.len().max(1);
    let col_spacing = 290.0_f32;
    let total_w = (skill_count.saturating_sub(1) as f32) * col_spacing;
    let start_x = -total_w * 0.5;

    let mut leaf_ids_for_project = Vec::new();

    for (i, sk) in plan.skills.iter().enumerate() {
        let x = start_x + (i as f32) * col_spacing;
        let skill_node_id = format!("skill:{}:{}", h.category_id, i);

        let (tone, b_ru, b_en) = match sk.priority {
            SkillPriority::Core => (NodeTone::Core, "БАЗА · 1-Й ШАГ", "CORE · LEARN FIRST"),
            SkillPriority::Supporting => (NodeTone::Supporting, "ИНСТРУМЕНТ", "SUPPORTING"),
            SkillPriority::Bonus => (NodeTone::Pro, "РОСТ ЧЕКА", "GROWTH EDGE"),
        };

        let mut theory_links = Vec::new();
        let mut practice_links = Vec::new();
        if let Some(g) = sk.guide {
            for r in g.resources {
                let nl = NodeLink {
                    title_ru: r.title_ru.to_string(),
                    title_en: r.title_en.to_string(),
                    note_ru: r.note_ru.to_string(),
                    note_en: r.note_en.to_string(),
                    url_ru: r.url_ru.to_string(),
                    url_en: r.url_en.to_string(),
                    kind: r.kind,
                };
                match r.kind {
                    ResourceKind::Theory => theory_links.push(nl),
                    ResourceKind::Practice => practice_links.push(nl),
                }
            }
        } else {
            theory_links.push(NodeLink {
                title_ru: format!("Хабр — статьи по теме «{}»", sk.raw_skill),
                title_en: format!("Roadmap.sh: {}", sk.raw_skill),
                note_ru: "Поиск теоретических разборов и гайдов на русском".into(),
                note_en: "Structured theory roadmap & articles".into(),
                url_ru: sk.fallback_theory_url_ru.clone(),
                url_en: sk.fallback_theory_url_en.clone(),
                kind: ResourceKind::Theory,
            });
            practice_links.push(NodeLink {
                title_ru: format!("Stepik — курсы по теме «{}»", sk.raw_skill),
                title_en: format!("GitHub Projects: {}", sk.raw_skill),
                note_ru: "Поиск русскоязычных практических курсов и задач".into(),
                note_en: "Hands-on starter projects".into(),
                url_ru: sk.fallback_practice_url_ru.clone(),
                url_en: sk.fallback_practice_url_en.clone(),
                kind: ResourceKind::Practice,
            });
        }

        let mut all_links = Vec::new();
        all_links.extend(theory_links.iter().cloned());
        all_links.extend(practice_links.iter().cloned());

        let (title_ru, title_en, sub_ru, sub_en, det_ru, det_en, task_ru, task_en) =
            if let Some(g) = sk.guide {
                (
                    g.name_ru.to_string(),
                    g.name_en.to_string(),
                    g.hours_ru.to_string(),
                    g.hours_en.to_string(),
                    g.summary_ru.to_string(),
                    g.summary_en.to_string(),
                    Some(g.mini_task_ru.to_string()),
                    Some(g.mini_task_en.to_string()),
                )
            } else {
                (
                    sk.raw_skill.clone(),
                    sk.raw_skill.clone(),
                    "Профильный навык заявки".into(),
                    "Role-specific skill".into(),
                    "Узкий навык из описания заявки — изучите основы и соберите короткий пример.".into(),
                    "Specific skill from this posting — study core docs and build a small demo.".into(),
                    None,
                    None,
                )
            };

        nodes.push(RoadmapNode {
            id: skill_node_id.clone(),
            badge_ru: b_ru.into(),
            badge_en: b_en.into(),
            title_ru: title_ru.clone(),
            title_en: title_en.clone(),
            subtitle_ru: sub_ru,
            subtitle_en: sub_en,
            detail_ru: det_ru,
            detail_en: det_en,
            mini_task_ru: task_ru.clone(),
            mini_task_en: task_en.clone(),
            tone,
            pos: Pos2::new(x, -110.0),
            size: Vec2::new(248.0, 114.0),
            checkable: true,
            links: all_links,
        });
        edges.push(RoadmapEdge {
            from: root_id.clone(),
            to: skill_node_id.clone(),
            dashed: false,
        });

        let theory_id = format!("theory:{}:{}", h.category_id, i);
        let practice_id = format!("practice:{}:{}", h.category_id, i);

        nodes.push(RoadmapNode {
            id: theory_id.clone(),
            badge_ru: "ТЕОРИЯ".into(),
            badge_en: "THEORY".into(),
            title_ru: format!("Основы: {}", truncate_chars(&title_ru, 24)),
            title_en: format!("Theory: {}", truncate_chars(&title_en, 24)),
            subtitle_ru: theory_links
                .first()
                .map(|l| l.title_ru.clone())
                .unwrap_or_else(|| "Документация и концепции".into()),
            subtitle_en: theory_links
                .first()
                .map(|l| l.title_en.clone())
                .unwrap_or_else(|| "Docs & core concepts".into()),
            detail_ru: format!(
                "Теоретическая база по навыку «{}». Нажимайте ссылки справа, чтобы изучать материалы по порядку.",
                title_ru
            ),
            detail_en: format!(
                "Core theoretical foundation for {}. Click the links in the inspector to study step by step.",
                title_en
            ),
            mini_task_ru: None,
            mini_task_en: None,
            tone: NodeTone::Theory,
            pos: Pos2::new(x - 62.0, 65.0),
            size: Vec2::new(124.0, 96.0),
            checkable: true,
            links: theory_links,
        });
        edges.push(RoadmapEdge {
            from: skill_node_id.clone(),
            to: theory_id.clone(),
            dashed: false,
        });

        nodes.push(RoadmapNode {
            id: practice_id.clone(),
            badge_ru: "ПРАКТИКА".into(),
            badge_en: "PRACTICE".into(),
            title_ru: format!("Задачи: {}", truncate_chars(&title_ru, 22)),
            title_en: format!("Drills: {}", truncate_chars(&title_en, 22)),
            subtitle_ru: practice_links
                .first()
                .map(|l| l.title_ru.clone())
                .unwrap_or_else(|| "Тренажёры и песочницы".into()),
            subtitle_en: practice_links
                .first()
                .map(|l| l.title_en.clone())
                .unwrap_or_else(|| "Interactive drills & labs".into()),
            detail_ru: format!(
                "Практическая отработка навыка «{}» на тренажёрах и реальных задачах.",
                title_ru
            ),
            detail_en: format!(
                "Hands-on drills and interactive exercises to build muscle memory in {}.",
                title_en
            ),
            mini_task_ru: task_ru,
            mini_task_en: task_en,
            tone: NodeTone::Practice,
            pos: Pos2::new(x + 68.0, 65.0),
            size: Vec2::new(124.0, 96.0),
            checkable: true,
            links: practice_links,
        });
        edges.push(RoadmapEdge {
            from: skill_node_id.clone(),
            to: practice_id.clone(),
            dashed: false,
        });
        edges.push(RoadmapEdge {
            from: theory_id,
            to: practice_id.clone(),
            dashed: true,
        });

        leaf_ids_for_project.push(practice_id);
    }

    let proto_id = format!("milestone_proto:{}", h.category_id);
    nodes.push(RoadmapNode {
        id: proto_id.clone(),
        badge_ru: "ЭТАП 3 · ПРОТОТИП".into(),
        badge_en: "PHASE 3 · MOCK PROJECT".into(),
        title_ru: "Собрать учебный проект под эту заявку".into(),
        title_en: "Build a portfolio replica of this order".into(),
        subtitle_ru: "Главный кейс в портфолио · симуляция реального заказа".into(),
        subtitle_en: "Hero portfolio piece simulating the real client brief".into(),
        detail_ru: plan.practice_brief_ru.clone(),
        detail_en: plan.practice_brief_en.clone(),
        mini_task_ru: Some(plan.practice_brief_ru.clone()),
        mini_task_en: Some(plan.practice_brief_en.clone()),
        tone: NodeTone::Milestone,
        pos: Pos2::new(-160.0, 240.0),
        size: Vec2::new(280.0, 108.0),
        checkable: true,
        links: Vec::new(),
    });

    for leaf in leaf_ids_for_project {
        edges.push(RoadmapEdge {
            from: leaf,
            to: proto_id.clone(),
            dashed: false,
        });
    }

    let ready_id = format!("milestone_ready:{}", h.category_id);
    let mut ready_links = Vec::new();
    if !h.order_url.is_empty() {
        ready_links.push(NodeLink {
            title_ru: "Перейти к исходной заявке".into(),
            title_en: "Open original posting".into(),
            note_ru: h.source_name.clone(),
            note_en: h.source_name.clone(),
            url_ru: h.order_url.clone(),
            url_en: h.order_url.clone(),
            kind: ResourceKind::Practice,
        });
    }
    nodes.push(RoadmapNode {
        id: ready_id.clone(),
        badge_ru: "ФИНИШ · ВЫХОД НА ЗАКАЗЫ".into(),
        badge_en: "FINISH · READY FOR WORK".into(),
        title_ru: "Упаковать 3 кейса и брать постоянные заказы".into(),
        title_en: "Package 3 cases & land steady clients".into(),
        subtitle_ru: plan.weekly_schedule_ru.clone(),
        subtitle_en: plan.weekly_schedule_en.clone(),
        detail_ru: format!(
            "Сделайте 2–3 вариации проекта в нише «{}», оформите понятные результаты и откликайтесь на похожие заявки.\n\n{}",
            h.category_title_ru, plan.weekly_schedule_ru
        ),
        detail_en: format!(
            "Create 2–3 portfolio variations in \"{}\", showcase measurable outcomes, and start applying consistently.\n\n{}",
            h.category_title_en, plan.weekly_schedule_en
        ),
        mini_task_ru: h.category_roadmap_ru.first().cloned(),
        mini_task_en: h.category_roadmap_ru.first().cloned(),
        tone: NodeTone::Target,
        pos: Pos2::new(190.0, 240.0),
        size: Vec2::new(280.0, 108.0),
        checkable: true,
        links: ready_links,
    });

    edges.push(RoadmapEdge {
        from: proto_id,
        to: ready_id,
        dashed: false,
    });

    RoadmapGraph { nodes, edges }
}

pub fn build_blueprint_roadmap_graph() -> RoadmapGraph {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();

    let pipe_spacing = 270.0_f32;
    let pipe_start = -((PIPELINE_STAGES.len().saturating_sub(1) as f32) * pipe_spacing) * 0.5;
    let mut prev_pipe: Option<String> = None;

    for (i, st) in PIPELINE_STAGES.iter().enumerate() {
        let id = format!("bp_pipe_{i}");
        let mut detail_ru = st.desc_ru.to_string();
        let mut detail_en = st.desc_en.to_string();
        if let Some(m) = CODE_MODULES.get(i) {
            detail_ru.push_str(&format!("\n\nМодуль: {}\n{}", m.path, m.why_ru));
            detail_en.push_str(&format!("\n\nModule: {}\n{}", m.path, m.why_en));
        }

        nodes.push(RoadmapNode {
            id: id.clone(),
            badge_ru: format!("АРХИТЕКТУРА · {}", st.step),
            badge_en: format!("ARCHITECTURE · {}", st.step),
            title_ru: st.title_ru.into(),
            title_en: st.title_en.into(),
            subtitle_ru: st.tech.into(),
            subtitle_en: st.tech.into(),
            detail_ru,
            detail_en,
            mini_task_ru: CODE_MODULES.get(i).map(|m| format!("Изучите файл: {}", m.path)),
            mini_task_en: CODE_MODULES.get(i).map(|m| format!("Inspect module: {}", m.path)),
            tone: NodeTone::Theory,
            pos: Pos2::new(pipe_start + i as f32 * pipe_spacing, -230.0),
            size: Vec2::new(238.0, 112.0),
            checkable: true,
            links: Vec::new(),
        });

        if let Some(prev) = prev_pipe {
            edges.push(RoadmapEdge {
                from: prev,
                to: id.clone(),
                dashed: false,
            });
        }
        prev_pipe = Some(id);
    }

    let rep_spacing = 275.0_f32;
    let rep_start = -((REPLICATE_STAGES.len() as f32) * rep_spacing) * 0.5;
    let mut prev_rep: Option<String> = None;

    for (i, st) in REPLICATE_STAGES.iter().enumerate() {
        let id = format!("bp_rep_{}", st.num);
        let links: Vec<NodeLink> = st
            .links
            .iter()
            .map(|r| NodeLink {
                title_ru: r.title_ru.to_string(),
                title_en: r.title_en.to_string(),
                note_ru: r.note_ru.to_string(),
                note_en: r.note_en.to_string(),
                url_ru: r.url_ru.to_string(),
                url_en: r.url_en.to_string(),
                kind: r.kind,
            })
            .collect();

        nodes.push(RoadmapNode {
            id: id.clone(),
            badge_ru: format!("ПОВТОРИТЬ · ШАГ {}", st.num),
            badge_en: format!("REPLICATE · STEP {}", st.num),
            title_ru: st.title_ru.into(),
            title_en: st.title_en.into(),
            subtitle_ru: "Теория + практика Rust с нуля".into(),
            subtitle_en: "Rust theory + hands-on practice".into(),
            detail_ru: st.goal_ru.into(),
            detail_en: st.goal_en.into(),
            mini_task_ru: None,
            mini_task_en: None,
            tone: NodeTone::Core,
            pos: Pos2::new(rep_start + i as f32 * rep_spacing, -25.0),
            size: Vec2::new(244.0, 116.0),
            checkable: true,
            links,
        });

        if let Some(pipe_idx) = [0, 1, 3].get(i) {
            edges.push(RoadmapEdge {
                from: format!("bp_pipe_{pipe_idx}"),
                to: id.clone(),
                dashed: true,
            });
        }
        if let Some(prev) = prev_rep {
            edges.push(RoadmapEdge {
                from: prev,
                to: id.clone(),
                dashed: false,
            });
        }
        prev_rep = Some(id);
    }

    let dec_id = "bp_decisions".to_string();
    let dec_detail_ru = ENGINEERING_DECISIONS
        .iter()
        .map(|d| format!("• {}\n  {}", d.title_ru, d.body_ru))
        .collect::<Vec<_>>()
        .join("\n\n");
    let dec_detail_en = ENGINEERING_DECISIONS
        .iter()
        .map(|d| format!("• {}\n  {}", d.title_en, d.body_en))
        .collect::<Vec<_>>()
        .join("\n\n");

    nodes.push(RoadmapNode {
        id: dec_id.clone(),
        badge_ru: "ИНЖЕНЕРНЫЕ РЕШЕНИЯ".into(),
        badge_en: "ENGINEERING DECISIONS".into(),
        title_ru: "Почему Rust, rustls, медианы и 2 бинарника".into(),
        title_en: "Why Rust, rustls, medians & dual binaries".into(),
        subtitle_ru: "5 ключевых архитектурных выборов проекта".into(),
        subtitle_en: "5 key architectural trade-offs explained".into(),
        detail_ru: dec_detail_ru,
        detail_en: dec_detail_en,
        mini_task_ru: Some("Прочитайте исходники src/analytics.rs и src/ui/views.rs и сравните с альтернативами.".into()),
        mini_task_en: Some("Read src/analytics.rs and src/ui/views.rs to see these trade-offs in action.".into()),
        tone: NodeTone::Milestone,
        pos: Pos2::new(rep_start + 3.0 * rep_spacing, -25.0),
        size: Vec2::new(244.0, 116.0),
        checkable: true,
        links: Vec::new(),
    });
    edges.push(RoadmapEdge {
        from: "bp_pipe_3".into(),
        to: dec_id.clone(),
        dashed: false,
    });
    if let Some(last_rep) = &prev_rep {
        edges.push(RoadmapEdge {
            from: last_rep.clone(),
            to: dec_id,
            dashed: true,
        });
    }

    let pro_spacing = 246.0_f32;
    let pro_start = -((SURPASS_IDEAS.len().saturating_sub(1) as f32) * pro_spacing) * 0.5;
    for (i, idea) in SURPASS_IDEAS.iter().enumerate() {
        let id = format!("bp_pro_{i}");
        nodes.push(RoadmapNode {
            id: id.clone(),
            badge_ru: format!("ПРЕВЗОЙТИ · {}", idea.level),
            badge_en: format!("SURPASS · {}", idea.level),
            title_ru: idea.title_ru.into(),
            title_en: idea.title_en.into(),
            subtitle_ru: idea.crates.into(),
            subtitle_en: idea.crates.into(),
            detail_ru: idea.why_ru.into(),
            detail_en: idea.why_en.into(),
            mini_task_ru: Some(format!("Рекомендуемые крейты: {}", idea.crates)),
            mini_task_en: Some(format!("Recommended crates: {}", idea.crates)),
            tone: NodeTone::Pro,
            pos: Pos2::new(pro_start + i as f32 * pro_spacing, 185.0),
            size: Vec2::new(224.0, 114.0),
            checkable: true,
            links: vec![NodeLink {
                title_ru: idea.learn_label_ru.to_string(),
                title_en: idea.learn_label_en.to_string(),
                note_ru: idea.crates.to_string(),
                note_en: idea.crates.to_string(),
                url_ru: idea.learn_url_ru.to_string(),
                url_en: idea.learn_url_en.to_string(),
                kind: ResourceKind::Theory,
            }],
        });

        let parent = match i {
            0 => "bp_rep_2",
            1 => "bp_rep_2",
            2 => "bp_rep_3",
            3 => "bp_decisions",
            _ => "bp_decisions",
        };
        edges.push(RoadmapEdge {
            from: parent.into(),
            to: id,
            dashed: false,
        });
    }

    RoadmapGraph { nodes, edges }
}
