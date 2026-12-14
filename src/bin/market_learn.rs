use clap::Parser;
use market_pulse_core::i18n::Lang;
use market_pulse_core::learn::prompt_studio::{run_prompt_studio_gui, PromptStudioLaunchConfig};
use market_pulse_core::learn::ui::{run_learn_gui, LearnLaunchConfig, LearnTab};
use market_pulse_core::ui::theme::ThemeMode;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "market-learn",
    version,
    about = "Пульс Знаний / Pulse Learn — дочерний навигатор обучения и генератор ИИ-промптов для Пульса Рынка"
)]
struct LearnCli {
    /// Режим окна: order | library | blueprint | prompt
    #[arg(long, default_value = "order")]
    mode: String,

    /// Язык интерфейса: ru | en
    #[arg(long, default_value = "ru")]
    lang: String,

    /// Тема оформления: light | dark
    #[arg(long, default_value = "light")]
    theme: String,

    /// Путь к JSON-файлу передачи выбранной заявки из market-pulse
    #[arg(long)]
    handoff: Option<PathBuf>,

    /// Путь к JSON-файлу контекста для отдельного окна генератора ИИ-промптов
    #[arg(long)]
    prompt_context: Option<PathBuf>,

    /// Проверить актуальность всех обучающих ссылок в консоли и вывести проблемные
    #[arg(long)]
    check_links: bool,
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    market_pulse_core::learn::install_crash_logger("market-learn");
    let cli = LearnCli::parse();

    if cli.check_links {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        let urls = market_pulse_core::learn::link_check::collect_catalog_urls(None);
        println!("Проверяем {} уникальных обучающих ссылок...", urls.len());
        let report = rt.block_on(market_pulse_core::learn::link_check::check_urls_batch(urls));
        let _ = market_pulse_core::learn::link_check::save_link_health_cache(&report);
        let (ok, restricted, bad) = report.counts();
        println!("Итого: OK={ok}, Только в браузере (403/429)={restricted}, Проблемных={bad}\n");
        let mut items: Vec<_> = report.results.iter().collect();
        items.sort_by(|a, b| a.0.cmp(b.0));
        for (url, health) in items {
            if !health.is_ok() {
                println!(
                    "  [{:<22}] {}  -- {}",
                    health.short_badge(Lang::Ru),
                    url,
                    health.detail(Lang::Ru)
                );
            }
        }
        return Ok(());
    }

    let lang = Lang::from_code(&cli.lang);
    let theme = match cli.theme.trim().to_lowercase().as_str() {
        "dark" => ThemeMode::SoftDark,
        _ => ThemeMode::SoftLight,
    };

    let mode_norm = cli.mode.trim().to_lowercase();
    if matches!(mode_norm.as_str(), "prompt" | "ai" | "prompt-studio") {
        if let Err(e) = run_prompt_studio_gui(PromptStudioLaunchConfig {
            lang,
            theme,
            context_path: cli.prompt_context,
        }) {
            market_pulse_core::learn::log_diagnostic(
                "market-prompt",
                &format!("GUI error: {e}"),
            );
            return Err(anyhow::anyhow!(
                "Ошибка запуска генератора ИИ-промптов: {e}"
            ));
        }
        return Ok(());
    }

    let initial_tab = match mode_norm.as_str() {
        "blueprint" | "code" | "docs" => LearnTab::Blueprint,
        "library" | "skills" => LearnTab::SkillLibrary,
        _ => LearnTab::OrderPlan,
    };

    if let Err(e) = run_learn_gui(LearnLaunchConfig {
        initial_tab,
        lang,
        theme,
        handoff_path: cli.handoff,
    }) {
        market_pulse_core::learn::log_diagnostic("market-learn", &format!("GUI error: {e}"));
        return Err(anyhow::anyhow!("Ошибка запуска market-learn: {e}"));
    }
    Ok(())
}
