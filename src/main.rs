use clap::Parser;
use market_pulse_core::analytics::analyze_market;
use market_pulse_core::cache;
use market_pulse_core::export;
use market_pulse_core::i18n::Lang;
use market_pulse_core::models::{format_thousands, FilterState, MarketKind, Region};
use market_pulse_core::sources;
use market_pulse_core::ui;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "market-pulse",
    version,
    about = "Пульс Рынка / Market Pulse — анализ актуальных заявок во фрилансе и на рынке труда"
)]
struct Cli {
    /// Запустить в консольном режиме без GUI и вывести сводку актуального спроса
    #[arg(long)]
    cli: bool,

    /// Использовать только локальный кэш / базовый срез без сетевых запросов
    #[arg(long)]
    offline: bool,

    /// Язык интерфейса: ru | en
    #[arg(long, default_value = "ru")]
    lang: String,

    /// Экспортировать аналитический отчёт в Markdown-файл
    #[arg(long, value_name = "FILE")]
    export: Option<PathBuf>,

    /// Фильтр в CLI-режиме: freelance | job
    #[arg(long)]
    market: Option<String>,

    /// Фильтр региона в CLI-режиме: cis | global
    #[arg(long)]
    region: Option<String>,

    /// Поисковый запрос в CLI-режиме
    #[arg(short, long)]
    query: Option<String>,
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    market_pulse_core::learn::install_crash_logger("market-pulse");
    let cli = Cli::parse();

    if cli.cli || cli.export.is_some() {
        run_headless(cli)
    } else {
        let lang = Lang::from_code(&cli.lang);
        if let Err(e) = ui::run_gui(cli.offline, lang) {
            market_pulse_core::learn::log_diagnostic("market-pulse", &format!("GUI error: {e}"));
            return Err(anyhow::anyhow!("Ошибка запуска интерфейса: {e}"));
        }
        Ok(())
    }
}

fn run_headless(cli: Cli) -> anyhow::Result<()> {
    let snapshot = if cli.offline {
        cache::load_cached_snapshot().unwrap_or_else(cache::offline_baseline_snapshot)
    } else {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        let fresh = rt.block_on(sources::fetch_all_sources());
        if !fresh.orders.is_empty() {
            let _ = cache::save_cached_snapshot(&fresh);
            fresh
        } else {
            cache::load_cached_snapshot().unwrap_or_else(cache::offline_baseline_snapshot)
        }
    };

    let mut filters = FilterState::default();
    if let Some(q) = cli.query {
        filters.query = q;
    }
    if let Some(m) = cli.market.as_deref() {
        filters.market = match m.to_lowercase().as_str() {
            "freelance" | "фриланс" => Some(MarketKind::Freelance),
            "job" | "jobs" | "вакансии" => Some(MarketKind::Job),
            _ => None,
        };
    }
    if let Some(r) = cli.region.as_deref() {
        filters.region = match r.to_lowercase().as_str() {
            "cis" | "ru" | "рф" => Some(Region::Cis),
            "global" | "мир" => Some(Region::Global),
            _ => None,
        };
    }

    let report = analyze_market(&snapshot, &filters);

    if let Some(path) = cli.export {
        export::save_markdown_to(&path, &report, &snapshot)?;
        println!("Отчёт сохранён: {}", path.display());
    }

    let ok_sources = snapshot.sources.iter().filter(|s| s.ok).count();
    println!(
        "\nПульс Рынка · {} заявок (фриланс: {}, вакансии: {}) · источников онлайн: {}/{}\n",
        report.total_orders,
        report.freelance_orders,
        report.job_orders,
        ok_sources,
        snapshot.sources.len()
    );

    println!("Топ самых частых заявок:");
    for (idx, c) in report.clusters.iter().take(12).enumerate() {
        let pay = match (c.median_project_rub, c.median_salary_rub) {
            (Some(p), Some(s)) => {
                format!("~{} ₽ / ~{} ₽/мес", format_thousands(p), format_thousands(s))
            }
            (Some(p), None) => format!("~{} ₽ за заказ", format_thousands(p)),
            (None, Some(s)) => format!("~{} ₽/мес", format_thousands(s)),
            (None, None) => "по договорённости".to_string(),
        };
        println!(
            "  {:>2}. {} — {} ({:.1}%) · {} · {} · индекс {}/100",
            idx + 1,
            c.title,
            c.count,
            c.share_pct,
            pay,
            c.entry_level.short_ru(),
            c.prospect_score
        );
    }

    println!("\nЛидирующие сферы развития:");
    for (idx, sp) in report.spheres.iter().enumerate() {
        println!(
            "  {}. {} — {} заявок ({:.1}%) · фриланс {} / вакансии {}",
            idx + 1,
            sp.sphere.label_ru(),
            sp.count,
            sp.share_pct,
            sp.freelance_count,
            sp.job_count
        );
    }

    if !report.trending_keywords.is_empty() {
        let kw: Vec<String> = report
            .trending_keywords
            .iter()
            .take(10)
            .map(|(k, n)| format!("{k} ({n})"))
            .collect();
        println!("\nЧастые навыки: {}", kw.join(" · "));
    }

    println!("\nСтатус источников:");
    for s in &snapshot.sources {
        let mark = if s.ok { "OK" } else { "--" };
        let extra = s
            .error
            .as_deref()
            .map(|e| format!(" ({e})"))
            .unwrap_or_default();
        println!(
            "  [{mark}] {:<20} {:>3} заявок  {:>4} мс{}",
            s.name, s.fetched_count, s.duration_ms, extra
        );
    }

    Ok(())
}
