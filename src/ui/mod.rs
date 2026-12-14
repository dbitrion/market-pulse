pub mod theme;
pub mod views;

use crate::analytics::analyze_market;
use crate::cache;
use crate::export;
use crate::i18n::Lang;
use crate::learn::{spawn_companion_learn, spawn_prompt_studio};
use crate::models::{FilterState, MarketAnalytics, MarketSnapshot};
use crate::sources::fetch_all_sources;
use crate::ui::theme::{apply_theme, install_fonts, ThemeMode};
use crate::ui::views::{
    render_all_orders_view, render_categories_accordion_view, render_filter_bar, render_header,
    render_insight_strip, render_most_profitable_view, render_sources_view, render_spheres_view,
    render_tab_bar, ActiveTab, ProfitFilterMode, UiAction,
};
use egui::{Key, Margin, Modifiers};
use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

pub struct MarketPulseApp {
    runtime: tokio::runtime::Runtime,
    snapshot: MarketSnapshot,
    filters: FilterState,
    analytics: MarketAnalytics,
    active_tab: ActiveTab,
    profit_mode: ProfitFilterMode,
    selected_cluster: Option<String>,
    expanded_categories: HashSet<String>,
    show_guide: bool,
    lang: Lang,
    theme_mode: ThemeMode,
    applied_theme: Option<ThemeMode>,
    cached_palette: crate::ui::theme::Palette,
    is_loading: bool,
    focus_search: bool,
    status_toast: Option<(String, Instant)>,
    tx: Sender<MarketSnapshot>,
    rx: Receiver<MarketSnapshot>,
}

impl MarketPulseApp {
    pub fn new(cc: &eframe::CreationContext<'_>, offline_only: bool, lang: Lang) -> Self {
        install_fonts(&cc.egui_ctx);
        let cached_palette = apply_theme(&cc.egui_ctx, ThemeMode::SoftLight);

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(4)
            .build()
            .expect("failed to start tokio runtime");

        let snapshot =
            cache::load_cached_snapshot().unwrap_or_else(cache::offline_baseline_snapshot);
        let filters = FilterState::default();
        let analytics = analyze_market(&snapshot, &filters);
        let selected_cluster = analytics.clusters.first().map(|c| c.archetype_id.clone());

        let expanded_categories: HashSet<String> = analytics
            .clusters
            .iter()
            .take(2)
            .map(|c| c.archetype_id.clone())
            .collect();

        let (tx, rx) = mpsc::channel();

        let mut app = Self {
            runtime,
            snapshot,
            filters,
            analytics,
            active_tab: ActiveTab::Categories,
            profit_mode: ProfitFilterMode::AllTop,
            selected_cluster,
            expanded_categories,
            show_guide: true,
            lang,
            theme_mode: ThemeMode::SoftLight,
            applied_theme: Some(ThemeMode::SoftLight),
            cached_palette,
            is_loading: false,
            focus_search: false,
            status_toast: None,
            tx,
            rx,
        };

        let stale = crate::sources::now_ts() - app.snapshot.fetched_at_ts > 900;
        if !offline_only && (app.snapshot.is_offline_baseline || stale) {
            app.trigger_refresh(cc.egui_ctx.clone());
        }

        app
    }

    fn trigger_refresh(&mut self, ctx: egui::Context) {
        if self.is_loading {
            return;
        }
        self.is_loading = true;
        let tx = self.tx.clone();
        self.runtime.spawn(async move {
            let fresh = fetch_all_sources().await;
            let _ = tx.send(fresh);
            ctx.request_repaint();
        });
    }

    fn recompute(&mut self, auto_expand_narrow: bool) {
        self.analytics = analyze_market(&self.snapshot, &self.filters);
        if auto_expand_narrow
            && (self.filters.sphere.is_some() || !self.filters.query.trim().is_empty())
            && self.analytics.clusters.len() <= 5
        {
            for c in &self.analytics.clusters {
                self.expanded_categories.insert(c.archetype_id.clone());
            }
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }
}

impl eframe::App for MarketPulseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(fresh) = self.rx.try_recv() {
            self.is_loading = false;
            if !fresh.orders.is_empty() {
                let count = fresh.orders.len();
                let ok_cnt = fresh.sources.iter().filter(|s| s.ok).count();
                let _ = cache::save_cached_snapshot(&fresh);
                self.snapshot = fresh;
                self.recompute(false);
                if self.expanded_categories.is_empty() {
                    for c in self.analytics.clusters.iter().take(2) {
                        self.expanded_categories.insert(c.archetype_id.clone());
                    }
                }
                self.set_toast(format!(
                    "{}: {count} ({ok_cnt} {})",
                    self.lang.pick("Обновлено", "Updated"),
                    self.lang.pick("площадок", "sources")
                ));
            } else {
                self.snapshot.sources = fresh.sources;
                self.set_toast(self.lang.pick(
                    "Нет ответа от сети — показан сохранённый срез",
                    "Network unreachable — showing cached snapshot",
                ));
            }
        }

        if let Some((_, at)) = &self.status_toast {
            if at.elapsed() > Duration::from_secs(5) {
                self.status_toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
        }

        let mut want_refresh = false;
        ctx.input(|i| {
            if i.modifiers.matches_logically(Modifiers::CTRL) && i.key_pressed(Key::R) {
                want_refresh = true;
            }
            if i.modifiers.matches_logically(Modifiers::CTRL) && i.key_pressed(Key::F) {
                self.focus_search = true;
            }
            if i.key_pressed(Key::Escape) && !self.filters.query.is_empty() {
                self.filters.query.clear();
                self.recompute(false);
            }
        });
        if want_refresh {
            self.trigger_refresh(ctx.clone());
        }

        if self.applied_theme != Some(self.theme_mode) {
            self.cached_palette = apply_theme(ctx, self.theme_mode);
            self.applied_theme = Some(self.theme_mode);
        }
        let palette = self.cached_palette;
        let mut actions: Vec<UiAction> = Vec::new();
        let toast_str = self.status_toast.as_ref().map(|(s, _)| s.clone());

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(palette.bg_canvas)
                    .inner_margin(Margin::symmetric(20, 16)),
            )
            .show(ctx, |ui| {
                render_header(
                    ui,
                    &self.snapshot,
                    self.is_loading,
                    toast_str.as_deref(),
                    self.lang,
                    self.theme_mode,
                    &palette,
                    &mut actions,
                );

                ui.add_space(10.0);

                if render_filter_bar(
                    ui,
                    &mut self.filters,
                    &mut self.focus_search,
                    self.lang,
                    self.theme_mode,
                    &palette,
                ) {
                    self.recompute(true);
                }

                ui.add_space(10.0);

                render_insight_strip(
                    ui,
                    &self.analytics,
                    self.lang,
                    self.theme_mode,
                    &palette,
                    &mut actions,
                );

                ui.add_space(10.0);

                render_tab_bar(
                    ui,
                    &mut self.active_tab,
                    &self.analytics,
                    &self.snapshot,
                    self.show_guide,
                    self.lang,
                    &palette,
                    &mut actions,
                );

                ui.add_space(10.0);

                match self.active_tab {
                    ActiveTab::Categories => render_categories_accordion_view(
                        ui,
                        &self.analytics,
                        &self.expanded_categories,
                        &mut self.selected_cluster,
                        self.show_guide,
                        self.lang,
                        self.theme_mode,
                        &palette,
                        &mut actions,
                    ),
                    ActiveTab::MostProfitable => render_most_profitable_view(
                        ui,
                        &self.analytics,
                        &mut self.profit_mode,
                        self.lang,
                        self.theme_mode,
                        &palette,
                        &mut actions,
                    ),
                    ActiveTab::Spheres => render_spheres_view(
                        ui,
                        &self.analytics,
                        self.lang,
                        self.theme_mode,
                        &palette,
                        &mut actions,
                    ),
                    ActiveTab::AllOrders => render_all_orders_view(
                        ui,
                        &self.analytics,
                        self.lang,
                        self.theme_mode,
                        &palette,
                        &mut actions,
                    ),
                    ActiveTab::Sources => render_sources_view(
                        ui,
                        &self.snapshot,
                        &self.filters,
                        self.lang,
                        &palette,
                        &mut actions,
                    ),
                }
            });

        for action in actions {
            match action {
                UiAction::Refresh => self.trigger_refresh(ctx.clone()),
                UiAction::ToggleTheme => {
                    self.theme_mode = match self.theme_mode {
                        ThemeMode::SoftLight => ThemeMode::SoftDark,
                        ThemeMode::SoftDark => ThemeMode::SoftLight,
                    };
                }
                UiAction::ToggleLang => {
                    self.lang = self.lang.toggle();
                }
                UiAction::ExportMarkdown => {
                    match export::save_default_markdown(&self.analytics, &self.snapshot) {
                        Ok(path) => self.set_toast(format!(
                            "{}: {}",
                            self.lang.pick("Отчёт сохранён", "Report saved"),
                            path.display()
                        )),
                        Err(e) => self.set_toast(format!(
                            "{}: {e}",
                            self.lang.pick("Ошибка экспорта", "Export error")
                        )),
                    }
                }
                UiAction::OpenUrl(url) => {
                    crate::learn::open_url_async(url);
                }
                UiAction::ToggleSource(id) => {
                    if !self.filters.disabled_sources.remove(&id) {
                        self.filters.disabled_sources.insert(id);
                    }
                    self.recompute(false);
                }
                UiAction::FocusSkill(skill) => {
                    let clean = skill.split('/').next().unwrap_or(&skill).trim().to_string();
                    self.filters.query = clean;
                    self.active_tab = ActiveTab::Categories;
                    self.recompute(true);
                }
                UiAction::SelectSphereAndOpenCategories(sphere) => {
                    self.filters.sphere = Some(sphere);
                    self.active_tab = ActiveTab::Categories;
                    self.recompute(true);
                }
                UiAction::ToggleCategory(id) => {
                    if !self.expanded_categories.remove(&id) {
                        self.expanded_categories.insert(id);
                    }
                }
                UiAction::ExpandAllCategories => {
                    for c in &self.analytics.clusters {
                        self.expanded_categories.insert(c.archetype_id.clone());
                    }
                }
                UiAction::CollapseAllCategories => {
                    self.expanded_categories.clear();
                }
                UiAction::ToggleGuidePanel => {
                    self.show_guide = !self.show_guide;
                }
                UiAction::OpenCategory(id) => {
                    self.active_tab = ActiveTab::Categories;
                    self.selected_cluster = Some(id.clone());
                    self.expanded_categories.insert(id);
                }
                UiAction::LearnOrder(handoff) => {
                    match spawn_companion_learn(Some(&handoff), "order", self.lang, self.theme_mode)
                    {
                        Ok(()) => self.set_toast(self.lang.pick(
                            "Открыто окно «Пульс Знаний»",
                            "Launched Pulse Learn window",
                        )),
                        Err(e) => self.set_toast(e.to_string()),
                    }
                }
                UiAction::OpenCodeBlueprint => {
                    match spawn_companion_learn(None, "blueprint", self.lang, self.theme_mode) {
                        Ok(()) => self.set_toast(self.lang.pick(
                            "Открыта документация «Как сделан код»",
                            "Opened How It's Built blueprint",
                        )),
                        Err(e) => self.set_toast(e.to_string()),
                    }
                }
                UiAction::OpenPromptStudio(ctx_opt) => {
                    match spawn_prompt_studio(ctx_opt.as_ref(), self.lang, self.theme_mode) {
                        Ok(()) => self.set_toast(self.lang.pick(
                            "Открыто окно «Генератор промпта для ИИ»",
                            "Launched AI Prompt Studio window",
                        )),
                        Err(e) => self.set_toast(e.to_string()),
                    }
                }
            }
        }
    }
}

pub fn run_gui(offline_only: bool, lang: Lang) -> eframe::Result<()> {
    let title = match lang {
        Lang::Ru => "Пульс Рынка — Востребованные заказы фриланса и рынка труда",
        Lang::En => "Market Pulse — Live Freelance & Job Market Demand",
    };
    let options = eframe::NativeOptions {
        vsync: false,
        viewport: egui::ViewportBuilder::default()
            .with_app_id("market-pulse")
            .with_title(title)
            .with_inner_size([1280.0, 840.0])
            .with_min_inner_size([880.0, 580.0]),
        ..Default::default()
    };

    eframe::run_native(
        "market-pulse",
        options,
        Box::new(move |cc| Ok(Box::new(MarketPulseApp::new(cc, offline_only, lang)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learn::analyzer::build_learning_plan;
    use crate::learn::ui::{apply_studio_theme, LearnTab};
    use crate::models::Sphere;
    use crate::ui::views::build_order_handoff;

    #[test]
    fn layout_keeps_insight_strip_compact_and_leaves_space_for_categories() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let snap = cache::offline_baseline_snapshot();
        let mut filters = FilterState {
            sphere: Some(Sphere::BotsAi),
            ..Default::default()
        };
        let analytics = analyze_market(&snap, &filters);
        let expanded: HashSet<String> = analytics
            .clusters
            .iter()
            .map(|c| c.archetype_id.clone())
            .collect();
        let mut selected = analytics.clusters.first().map(|c| c.archetype_id.clone());
        let mut tab = ActiveTab::Categories;
        let mut focus = false;

        let mut insight_rect = egui::Rect::NOTHING;
        let mut content_avail_h = 0.0_f32;

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 840.0),
            )),
            ..Default::default()
        };

        let _ = ctx.run(raw_input, |ctx| {
            let p = apply_theme(ctx, ThemeMode::SoftLight);
            let mut actions = Vec::new();
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(p.bg_canvas)
                        .inner_margin(Margin::symmetric(20, 16)),
                )
                .show(ctx, |ui| {
                    render_header(
                        ui,
                        &snap,
                        false,
                        None,
                        Lang::En,
                        ThemeMode::SoftLight,
                        &p,
                        &mut actions,
                    );
                    ui.add_space(10.0);
                    render_filter_bar(
                        ui,
                        &mut filters,
                        &mut focus,
                        Lang::En,
                        ThemeMode::SoftLight,
                        &p,
                    );
                    ui.add_space(10.0);
                    let r = ui.scope(|ui| {
                        render_insight_strip(
                            ui,
                            &analytics,
                            Lang::En,
                            ThemeMode::SoftLight,
                            &p,
                            &mut actions,
                        );
                    });
                    insight_rect = r.response.rect;
                    ui.add_space(10.0);
                    render_tab_bar(
                        ui,
                        &mut tab,
                        &analytics,
                        &snap,
                        true,
                        Lang::En,
                        &p,
                        &mut actions,
                    );
                    ui.add_space(10.0);
                    content_avail_h = ui.available_height();
                    render_categories_accordion_view(
                        ui,
                        &analytics,
                        &expanded,
                        &mut selected,
                        true,
                        Lang::En,
                        ThemeMode::SoftLight,
                        &p,
                        &mut actions,
                    );
                });
        });

        assert!(insight_rect.width() <= 1250.0);
        assert!(insight_rect.height() <= 165.0);
        assert!(content_avail_h >= 450.0);
    }

    #[test]
    fn handoff_generates_complete_learning_plan_with_theory_and_practice() {
        let snap = cache::offline_baseline_snapshot();
        let analytics = analyze_market(&snap, &FilterState::default());
        let first_cluster = analytics.clusters.first().expect("cluster exists");
        let first_order = first_cluster.orders.first().expect("order exists");

        let handoff = build_order_handoff(first_order, Some(first_cluster));
        let plan = build_learning_plan(&handoff);
        assert!(!plan.skills.is_empty(), "plan must contain matched skills");
        assert!(plan.steps.len() >= 4, "plan must have 4+ study phases");

        // Verify companion studio theme & tab labels in both RU and EN
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let p = apply_studio_theme(&ctx, ThemeMode::SoftLight);
        assert_ne!(p.accent, apply_theme(&ctx, ThemeMode::SoftLight).accent);
        assert_ne!(LearnTab::Blueprint.label(Lang::Ru), LearnTab::Blueprint.label(Lang::En));
    }

    #[test]
    fn most_profitable_tab_renders_cleanly_in_all_modes() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let snap = cache::offline_baseline_snapshot();
        let analytics = analyze_market(&snap, &FilterState::default());

        for mut pm in ProfitFilterMode::ALL {
            for (lang, theme) in [
                (Lang::Ru, ThemeMode::SoftLight),
                (Lang::En, ThemeMode::SoftDark),
            ] {
                let raw_input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280.0, 840.0),
                    )),
                    ..Default::default()
                };
                let out = ctx.run(raw_input, |ctx| {
                    let p = apply_theme(ctx, theme);
                    let mut actions = Vec::new();
                    egui::CentralPanel::default().show(ctx, |ui| {
                        render_most_profitable_view(
                            ui,
                            &analytics,
                            &mut pm,
                            lang,
                            theme,
                            &p,
                            &mut actions,
                        );
                    });
                });
                let meshes = ctx.tessellate(out.shapes, out.pixels_per_point);
                assert!(!meshes.is_empty());
            }
        }
    }
}
