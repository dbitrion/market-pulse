use crate::models::{format_thousands, MarketAnalytics, MarketSnapshot};
use std::path::{Path, PathBuf};

pub fn render_markdown(analytics: &MarketAnalytics, snapshot: &MarketSnapshot) -> String {
    let mut md = String::new();
    md.push_str("# Пульс Рынка — Отчёт по актуальному спросу\n\n");

    let mode_label = if snapshot.is_offline_baseline {
        "Базовый офлайн-срез"
    } else {
        "Живые данные с открытых площадок"
    };
    md.push_str(&format!(
        "- **Режим:** {mode_label}\n- **Проанализировано заявок:** {} (фриланс: {}, вакансии: {})\n- **Активных источников:** {}\n\n",
        analytics.total_orders,
        analytics.freelance_orders,
        analytics.job_orders,
        snapshot.sources.iter().filter(|s| s.ok).count()
    ));

    md.push_str("## Топ самых частых заявок\n\n");
    md.push_str("| # | Запрос клиентов | Сфера | Заявок | Доля | Ориентир оплаты | Порог входа | Индекс |\n");
    md.push_str("|---:|---|---|---:|---:|---|---|---:|\n");

    for (i, c) in analytics.clusters.iter().enumerate() {
        let budget = match (c.median_project_rub, c.median_salary_rub) {
            (Some(p), Some(s)) => format!("~{} ₽ / ~{} ₽/мес", format_thousands(p), format_thousands(s)),
            (Some(p), None) => format!("~{} ₽ за заказ", format_thousands(p)),
            (None, Some(s)) => format!("~{} ₽/мес", format_thousands(s)),
            (None, None) => "—".to_string(),
        };
        md.push_str(&format!(
            "| {} | **{}** | {} | {} | {:.1}% | {} | {} ({}) | {}/100 |\n",
            i + 1,
            c.title,
            c.sphere.short_ru(),
            c.count,
            c.share_pct,
            budget,
            c.entry_level.short_ru(),
            c.time_to_start,
            c.prospect_score
        ));
    }

    if !analytics.profitable_projects.is_empty() || !analytics.profitable_salaries.is_empty() {
        md.push_str("\n## Самое прибыльное дело (Топ по бюджетам)\n\n");
        if !analytics.profitable_projects.is_empty() {
            md.push_str("### Самые дорогие фриланс-заказы (за проект)\n");
            for (i, po) in analytics.profitable_projects.iter().take(10).enumerate() {
                md.push_str(&format!(
                    "{}. **{}** — {} (`{}` · {})\n",
                    i + 1,
                    po.budget_display,
                    po.analyzed.order.title,
                    po.analyzed.order.source_name,
                    po.analyzed.sphere.short_ru()
                ));
            }
            md.push('\n');
        }
        if !analytics.profitable_salaries.is_empty() {
            md.push_str("### Самые высокие ставки / вакансии (в месяц)\n");
            for (i, po) in analytics.profitable_salaries.iter().take(10).enumerate() {
                md.push_str(&format!(
                    "{}. **{}** — {} (`{}` · {})\n",
                    i + 1,
                    po.budget_display,
                    po.analyzed.order.title,
                    po.analyzed.order.source_name,
                    po.analyzed.sphere.short_ru()
                ));
            }
            md.push('\n');
        }
    }

    md.push_str("\n## Сферы развития по объёму спроса\n\n");
    for (i, sp) in analytics.spheres.iter().enumerate() {
        md.push_str(&format!(
            "{}. **{}** — {} заявок ({:.1}%, фриланс: {}, вакансии: {}, индекс: {}/100)\n",
            i + 1,
            sp.sphere.label_ru(),
            sp.count,
            sp.share_pct,
            sp.freelance_count,
            sp.job_count,
            sp.prospect_score
        ));
    }

    if !analytics.trending_keywords.is_empty() {
        md.push_str("\n## Горячие навыки и технологии\n\n");
        let list: Vec<String> = analytics
            .trending_keywords
            .iter()
            .take(15)
            .map(|(k, v)| format!("`{k}` ({v})"))
            .collect();
        md.push_str(&list.join(" · "));
        md.push('\n');
    }

    md.push_str("\n## Примеры свежих заявок по лидирующим направлениям\n\n");
    for c in analytics.clusters.iter().take(6) {
        md.push_str(&format!("### {}\n", c.title));
        for ao in c.orders.iter().take(5) {
            let o = &ao.order;
            let budget_str = o
                .budget
                .as_ref()
                .map(|b| format!(" — *{}*", b.format_compact_rub()))
                .unwrap_or_default();
            let skills_str = if ao.required_skills.is_empty() {
                String::new()
            } else {
                format!(" · Навыки: {}", ao.required_skills.join(", "))
            };
            if !o.url.is_empty() {
                md.push_str(&format!(
                    "- [{}]({}) (`{}`){}{}\n",
                    o.title, o.url, o.source_name, budget_str, skills_str
                ));
            } else {
                md.push_str(&format!(
                    "- {} (`{}`){}{}\n",
                    o.title, o.source_name, budget_str, skills_str
                ));
            }
        }
        md.push('\n');
    }

    md
}

pub fn save_markdown_to(
    path: &Path,
    analytics: &MarketAnalytics,
    snapshot: &MarketSnapshot,
) -> anyhow::Result<PathBuf> {
    let content = render_markdown(analytics, snapshot);
    std::fs::write(path, content)?;
    Ok(path.to_path_buf())
}

pub fn save_default_markdown(
    analytics: &MarketAnalytics,
    snapshot: &MarketSnapshot,
) -> anyhow::Result<PathBuf> {
    let target = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("market-pulse-report.md");
    save_markdown_to(&target, analytics, snapshot)
}
