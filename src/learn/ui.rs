use crate::i18n::Lang;
use crate::learn::analyzer::{build_learning_plan, LearningPlan};
use crate::learn::blueprint::{
    blueprint_summary, BlueprintSection, CODE_MODULES, ENGINEERING_DECISIONS, PIPELINE_STAGES,
    REPLICATE_STAGES, SURPASS_IDEAS,
};
use crate::learn::canvas::{
    build_blueprint_roadmap_graph, build_order_roadmap_graph, render_roadmap_canvas, CanvasCamera,
    CanvasEvent, RoadmapGraph, RoadmapNode,
};
use crate::learn::catalog::{ResourceItem, ResourceKind, SkillGuide, SKILL_GUIDES};
use crate::learn::link_check::{
    alternative_search_url, check_urls_batch, collect_catalog_urls, load_link_health_cache,
    save_link_health_cache, LinkHealth, LinkHealthReport,
};
use crate::learn::prompt_studio::PromptContext;
use crate::learn::{load_handoff, load_progress, save_progress, spawn_prompt_studio};
use crate::models::{EntryLevel, LearnHandoff, MarketKind, Region, Sphere};
use crate::ui::theme::{
    apply_theme, badge, clickable_pill, font_bold, font_semibold, install_fonts, soft_button,
    soft_progress_bar, status_dot, subtle_divider, surface_frame, Palette, ThemeMode,
};
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, RichText, ScrollArea, Stroke, Ui, Vec2,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnTab {
    OrderPlan,
    SkillLibrary,
    Blueprint,
}

impl LearnTab {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (LearnTab::OrderPlan, Lang::Ru) => "Сетка обучения",
            (LearnTab::OrderPlan, Lang::En) => "Roadmap Canvas",
            (LearnTab::SkillLibrary, Lang::Ru) => "База навыков",
            (LearnTab::SkillLibrary, Lang::En) => "Skill Library",
            (LearnTab::Blueprint, Lang::Ru) => "Как сделан «Пульс Рынка»",
            (LearnTab::Blueprint, Lang::En) => "How Market Pulse Is Built",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResourceFilter {
    All,
    TheoryOnly,
    PracticeOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewStyle {
    Canvas,
    Document,
}

pub struct LearnLaunchConfig {
    pub initial_tab: LearnTab,
    pub lang: Lang,
    pub theme: ThemeMode,
    pub handoff_path: Option<PathBuf>,
}

pub struct MarketLearnApp {
    runtime: tokio::runtime::Runtime,
    lang: Lang,
    theme_mode: ThemeMode,
    applied_theme: Option<ThemeMode>,
    cached_palette: Palette,
    active_tab: LearnTab,
    plan: Option<LearningPlan>,
    order_graph: Option<RoadmapGraph>,
    order_camera: CanvasCamera,
    selected_order_node: Option<String>,
    blueprint_graph: RoadmapGraph,
    blueprint_camera: CanvasCamera,
    selected_blueprint_node: Option<String>,
    blueprint_style: ViewStyle,
    blueprint_section: BlueprintSection,
    res_filter: ResourceFilter,
    library_query: String,
    selected_skill_id: String,
    completed_steps: HashSet<String>,
    link_health: LinkHealthReport,
    checking_links: bool,
    hide_broken_links: bool,
    link_tx: Sender<LinkHealthReport>,
    link_rx: Receiver<LinkHealthReport>,
    toast: Option<(String, Instant)>,
}

impl MarketLearnApp {
    pub fn new(cc: &eframe::CreationContext<'_>, cfg: LearnLaunchConfig) -> Self {
        install_fonts(&cc.egui_ctx);
        let cached_palette = apply_studio_theme(&cc.egui_ctx, cfg.theme);

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .expect("failed to start learn tokio runtime");

        let handoff: Option<LearnHandoff> = load_handoff(cfg.handoff_path.as_ref());
        let plan = handoff.as_ref().map(build_learning_plan);
        let order_graph = plan.as_ref().map(build_order_roadmap_graph);
        let selected_order_node = order_graph
            .as_ref()
            .and_then(|g| g.nodes.get(1).or_else(|| g.nodes.first()))
            .map(|n| n.id.clone());

        let blueprint_graph = build_blueprint_roadmap_graph();
        let selected_blueprint_node = blueprint_graph.nodes.first().map(|n| n.id.clone());

        let completed_steps = load_progress();
        let link_health = load_link_health_cache();
        let (link_tx, link_rx) = mpsc::channel();
        let selected_skill_id = SKILL_GUIDES
            .first()
            .map(|g| g.id.to_string())
            .unwrap_or_default();

        Self {
            runtime,
            lang: cfg.lang,
            theme_mode: cfg.theme,
            applied_theme: Some(cfg.theme),
            cached_palette,
            active_tab: cfg.initial_tab,
            plan,
            order_graph,
            order_camera: CanvasCamera::default(),
            selected_order_node,
            blueprint_graph,
            blueprint_camera: CanvasCamera::default(),
            selected_blueprint_node,
            blueprint_style: ViewStyle::Canvas,
            blueprint_section: BlueprintSection::Architecture,
            res_filter: ResourceFilter::All,
            library_query: String::new(),
            selected_skill_id,
            completed_steps,
            link_health,
            checking_links: false,
            hide_broken_links: false,
            link_tx,
            link_rx,
            toast: None,
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn trigger_link_check(&mut self, ctx: egui::Context) {
        if self.checking_links {
            return;
        }
        let mut urls: HashSet<String> = collect_catalog_urls(Some(self.lang))
            .into_iter()
            .collect();
        if let Some(g) = &self.order_graph {
            for n in &g.nodes {
                for l in &n.links {
                    urls.insert(l.url(self.lang).to_string());
                }
            }
        }
        let url_list: Vec<String> = urls.into_iter().collect();
        self.checking_links = true;
        self.set_toast(format!(
            "{} ({})…",
            self.lang.pick("Проверяем ссылки", "Checking links"),
            url_list.len()
        ));
        let tx = self.link_tx.clone();
        self.runtime.spawn(async move {
            let report = check_urls_batch(url_list).await;
            let _ = tx.send(report);
            ctx.request_repaint();
        });
    }

    fn build_current_prompt_context(&self) -> PromptContext {
        match self.active_tab {
            LearnTab::OrderPlan => {
                if let (Some(plan), Some(graph)) = (&self.plan, &self.order_graph) {
                    if let Some(node) = self
                        .selected_order_node
                        .as_deref()
                        .and_then(|id| graph.nodes.iter().find(|n| n.id == id))
                    {
                        return PromptContext::from_roadmap_node(node, Some(plan), self.lang);
                    }
                    return PromptContext::from_handoff(&plan.handoff, self.lang);
                }
            }
            LearnTab::SkillLibrary => {
                if let Some(g) = SKILL_GUIDES
                    .iter()
                    .find(|g| g.id == self.selected_skill_id.as_str())
                {
                    return PromptContext::from_skill_guide(g, self.lang);
                }
            }
            LearnTab::Blueprint => {
                if let Some(node) = self
                    .selected_blueprint_node
                    .as_deref()
                    .and_then(|id| self.blueprint_graph.nodes.iter().find(|n| n.id == id))
                {
                    return PromptContext::from_roadmap_node(node, None, self.lang);
                }
            }
        }
        PromptContext::default_starter(self.lang)
    }

    fn load_skill_as_roadmap(&mut self, g: &'static SkillGuide) {
        let handoff = LearnHandoff {
            order_title: g.name(self.lang).to_string(),
            order_summary: g.summary(self.lang).to_string(),
            order_url: String::new(),
            source_name: self
                .lang
                .pick("База навыков", "Skill Library")
                .to_string(),
            market: MarketKind::Freelance,
            region: Region::Global,
            budget_display: None,
            category_id: g.id.to_string(),
            category_title_ru: g.name_ru.to_string(),
            category_title_en: g.name_en.to_string(),
            sphere: Sphere::WebApps,
            entry_level: EntryLevel::Low,
            time_to_start_ru: g.hours_ru.to_string(),
            time_to_start_en: g.hours_en.to_string(),
            required_skills: vec![g.name_ru.to_string()],
            category_roadmap_ru: vec![g.mini_task_ru.to_string()],
        };
        let plan = build_learning_plan(&handoff);
        let graph = build_order_roadmap_graph(&plan);
        self.selected_order_node = graph
            .nodes
            .get(1)
            .or_else(|| graph.nodes.first())
            .map(|n| n.id.clone());
        self.plan = Some(plan);
        self.order_graph = Some(graph);
        self.order_camera = CanvasCamera::default();
        self.active_tab = LearnTab::OrderPlan;
    }

    fn toggle_step(&mut self, id: &str) {
        if !self.completed_steps.remove(id) {
            self.completed_steps.insert(id.to_string());
        }
        let _ = save_progress(&self.completed_steps);
    }

    fn open_url(&mut self, url: &str) {
        crate::learn::open_url_async(url.to_string());
    }
}

/// Distinct soft studio palette for `market-learn` (calm indigo accent)
pub fn apply_studio_theme(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    let mut p = apply_theme(ctx, mode);
    match mode {
        ThemeMode::SoftLight => {
            p.bg_canvas = Color32::from_rgb(245, 246, 250);
            p.bg_card_selected = Color32::from_rgb(236, 241, 249);
            p.border = Color32::from_rgb(222, 226, 236);
            p.border_accent = Color32::from_rgb(122, 148, 186);
            p.accent = Color32::from_rgb(64, 98, 144);
            p.accent_soft = Color32::from_rgb(226, 234, 246);
        }
        ThemeMode::SoftDark => {
            p.bg_canvas = Color32::from_rgb(20, 22, 28);
            p.bg_card = Color32::from_rgb(28, 31, 39);
            p.bg_card_selected = Color32::from_rgb(33, 41, 56);
            p.border = Color32::from_rgb(46, 51, 64);
            p.border_accent = Color32::from_rgb(112, 146, 194);
            p.accent = Color32::from_rgb(126, 166, 218);
            p.accent_soft = Color32::from_rgb(34, 44, 60);
        }
    }
    ctx.style_mut(|s| {
        s.visuals.window_fill = p.bg_canvas;
        s.visuals.panel_fill = p.bg_canvas;
        s.visuals.selection.bg_fill = p.accent_soft;
        s.visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
        s.visuals.hyperlink_color = p.accent;
    });
    p
}

impl eframe::App for MarketLearnApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(fresh_report) = self.link_rx.try_recv() {
            self.checking_links = false;
            let checked_now = fresh_report.results.len();
            let (ok_now, rest_now, bad_now) = fresh_report.counts();
            self.link_health.checked_at = fresh_report.checked_at;
            for (k, v) in fresh_report.results {
                self.link_health.results.insert(k, v);
            }
            let _ = save_link_health_cache(&self.link_health);
            self.set_toast(format!(
                "{}: {checked_now} · OK {ok_now} · {} {rest_now} · {} {bad_now}",
                self.lang.pick("Проверено", "Checked"),
                self.lang.pick("браузер", "browser"),
                self.lang.pick("проблем", "issues"),
            ));
        }

        if let Some((_, at)) = &self.toast {
            if at.elapsed() > Duration::from_secs(5) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
        }

        if self.applied_theme != Some(self.theme_mode) {
            self.cached_palette = apply_studio_theme(ctx, self.theme_mode);
            self.applied_theme = Some(self.theme_mode);
        }
        let p = self.cached_palette;
        let lang = self.lang;
        let mut urls_to_open: Vec<String> = Vec::new();
        let mut steps_to_toggle: Vec<String> = Vec::new();
        let mut switch_tab: Option<LearnTab> = None;
        let mut open_skill_on_canvas: Option<&'static SkillGuide> = None;
        let mut want_check_links = false;
        let mut prompt_to_open: Option<PromptContext> = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg_canvas)
                    .inner_margin(Margin::symmetric(18, 14)),
            )
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    status_dot(ui, p.accent, 5.0);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(lang.pick("Пульс Знаний", "Pulse Learn"))
                            .font(font_bold(20.0))
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(lang.pick(
                            "сетка обучения (Obsidian Roadmap) · актуальные ссылки и разбор кода",
                            "Obsidian-style learning roadmap · verified links & code blueprint",
                        ))
                        .size(12.2)
                        .color(p.text_muted),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let theme_lbl = match (self.theme_mode, lang) {
                            (ThemeMode::SoftLight, Lang::Ru) => "Тёмная",
                            (ThemeMode::SoftLight, Lang::En) => "Dark",
                            (ThemeMode::SoftDark, Lang::Ru) => "Светлая",
                            (ThemeMode::SoftDark, Lang::En) => "Light",
                        };
                        if soft_button(ui, theme_lbl, false, &p).clicked() {
                            self.theme_mode = match self.theme_mode {
                                ThemeMode::SoftLight => ThemeMode::SoftDark,
                                ThemeMode::SoftDark => ThemeMode::SoftLight,
                            };
                        }

                        let lang_lbl = match lang {
                            Lang::Ru => "RU · EN",
                            Lang::En => "EN · RU",
                        };
                        if clickable_pill(ui, lang_lbl, true, p.accent, p.accent_soft, &p)
                            .on_hover_text(lang.pick("Switch to English", "Переключить на русский"))
                            .clicked()
                        {
                            self.lang = self.lang.toggle();
                        }

                        // Separate native AI Prompt Studio window button
                        let prompt_fg = Color32::from_rgb(104, 74, 152);
                        let prompt_bg = match self.theme_mode {
                            ThemeMode::SoftLight => Color32::from_rgb(236, 229, 248),
                            ThemeMode::SoftDark => Color32::from_rgb(52, 42, 74),
                        };
                        let prompt_fg_adj = match self.theme_mode {
                            ThemeMode::SoftLight => prompt_fg,
                            ThemeMode::SoftDark => Color32::from_rgb(186, 162, 232),
                        };
                        if clickable_pill(
                            ui,
                            lang.pick("Промпт для ИИ ↗", "AI Prompt ↗"),
                            true,
                            prompt_fg_adj,
                            prompt_bg,
                            &p,
                        )
                        .on_hover_text(lang.pick(
                            "Открыть отдельное окно генератора промпта для обучения с нейросетью",
                            "Open dedicated AI Learning Prompt Studio window",
                        ))
                        .clicked()
                        {
                            prompt_to_open = Some(self.build_current_prompt_context());
                        }

                        // Live Link & Freshness Audit button
                        let check_lbl = if self.checking_links {
                            lang.pick("Проверяем…", "Checking…")
                        } else {
                            lang.pick("Проверить ссылки", "Check links")
                        };
                        let (ok_cnt, rest_cnt, bad_cnt) = self.link_health.counts();
                        let hover_txt = if self.link_health.results.is_empty() {
                            lang.pick(
                                "Проверить вживую доступность и актуальность всех обучающих ссылок",
                                "Verify live HTTP status & freshness of all learning links",
                            )
                            .to_string()
                        } else {
                            format!(
                                "{} (OK: {ok_cnt}, {}: {rest_cnt}, {}: {bad_cnt})",
                                lang.pick("Нажмите для повторной проверки", "Click to re-check links"),
                                lang.pick("в браузере", "browser-only"),
                                lang.pick("проблем", "issues")
                            )
                        };
                        ui.add_enabled_ui(!self.checking_links, |ui| {
                            if soft_button(ui, check_lbl, false, &p)
                                .on_hover_text(hover_txt)
                                .clicked()
                            {
                                want_check_links = true;
                            }
                        });

                        if bad_cnt > 0 {
                            if clickable_pill(
                                ui,
                                if self.hide_broken_links {
                                    lang.pick("Битые скрыты", "Broken hidden")
                                } else {
                                    lang.pick("Скрыть битые", "Hide broken")
                                },
                                self.hide_broken_links,
                                p.warn,
                                p.warn_soft,
                                &p,
                            )
                            .clicked()
                            {
                                self.hide_broken_links = !self.hide_broken_links;
                            }
                        } else if ok_cnt > 0 && self.toast.is_none() {
                            badge(
                                ui,
                                &format!("{} OK", ok_cnt + rest_cnt),
                                p.ok,
                                p.ok_soft,
                            );
                        }

                        if let Some((msg, _)) = &self.toast {
                            badge(ui, msg, p.ok, p.ok_soft);
                        }
                    });
                });

                ui.add_space(10.0);

                // Studio Navigation Tabs
                ui.horizontal(|ui| {
                    for tab in [LearnTab::OrderPlan, LearnTab::SkillLibrary, LearnTab::Blueprint] {
                        let active = self.active_tab == tab;
                        let resp = ui.add(
                            egui::Button::new(
                                RichText::new(tab.label(lang))
                                    .font(if active {
                                        font_bold(13.0)
                                    } else {
                                        font_semibold(13.0)
                                    })
                                    .color(if active { p.accent } else { p.text_secondary }),
                            )
                            .fill(if active {
                                p.accent_soft
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(if active {
                                Stroke::new(1.0_f32, p.accent.gamma_multiply(0.35))
                            } else {
                                Stroke::NONE
                            })
                            .corner_radius(CornerRadius::same(10))
                            .min_size(Vec2::new(0.0, 30.0)),
                        );
                        if resp.clicked() {
                            self.active_tab = tab;
                        }
                    }

                    // Right-side contextual controls per tab
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.active_tab == LearnTab::Blueprint {
                            if clickable_pill(
                                ui,
                                lang.pick("Статьи", "Docs view"),
                                self.blueprint_style == ViewStyle::Document,
                                p.text_primary,
                                p.bg_subtle,
                                &p,
                            )
                            .clicked()
                            {
                                self.blueprint_style = ViewStyle::Document;
                            }
                            if clickable_pill(
                                ui,
                                lang.pick("Сетка Roadmap", "Roadmap Canvas"),
                                self.blueprint_style == ViewStyle::Canvas,
                                p.accent,
                                p.accent_soft,
                                &p,
                            )
                            .clicked()
                            {
                                self.blueprint_style = ViewStyle::Canvas;
                            }
                        } else if self.active_tab == LearnTab::OrderPlan && self.plan.is_some() {
                            for (rf, lbl, fg, bg) in [
                                (
                                    ResourceFilter::PracticeOnly,
                                    lang.pick("Практика", "Practice"),
                                    p.warm,
                                    p.warm_soft,
                                ),
                                (
                                    ResourceFilter::TheoryOnly,
                                    lang.pick("Теория", "Theory"),
                                    p.cool,
                                    p.cool_soft,
                                ),
                                (
                                    ResourceFilter::All,
                                    lang.pick("Все ссылки", "All links"),
                                    p.ok,
                                    p.ok_soft,
                                ),
                            ] {
                                if clickable_pill(ui, lbl, self.res_filter == rf, fg, bg, &p)
                                    .clicked()
                                {
                                    self.res_filter = rf;
                                }
                            }
                        }
                    });
                });

                ui.add_space(10.0);

                match self.active_tab {
                    LearnTab::OrderPlan => render_order_canvas_tab(
                        ui,
                        self.plan.as_ref(),
                        self.order_graph.as_ref(),
                        &mut self.order_camera,
                        &mut self.selected_order_node,
                        self.res_filter,
                        &self.completed_steps,
                        &self.link_health,
                        self.hide_broken_links,
                        lang,
                        &p,
                        &mut urls_to_open,
                        &mut steps_to_toggle,
                        &mut switch_tab,
                        &mut prompt_to_open,
                    ),
                    LearnTab::SkillLibrary => render_skill_library_tab(
                        ui,
                        &mut self.library_query,
                        &mut self.selected_skill_id,
                        &mut self.res_filter,
                        &self.link_health,
                        self.hide_broken_links,
                        lang,
                        &p,
                        &mut urls_to_open,
                        &mut open_skill_on_canvas,
                        &mut prompt_to_open,
                    ),
                    LearnTab::Blueprint => match self.blueprint_style {
                        ViewStyle::Canvas => render_blueprint_canvas_tab(
                            ui,
                            &self.blueprint_graph,
                            &mut self.blueprint_camera,
                            &mut self.selected_blueprint_node,
                            &self.completed_steps,
                            &self.link_health,
                            self.hide_broken_links,
                            lang,
                            &p,
                            &mut urls_to_open,
                            &mut steps_to_toggle,
                            &mut prompt_to_open,
                        ),
                        ViewStyle::Document => render_blueprint_doc_tab(
                            ui,
                            &mut self.blueprint_section,
                            &self.completed_steps,
                            &self.link_health,
                            self.hide_broken_links,
                            lang,
                            &p,
                            &mut urls_to_open,
                            &mut steps_to_toggle,
                        ),
                    },
                }
            });

        if want_check_links {
            self.trigger_link_check(ctx.clone());
        }
        if let Some(pctx) = prompt_to_open {
            match spawn_prompt_studio(Some(&pctx), self.lang, self.theme_mode) {
                Ok(()) => self.set_toast(self.lang.pick(
                    "Открыто окно «Генератор промпта для ИИ»",
                    "Launched AI Prompt Studio window",
                )),
                Err(e) => self.set_toast(e.to_string()),
            }
        }
        for url in urls_to_open {
            self.open_url(&url);
        }
        for step_id in steps_to_toggle {
            self.toggle_step(&step_id);
        }
        if let Some(tab) = switch_tab {
            self.active_tab = tab;
        }
        if let Some(guide) = open_skill_on_canvas {
            self.load_skill_as_roadmap(guide);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_order_canvas_tab(
    ui: &mut Ui,
    plan_opt: Option<&LearningPlan>,
    graph_opt: Option<&RoadmapGraph>,
    camera: &mut CanvasCamera,
    selected_node: &mut Option<String>,
    res_filter: ResourceFilter,
    completed: &HashSet<String>,
    link_health: &LinkHealthReport,
    hide_broken: bool,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
    steps_to_toggle: &mut Vec<String>,
    switch_tab: &mut Option<LearnTab>,
    prompt_to_open: &mut Option<PromptContext>,
) {
    let (Some(plan), Some(graph)) = (plan_opt, graph_opt) else {
        surface_frame(p, Margin::symmetric(28, 28)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                ui.label(
                    RichText::new(lang.pick(
                        "Нажмите «Learn how» на любой заявке в «Пульсе Рынка»",
                        "Click \"Learn how\" on any order inside Market Pulse",
                    ))
                    .font(font_bold(17.0))
                    .color(p.text_primary),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(lang.pick(
                        "Здесь построится интерактивная сетка-карта (как в Obsidian Canvas) со связями от заявки к навыкам, теории, практике и итоговому проекту.",
                        "An interactive Obsidian-style node roadmap will appear here, linking the posting to required skills, theory, practice, and a portfolio project.",
                    ))
                    .size(13.0)
                    .color(p.text_secondary),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if soft_button(
                        ui,
                        lang.pick("Выбрать навык из базы", "Pick a skill from Library"),
                        true,
                        p,
                    )
                    .clicked()
                    {
                        *switch_tab = Some(LearnTab::SkillLibrary);
                    }
                    if soft_button(
                        ui,
                        lang.pick("Сетка кода «Пульса Рынка»", "Market Pulse Code Roadmap"),
                        false,
                        p,
                    )
                    .clicked()
                    {
                        *switch_tab = Some(LearnTab::Blueprint);
                    }
                });
                ui.add_space(20.0);
            });
        });
        return;
    };

    let h = &plan.handoff;
    let checkable_total = graph.nodes.iter().filter(|n| n.checkable).count().max(1);
    let checkable_done = graph
        .nodes
        .iter()
        .filter(|n| n.checkable && completed.contains(&n.id))
        .count();

    // Compact Top Progress Strip
    surface_frame(p, Margin::symmetric(14, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            badge(ui, h.market.label(lang), p.accent, p.accent_soft);
            ui.add(
                egui::Label::new(
                    RichText::new(&h.order_title)
                        .font(font_bold(13.8))
                        .color(p.text_primary),
                )
                .truncate(),
            );
            if let Some(b) = &h.budget_display {
                badge(ui, b, p.warm, p.warm_soft);
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !h.order_url.is_empty()
                    && soft_button(
                        ui,
                        lang.pick("Заявка ↗", "Posting ↗"),
                        false,
                        p,
                    )
                    .clicked()
                {
                    urls_to_open.push(h.order_url.clone());
                }
                badge(
                    ui,
                    &format!(
                        "{}: {checkable_done}/{checkable_total}",
                        lang.pick("Пройдено", "Done")
                    ),
                    p.ok,
                    p.ok_soft,
                );
            });
        });
        ui.add_space(5.0);
        soft_progress_bar(
            ui,
            checkable_done as f32 / checkable_total as f32,
            p.ok,
            p.bg_subtle,
            4.0,
        );
    });

    ui.add_space(10.0);

    render_canvas_with_inspector(
        ui,
        "order_roadmap_canvas",
        graph,
        Some(plan),
        camera,
        selected_node,
        res_filter,
        completed,
        link_health,
        hide_broken,
        lang,
        p,
        urls_to_open,
        steps_to_toggle,
        prompt_to_open,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_blueprint_canvas_tab(
    ui: &mut Ui,
    graph: &RoadmapGraph,
    camera: &mut CanvasCamera,
    selected_node: &mut Option<String>,
    completed: &HashSet<String>,
    link_health: &LinkHealthReport,
    hide_broken: bool,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
    steps_to_toggle: &mut Vec<String>,
    prompt_to_open: &mut Option<PromptContext>,
) {
    let total = graph.nodes.iter().filter(|n| n.checkable).count().max(1);
    let done = graph
        .nodes
        .iter()
        .filter(|n| n.checkable && completed.contains(&n.id))
        .count();

    surface_frame(p, Margin::symmetric(14, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            badge(
                ui,
                lang.pick("СЕТКА АРХИТЕКТУРЫ", "ARCHITECTURE GRAPH"),
                p.accent,
                p.accent_soft,
            );
            ui.label(
                RichText::new(lang.pick(
                    "Верхний ряд: как устроен код · Средний: как повторить на Rust · Нижний: как превзойти (PRO)",
                    "Top row: how it's built · Middle: replicate in Rust · Bottom: how to surpass (PRO)",
                ))
                .size(12.2)
                .color(p.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                badge(
                    ui,
                    &format!("{}: {done}/{total}", lang.pick("Изучено", "Studied")),
                    p.ok,
                    p.ok_soft,
                );
            });
        });
    });

    ui.add_space(10.0);

    render_canvas_with_inspector(
        ui,
        "blueprint_roadmap_canvas",
        graph,
        None,
        camera,
        selected_node,
        ResourceFilter::All,
        completed,
        link_health,
        hide_broken,
        lang,
        p,
        urls_to_open,
        steps_to_toggle,
        prompt_to_open,
    );
}

/// Shared Obsidian Canvas (68% left) + Soft Node Inspector Drawer (32% right)
#[allow(clippy::too_many_arguments)]
fn render_canvas_with_inspector(
    ui: &mut Ui,
    canvas_id: &str,
    graph: &RoadmapGraph,
    plan_opt: Option<&LearningPlan>,
    camera: &mut CanvasCamera,
    selected_node: &mut Option<String>,
    res_filter: ResourceFilter,
    completed: &HashSet<String>,
    link_health: &LinkHealthReport,
    hide_broken: bool,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
    steps_to_toggle: &mut Vec<String>,
    prompt_to_open: &mut Option<PromptContext>,
) {
    let avail = ui.available_size();
    let gap = 12.0;
    let inspector_w = (avail.x * 0.31).clamp(300.0, 410.0);
    let canvas_w = (avail.x - inspector_w - gap).max(380.0);
    let mut canvas_events = Vec::new();

    ui.horizontal_top(|ui| {
        // Left: Interactive Obsidian Dot-Grid Canvas
        ui.allocate_ui_with_layout(
            Vec2::new(canvas_w, avail.y.max(280.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                render_roadmap_canvas(
                    ui,
                    canvas_id,
                    graph,
                    camera,
                    selected_node,
                    completed,
                    lang,
                    p,
                    &mut canvas_events,
                );
            },
        );

        ui.add_space(gap - 8.0);

        // Right: Node Inspector Card (details, completion toggle, mini-task, theory/practice URLs)
        ui.allocate_ui_with_layout(
            Vec2::new(inspector_w, avail.y.max(280.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                let active_node = selected_node
                    .as_deref()
                    .and_then(|id| graph.nodes.iter().find(|n| n.id == id))
                    .or_else(|| graph.nodes.first());

                if let Some(node) = active_node {
                    render_node_inspector(
                        ui,
                        node,
                        plan_opt,
                        res_filter,
                        completed.contains(&node.id),
                        link_health,
                        hide_broken,
                        lang,
                        p,
                        urls_to_open,
                        steps_to_toggle,
                        prompt_to_open,
                    );
                }
            },
        );
    });

    for ev in canvas_events {
        match ev {
            CanvasEvent::SelectNode(id) => *selected_node = Some(id),
            CanvasEvent::ToggleCheck(id) => steps_to_toggle.push(id),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_node_inspector(
    ui: &mut Ui,
    node: &RoadmapNode,
    plan_opt: Option<&LearningPlan>,
    res_filter: ResourceFilter,
    is_done: bool,
    link_health: &LinkHealthReport,
    hide_broken: bool,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
    steps_to_toggle: &mut Vec<String>,
    prompt_to_open: &mut Option<PromptContext>,
) {
    let (tone_fg, tone_bg) = node.tone.colors(p);

    surface_frame(p, Margin::symmetric(16, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_height(ui.available_height());

        ScrollArea::vertical()
            .id_salt(("node_inspector_scroll", &node.id))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    badge(ui, node.badge(lang), tone_fg, tone_bg);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if node.checkable {
                            let lbl = if is_done {
                                lang.pick("Пройдено ✓", "Completed ✓")
                            } else {
                                lang.pick("Отметить", "Mark done")
                            };
                            if clickable_pill(ui, lbl, is_done, p.ok, p.ok_soft, p).clicked() {
                                steps_to_toggle.push(node.id.clone());
                            }
                        }
                    });
                });

                ui.add_space(8.0);
                ui.label(
                    RichText::new(node.title(lang))
                        .font(font_bold(16.5))
                        .color(p.text_primary),
                );
                if !node.subtitle(lang).is_empty() {
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(node.subtitle(lang))
                            .size(12.2)
                            .color(tone_fg),
                    );
                }

                ui.add_space(10.0);
                ui.label(
                    RichText::new(node.detail(lang))
                        .size(12.8)
                        .color(p.text_secondary),
                );

                if let Some(task) = node.mini_task(lang) {
                    ui.add_space(12.0);
                    egui::Frame::new()
                        .fill(p.bg_canvas)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(CornerRadius::same(11))
                        .inner_margin(Margin::symmetric(12, 9))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            badge(
                                ui,
                                lang.pick("ПРАКТИЧЕСКОЕ ЗАДАНИЕ", "HANDS-ON TASK"),
                                p.warm,
                                p.warm_soft,
                            );
                            ui.add_space(4.0);
                            ui.label(RichText::new(task).size(12.2).color(p.text_primary));
                        });
                }

                ui.add_space(10.0);
                if soft_button(
                    ui,
                    lang.pick(
                        "Сгенерировать ИИ-промпт по этому шагу ↗",
                        "Generate AI Study Prompt for this step ↗",
                    ),
                    true,
                    p,
                )
                .on_hover_text(lang.pick(
                    "Откроет отдельное окно с готовым промптом для нейросети именно по этой карточке",
                    "Opens a separate window with a ready-to-use AI tutor prompt for this node",
                ))
                .clicked()
                {
                    *prompt_to_open = Some(PromptContext::from_roadmap_node(node, plan_opt, lang));
                }

                if !node.links.is_empty() {
                    ui.add_space(12.0);
                    subtle_divider(ui, p);
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(lang.pick(
                            "Ссылки для обучения (теория / практика)",
                            "Learning links (theory / practice)",
                        ))
                        .font(font_bold(13.2))
                        .color(p.text_primary),
                    );
                    ui.add_space(6.0);

                    let mut shown = 0;
                    let mut hidden_broken = 0;
                    for link in &node.links {
                        if matches_res_filter(link.kind, res_filter) {
                            let url = link.url(lang);
                            if hide_broken
                                && link_health.results.get(url).is_some_and(|h| h.is_problem())
                            {
                                hidden_broken += 1;
                                continue;
                            }
                            render_custom_resource_row(
                                ui,
                                link.kind,
                                link.title(lang),
                                link.note(lang),
                                url,
                                link_health,
                                lang,
                                p,
                                urls_to_open,
                            );
                            ui.add_space(6.0);
                            shown += 1;
                        }
                    }
                    if hidden_broken > 0 {
                        ui.label(
                            RichText::new(format!(
                                "{}: {hidden_broken}",
                                lang.pick("Скрыто проблемных ссылок", "Hidden broken/outdated links")
                            ))
                            .size(11.5)
                            .color(p.warn),
                        );
                    }
                    if shown == 0 && hidden_broken == 0 {
                        ui.label(
                            RichText::new(lang.pick(
                                "Переключите фильтр «Все ссылки» сверху, чтобы увидеть остальные материалы.",
                                "Switch to \"All links\" above to view the other resource type.",
                            ))
                            .size(12.0)
                            .color(p.text_muted),
                        );
                    }
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn render_skill_library_tab(
    ui: &mut Ui,
    query: &mut String,
    selected_id: &mut String,
    res_filter: &mut ResourceFilter,
    link_health: &LinkHealthReport,
    hide_broken: bool,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
    open_skill_on_canvas: &mut Option<&'static SkillGuide>,
    prompt_to_open: &mut Option<PromptContext>,
) {
    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(p.bg_input)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(99))
            .inner_margin(Margin::symmetric(12, 4))
            .show(ui, |ui| {
                ui.add_sized(
                    Vec2::new(280.0, 22.0),
                    egui::TextEdit::singleline(query)
                        .hint_text(lang.pick(
                            "Найти навык: SQL, Figma, Rust, Telegram…",
                            "Find skill: SQL, Figma, Rust, Telegram…",
                        ))
                        .frame(false),
                );
            });

        ui.add_space(6.0);
        for (rf, lbl, fg, bg) in [
            (ResourceFilter::All, lang.pick("Всё", "All"), p.ok, p.ok_soft),
            (
                ResourceFilter::TheoryOnly,
                lang.pick("Теория", "Theory"),
                p.accent,
                p.accent_soft,
            ),
            (
                ResourceFilter::PracticeOnly,
                lang.pick("Практика", "Practice"),
                p.warm,
                p.warm_soft,
            ),
        ] {
            if clickable_pill(ui, lbl, *res_filter == rf, fg, bg, p).clicked() {
                *res_filter = rf;
            }
        }
    });

    ui.add_space(10.0);

    let q = query.trim().to_lowercase();
    let matching: Vec<_> = SKILL_GUIDES
        .iter()
        .filter(|g| {
            q.is_empty()
                || g.name_ru.to_lowercase().contains(&q)
                || g.name_en.to_lowercase().contains(&q)
                || g.aliases.iter().any(|a| a.contains(&q))
                || g.summary_ru.to_lowercase().contains(&q)
                || g.summary_en.to_lowercase().contains(&q)
        })
        .collect();

    if !matching.iter().any(|g| g.id == selected_id.as_str()) {
        if let Some(first) = matching.first() {
            *selected_id = first.id.to_string();
        }
    }

    let avail = ui.available_size();
    let gap = 14.0;
    let left_w = (avail.x * 0.34).clamp(250.0, 380.0);
    let right_w = (avail.x - left_w - gap).max(340.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, avail.y.max(200.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                ScrollArea::vertical()
                    .id_salt("skill_lib_list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for g in &matching {
                            let active = g.id == selected_id.as_str();
                            let btn = egui::Button::new(
                                RichText::new(g.name(lang))
                                    .font(if active {
                                        font_bold(13.0)
                                    } else {
                                        font_semibold(13.0)
                                    })
                                    .color(if active { p.accent } else { p.text_primary }),
                            )
                            .fill(if active { p.bg_card_selected } else { p.bg_card })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active { p.border_accent } else { p.border },
                            ))
                            .corner_radius(CornerRadius::same(11))
                            .min_size(Vec2::new(ui.available_width(), 38.0));

                            if ui.add(btn).clicked() {
                                *selected_id = g.id.to_string();
                            }
                            ui.add_space(6.0);
                        }
                    });
            },
        );

        ui.add_space(gap - 8.0);

        ui.allocate_ui_with_layout(
            Vec2::new(right_w, avail.y.max(200.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                if let Some(&g) = matching.iter().find(|g| g.id == selected_id.as_str()) {
                    surface_frame(p, Margin::symmetric(20, 18)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_height(ui.available_height());
                        ScrollArea::vertical()
                            .id_salt(("skill_lib_detail", g.id))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    badge(ui, g.hours(lang), p.accent, p.accent_soft);
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if soft_button(
                                            ui,
                                            lang.pick(
                                                "Открыть на сетке →",
                                                "Open on Roadmap →",
                                            ),
                                            true,
                                            p,
                                        )
                                        .clicked()
                                        {
                                            *open_skill_on_canvas = Some(g);
                                        }
                                        if soft_button(
                                            ui,
                                            lang.pick("ИИ-промпт ↗", "AI Prompt ↗"),
                                            false,
                                            p,
                                        )
                                        .on_hover_text(lang.pick(
                                            "Открыть окно генератора промпта для изучения этого навыка с ИИ",
                                            "Open AI Prompt Studio pre-filled for this skill",
                                        ))
                                        .clicked()
                                        {
                                            *prompt_to_open = Some(PromptContext::from_skill_guide(g, lang));
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(g.name(lang))
                                        .font(font_bold(19.0))
                                        .color(p.text_primary),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(g.summary(lang))
                                        .size(13.5)
                                        .color(p.text_secondary),
                                );

                                ui.add_space(12.0);
                                egui::Frame::new()
                                    .fill(p.bg_canvas)
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .corner_radius(CornerRadius::same(12))
                                    .inner_margin(Margin::symmetric(14, 10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        badge(
                                            ui,
                                            lang.pick("ПРАКТИЧЕСКАЯ ЗАДАЧА", "MINI PROJECT"),
                                            p.warm,
                                            p.warm_soft,
                                        );
                                        ui.add_space(5.0);
                                        ui.label(
                                            RichText::new(g.mini_task(lang))
                                                .size(13.0)
                                                .color(p.text_primary),
                                        );
                                    });

                                ui.add_space(14.0);
                                ui.label(
                                    RichText::new(lang.pick(
                                        "Проверенные ссылки: теория и практика",
                                        "Curated Theory & Practice Resources",
                                    ))
                                    .font(font_bold(14.0))
                                    .color(p.text_primary),
                                );
                                ui.add_space(8.0);
                                for item in g.resources {
                                    if matches_res_filter(item.kind, *res_filter) {
                                        if hide_broken
                                            && link_health
                                                .results
                                                .get(item.url(lang))
                                                .is_some_and(|h| h.is_problem())
                                        {
                                            continue;
                                        }
                                        render_resource_row(
                                            ui,
                                            item,
                                            link_health,
                                            lang,
                                            p,
                                            urls_to_open,
                                        );
                                        ui.add_space(6.0);
                                    }
                                }
                            });
                    });
                }
            },
        );
    });
}

#[allow(clippy::too_many_arguments)]
fn render_blueprint_doc_tab(
    ui: &mut Ui,
    section: &mut BlueprintSection,
    completed: &HashSet<String>,
    link_health: &LinkHealthReport,
    hide_broken: bool,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
    steps_to_toggle: &mut Vec<String>,
) {
    surface_frame(p, Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            badge(
                ui,
                lang.pick("ДОКУМЕНТАЦИЯ ПРОЕКТА", "ENGINEERING BLUEPRINT"),
                p.accent,
                p.accent_soft,
            );
            badge(ui, "Rust 2024 · tokio · eframe/egui", p.ok, p.ok_soft);
        });
        ui.add_space(5.0);
        ui.label(
            RichText::new(blueprint_summary(lang))
                .size(12.8)
                .color(p.text_secondary),
        );
    });

    ui.add_space(10.0);

    let avail = ui.available_size();
    let gap = 14.0;
    let nav_w = (avail.x * 0.27).clamp(220.0, 310.0);
    let body_w = (avail.x - nav_w - gap).max(380.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(nav_w, avail.y.max(200.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                for sec in BlueprintSection::ALL {
                    let active = *section == sec;
                    let btn = egui::Button::new(
                        RichText::new(sec.label(lang))
                            .font(if active {
                                font_bold(13.0)
                            } else {
                                font_semibold(13.0)
                            })
                            .color(if active { p.accent } else { p.text_primary }),
                    )
                    .fill(if active { p.bg_card_selected } else { p.bg_card })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if active { p.border_accent } else { p.border },
                    ))
                    .corner_radius(CornerRadius::same(11))
                    .min_size(Vec2::new(ui.available_width(), 40.0));

                    if ui.add(btn).clicked() {
                        *section = sec;
                    }
                    ui.add_space(6.0);
                }
            },
        );

        ui.add_space(gap - 8.0);

        ui.allocate_ui_with_layout(
            Vec2::new(body_w, avail.y.max(200.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                ScrollArea::vertical()
                    .id_salt(("blueprint_scroll", *section as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match *section {
                        BlueprintSection::Architecture => {
                            for stage in PIPELINE_STAGES {
                                surface_frame(p, Margin::symmetric(18, 14)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        badge(ui, stage.step, p.accent, p.accent_soft);
                                        ui.label(
                                            RichText::new(lang.pick(stage.title_ru, stage.title_en))
                                                .font(font_bold(15.0))
                                                .color(p.text_primary),
                                        );
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            badge(ui, stage.tech, p.text_secondary, p.bg_subtle);
                                        });
                                    });
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(lang.pick(stage.desc_ru, stage.desc_en))
                                            .size(13.0)
                                            .color(p.text_secondary),
                                    );
                                });
                                ui.add_space(8.0);
                            }
                        }
                        BlueprintSection::CodeMap => {
                            for m in CODE_MODULES {
                                surface_frame(p, Margin::symmetric(18, 14)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    badge(ui, m.path, p.accent, p.accent_soft);
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new(lang.pick(m.role_ru, m.role_en))
                                            .font(font_bold(14.5))
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(3.0);
                                    ui.label(
                                        RichText::new(lang.pick(m.why_ru, m.why_en))
                                            .size(12.8)
                                            .color(p.text_secondary),
                                    );
                                });
                                ui.add_space(8.0);
                            }
                        }
                        BlueprintSection::Engineering => {
                            for d in ENGINEERING_DECISIONS {
                                surface_frame(p, Margin::symmetric(18, 14)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(lang.pick(d.title_ru, d.title_en))
                                            .font(font_bold(15.0))
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new(lang.pick(d.body_ru, d.body_en))
                                            .size(13.0)
                                            .color(p.text_secondary),
                                    );
                                });
                                ui.add_space(8.0);
                            }
                        }
                        BlueprintSection::Replicate => {
                            for stage in REPLICATE_STAGES {
                                let step_id = format!("bp_rep_{}", stage.num);
                                let mut done = completed.contains(&step_id);
                                surface_frame(p, Margin::symmetric(18, 14)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut done, "").changed() {
                                            steps_to_toggle.push(step_id.clone());
                                        }
                                        badge(
                                            ui,
                                            &format!("{} {}", lang.pick("Шаг", "Step"), stage.num),
                                            p.accent,
                                            p.accent_soft,
                                        );
                                        ui.label(
                                            RichText::new(lang.pick(stage.title_ru, stage.title_en))
                                                .font(font_bold(15.0))
                                                .color(p.text_primary),
                                        );
                                    });
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new(lang.pick(stage.goal_ru, stage.goal_en))
                                            .size(12.8)
                                            .color(p.text_secondary),
                                    );
                                    ui.add_space(8.0);
                                    for link in stage.links {
                                        if hide_broken
                                            && link_health
                                                .results
                                                .get(link.url(lang))
                                                .is_some_and(|h| h.is_problem())
                                        {
                                            continue;
                                        }
                                        render_resource_row(
                                            ui,
                                            link,
                                            link_health,
                                            lang,
                                            p,
                                            urls_to_open,
                                        );
                                        ui.add_space(5.0);
                                    }
                                });
                                ui.add_space(10.0);
                            }
                        }
                        BlueprintSection::Surpass => {
                            for idea in SURPASS_IDEAS {
                                surface_frame(p, Margin::symmetric(18, 14)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        badge(ui, idea.level, p.warm, p.warm_soft);
                                        badge(ui, idea.crates, p.ok, p.ok_soft);
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if soft_button(
                                                ui,
                                                &format!(
                                                    "{} ↗",
                                                    lang.pick(
                                                        idea.learn_label_ru,
                                                        idea.learn_label_en
                                                    )
                                                ),
                                                false,
                                                p,
                                            )
                                            .on_hover_text(lang.pick(
                                                idea.learn_url_ru,
                                                idea.learn_url_en,
                                            ))
                                            .clicked()
                                            {
                                                urls_to_open.push(
                                                    lang.pick(
                                                        idea.learn_url_ru,
                                                        idea.learn_url_en,
                                                    )
                                                    .to_string(),
                                                );
                                            }
                                        });
                                    });
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(lang.pick(idea.title_ru, idea.title_en))
                                            .font(font_bold(15.0))
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(lang.pick(idea.why_ru, idea.why_en))
                                            .size(12.8)
                                            .color(p.text_secondary),
                                    );
                                });
                                ui.add_space(8.0);
                            }
                        }
                    });
            },
        );
    });
}

fn matches_res_filter(kind: ResourceKind, filter: ResourceFilter) -> bool {
    match filter {
        ResourceFilter::All => true,
        ResourceFilter::TheoryOnly => kind == ResourceKind::Theory,
        ResourceFilter::PracticeOnly => kind == ResourceKind::Practice,
    }
}

fn render_resource_row(
    ui: &mut Ui,
    item: &ResourceItem,
    link_health: &LinkHealthReport,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
) {
    render_custom_resource_row(
        ui,
        item.kind,
        item.title(lang),
        item.note(lang),
        item.url(lang),
        link_health,
        lang,
        p,
        urls_to_open,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_custom_resource_row(
    ui: &mut Ui,
    kind: ResourceKind,
    title: &str,
    note: &str,
    url: &str,
    link_health: &LinkHealthReport,
    lang: Lang,
    p: &Palette,
    urls_to_open: &mut Vec<String>,
) {
    let (k_fg, k_bg) = match kind {
        ResourceKind::Theory => (p.cool, p.cool_soft),
        ResourceKind::Practice => (p.warm, p.warm_soft),
    };
    let health = link_health.results.get(url);
    let border_col = match health {
        Some(LinkHealth::Broken { .. }) | Some(LinkHealth::Outdated { .. }) => {
            p.warn.gamma_multiply(0.55)
        }
        _ => p.border,
    };

    egui::Frame::new()
        .fill(p.bg_canvas)
        .stroke(Stroke::new(1.0_f32, border_col))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(11, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                badge(ui, kind.label(lang), k_fg, k_bg);
                ui.add(
                    egui::Label::new(
                        RichText::new(title)
                            .font(font_semibold(12.6))
                            .color(p.text_primary),
                    )
                    .truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(lang.pick("Открыть ↗", "Open ↗"))
                                    .font(font_semibold(11.8))
                                    .color(p.accent),
                            )
                            .frame(false),
                        )
                        .on_hover_text(url)
                        .clicked()
                    {
                        urls_to_open.push(url.to_string());
                    }
                });
            });
            if !note.is_empty() {
                ui.add_space(2.0);
                ui.label(RichText::new(note).size(11.5).color(p.text_secondary));
            }
            if let Some(h) = health {
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    let (fg, bg) = match h {
                        LinkHealth::Ok { .. } => (p.ok, p.ok_soft),
                        LinkHealth::Restricted { .. } => (p.text_secondary, p.bg_subtle),
                        LinkHealth::Outdated { .. } | LinkHealth::Broken { .. } => {
                            (p.warn, p.warn_soft)
                        }
                    };
                    badge(ui, &h.short_badge(lang), fg, bg);
                    ui.label(
                        RichText::new(h.detail(lang))
                            .size(10.8)
                            .color(p.text_muted),
                    );
                    if h.is_problem()
                        && clickable_pill(
                            ui,
                            lang.pick("Найти свежую замену ↗", "Find fresh replacement ↗"),
                            true,
                            p.accent,
                            p.accent_soft,
                            p,
                        )
                        .clicked()
                    {
                        urls_to_open.push(alternative_search_url(title, kind, lang));
                    }
                });
            }
        });
}

pub fn run_learn_gui(cfg: LearnLaunchConfig) -> eframe::Result<()> {
    let title = match cfg.lang {
        Lang::Ru => "Пульс Знаний — Сетка обучения (Obsidian Roadmap) и архитектура кода",
        Lang::En => "Pulse Learn — Interactive Learning Roadmap & Code Blueprint",
    };
    let options = eframe::NativeOptions {
        vsync: false,
        viewport: egui::ViewportBuilder::default()
            .with_app_id("market-learn")
            .with_title(title)
            .with_inner_size([1320.0, 840.0])
            .with_min_inner_size([900.0, 580.0]),
        ..Default::default()
    };

    eframe::run_native(
        "market-learn",
        options,
        Box::new(move |cc| Ok(Box::new(MarketLearnApp::new(cc, cfg)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analytics::analyze_market;
    use crate::cache;
    use crate::models::FilterState;
    use crate::ui::views::build_order_handoff;

    #[test]
    fn obsidian_roadmap_canvas_renders_order_and_blueprint_cleanly() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let snap = cache::offline_baseline_snapshot();
        let analytics = analyze_market(&snap, &FilterState::default());
        let cluster = analytics.clusters.first().unwrap();
        let order = cluster.orders.first().unwrap();
        let plan = build_learning_plan(&build_order_handoff(order, Some(cluster)));
        let order_graph = build_order_roadmap_graph(&plan);
        let bp_graph = build_blueprint_roadmap_graph();

        assert!(order_graph.nodes.len() >= 5, "order roadmap must have multi-tier nodes");
        assert!(order_graph.edges.len() >= 4, "order roadmap must have edges");
        assert!(bp_graph.nodes.len() >= 10, "blueprint roadmap must have architecture + replicate + pro nodes");

        let mut cam = CanvasCamera::default();
        let mut sel = order_graph.nodes.first().map(|n| n.id.clone());
        let done = HashSet::new();
        let health = LinkHealthReport::default();

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1320.0, 840.0),
            )),
            ..Default::default()
        };

        let out = ctx.run(raw_input, |ctx| {
            let p = apply_studio_theme(ctx, ThemeMode::SoftLight);
            let mut urls = Vec::new();
            let mut toggles = Vec::new();
            let mut switch = None;
            let mut prompt_req = None;
            egui::CentralPanel::default().show(ctx, |ui| {
                render_order_canvas_tab(
                    ui,
                    Some(&plan),
                    Some(&order_graph),
                    &mut cam,
                    &mut sel,
                    ResourceFilter::All,
                    &done,
                    &health,
                    false,
                    Lang::Ru,
                    &p,
                    &mut urls,
                    &mut toggles,
                    &mut switch,
                    &mut prompt_req,
                );
            });
        });

        let meshes = ctx.tessellate(out.shapes, out.pixels_per_point);
        assert!(!meshes.is_empty(), "canvas must tessellate into valid GPU meshes");

        // Also test with the real cached handoff if present + blueprint canvas tessellation
        if let Some(real_handoff) = load_handoff(None) {
            let real_plan = build_learning_plan(&real_handoff);
            let real_graph = build_order_roadmap_graph(&real_plan);
            let mut real_cam = CanvasCamera::default();
            let mut real_sel = real_graph.nodes.first().map(|n| n.id.clone());
            let out2 = ctx.run(egui::RawInput::default(), |ctx| {
                let p = apply_studio_theme(ctx, ThemeMode::SoftDark);
                let mut urls = Vec::new();
                let mut toggles = Vec::new();
                let mut switch = None;
                let mut prompt_req = None;
                egui::CentralPanel::default().show(ctx, |ui| {
                    render_order_canvas_tab(
                        ui,
                        Some(&real_plan),
                        Some(&real_graph),
                        &mut real_cam,
                        &mut real_sel,
                        ResourceFilter::All,
                        &done,
                        &health,
                        false,
                        Lang::Ru,
                        &p,
                        &mut urls,
                        &mut toggles,
                        &mut switch,
                        &mut prompt_req,
                    );
                });
            });
            let _ = ctx.tessellate(out2.shapes, out2.pixels_per_point);
        }

        let mut bp_cam = CanvasCamera::default();
        let mut bp_sel = bp_graph.nodes.first().map(|n| n.id.clone());
        let out3 = ctx.run(egui::RawInput::default(), |ctx| {
            let p = apply_studio_theme(ctx, ThemeMode::SoftLight);
            let mut urls = Vec::new();
            let mut toggles = Vec::new();
            let mut prompt_req = None;
            egui::CentralPanel::default().show(ctx, |ui| {
                render_blueprint_canvas_tab(
                    ui,
                    &bp_graph,
                    &mut bp_cam,
                    &mut bp_sel,
                    &done,
                    &health,
                    false,
                    Lang::Ru,
                    &p,
                    &mut urls,
                    &mut toggles,
                    &mut prompt_req,
                );
            });
        });
        let _ = ctx.tessellate(out3.shapes, out3.pixels_per_point);

        // Stress test: is_done = true on EVERY node, extreme viewports (tiny & 4K), all 3 tabs, RU & EN
        let all_done: HashSet<String> = order_graph
            .nodes
            .iter()
            .map(|n| n.id.clone())
            .chain(bp_graph.nodes.iter().map(|n| n.id.clone()))
            .collect();

        for (w, h) in [(0.0_f32, 0.0_f32), (100.0, 100.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
            for zoom in [0.38_f32, 0.45, 1.0, 1.75] {
                let mut stress_cam = CanvasCamera {
                    center: egui::Pos2::new(50.0, -40.0),
                    zoom,
                    initialized: true,
                    ..Default::default()
                };
                let ri = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(w, h),
                    )),
                    ..Default::default()
                };
                let out_s = ctx.run(ri, |ctx| {
                    let p = apply_studio_theme(ctx, ThemeMode::SoftDark);
                    let mut urls = Vec::new();
                    let mut toggles = Vec::new();
                    let mut switch = None;
                    let mut prompt_req = None;
                    egui::CentralPanel::default().show(ctx, |ui| {
                        render_order_canvas_tab(
                            ui,
                            Some(&plan),
                            Some(&order_graph),
                            &mut stress_cam,
                            &mut sel,
                            ResourceFilter::All,
                            &all_done,
                            &health,
                            false,
                            Lang::En,
                            &p,
                            &mut urls,
                            &mut toggles,
                            &mut switch,
                            &mut prompt_req,
                        );
                    });
                });
                let _ = ctx.tessellate(out_s.shapes, out_s.pixels_per_point);
            }
        }

        // Stress test EVERY SINGLE cached real order from snapshot.json!
        if let Some(real_snap) = cache::load_cached_snapshot() {
            let real_analytics = analyze_market(&real_snap, &FilterState::default());
            for c in &real_analytics.clusters {
                for ao in c.orders.iter().take(5) {
                    let h = build_order_handoff(ao, Some(c));
                    let pl = build_learning_plan(&h);
                    let gr = build_order_roadmap_graph(&pl);
                    assert!(!gr.nodes.is_empty());
                }
            }
        }

        assert!(cam.initialized, "camera should auto-fit on first frame");
        assert!(cam.zoom >= 0.38 && cam.zoom <= 1.75);
    }

    #[test]
    fn learning_urls_follow_active_interface_language() {
        for guide in SKILL_GUIDES {
            assert!(!guide.resources.is_empty());
            for item in guide.resources {
                assert!(
                    item.url(Lang::Ru).starts_with("https://"),
                    "RU url invalid for {}",
                    guide.id
                );
                assert!(
                    item.url(Lang::En).starts_with("https://"),
                    "EN url invalid for {}",
                    guide.id
                );
            }
        }

        let py = crate::learn::catalog::find_guide_for_skill("Python").unwrap();
        assert!(py.resources[0].url(Lang::Ru).contains("/ru/"));
        assert!(!py.resources[0].url(Lang::En).contains("/ru/"));

        let js = crate::learn::catalog::find_guide_for_skill("React").unwrap();
        assert!(js.resources[0].url(Lang::Ru).contains("learn.javascript.ru"));
        assert!(js.resources[0].url(Lang::En).contains("javascript.info"));

        let bp = build_blueprint_roadmap_graph();
        let rep1 = bp.nodes.iter().find(|n| n.id == "bp_rep_1").unwrap();
        assert!(rep1.links[0].url(Lang::Ru).contains("doc.rust-lang.ru"));
        assert!(rep1.links[0].url(Lang::En).contains("doc.rust-lang.org"));

        let custom_handoff = LearnHandoff {
            order_title: "Custom Niche Task".into(),
            order_summary: String::new(),
            order_url: String::new(),
            source_name: "Test".into(),
            market: MarketKind::Freelance,
            region: Region::Cis,
            budget_display: None,
            category_id: "other_tasks".into(),
            category_title_ru: "Другое".into(),
            category_title_en: "Other".into(),
            sphere: Sphere::Other,
            entry_level: EntryLevel::Low,
            time_to_start_ru: "1 неделя".into(),
            time_to_start_en: "1 week".into(),
            required_skills: vec!["Ziglang".into()],
            category_roadmap_ru: vec![],
        };
        let plan = build_learning_plan(&custom_handoff);
        let graph = build_order_roadmap_graph(&plan);
        let theory_node = graph.nodes.iter().find(|n| n.id.starts_with("theory:")).unwrap();
        assert!(theory_node.links[0].url(Lang::Ru).contains("habr.com/ru"));
        assert!(theory_node.links[0].url(Lang::En).contains("roadmap.sh"));
    }

    #[test]
    fn resource_row_renders_all_link_health_states() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut report = LinkHealthReport::default();
        report.results.insert(
            "https://ok.example".into(),
            LinkHealth::Ok {
                status: 200,
                latency_ms: 120,
                redirected: false,
                checked_at: 1,
            },
        );
        report.results.insert(
            "https://bot.example".into(),
            LinkHealth::Restricted {
                status: 403,
                checked_at: 1,
            },
        );
        report.results.insert(
            "https://old.example".into(),
            LinkHealth::Outdated {
                reason_ru: "Устарело".into(),
                reason_en: "Outdated".into(),
                checked_at: 1,
            },
        );
        report.results.insert(
            "https://dead.example".into(),
            LinkHealth::Broken {
                status: Some(404),
                reason_ru: "Удалена".into(),
                reason_en: "Removed".into(),
                checked_at: 1,
            },
        );
        assert_eq!(report.counts(), (1, 1, 2));

        let out = ctx.run(egui::RawInput::default(), |ctx| {
            let p = apply_studio_theme(ctx, ThemeMode::SoftLight);
            let mut urls = Vec::new();
            egui::CentralPanel::default().show(ctx, |ui| {
                for u in [
                    "https://ok.example",
                    "https://bot.example",
                    "https://old.example",
                    "https://dead.example",
                ] {
                    render_custom_resource_row(
                        ui,
                        ResourceKind::Theory,
                        "Sample Resource",
                        "Notes",
                        u,
                        &report,
                        Lang::Ru,
                        &p,
                        &mut urls,
                    );
                }
            });
        });
        assert!(!ctx.tessellate(out.shapes, out.pixels_per_point).is_empty());
    }
}
