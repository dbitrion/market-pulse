use crate::i18n::Lang;
use crate::learn::prompt_studio::PromptContext;
use crate::models::{
    format_thousands, AnalyzedOrder, ClusterReport, EntryLevel, FilterState, LearnHandoff,
    MarketAnalytics, MarketKind, MarketSnapshot, ProfitableCluster, ProfitableOrder, Region,
    SortMode, Sphere,
};
use crate::sources::now_ts;
use crate::taxonomy::{archetype_en, archetype_subtitle, archetype_time, archetype_title};
use crate::ui::theme::{
    badge, card_frame, chevron, clickable_pill, font_bold, font_semibold,
    paint_card_highlight_border, soft_button, soft_metric_box, soft_progress_bar, status_dot,
    subtle_divider, surface_frame, Palette, ThemeMode,
};
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Categories,
    MostProfitable,
    Spheres,
    AllOrders,
    Sources,
}

impl ActiveTab {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (ActiveTab::Categories, Lang::Ru) => "Заявки по категориям",
            (ActiveTab::Categories, Lang::En) => "Orders by Category",
            (ActiveTab::MostProfitable, Lang::Ru) => "Самое прибыльное дело",
            (ActiveTab::MostProfitable, Lang::En) => "Most Profitable",
            (ActiveTab::Spheres, Lang::Ru) => "Сферы развития",
            (ActiveTab::Spheres, Lang::En) => "Career Spheres",
            (ActiveTab::AllOrders, Lang::Ru) => "Лента всех заявок",
            (ActiveTab::AllOrders, Lang::En) => "All Orders Feed",
            (ActiveTab::Sources, Lang::Ru) => "Источники",
            (ActiveTab::Sources, Lang::En) => "Sources",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfitFilterMode {
    AllTop,
    FreelanceProjects,
    MonthlySalaries,
    FastRoi,
}

impl ProfitFilterMode {
    pub const ALL: [ProfitFilterMode; 4] = [
        ProfitFilterMode::AllTop,
        ProfitFilterMode::FreelanceProjects,
        ProfitFilterMode::MonthlySalaries,
        ProfitFilterMode::FastRoi,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (ProfitFilterMode::AllTop, Lang::Ru) => "Все прибыльные",
            (ProfitFilterMode::AllTop, Lang::En) => "All top-paying",
            (ProfitFilterMode::FreelanceProjects, Lang::Ru) => "Фриланс (за заказ)",
            (ProfitFilterMode::FreelanceProjects, Lang::En) => "Freelance (per project)",
            (ProfitFilterMode::MonthlySalaries, Lang::Ru) => "Вакансии (₽/мес)",
            (ProfitFilterMode::MonthlySalaries, Lang::En) => "Jobs (monthly)",
            (ProfitFilterMode::FastRoi, Lang::Ru) => "Быстрый старт + деньги (ROI)",
            (ProfitFilterMode::FastRoi, Lang::En) => "Fast ramp-up + pay (ROI)",
        }
    }
}

pub enum UiAction {
    Refresh,
    ToggleTheme,
    ToggleLang,
    ExportMarkdown,
    OpenUrl(String),
    ToggleSource(String),
    FocusSkill(String),
    SelectSphereAndOpenCategories(Sphere),
    ToggleCategory(String),
    ExpandAllCategories,
    CollapseAllCategories,
    ToggleGuidePanel,
    OpenCategory(String),
    LearnOrder(LearnHandoff),
    OpenCodeBlueprint,
    OpenPromptStudio(Option<PromptContext>),
}

fn prompt_pill_colors(mode: ThemeMode) -> (Color32, Color32) {
    match mode {
        ThemeMode::SoftLight => (
            Color32::from_rgb(104, 74, 152),
            Color32::from_rgb(236, 229, 248),
        ),
        ThemeMode::SoftDark => (
            Color32::from_rgb(186, 162, 232),
            Color32::from_rgb(52, 42, 74),
        ),
    }
}

pub fn format_relative_time(ts: i64, lang: Lang) -> String {
    let diff = (now_ts() - ts).max(0);
    if diff < 60 {
        lang.pick("только что", "just now").to_string()
    } else if diff < 3600 {
        format!("{} {}", diff / 60, lang.pick("мин назад", "m ago"))
    } else if diff < 86_400 {
        format!("{} {}", diff / 3600, lang.pick("ч назад", "h ago"))
    } else {
        format!("{} {}", diff / 86_400, lang.pick("дн назад", "d ago"))
    }
}

pub fn format_cluster_budget(c: &ClusterReport, lang: Lang) -> (String, String) {
    match (c.median_project_rub, c.median_salary_rub) {
        (Some(proj), Some(sal)) => (
            format!("~{} ₽", format_thousands(proj)),
            format!(
                "{} ~{} ₽/{}",
                lang.pick("штат", "job"),
                format_thousands(sal),
                lang.pick("мес", "mo")
            ),
        ),
        (Some(proj), None) => (
            format!("~{} ₽", format_thousands(proj)),
            lang.pick("медиана за заказ", "median per project").to_string(),
        ),
        (None, Some(sal)) => (
            format!("~{} ₽/{}", format_thousands(sal), lang.pick("мес", "mo")),
            lang.pick("медиана вакансий", "median monthly salary").to_string(),
        ),
        (None, None) => (
            lang.pick("По договорённости", "Negotiable").to_string(),
            lang.pick("бюджет не указан", "budget unlisted").to_string(),
        ),
    }
}

pub fn build_order_handoff(analyzed: &AnalyzedOrder, cluster: Option<&ClusterReport>) -> LearnHandoff {
    let (title_en, _, time_en) = archetype_en(&analyzed.category_id);
    LearnHandoff {
        order_title: analyzed.order.title.clone(),
        order_summary: analyzed.order.summary.clone(),
        order_url: analyzed.order.url.clone(),
        source_name: analyzed.order.source_name.clone(),
        market: analyzed.order.market,
        region: analyzed.order.region,
        budget_display: analyzed.order.budget.as_ref().map(|b| b.format_compact_rub()),
        category_id: analyzed.category_id.clone(),
        category_title_ru: analyzed.category_title.clone(),
        category_title_en: title_en.to_string(),
        sphere: analyzed.sphere,
        entry_level: cluster
            .map(|c| c.entry_level)
            .unwrap_or(crate::models::EntryLevel::Medium),
        time_to_start_ru: cluster
            .map(|c| c.time_to_start.clone())
            .unwrap_or_else(|| "1–3 месяца".to_string()),
        time_to_start_en: time_en.to_string(),
        required_skills: analyzed.required_skills.clone(),
        category_roadmap_ru: cluster.map(|c| c.roadmap.clone()).unwrap_or_default(),
    }
}

pub fn build_cluster_handoff(cluster: &ClusterReport) -> LearnHandoff {
    let (title_en, _, time_en) = archetype_en(&cluster.archetype_id);
    let mut skills: Vec<String> = cluster.top_skills.iter().map(|(s, _)| s.clone()).collect();
    if skills.is_empty() {
        skills = cluster.default_skills.clone();
    }
    LearnHandoff {
        order_title: cluster.title.clone(),
        order_summary: cluster.subtitle.clone(),
        order_url: String::new(),
        source_name: format!("{} ({} заявок)", cluster.sphere.label_ru(), cluster.count),
        market: if cluster.freelance_count >= cluster.job_count {
            MarketKind::Freelance
        } else {
            MarketKind::Job
        },
        region: Region::Global,
        budget_display: cluster
            .median_project_rub
            .map(|v| format!("~{} ₽", format_thousands(v)))
            .or_else(|| cluster.median_salary_rub.map(|v| format!("~{} ₽/мес", format_thousands(v)))),
        category_id: cluster.archetype_id.clone(),
        category_title_ru: cluster.title.clone(),
        category_title_en: title_en.to_string(),
        sphere: cluster.sphere,
        entry_level: cluster.entry_level,
        time_to_start_ru: cluster.time_to_start.clone(),
        time_to_start_en: time_en.to_string(),
        required_skills: skills,
        category_roadmap_ru: cluster.roadmap.clone(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_header(
    ui: &mut Ui,
    snapshot: &MarketSnapshot,
    is_loading: bool,
    status_toast: Option<&str>,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal(|ui| {
        let dot_color = if is_loading {
            p.warn
        } else if snapshot.is_offline_baseline {
            p.cool
        } else {
            p.ok
        };
        status_dot(ui, dot_color, 5.0);
        ui.add_space(2.0);
        ui.label(
            RichText::new(lang.pick("Пульс Рынка", "Market Pulse"))
                .font(font_bold(20.0))
                .color(p.text_primary),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(lang.pick(
                "актуальные заявки фриланса и рынка труда",
                "live freelance & job market demand radar",
            ))
            .size(12.8)
            .color(p.text_muted),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let theme_lbl = match (mode, lang) {
                (ThemeMode::SoftLight, Lang::Ru) => "Тёмная",
                (ThemeMode::SoftLight, Lang::En) => "Dark",
                (ThemeMode::SoftDark, Lang::Ru) => "Светлая",
                (ThemeMode::SoftDark, Lang::En) => "Light",
            };
            if soft_button(ui, theme_lbl, false, p).clicked() {
                actions.push(UiAction::ToggleTheme);
            }

            let lang_lbl = match lang {
                Lang::Ru => "RU · EN",
                Lang::En => "EN · RU",
            };
            if clickable_pill(ui, lang_lbl, true, p.cool, p.cool_soft, p)
                .on_hover_text(lang.pick("Switch to English", "Переключить на русский"))
                .clicked()
            {
                actions.push(UiAction::ToggleLang);
            }

            if soft_button(ui, lang.pick("Экспорт .md", "Export .md"), false, p)
                .on_hover_text(lang.pick(
                    "Сохранить аналитический отчёт в Markdown",
                    "Export demand report to Markdown",
                ))
                .clicked()
            {
                actions.push(UiAction::ExportMarkdown);
            }

            // Dedicated button for separate AI Learning Prompt Studio window
            let (pr_fg, pr_bg) = prompt_pill_colors(mode);
            if clickable_pill(
                ui,
                lang.pick("Промпт ИИ ↗", "AI Prompt ↗"),
                true,
                pr_fg,
                pr_bg,
                p,
            )
            .on_hover_text(lang.pick(
                "Открыть отдельное окно генератора промпта для обучения с ИИ",
                "Open dedicated AI Learning Prompt Studio window",
            ))
            .clicked()
            {
                actions.push(UiAction::OpenPromptStudio(None));
            }

            // Dedicated button for "How Market Pulse Was Built" companion blueprint window
            if clickable_pill(
                ui,
                lang.pick("Как сделан код ↗", "How It's Built ↗"),
                true,
                p.cool,
                p.cool_soft,
                p,
            )
            .on_hover_text(lang.pick(
                "Открыть дочернее окно с архитектурой «Пульса Рынка» и планом, как повторить/превзойти код",
                "Open companion window with Market Pulse architecture & guide to replicate/surpass the code",
            ))
            .clicked()
            {
                actions.push(UiAction::OpenCodeBlueprint);
            }

            let refresh_label = if is_loading {
                lang.pick("Обновляем…", "Refreshing…")
            } else {
                lang.pick("Обновить", "Refresh")
            };
            ui.add_enabled_ui(!is_loading, |ui| {
                if soft_button(ui, refresh_label, true, p)
                    .on_hover_text(lang.pick(
                        "Собрать свежие заявки со всех площадок (Ctrl+R)",
                        "Fetch live postings from all sources (Ctrl+R)",
                    ))
                    .clicked()
                {
                    actions.push(UiAction::Refresh);
                }
            });

            ui.add_space(6.0);
            if let Some(toast) = status_toast {
                badge(ui, toast, p.accent, p.accent_soft);
            } else if is_loading {
                badge(
                    ui,
                    lang.pick("Сбор данных…", "Fetching live data…"),
                    p.warn,
                    p.warn_soft,
                );
            } else if snapshot.is_offline_baseline {
                badge(
                    ui,
                    lang.pick("Базовый срез · офлайн", "Offline baseline"),
                    p.cool,
                    p.cool_soft,
                );
            } else {
                let ok_sources = snapshot.sources.iter().filter(|s| s.ok).count();
                let info = format!(
                    "{} {} · {}",
                    ok_sources,
                    lang.pick("площадок", "sources"),
                    format_relative_time(snapshot.fetched_at_ts, lang)
                );
                badge(ui, &info, p.ok, p.ok_soft);
            }
        });
    });
}

pub fn render_filter_bar(
    ui: &mut Ui,
    filters: &mut FilterState,
    focus_search: &mut bool,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
) -> bool {
    let mut changed = false;

    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(p.bg_input)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(99))
            .inner_margin(Margin::symmetric(12, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let resp = ui.add_sized(
                        Vec2::new(235.0, 22.0),
                        egui::TextEdit::singleline(&mut filters.query)
                            .hint_text(lang.pick(
                                "Поиск: превью, SQL, Python, Figma…",
                                "Search: thumbnail, SQL, Python, Figma…",
                            ))
                            .frame(false),
                    );
                    if *focus_search {
                        resp.request_focus();
                        *focus_search = false;
                    }
                    if resp.changed() {
                        changed = true;
                    }
                    if !filters.query.is_empty()
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new("×").size(14.0).color(p.text_muted),
                                )
                                .frame(false),
                            )
                            .clicked()
                    {
                        filters.query.clear();
                        changed = true;
                    }
                });
            });

        ui.add_space(4.0);

        for (opt, label) in [
            (None, lang.pick("Всё", "All")),
            (Some(MarketKind::Freelance), MarketKind::Freelance.plural(lang)),
            (Some(MarketKind::Job), MarketKind::Job.plural(lang)),
        ] {
            if clickable_pill(ui, label, filters.market == opt, p.accent, p.accent_soft, p)
                .clicked()
            {
                filters.market = opt;
                changed = true;
            }
        }

        ui.add_space(4.0);

        for (opt, label) in [
            (None, lang.pick("Везде", "Anywhere")),
            (Some(Region::Cis), Region::Cis.label(lang)),
            (Some(Region::Global), Region::Global.label(lang)),
        ] {
            if clickable_pill(ui, label, filters.region == opt, p.cool, p.cool_soft, p).clicked() {
                filters.region = opt;
                changed = true;
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            egui::ComboBox::from_id_salt("sort_mode_combo")
                .selected_text(
                    RichText::new(format!(
                        "{}: {}",
                        lang.pick("Сортировка", "Sort"),
                        filters.sort.label(lang)
                    ))
                    .font(font_semibold(12.0))
                    .color(p.text_primary),
                )
                .width(190.0)
                .show_ui(ui, |ui| {
                    for sm in SortMode::ALL {
                        if ui
                            .selectable_value(&mut filters.sort, sm, sm.label(lang))
                            .clicked()
                        {
                            changed = true;
                        }
                    }
                });
        });
    });

    ui.add_space(4.0);

    ui.horizontal_wrapped(|ui| {
        if clickable_pill(
            ui,
            lang.pick("Все сферы", "All Spheres"),
            filters.sphere.is_none(),
            p.accent,
            p.accent_soft,
            p,
        )
        .clicked()
        {
            filters.sphere = None;
            changed = true;
        }
        for sp in Sphere::ALL {
            let (fg, bg) = p.sphere_colors(sp, mode);
            if clickable_pill(ui, sp.short(lang), filters.sphere == Some(sp), fg, bg, p).clicked() {
                filters.sphere = if filters.sphere == Some(sp) {
                    None
                } else {
                    Some(sp)
                };
                changed = true;
            }
        }
    });

    changed
}

pub fn render_insight_strip(
    ui: &mut Ui,
    analytics: &MarketAnalytics,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    ui.columns(3, |cols| {
        surface_frame(p, Margin::symmetric(14, 11)).show(&mut cols[0], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(78.0);
            ui.label(
                RichText::new(lang.pick("Топ-категория прямо сейчас", "Top category right now"))
                    .size(11.5)
                    .color(p.text_muted),
            );
            ui.add_space(4.0);
            if let Some(top) = analytics.clusters.first() {
                let top_title = archetype_title(&top.archetype_id, &top.title, lang);
                ui.add(
                    egui::Label::new(
                        RichText::new(top_title)
                            .font(font_bold(13.5))
                            .color(p.text_primary),
                    )
                    .truncate(),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    badge(
                        ui,
                        &format!(
                            "{} {} · {:.1}%",
                            top.count,
                            lang.pick("заявок", "orders"),
                            top.share_pct
                        ),
                        p.accent,
                        p.accent_soft,
                    );
                    let (ec_fg, ec_bg) = p.entry_colors(top.entry_level);
                    badge(ui, top.entry_level.short(lang), ec_fg, ec_bg);
                });
            } else {
                ui.label(
                    RichText::new(lang.pick("Нет совпадений", "No matches"))
                        .size(12.5)
                        .color(p.text_secondary),
                );
            }
        });

        surface_frame(p, Margin::symmetric(14, 11)).show(&mut cols[1], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(78.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(lang.pick("Лидирующая сфера", "Leading sphere"))
                        .size(11.5)
                        .color(p.text_muted),
                );
                if let Some(sp) = analytics.spheres.first() {
                    let (s_fg, s_bg) = p.sphere_colors(sp.sphere, mode);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        badge(ui, &format!("{:.0}%", sp.share_pct), s_fg, s_bg);
                    });
                }
            });
            ui.add_space(4.0);
            if let Some(sp) = analytics.spheres.first() {
                let (s_fg, _) = p.sphere_colors(sp.sphere, mode);
                ui.label(
                    RichText::new(sp.sphere.label(lang))
                        .font(font_bold(14.0))
                        .color(p.text_primary),
                );
                ui.add_space(5.0);
                soft_progress_bar(
                    ui,
                    (sp.share_pct / 100.0).clamp(0.08, 1.0),
                    s_fg,
                    p.bg_subtle,
                    5.0,
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{} {} · {} {} / {} {}",
                        sp.count,
                        lang.pick("заявок", "orders"),
                        lang.pick("фриланс", "freelance"),
                        sp.freelance_count,
                        lang.pick("вакансии", "jobs"),
                        sp.job_count
                    ))
                    .size(11.5)
                    .color(p.text_secondary),
                );
            } else {
                ui.label(RichText::new("—").color(p.text_secondary));
            }
        });

        surface_frame(p, Margin::symmetric(14, 11)).show(&mut cols[2], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(78.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(lang.pick("Частые навыки", "Trending skills"))
                        .size(11.5)
                        .color(p.text_muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}: {}",
                            lang.pick("найдено", "total"),
                            analytics.total_orders
                        ))
                        .font(font_semibold(11.5))
                        .color(p.text_secondary),
                    );
                });
            });
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                for (skill, cnt) in analytics.trending_keywords.iter().take(5) {
                    let lbl = format!("{skill} · {cnt}");
                    if clickable_pill(ui, &lbl, false, p.accent, p.accent_soft, p)
                        .on_hover_text(lang.pick(
                            "Нажмите, чтобы отфильтровать заявки по этому навыку",
                            "Click to filter orders by this skill",
                        ))
                        .clicked()
                    {
                        actions.push(UiAction::FocusSkill(skill.clone()));
                    }
                }
                if analytics.trending_keywords.is_empty() {
                    ui.label(
                        RichText::new(lang.pick("Нет данных", "No data"))
                            .size(12.0)
                            .color(p.text_muted),
                    );
                }
            });
        });
    });
}

#[allow(clippy::too_many_arguments)]
pub fn render_tab_bar(
    ui: &mut Ui,
    active_tab: &mut ActiveTab,
    analytics: &MarketAnalytics,
    snapshot: &MarketSnapshot,
    show_guide: bool,
    lang: Lang,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal(|ui| {
        let budgeted_total =
            analytics.profitable_projects.len() + analytics.profitable_salaries.len();
        let tabs = [
            (
                ActiveTab::Categories,
                format!(
                    "{} ({} / {})",
                    ActiveTab::Categories.label(lang),
                    analytics.clusters.len(),
                    analytics.total_orders
                ),
            ),
            (
                ActiveTab::MostProfitable,
                format!(
                    "{} ({})",
                    ActiveTab::MostProfitable.label(lang),
                    budgeted_total
                ),
            ),
            (
                ActiveTab::Spheres,
                format!(
                    "{} ({})",
                    ActiveTab::Spheres.label(lang),
                    analytics.spheres.len()
                ),
            ),
            (
                ActiveTab::AllOrders,
                format!(
                    "{} ({})",
                    ActiveTab::AllOrders.label(lang),
                    analytics.filtered_orders.len()
                ),
            ),
            (
                ActiveTab::Sources,
                format!(
                    "{} ({})",
                    ActiveTab::Sources.label(lang),
                    snapshot.sources.len()
                ),
            ),
        ];

        for (tab, label) in tabs {
            let active = *active_tab == tab;
            let (fg_active, bg_active) = if tab == ActiveTab::MostProfitable {
                (p.warm, p.warm_soft)
            } else {
                (p.accent, p.accent_soft)
            };
            let resp = ui.add(
                egui::Button::new(
                    RichText::new(label)
                        .font(if active {
                            font_bold(12.8)
                        } else {
                            font_semibold(12.8)
                        })
                        .color(if active {
                            fg_active
                        } else if tab == ActiveTab::MostProfitable {
                            p.warm
                        } else {
                            p.text_secondary
                        }),
                )
                .fill(if active {
                    bg_active
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(if active {
                    Stroke::new(1.0_f32, fg_active.gamma_multiply(0.4))
                } else if tab == ActiveTab::MostProfitable {
                    Stroke::new(1.0_f32, p.warm.gamma_multiply(0.25))
                } else {
                    Stroke::NONE
                })
                .corner_radius(CornerRadius::same(10))
                .min_size(Vec2::new(0.0, 30.0)),
            );
            if resp.clicked() {
                *active_tab = tab;
            }
        }

        if *active_tab == ActiveTab::Categories && !analytics.clusters.is_empty() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let guide_lbl = if show_guide {
                    lang.pick("Скрыть гайд", "Hide guide")
                } else {
                    lang.pick("Гайд развития", "Career guide")
                };
                if clickable_pill(ui, guide_lbl, show_guide, p.cool, p.cool_soft, p).clicked() {
                    actions.push(UiAction::ToggleGuidePanel);
                }
                if clickable_pill(
                    ui,
                    lang.pick("Свернуть все", "Collapse all"),
                    false,
                    p.text_primary,
                    p.bg_subtle,
                    p,
                )
                .clicked()
                {
                    actions.push(UiAction::CollapseAllCategories);
                }
                if clickable_pill(
                    ui,
                    lang.pick("Развернуть все", "Expand all"),
                    false,
                    p.accent,
                    p.accent_soft,
                    p,
                )
                .clicked()
                {
                    actions.push(UiAction::ExpandAllCategories);
                }
            });
        }
    });
}

#[allow(clippy::too_many_arguments)]
pub fn render_categories_accordion_view(
    ui: &mut Ui,
    analytics: &MarketAnalytics,
    expanded_categories: &HashSet<String>,
    selected_id: &mut Option<String>,
    show_guide: bool,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    if analytics.clusters.is_empty() {
        render_empty_state(
            ui,
            lang.pick("По текущим фильтрам заявок не найдено", "No orders match current filters"),
            lang.pick(
                "Попробуйте очистить строку поиска или переключить фильтр «Фриланс / Вакансии».",
                "Try clearing the search query or switching the Freelance / Jobs filter.",
            ),
            p,
        );
        return;
    }

    let valid_sel = selected_id
        .as_ref()
        .is_some_and(|id| analytics.clusters.iter().any(|c| &c.archetype_id == id));
    if !valid_sel {
        *selected_id = analytics.clusters.first().map(|c| c.archetype_id.clone());
    }

    let max_count = analytics
        .clusters
        .iter()
        .map(|c| c.count)
        .max()
        .unwrap_or(1)
        .max(1);

    let avail = ui.available_size();
    let gap = 14.0;
    let list_w = if show_guide && avail.x >= 940.0 {
        (avail.x * 0.63).clamp(460.0, 860.0)
    } else {
        avail.x
    };
    let guide_w = (avail.x - list_w - gap).max(280.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(list_w, avail.y.max(200.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                ScrollArea::vertical()
                    .id_salt("categories_accordion_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (idx, cluster) in analytics.clusters.iter().enumerate() {
                            let is_expanded = expanded_categories.contains(&cluster.archetype_id);
                            let is_selected =
                                selected_id.as_deref() == Some(cluster.archetype_id.as_str());
                            render_category_accordion_card(
                                ui,
                                idx,
                                cluster,
                                max_count,
                                is_expanded,
                                is_selected,
                                selected_id,
                                lang,
                                mode,
                                p,
                                actions,
                            );
                            ui.add_space(10.0);
                        }
                    });
            },
        );

        if show_guide && avail.x >= 940.0 {
            ui.add_space(gap - 8.0);
            ui.allocate_ui_with_layout(
                Vec2::new(guide_w, avail.y.max(200.0)),
                Layout::top_down(Align::LEFT),
                |ui| {
                    if let Some(cluster) = analytics
                        .clusters
                        .iter()
                        .find(|c| selected_id.as_deref() == Some(c.archetype_id.as_str()))
                    {
                        render_cluster_guide(ui, cluster, lang, mode, p, actions);
                    }
                },
            );
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_category_accordion_card(
    ui: &mut Ui,
    idx: usize,
    cluster: &ClusterReport,
    max_count: usize,
    is_expanded: bool,
    is_selected: bool,
    selected_id: &mut Option<String>,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let (sp_fg, sp_bg) = p.sphere_colors(cluster.sphere, mode);
    let (en_fg, en_bg) = p.entry_colors(cluster.entry_level);
    let cat_title = archetype_title(&cluster.archetype_id, &cluster.title, lang);
    let cat_sub = archetype_subtitle(&cluster.archetype_id, &cluster.subtitle, lang);
    let cat_time = archetype_time(&cluster.archetype_id, &cluster.time_to_start, lang);

    card_frame(p, is_selected && !is_expanded, false).show(ui, |ui| {
        ui.set_width(ui.available_width());

        let header_resp = ui.vertical(|ui| {
            ui.horizontal(|ui| {
                chevron(ui, is_expanded, if is_expanded { p.accent } else { p.text_muted });
                ui.label(
                    RichText::new(format!("#{}", idx + 1))
                        .font(font_bold(12.5))
                        .color(if idx < 3 { p.accent } else { p.text_muted }),
                );
                badge(ui, cluster.sphere.short(lang), sp_fg, sp_bg);
                badge(ui, cluster.entry_level.short(lang), en_fg, en_bg);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let toggle_text = if is_expanded {
                        lang.pick("Свернуть", "Collapse")
                    } else {
                        lang.pick("Развернуть", "Expand")
                    };
                    ui.label(
                        RichText::new(toggle_text)
                            .font(font_semibold(11.5))
                            .color(p.accent),
                    );
                    ui.add_space(6.0);
                    badge(
                        ui,
                        &format!(
                            "{} {} ({:.1}%)",
                            cluster.count,
                            lang.pick("заявок", "orders"),
                            cluster.share_pct
                        ),
                        p.text_primary,
                        p.bg_subtle,
                    );
                });
            });

            ui.add_space(6.0);
            ui.label(
                RichText::new(&cat_title)
                    .font(font_bold(15.5))
                    .color(p.text_primary),
            );
            ui.add_space(2.0);
            ui.label(RichText::new(&cat_sub).size(12.5).color(p.text_secondary));

            ui.add_space(8.0);
            soft_progress_bar(
                ui,
                cluster.count as f32 / max_count as f32,
                if is_expanded { p.accent } else { sp_fg },
                p.bg_subtle,
                5.0,
            );

            ui.add_space(7.0);
            let (budget_main, budget_sub) = format_cluster_budget(cluster, lang);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}: {budget_main} ({budget_sub})  ·  {}: {cat_time}  ·  {} {}/100",
                        lang.pick("Оплата", "Pay"),
                        lang.pick("Старт", "Ramp-up"),
                        lang.pick("Индекс", "Index"),
                        cluster.prospect_score
                    ))
                    .size(11.5)
                    .color(p.text_muted),
                );
            });

            if !is_expanded {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                    ui.label(
                        RichText::new(lang.pick("Ключевые навыки:", "Key skills:"))
                            .size(11.5)
                            .color(p.text_muted),
                    );
                    if !cluster.top_skills.is_empty() {
                        for (sk, cnt) in cluster.top_skills.iter().take(6) {
                            badge(ui, &format!("{sk} · {cnt}"), p.text_secondary, p.bg_canvas);
                        }
                    } else {
                        for sk in cluster.default_skills.iter().take(5) {
                            badge(ui, sk, p.text_secondary, p.bg_canvas);
                        }
                    }
                });
            }
        });

        let header_click = ui.interact(
            header_resp.response.rect,
            ui.make_persistent_id(("cat_hdr_click", &cluster.archetype_id)),
            Sense::click(),
        );
        if header_click.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            if !is_expanded {
                let r = header_resp.response.rect.expand2(Vec2::new(16.0, 14.0));
                paint_card_highlight_border(ui, r, p.border_accent);
            }
        }
        if header_click.clicked() {
            *selected_id = Some(cluster.archetype_id.clone());
            actions.push(UiAction::ToggleCategory(cluster.archetype_id.clone()));
        }

        if is_expanded {
            ui.add_space(10.0);
            subtle_divider(ui, p);
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} ({})",
                        lang.pick("Все найденные заявки в категории", "All matched orders in category"),
                        cluster.orders.len()
                    ))
                    .font(font_semibold(12.5))
                    .color(p.text_secondary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}: {} · {}: {}",
                            lang.pick("фриланс", "freelance"),
                            cluster.freelance_count,
                            lang.pick("вакансии", "jobs"),
                            cluster.job_count
                        ))
                        .size(11.5)
                        .color(p.text_muted),
                    );
                });
            });

            ui.add_space(8.0);

            for analyzed in &cluster.orders {
                render_order_with_skills_card(
                    ui,
                    analyzed,
                    Some(cluster),
                    false,
                    lang,
                    mode,
                    p,
                    actions,
                );
                ui.add_space(7.0);
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_order_with_skills_card(
    ui: &mut Ui,
    analyzed: &AnalyzedOrder,
    cluster_opt: Option<&ClusterReport>,
    show_category_badge: bool,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let order = &analyzed.order;

    egui::Frame::new()
        .fill(p.bg_canvas)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::symmetric(13, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                let (m_fg, m_bg) = if order.market == MarketKind::Freelance {
                    (p.accent, p.accent_soft)
                } else {
                    (p.cool, p.cool_soft)
                };
                badge(ui, order.market.label(lang), m_fg, m_bg);
                badge(ui, &order.source_name, p.text_secondary, p.bg_card);
                badge(ui, order.region.label(lang), p.text_muted, p.bg_subtle);

                if show_category_badge {
                    let (sp_fg, sp_bg) = p.sphere_colors(analyzed.sphere, mode);
                    badge(ui, analyzed.sphere.short(lang), sp_fg, sp_bg);
                }

                if let Some(b) = &order.budget {
                    badge(ui, &b.format_compact_rub(), p.warm, p.warm_soft);
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // Prominent soft "Learn how" companion trigger right on every order!
                    if clickable_pill(ui, "Learn how", true, p.cool, p.cool_soft, p)
                        .on_hover_text(lang.pick(
                            "Открыть «Пульс Знаний»: разбор навыков, план обучения и ссылки теория/практика для этой заявки",
                            "Open Pulse Learn: analyze required skills, study roadmap & theory/practice links for this order",
                        ))
                        .clicked()
                    {
                        actions.push(UiAction::LearnOrder(build_order_handoff(
                            analyzed,
                            cluster_opt,
                        )));
                    }

                    let (pr_fg, pr_bg) = prompt_pill_colors(mode);
                    if clickable_pill(
                        ui,
                        lang.pick("ИИ-промпт", "AI Prompt"),
                        false,
                        pr_fg,
                        pr_bg,
                        p,
                    )
                    .on_hover_text(lang.pick(
                        "Сгенерировать в отдельном окне персональный промпт для обучения с ИИ под эту заявку",
                        "Generate a tailored AI study prompt for this exact order in a separate window",
                    ))
                    .clicked()
                    {
                        let handoff = build_order_handoff(analyzed, cluster_opt);
                        actions.push(UiAction::OpenPromptStudio(Some(
                            PromptContext::from_handoff(&handoff, lang),
                        )));
                    }

                    if !order.url.is_empty()
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new(lang.pick("Открыть ↗", "Open ↗"))
                                        .font(font_semibold(11.8))
                                        .color(p.accent),
                                )
                                .frame(false),
                            )
                            .clicked()
                    {
                        actions.push(UiAction::OpenUrl(order.url.clone()));
                    }
                    ui.label(
                        RichText::new(format_relative_time(order.published_ts, lang))
                            .size(11.2)
                            .color(p.text_muted),
                    );
                });
            });

            ui.add_space(5.0);
            ui.label(
                RichText::new(&order.title)
                    .font(font_bold(13.8))
                    .color(p.text_primary),
            );

            if show_category_badge {
                ui.add_space(2.0);
                let cat_name = archetype_title(&analyzed.category_id, &analyzed.category_title, lang);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(format!(
                                "{}: {cat_name} →",
                                lang.pick("Категория", "Category")
                            ))
                            .size(11.5)
                            .color(p.accent),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    actions.push(UiAction::OpenCategory(analyzed.category_id.clone()));
                }
            }

            if !order.summary.is_empty() {
                ui.add_space(3.0);
                ui.label(
                    RichText::new(&order.summary)
                        .size(12.2)
                        .color(p.text_secondary),
                );
            }

            ui.add_space(7.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                ui.label(
                    RichText::new(lang.pick("Требуются навыки:", "Required skills:"))
                        .font(font_semibold(11.5))
                        .color(p.text_muted),
                );
                for skill in &analyzed.required_skills {
                    if clickable_pill(ui, skill, false, p.accent, p.accent_soft, p)
                        .on_hover_text(lang.pick(
                            "Нажмите, чтобы отфильтровать заявки по этому навыку",
                            "Click to filter orders by this skill",
                        ))
                        .clicked()
                    {
                        actions.push(UiAction::FocusSkill(skill.clone()));
                    }
                }
            });
        });
}

fn render_cluster_guide(
    ui: &mut Ui,
    cluster: &ClusterReport,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let (sp_fg, sp_bg) = p.sphere_colors(cluster.sphere, mode);
    let (en_fg, en_bg) = p.entry_colors(cluster.entry_level);
    let cat_title = archetype_title(&cluster.archetype_id, &cluster.title, lang);
    let cat_time = archetype_time(&cluster.archetype_id, &cluster.time_to_start, lang);

    surface_frame(p, Margin::symmetric(18, 16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_height(ui.available_height());

        ScrollArea::vertical()
            .id_salt(("guide_panel_scroll", &cluster.archetype_id))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(lang.pick(
                            "Гайд по развитию в категории",
                            "Category Career Guide",
                        ))
                        .size(11.5)
                        .color(p.text_muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if clickable_pill(ui, "Learn how →", true, p.cool, p.cool_soft, p)
                            .on_hover_text(lang.pick(
                                "Открыть подробный план обучения и ссылки для этой категории",
                                "Open full study roadmap & theory/practice links for this category",
                            ))
                            .clicked()
                        {
                            actions.push(UiAction::LearnOrder(build_cluster_handoff(cluster)));
                        }
                        let (pr_fg, pr_bg) = prompt_pill_colors(mode);
                        if clickable_pill(
                            ui,
                            lang.pick("Промпт ИИ ↗", "AI Prompt ↗"),
                            false,
                            pr_fg,
                            pr_bg,
                            p,
                        )
                        .on_hover_text(lang.pick(
                            "Открыть генератор ИИ-промпта для обучения этой категории",
                            "Open AI Prompt Studio pre-filled for this category",
                        ))
                        .clicked()
                        {
                            let h = build_cluster_handoff(cluster);
                            actions.push(UiAction::OpenPromptStudio(Some(
                                PromptContext::from_handoff(&h, lang),
                            )));
                        }
                    });
                });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    badge(ui, cluster.sphere.label(lang), sp_fg, sp_bg);
                    badge(ui, cluster.entry_level.label(lang), en_fg, en_bg);
                    badge(
                        ui,
                        &format!("{}: {cat_time}", lang.pick("Старт", "Ramp-up")),
                        p.text_secondary,
                        p.bg_subtle,
                    );
                });

                ui.add_space(8.0);
                ui.label(
                    RichText::new(&cat_title)
                        .font(font_bold(17.0))
                        .color(p.text_primary),
                );

                ui.add_space(10.0);
                let (b_main, b_sub) = format_cluster_budget(cluster, lang);
                ui.columns(2, |cols| {
                    soft_metric_box(
                        &mut cols[0],
                        lang.pick("Спрос сейчас", "Live demand"),
                        &format!("{} {}", cluster.count, lang.pick("заявок", "orders")),
                        &format!(
                            "{} {} · {} {}",
                            lang.pick("фрил", "freelance"),
                            cluster.freelance_count,
                            lang.pick("вак", "jobs"),
                            cluster.job_count
                        ),
                        p.text_primary,
                        p,
                    );
                    soft_metric_box(
                        &mut cols[1],
                        lang.pick("Ориентир оплаты", "Median pay"),
                        &b_main,
                        &b_sub,
                        p.accent,
                        p,
                    );
                });

                ui.add_space(12.0);
                ui.label(
                    RichText::new(lang.pick("Почему это востребовано", "Why it is in demand"))
                        .font(font_bold(13.2))
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&cluster.why_in_demand)
                        .size(12.8)
                        .color(p.text_secondary),
                );

                ui.add_space(12.0);
                ui.label(
                    RichText::new(lang.pick("Пошаговый план входа", "First steps roadmap"))
                        .font(font_bold(13.2))
                        .color(p.text_primary),
                );
                ui.add_space(5.0);
                for (i, step) in cluster.roadmap.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        badge(ui, &format!("{}", i + 1), p.accent, p.accent_soft);
                        ui.label(RichText::new(step).size(12.5).color(p.text_primary));
                    });
                    ui.add_space(3.0);
                }

                ui.add_space(12.0);
                ui.label(
                    RichText::new(lang.pick("Топ навыков в этой категории", "Top skills in category"))
                        .font(font_bold(13.2))
                        .color(p.text_primary),
                );
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                    if !cluster.top_skills.is_empty() {
                        for (sk, cnt) in &cluster.top_skills {
                            let lbl = format!("{sk} · {cnt}");
                            if clickable_pill(ui, &lbl, false, p.accent, p.accent_soft, p).clicked()
                            {
                                actions.push(UiAction::FocusSkill(sk.clone()));
                            }
                        }
                    } else {
                        for sk in &cluster.default_skills {
                            badge(ui, sk, p.text_secondary, p.bg_subtle);
                        }
                    }
                });

                if !cluster.source_breakdown.is_empty() {
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(lang.pick(
                            "Распределение по площадкам",
                            "Distribution by platform",
                        ))
                        .font(font_bold(13.2))
                        .color(p.text_primary),
                    );
                    ui.add_space(5.0);
                    let max_src = cluster
                        .source_breakdown
                        .iter()
                        .map(|(_, c)| *c)
                        .max()
                        .unwrap_or(1)
                        .max(1);
                    for (src_name, cnt) in cluster.source_breakdown.iter().take(6) {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(src_name)
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{cnt}"))
                                        .font(font_semibold(12.0))
                                        .color(p.text_primary),
                                );
                            });
                        });
                        soft_progress_bar(
                            ui,
                            *cnt as f32 / max_src as f32,
                            sp_fg.gamma_multiply(0.85),
                            p.bg_subtle,
                            4.0,
                        );
                        ui.add_space(4.0);
                    }
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
pub fn render_most_profitable_view(
    ui: &mut Ui,
    analytics: &MarketAnalytics,
    profit_mode: &mut ProfitFilterMode,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let total_budgeted = analytics.profitable_projects.len() + analytics.profitable_salaries.len();
    if total_budgeted == 0 {
        render_empty_state(
            ui,
            lang.pick(
                "В текущей выборке нет заявок с указанным бюджетом",
                "No orders with explicit budgets in current filter",
            ),
            lang.pick(
                "Сбросьте узкий фильтр поиска/сферы или нажмите «Обновить», чтобы увидеть рейтинг самых прибыльных заявок.",
                "Clear narrow search/sphere filters or click Refresh to view the highest-paying orders.",
            ),
            p,
        );
        return;
    }

    // 1. Top 3-card Profit Highlights Strip
    ui.columns(3, |cols| {
        surface_frame(p, Margin::symmetric(14, 10)).show(&mut cols[0], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(74.0);
            ui.label(
                RichText::new(lang.pick(
                    "Самый дорогой фриланс-заказ",
                    "Top single freelance project",
                ))
                .size(11.3)
                .color(p.text_muted),
            );
            ui.add_space(3.0);
            if let Some(top_proj) = analytics.profitable_projects.first() {
                ui.horizontal(|ui| {
                    badge(ui, &top_proj.budget_display, p.warm, p.warm_soft);
                    let (sp_fg, sp_bg) = p.sphere_colors(top_proj.analyzed.sphere, mode);
                    badge(ui, top_proj.analyzed.sphere.short(lang), sp_fg, sp_bg);
                });
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&top_proj.analyzed.order.title)
                            .font(font_semibold(12.5))
                            .color(p.text_primary),
                    )
                    .truncate(),
                );
            } else {
                ui.label(
                    RichText::new(lang.pick("Нет заказов с фикс-бюджетом", "No fixed-price gigs"))
                        .size(12.0)
                        .color(p.text_secondary),
                );
            }
        });

        surface_frame(p, Margin::symmetric(14, 10)).show(&mut cols[1], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(74.0);
            ui.label(
                RichText::new(lang.pick(
                    "Максимальная ставка в месяц",
                    "Highest monthly rate / salary",
                ))
                .size(11.3)
                .color(p.text_muted),
            );
            ui.add_space(3.0);
            if let Some(top_sal) = analytics.profitable_salaries.first() {
                ui.horizontal(|ui| {
                    badge(ui, &top_sal.budget_display, p.cool, p.cool_soft);
                    let (sp_fg, sp_bg) = p.sphere_colors(top_sal.analyzed.sphere, mode);
                    badge(ui, top_sal.analyzed.sphere.short(lang), sp_fg, sp_bg);
                });
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&top_sal.analyzed.order.title)
                            .font(font_semibold(12.5))
                            .color(p.text_primary),
                    )
                    .truncate(),
                );
            } else {
                ui.label(
                    RichText::new(lang.pick("Нет вакансий с вилкой", "No salaried jobs"))
                        .size(12.0)
                        .color(p.text_secondary),
                );
            }
        });

        surface_frame(p, Margin::symmetric(14, 10)).show(&mut cols[2], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(74.0);
            ui.label(
                RichText::new(lang.pick(
                    "Самое прибыльное направление",
                    "Highest-earning specialty",
                ))
                .size(11.3)
                .color(p.text_muted),
            );
            ui.add_space(3.0);
            if let Some(top_c) = analytics.profitable_clusters.first() {
                let title = archetype_title(&top_c.archetype_id, &top_c.title, lang);
                ui.horizontal(|ui| {
                    badge(
                        ui,
                        &format_profit_cluster_headline(top_c, lang),
                        p.ok,
                        p.ok_soft,
                    );
                    badge(
                        ui,
                        &format!("ROI {}/100", top_c.roi_score),
                        p.warm,
                        p.warm_soft,
                    );
                });
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(title)
                            .font(font_semibold(12.5))
                            .color(p.text_primary),
                    )
                    .truncate(),
                );
            } else {
                ui.label(RichText::new("—").color(p.text_secondary));
            }
        });
    });

    ui.add_space(10.0);

    // 2. Mode Filter Pills
    ui.horizontal_wrapped(|ui| {
        for pm in ProfitFilterMode::ALL {
            let (fg, bg) = match pm {
                ProfitFilterMode::AllTop => (p.warm, p.warm_soft),
                ProfitFilterMode::FreelanceProjects => (p.accent, p.accent_soft),
                ProfitFilterMode::MonthlySalaries => (p.cool, p.cool_soft),
                ProfitFilterMode::FastRoi => (p.ok, p.ok_soft),
            };
            if clickable_pill(ui, pm.label(lang), *profit_mode == pm, fg, bg, p).clicked() {
                *profit_mode = pm;
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{}: {} ({} {} · {} {})",
                    lang.pick("Заявок с бюджетом", "Budgeted orders"),
                    total_budgeted,
                    analytics.profitable_projects.len(),
                    lang.pick("фриланс", "freelance"),
                    analytics.profitable_salaries.len(),
                    lang.pick("мес", "monthly"),
                ))
                .size(11.5)
                .color(p.text_muted),
            );
        });
    });

    ui.add_space(10.0);

    // Prepare ranked niches list according to selected mode
    let mut ranked_niches: Vec<&ProfitableCluster> = analytics
        .profitable_clusters
        .iter()
        .filter(|c| match *profit_mode {
            ProfitFilterMode::AllTop => true,
            ProfitFilterMode::FreelanceProjects => c.median_project_rub.is_some(),
            ProfitFilterMode::MonthlySalaries => c.median_salary_rub.is_some(),
            ProfitFilterMode::FastRoi => c.entry_level != EntryLevel::High,
        })
        .collect();

    match *profit_mode {
        ProfitFilterMode::AllTop => {}
        ProfitFilterMode::FreelanceProjects => {
            ranked_niches.sort_by(|a, b| {
                b.median_project_rub
                    .unwrap_or(0)
                    .cmp(&a.median_project_rub.unwrap_or(0))
                    .then(b.max_project_rub.unwrap_or(0).cmp(&a.max_project_rub.unwrap_or(0)))
            });
        }
        ProfitFilterMode::MonthlySalaries => {
            ranked_niches.sort_by(|a, b| {
                b.median_salary_rub
                    .unwrap_or(0)
                    .cmp(&a.median_salary_rub.unwrap_or(0))
                    .then(b.max_salary_rub.unwrap_or(0).cmp(&a.max_salary_rub.unwrap_or(0)))
            });
        }
        ProfitFilterMode::FastRoi => {
            ranked_niches.sort_by(|a, b| {
                b.roi_score
                    .cmp(&a.roi_score)
                    .then(b.earning_power_rub.cmp(&a.earning_power_rub))
            });
        }
    }

    let max_niche_val = ranked_niches
        .iter()
        .map(|c| match *profit_mode {
            ProfitFilterMode::FreelanceProjects => c.median_project_rub.unwrap_or(1),
            ProfitFilterMode::MonthlySalaries => c.median_salary_rub.unwrap_or(1),
            _ => c.earning_power_rub.max(1),
        })
        .max()
        .unwrap_or(1)
        .max(1);

    // 3. Split Two-Column Workspace: Left = Top Profitable Niches, Right = Highest-Paying Orders
    let avail = ui.available_size();
    let gap = 14.0;
    let left_w = (avail.x * 0.42).clamp(320.0, 470.0);
    let right_w = (avail.x - left_w - gap).max(360.0);

    ui.horizontal_top(|ui| {
        // LEFT COLUMN: Most Profitable Specialties
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, avail.y.max(240.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.label(
                    RichText::new(match *profit_mode {
                        ProfitFilterMode::FastRoi => lang.pick(
                            "Лучшее соотношение «быстрый старт / доход»",
                            "Best ramp-up vs earnings (ROI)",
                        ),
                        _ => lang.pick(
                            "Топ самых прибыльных направлений",
                            "Top highest-earning specialties",
                        ),
                    })
                    .font(font_bold(13.8))
                    .color(p.text_primary),
                );
                ui.add_space(6.0);

                ScrollArea::vertical()
                    .id_salt(("profitable_niches_scroll", *profit_mode as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if ranked_niches.is_empty() {
                            ui.label(
                                RichText::new(lang.pick(
                                    "Нет направлений с бюджетами для этого режима.",
                                    "No budgeted specialties for this mode.",
                                ))
                                .size(12.5)
                                .color(p.text_muted),
                            );
                        }
                        for (idx, nc) in ranked_niches.iter().enumerate() {
                            render_profitable_niche_card(
                                ui,
                                idx,
                                nc,
                                max_niche_val,
                                *profit_mode,
                                analytics,
                                lang,
                                mode,
                                p,
                                actions,
                            );
                            ui.add_space(8.0);
                        }
                    });
            },
        );

        ui.add_space(gap - 8.0);

        // RIGHT COLUMN: Highest-Paying Concrete Live Orders
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, avail.y.max(240.0)),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.label(
                    RichText::new(lang.pick(
                        "Самые прибыльные живые заявки (по убыванию оплаты)",
                        "Highest-paying live orders (sorted by budget)",
                    ))
                    .font(font_bold(13.8))
                    .color(p.text_primary),
                );
                ui.add_space(6.0);

                ScrollArea::vertical()
                    .id_salt(("profitable_orders_scroll", *profit_mode as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match *profit_mode {
                        ProfitFilterMode::AllTop => {
                            if !analytics.profitable_projects.is_empty() {
                                ui.horizontal(|ui| {
                                    badge(
                                        ui,
                                        lang.pick(
                                            "ТОП ФРИЛАНС-ЗАКАЗОВ (ЗА ПРОЕКТ)",
                                            "TOP FREELANCE GIGS (PER PROJECT)",
                                        ),
                                        p.warm,
                                        p.warm_soft,
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {}",
                                            analytics.profitable_projects.len(),
                                            lang.pick("с бюджетом", "budgeted")
                                        ))
                                        .size(11.3)
                                        .color(p.text_muted),
                                    );
                                });
                                ui.add_space(6.0);
                                for (idx, po) in analytics.profitable_projects.iter().take(15).enumerate() {
                                    render_profitable_order_card(
                                        ui, idx, po, analytics, lang, mode, p, actions,
                                    );
                                    ui.add_space(7.0);
                                }
                                ui.add_space(6.0);
                            }

                            if !analytics.profitable_salaries.is_empty() {
                                ui.horizontal(|ui| {
                                    badge(
                                        ui,
                                        lang.pick(
                                            "ТОП ВАКАНСИЙ И КОНТРАКТОВ (₽/МЕС)",
                                            "TOP JOBS & RETAINERS (MONTHLY)",
                                        ),
                                        p.cool,
                                        p.cool_soft,
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {}",
                                            analytics.profitable_salaries.len(),
                                            lang.pick("с вилкой", "with salary")
                                        ))
                                        .size(11.3)
                                        .color(p.text_muted),
                                    );
                                });
                                ui.add_space(6.0);
                                for (idx, po) in analytics.profitable_salaries.iter().take(25).enumerate() {
                                    render_profitable_order_card(
                                        ui, idx, po, analytics, lang, mode, p, actions,
                                    );
                                    ui.add_space(7.0);
                                }
                            }
                        }
                        ProfitFilterMode::FreelanceProjects => {
                            if analytics.profitable_projects.is_empty() {
                                ui.label(
                                    RichText::new(lang.pick(
                                        "Нет фриланс-заказов с указанным бюджетом в текущей выборке.",
                                        "No budgeted freelance orders in current filter.",
                                    ))
                                    .size(12.5)
                                    .color(p.text_muted),
                                );
                            }
                            for (idx, po) in analytics.profitable_projects.iter().enumerate() {
                                render_profitable_order_card(
                                    ui, idx, po, analytics, lang, mode, p, actions,
                                );
                                ui.add_space(7.0);
                            }
                        }
                        ProfitFilterMode::MonthlySalaries => {
                            if analytics.profitable_salaries.is_empty() {
                                ui.label(
                                    RichText::new(lang.pick(
                                        "Нет вакансий с указанной зарплатой в текущей выборке.",
                                        "No salaried postings in current filter.",
                                    ))
                                    .size(12.5)
                                    .color(p.text_muted),
                                );
                            }
                            for (idx, po) in analytics.profitable_salaries.iter().enumerate() {
                                render_profitable_order_card(
                                    ui, idx, po, analytics, lang, mode, p, actions,
                                );
                                ui.add_space(7.0);
                            }
                        }
                        ProfitFilterMode::FastRoi => {
                            let roi_ids: HashSet<&str> = ranked_niches
                                .iter()
                                .map(|c| c.archetype_id.as_str())
                                .collect();
                            let fast_projects: Vec<&ProfitableOrder> = analytics
                                .profitable_projects
                                .iter()
                                .filter(|o| roi_ids.contains(o.analyzed.category_id.as_str()))
                                .take(20)
                                .collect();
                            let fast_jobs: Vec<&ProfitableOrder> = analytics
                                .profitable_salaries
                                .iter()
                                .filter(|o| roi_ids.contains(o.analyzed.category_id.as_str()))
                                .take(15)
                                .collect();

                            if fast_projects.is_empty() && fast_jobs.is_empty() {
                                ui.label(
                                    RichText::new(lang.pick(
                                        "В этой выборке нет заявок с быстрым порогом входа и указанным бюджетом.",
                                        "No beginner/mid-entry budgeted orders in this slice.",
                                    ))
                                    .size(12.5)
                                    .color(p.text_muted),
                                );
                            }
                            for (idx, po) in fast_projects.iter().enumerate() {
                                render_profitable_order_card(
                                    ui, idx, po, analytics, lang, mode, p, actions,
                                );
                                ui.add_space(7.0);
                            }
                            if !fast_jobs.is_empty() {
                                ui.add_space(6.0);
                                badge(
                                    ui,
                                    lang.pick(
                                        "ВАКАНСИИ С ДОСТУПНЫМ ПОРОГОМ (₽/МЕС)",
                                        "ACCESSIBLE-ENTRY JOBS (MONTHLY)",
                                    ),
                                    p.ok,
                                    p.ok_soft,
                                );
                                ui.add_space(6.0);
                                for (idx, po) in fast_jobs.iter().enumerate() {
                                    render_profitable_order_card(
                                        ui, idx, po, analytics, lang, mode, p, actions,
                                    );
                                    ui.add_space(7.0);
                                }
                            }
                        }
                    });
            },
        );
    });
}

fn format_profit_cluster_headline(nc: &ProfitableCluster, lang: Lang) -> String {
    match (nc.median_salary_rub, nc.median_project_rub) {
        (Some(sal), _) => format!("~{} ₽/{}", format_thousands(sal), lang.pick("мес", "mo")),
        (None, Some(proj)) => format!(
            "~{} ₽/{}",
            format_thousands(proj),
            lang.pick("заказ", "gig")
        ),
        (None, None) => lang.pick("По договорённости", "Negotiable").to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_profitable_niche_card(
    ui: &mut Ui,
    idx: usize,
    nc: &ProfitableCluster,
    max_val: u64,
    profit_mode: ProfitFilterMode,
    analytics: &MarketAnalytics,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let (sp_fg, sp_bg) = p.sphere_colors(nc.sphere, mode);
    let (en_fg, en_bg) = p.entry_colors(nc.entry_level);
    let title = archetype_title(&nc.archetype_id, &nc.title, lang);
    let ramp = archetype_time(&nc.archetype_id, &nc.time_to_start, lang);
    let cluster_opt = analytics
        .clusters
        .iter()
        .find(|c| c.archetype_id == nc.archetype_id);

    let bar_val = match profit_mode {
        ProfitFilterMode::FreelanceProjects => nc.median_project_rub.unwrap_or(0),
        ProfitFilterMode::MonthlySalaries => nc.median_salary_rub.unwrap_or(0),
        _ => nc.earning_power_rub,
    };

    surface_frame(p, Margin::symmetric(14, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("#{}", idx + 1))
                    .font(font_bold(13.0))
                    .color(if idx < 3 { p.warm } else { p.text_muted }),
            );
            badge(ui, nc.sphere.short(lang), sp_fg, sp_bg);
            badge(ui, nc.entry_level.short(lang), en_fg, en_bg);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                badge(
                    ui,
                    &format!("ROI {}", nc.roi_score),
                    p.ok,
                    p.ok_soft,
                );
            });
        });

        ui.add_space(5.0);
        ui.label(
            RichText::new(&title)
                .font(font_bold(14.0))
                .color(p.text_primary),
        );

        ui.add_space(6.0);
        soft_progress_bar(
            ui,
            (bar_val as f32 / max_val.max(1) as f32).clamp(0.08, 1.0),
            p.warm,
            p.bg_subtle,
            5.0,
        );

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if let Some(proj) = nc.median_project_rub {
                let max_s = nc
                    .max_project_rub
                    .filter(|&m| m > proj)
                    .map(|m| format!(" ({} {} ₽)", lang.pick("до", "up to"), format_thousands(m)))
                    .unwrap_or_default();
                badge(
                    ui,
                    &format!(
                        "{}: ~{} ₽{max_s}",
                        lang.pick("Заказ", "Gig"),
                        format_thousands(proj)
                    ),
                    p.warm,
                    p.warm_soft,
                );
            }
            if let Some(sal) = nc.median_salary_rub {
                let max_s = nc
                    .max_salary_rub
                    .filter(|&m| m > sal)
                    .map(|m| format!(" ({} {} ₽)", lang.pick("до", "up to"), format_thousands(m)))
                    .unwrap_or_default();
                badge(
                    ui,
                    &format!(
                        "{}: ~{} ₽/{}{max_s}",
                        lang.pick("Штат", "Job"),
                        format_thousands(sal),
                        lang.pick("мес", "mo")
                    ),
                    p.cool,
                    p.cool_soft,
                );
            }
        });

        ui.add_space(5.0);
        ui.label(
            RichText::new(format!(
                "{}: {} · {}: {ramp}",
                lang.pick("Заявок", "Orders"),
                nc.count,
                lang.pick("Порог входа", "Ramp-up")
            ))
            .size(11.4)
            .color(p.text_muted),
        );

        if !nc.top_skills.is_empty() {
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                for sk in nc.top_skills.iter().take(4) {
                    badge(ui, sk, p.text_secondary, p.bg_canvas);
                }
            });
        }

        if let Some(cluster) = cluster_opt {
            ui.add_space(7.0);
            ui.horizontal(|ui| {
                if clickable_pill(
                    ui,
                    lang.pick("Все заявки →", "Orders →"),
                    false,
                    p.accent,
                    p.accent_soft,
                    p,
                )
                .clicked()
                {
                    actions.push(UiAction::OpenCategory(cluster.archetype_id.clone()));
                }
                if clickable_pill(ui, "Learn how", true, p.cool, p.cool_soft, p).clicked() {
                    actions.push(UiAction::LearnOrder(build_cluster_handoff(cluster)));
                }
                let (pr_fg, pr_bg) = prompt_pill_colors(mode);
                if clickable_pill(
                    ui,
                    lang.pick("ИИ-промпт", "AI Prompt"),
                    false,
                    pr_fg,
                    pr_bg,
                    p,
                )
                .clicked()
                {
                    let h = build_cluster_handoff(cluster);
                    actions.push(UiAction::OpenPromptStudio(Some(
                        PromptContext::from_handoff(&h, lang),
                    )));
                }
            });
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn render_profitable_order_card(
    ui: &mut Ui,
    idx: usize,
    po: &ProfitableOrder,
    analytics: &MarketAnalytics,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let analyzed = &po.analyzed;
    let order = &analyzed.order;
    let cluster_opt = analytics
        .clusters
        .iter()
        .find(|c| c.archetype_id == analyzed.category_id);
    let (sp_fg, sp_bg) = p.sphere_colors(analyzed.sphere, mode);
    let (price_fg, price_bg) = if po.is_monthly {
        (p.cool, p.cool_soft)
    } else {
        (p.warm, p.warm_soft)
    };

    egui::Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(
            if idx < 3 { 1.2_f32 } else { 1.0_f32 },
            if idx < 3 {
                price_fg.gamma_multiply(0.45)
            } else {
                p.border
            },
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("#{}", idx + 1))
                        .font(font_bold(13.0))
                        .color(if idx < 3 { price_fg } else { p.text_muted }),
                );
                badge(ui, &po.budget_display, price_fg, price_bg);
                badge(ui, analyzed.sphere.short(lang), sp_fg, sp_bg);
                badge(ui, &order.source_name, p.text_secondary, p.bg_subtle);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if clickable_pill(ui, "Learn how", true, p.cool, p.cool_soft, p).clicked() {
                        actions.push(UiAction::LearnOrder(build_order_handoff(
                            analyzed,
                            cluster_opt,
                        )));
                    }
                    let (pr_fg, pr_bg) = prompt_pill_colors(mode);
                    if clickable_pill(
                        ui,
                        lang.pick("ИИ-промпт", "AI Prompt"),
                        false,
                        pr_fg,
                        pr_bg,
                        p,
                    )
                    .clicked()
                    {
                        let h = build_order_handoff(analyzed, cluster_opt);
                        actions.push(UiAction::OpenPromptStudio(Some(
                            PromptContext::from_handoff(&h, lang),
                        )));
                    }
                    if !order.url.is_empty()
                        && ui
                            .add(
                                egui::Button::new(
                                    RichText::new(lang.pick("Открыть ↗", "Open ↗"))
                                        .font(font_semibold(11.8))
                                        .color(p.accent),
                                )
                                .frame(false),
                            )
                            .clicked()
                    {
                        actions.push(UiAction::OpenUrl(order.url.clone()));
                    }
                });
            });

            ui.add_space(5.0);
            ui.label(
                RichText::new(&order.title)
                    .font(font_bold(13.8))
                    .color(p.text_primary),
            );
            if !order.summary.is_empty() {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(&order.summary)
                        .size(12.2)
                        .color(p.text_secondary),
                );
            }

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                let cat_lbl = archetype_title(&analyzed.category_id, &analyzed.category_title, lang);
                if clickable_pill(ui, &cat_lbl, false, sp_fg, sp_bg, p)
                    .on_hover_text(lang.pick(
                        "Перейти к этой категории",
                        "Jump to this category",
                    ))
                    .clicked()
                {
                    actions.push(UiAction::OpenCategory(analyzed.category_id.clone()));
                }
                for sk in &analyzed.required_skills {
                    if clickable_pill(ui, sk, false, p.accent, p.accent_soft, p).clicked() {
                        actions.push(UiAction::FocusSkill(sk.clone()));
                    }
                }
            });
        });
}

pub fn render_spheres_view(
    ui: &mut Ui,
    analytics: &MarketAnalytics,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    if analytics.spheres.is_empty() {
        render_empty_state(
            ui,
            lang.pick("Нет данных по сферам", "No sphere data"),
            lang.pick(
                "Сбросьте активные фильтры или нажмите «Обновить».",
                "Reset active filters or click Refresh.",
            ),
            p,
        );
        return;
    }

    let max_cnt = analytics
        .spheres
        .iter()
        .map(|s| s.count)
        .max()
        .unwrap_or(1)
        .max(1);

    ScrollArea::vertical()
        .id_salt("spheres_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (idx, sp) in analytics.spheres.iter().enumerate() {
                let (s_fg, s_bg) = p.sphere_colors(sp.sphere, mode);

                surface_frame(p, Margin::symmetric(18, 16)).show(ui, |ui| {
                    ui.set_width(ui.available_width());

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("#{}", idx + 1))
                                .font(font_bold(15.0))
                                .color(s_fg),
                        );
                        ui.label(
                            RichText::new(sp.sphere.label(lang))
                                .font(font_bold(16.5))
                                .color(p.text_primary),
                        );
                        badge(
                            ui,
                            &format!("{:.1}% {}", sp.share_pct, lang.pick("рынка", "share")),
                            s_fg,
                            s_bg,
                        );
                        badge(
                            ui,
                            &format!("{} {}/100", lang.pick("Индекс", "Index"), sp.prospect_score),
                            p.accent,
                            p.accent_soft,
                        );

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if soft_button(
                                ui,
                                lang.pick("Смотреть заявки →", "View orders →"),
                                false,
                                p,
                            )
                            .clicked()
                            {
                                actions.push(UiAction::SelectSphereAndOpenCategories(sp.sphere));
                            }
                        });
                    });

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(sp.sphere.description(lang))
                            .size(12.8)
                            .color(p.text_secondary),
                    );

                    ui.add_space(8.0);
                    soft_progress_bar(ui, sp.count as f32 / max_cnt as f32, s_fg, p.bg_subtle, 7.0);

                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}: {}  ({}: {} · {}: {})",
                                lang.pick("Всего заявок", "Total orders"),
                                sp.count,
                                lang.pick("фриланс", "freelance"),
                                sp.freelance_count,
                                lang.pick("вакансии", "jobs"),
                                sp.job_count
                            ))
                            .font(font_semibold(12.0))
                            .color(p.text_primary),
                        );
                        if let Some(proj) = sp.median_project_rub {
                            ui.label(
                                RichText::new(format!(
                                    "·  {} ~{} ₽",
                                    lang.pick("Заказ", "Project"),
                                    format_thousands(proj)
                                ))
                                .size(12.0)
                                .color(p.warm),
                            );
                        }
                        if let Some(sal) = sp.median_salary_rub {
                            ui.label(
                                RichText::new(format!(
                                    "·  {} ~{} ₽/{}",
                                    lang.pick("Штат", "Salary"),
                                    format_thousands(sal),
                                    lang.pick("мес", "mo")
                                ))
                                .size(12.0)
                                .color(p.cool),
                            );
                        }
                    });

                    if !sp.top_archetypes.is_empty() {
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(lang.pick("Частые категории:", "Top categories:"))
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                            for (title, cnt) in &sp.top_archetypes {
                                badge(
                                    ui,
                                    &format!("{title} ({cnt})"),
                                    p.text_secondary,
                                    p.bg_subtle,
                                );
                            }
                        });
                    }
                });

                ui.add_space(10.0);
            }
        });
}

pub fn render_all_orders_view(
    ui: &mut Ui,
    analytics: &MarketAnalytics,
    lang: Lang,
    mode: ThemeMode,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    if analytics.filtered_orders.is_empty() {
        render_empty_state(
            ui,
            lang.pick("Нет заказов по текущему фильтру", "No orders match filter"),
            lang.pick(
                "Очистите поиск или включите дополнительные источники.",
                "Clear search or enable additional sources.",
            ),
            p,
        );
        return;
    }

    ScrollArea::vertical()
        .id_salt("all_orders_flat_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for analyzed in &analytics.filtered_orders {
                let cluster_opt = analytics
                    .clusters
                    .iter()
                    .find(|c| c.archetype_id == analyzed.category_id);
                render_order_with_skills_card(
                    ui,
                    analyzed,
                    cluster_opt,
                    true,
                    lang,
                    mode,
                    p,
                    actions,
                );
                ui.add_space(8.0);
            }
        });
}

pub fn render_sources_view(
    ui: &mut Ui,
    snapshot: &MarketSnapshot,
    filters: &FilterState,
    lang: Lang,
    p: &Palette,
    actions: &mut Vec<UiAction>,
) {
    ScrollArea::vertical()
        .id_salt("sources_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.label(
                RichText::new(lang.pick(
                    "Программа собирает открытые ленты фриланс-бирж и API рынка труда параллельно. Вы можете отключать любые площадки для точной выборки.",
                    "Market Pulse fetches public freelance feeds and job APIs concurrently. Toggle any platform on or off to tailor your dataset.",
                ))
                .size(13.0)
                .color(p.text_secondary),
            );
            ui.add_space(10.0);

            for src in &snapshot.sources {
                let enabled = !filters.disabled_sources.contains(&src.id);
                surface_frame(p, Margin::symmetric(16, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let dot_col = if !enabled {
                            p.text_muted
                        } else if src.ok {
                            p.ok
                        } else {
                            p.danger
                        };
                        status_dot(ui, dot_col, 4.5);
                        ui.label(
                            RichText::new(&src.name)
                                .font(font_bold(14.5))
                                .color(p.text_primary),
                        );
                        badge(
                            ui,
                            src.market.plural(lang),
                            if src.market == MarketKind::Freelance {
                                p.accent
                            } else {
                                p.cool
                            },
                            if src.market == MarketKind::Freelance {
                                p.accent_soft
                            } else {
                                p.cool_soft
                            },
                        );
                        badge(ui, src.region.label(lang), p.text_secondary, p.bg_subtle);

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let toggle_lbl = if enabled {
                                lang.pick("Включён", "Enabled")
                            } else {
                                lang.pick("Выключен", "Disabled")
                            };
                            if clickable_pill(ui, toggle_lbl, enabled, p.accent, p.accent_soft, p)
                                .clicked()
                            {
                                actions.push(UiAction::ToggleSource(src.id.clone()));
                            }
                            if !src.url.is_empty()
                                && ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(lang.pick("Сайт ↗", "Site ↗"))
                                                .font(font_semibold(12.0))
                                                .color(p.text_secondary),
                                        )
                                        .frame(false),
                                    )
                                    .clicked()
                            {
                                actions.push(UiAction::OpenUrl(src.url.clone()));
                            }
                            ui.label(
                                RichText::new(format!(
                                    "{} {} · {} {}",
                                    src.fetched_count,
                                    lang.pick("заявок", "orders"),
                                    src.duration_ms,
                                    lang.pick("мс", "ms")
                                ))
                                .size(12.0)
                                .color(p.text_muted),
                            );
                        });
                    });

                    if let Some(err) = &src.error {
                        ui.add_space(6.0);
                        badge(
                            ui,
                            &format!("{}: {err}", lang.pick("Статус", "Status")),
                            p.danger,
                            p.danger_soft,
                        );
                    }
                });
                ui.add_space(8.0);
            }
        });
}

fn render_empty_state(ui: &mut Ui, title: &str, subtitle: &str, p: &Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(64.0);
        ui.label(
            RichText::new(title)
                .font(font_bold(16.0))
                .color(p.text_primary),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(subtitle)
                .size(13.0)
                .color(p.text_secondary),
        );
    });
}
