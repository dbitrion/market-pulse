use crate::models::{Budget, MarketKind, MarketSnapshot, RawOrder, Region, SourceStatus};
use crate::sources::{make_order_id, now_ts};
use std::path::PathBuf;

pub fn cache_file_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("market-pulse").join("snapshot.json");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".cache")
                .join("market-pulse")
                .join("snapshot.json");
        }
    }
    PathBuf::from(".market-pulse-cache.json")
}

pub fn load_cached_snapshot() -> Option<MarketSnapshot> {
    let path = cache_file_path();
    let bytes = std::fs::read(path).ok()?;
    let snap: MarketSnapshot = serde_json::from_slice(&bytes).ok()?;
    if snap.orders.is_empty() {
        return None;
    }
    Some(snap)
}

pub fn save_cached_snapshot(snapshot: &MarketSnapshot) -> anyhow::Result<PathBuf> {
    let path = cache_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec_pretty(snapshot)?;
    std::fs::write(&path, data)?;
    Ok(path)
}

/// Transparently marked offline baseline shown immediately while the first live network
/// refresh runs (or when the user starts the app without internet access).
pub fn offline_baseline_snapshot() -> MarketSnapshot {
    let ts = now_ts();

    let rows: &[(&str, &str, &str, &str, MarketKind, Region, Option<(u64, u64, bool)>, &[&str])] = &[
        (
            "Сделать красивое превью на видео YouTube для техно-канала (постоянный поток)",
            "Нужен дизайнер обложек в Photoshop/Figma, 3–4 кликабельных превью в неделю, высокий CTR.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((3_000, 5_000, false)), &["Photoshop", "YouTube", "Превью"],
        ),
        (
            "YouTube Thumbnail Designer for weekly educational videos",
            "Looking for a reliable thumbnail artist to design clean, high-CTR video covers in Photoshop.",
            "freelancer", "Freelancer.com", MarketKind::Freelance, Region::Global, Some((4_500, 9_000, false)), &["Photoshop", "YouTube", "Thumbnail"],
        ),
        (
            "Дизайн обложки для видео и оформление YouTube канала под ключ",
            "Шапка канала, 5 шаблонов превью для роликов и Shorts в едином стиле.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((8_000, 15_000, false)), &["Figma", "YouTube", "Дизайн"],
        ),
        (
            "Написать код для автопоиска в БД SQL (PostgreSQL + триграммы)",
            "Таблица каталога на 400 тыс. позиций, нужен быстрый автопоиск с опечатками и оптимизация индексов.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((18_000, 35_000, false)), &["SQL", "PostgreSQL", "Python"],
        ),
        (
            "Оптимизация медленных SQL-запросов и полнотекстовый поиск по базе MySQL",
            "Ускорить аналитические выборки, пересмотреть индексы и настроить поиск по базе клиентов.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((15_000, 28_000, false)), &["SQL", "MySQL"],
        ),
        (
            "SQL Database Engineer / PostgreSQL Developer (удалённо)",
            "Проектирование схем БД, оптимизация запросов, хранимые процедуры, ClickHouse.",
            "hh_ru", "HeadHunter (hh.ru)", MarketKind::Job, Region::Cis, Some((160_000, 230_000, true)), &["SQL", "PostgreSQL", "ClickHouse"],
        ),
        (
            "Разработать Telegram-бота на Python (aiogram) с оплатой и админкой",
            "Бот для записи клиентов, выдачи доступа в закрытый канал и уведомлений в Google Sheets.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((20_000, 40_000, false)), &["Python", "Telegram", "aiogram"],
        ),
        (
            "Создать Telegram Mini App каталог с корзиной и оплатой",
            "Мини-приложение внутри Telegram для магазина, интеграция с Telegram Bot API и БД.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((35_000, 65_000, false)), &["Telegram", "React", "Python"],
        ),
        (
            "Чат-бот в Telegram + интеграция с amoCRM",
            "Автоматическая квалификация заявок через бота и передача лидов в воронку CRM.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((15_000, 30_000, false)), &["Telegram", "amoCRM"],
        ),
        (
            "Оформить инфографику для карточки товара Wildberries (7 слайдов)",
            "Нужна продающая инфографика и ретушь фото для нового товара на WB и Ozon.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((4_000, 8_000, false)), &["Figma", "Wildberries", "Инфографика"],
        ),
        (
            "Дизайнер карточек товаров для Ozon и Wildberries (удалённо)",
            "Регулярное создание инфографики, rich-контента и обновление визуала SKU.",
            "hh_ru", "HeadHunter (hh.ru)", MarketKind::Job, Region::Cis, Some((70_000, 110_000, true)), &["Figma", "Photoshop", "Ozon"],
        ),
        (
            "Монтаж видео Reels и YouTube Shorts с динамичными субтитрами",
            "15 вертикальных роликов в месяц, саунд-дизайн, цветокоррекция в Premiere Pro или CapCut.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((25_000, 40_000, false)), &["Premiere Pro", "Reels", "Shorts"],
        ),
        (
            "Short-form Video Editor (YouTube Shorts, TikTok, Motion Graphics)",
            "Fast-paced editing in Premiere Pro / After Effects / DaVinci Resolve for creator brand.",
            "freelancer", "Freelancer.com", MarketKind::Freelance, Region::Global, Some((18_000, 38_000, false)), &["After Effects", "Premiere Pro"],
        ),
        (
            "Сделать лендинг под ключ на Tilda Zero Block",
            "Адаптивный продающий сайт для студии дизайна, подключение форм, Метрики и домена.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((20_000, 45_000, false)), &["Tilda", "HTML", "CSS"],
        ),
        (
            "Разработка интернет-магазина на WordPress / WooCommerce",
            "Каталог, фильтры, онлайн-оплата, адаптивная вёрстка по готовому макету Figma.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((35_000, 70_000, false)), &["WordPress", "WooCommerce"],
        ),
        (
            "Написать парсер цен конкурентов на Python (Playwright + Excel)",
            "Ежедневный сбор данных с 5 сайтов, выгрузка в Google Sheets и уведомление в Telegram.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((12_000, 25_000, false)), &["Python", "Playwright", "Парсинг"],
        ),
        (
            "Автоматизация заявок и интеграции API через n8n",
            "Связать формы сайта, Telegram, почту и таблицы через webhooks в n8n.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((15_000, 30_000, false)), &["n8n", "API"],
        ),
        (
            "Python Web Scraping & Data Extraction Specialist",
            "Build reliable crawler with Scrapy/Playwright for e-commerce catalog monitoring.",
            "freelancer", "Freelancer.com", MarketKind::Freelance, Region::Global, Some((20_000, 48_000, false)), &["Python", "Scraping"],
        ),
        (
            "Внедрение AI-ассистента с поиском по базе знаний (RAG + LLM)",
            "Чат-консультант на OpenAI/Gemini API с ответами строго по PDF-регламентам компании.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((45_000, 95_000, false)), &["Python", "LLM", "RAG"],
        ),
        (
            "AI Engineer / LLM Agents Developer (Remote)",
            "Build production AI agents, prompt pipelines, RAG evaluation, Python & FastAPI.",
            "remotive", "Remotive", MarketKind::Job, Region::Global, Some((320_000, 480_000, true)), &["AI", "LLM", "Python", "FastAPI"],
        ),
        (
            "UI/UX дизайн веб-сервиса и личного кабинета в Figma",
            "Проектирование 15 экранов SaaS-панели, Auto Layout и компонентная дизайн-система.",
            "habr_freelance", "Хабр Фриланс", MarketKind::Freelance, Region::Cis, Some((40_000, 80_000, false)), &["Figma", "UI/UX"],
        ),
        (
            "Product Designer (UI/UX, Figma) — удалённо",
            "Развитие пользовательских сценариев, дизайн-система, прототипирование и юзабилити-тесты.",
            "hh_ru", "HeadHunter (hh.ru)", MarketKind::Job, Region::Cis, Some((150_000, 220_000, true)), &["Figma", "UI/UX"],
        ),
        (
            "Frontend-разработчик (React, TypeScript, Next.js)",
            "Разработка клиентской части маркетплейса, интеграция REST API, оптимизация загрузки.",
            "hh_ru", "HeadHunter (hh.ru)", MarketKind::Job, Region::Cis, Some((170_000, 260_000, true)), &["React", "TypeScript", "Next.js"],
        ),
        (
            "Senior Backend Engineer (Go / Rust / PostgreSQL)",
            "Высоконагруженные микросервисы, REST/gRPC API, PostgreSQL, Redis, Docker.",
            "habr_career", "Хабр Карьера", MarketKind::Job, Region::Cis, Some((240_000, 360_000, true)), &["Go", "Rust", "PostgreSQL", "Docker"],
        ),
        (
            "Настроить рекламную кампанию в Яндекс Директ и Метрике",
            "Сбор семантики, запуск поиска и РСЯ, настройка целей и еженедельная оптимизация CPL.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((18_000, 35_000, false)), &["Яндекс Директ", "SEO"],
        ),
        (
            "Аналитик данных / BI-разработчик (SQL, Power BI, DataLens)",
            "Построение управленческих дашбордов продаж, автоматизация отчётов Excel/Google Sheets.",
            "hh_ru", "HeadHunter (hh.ru)", MarketKind::Job, Region::Cis, Some((130_000, 195_000, true)), &["SQL", "Power BI", "Excel"],
        ),
        (
            "Разработчик 1С / интеграция Битрикс24 и МойСклад",
            "Настройка двустороннего обмена заказами, воронками CRM и складскими остатками.",
            "hh_ru", "HeadHunter (hh.ru)", MarketKind::Job, Region::Cis, Some((160_000, 240_000, true)), &["1С", "Битрикс24", "CRM"],
        ),
        (
            "DevOps-инженер: CI/CD, Docker Compose и автодеплой GitLab CI",
            "Настройка пайплайнов сборки, Docker-контейнеризация микросервисов и автоматический деплой.",
            "habr_career", "Хабр Карьера", MarketKind::Job, Region::Cis, Some((210_000, 310_000, true)), &["Docker", "GitLab CI", "CI/CD"],
        ),
        (
            "Senior Cloud / Kubernetes DevOps Engineer (Terraform, AWS, Helm)",
            "Оркестрация кластеров Kubernetes, инфраструктура как код на Terraform и Ansible, облако AWS/GCP.",
            "remotive", "Remotive", MarketKind::Job, Region::Global, Some((360_000, 540_000, true)), &["Kubernetes", "Terraform", "AWS", "Helm"],
        ),
        (
            "Настройка Linux VPS-сервера, Nginx, SSL и мониторинга Prometheus + Grafana",
            "Перенести продакшен-проект на выделенный Linux-сервер, настроить бэкапы и алерты SRE.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((22_000, 45_000, false)), &["Linux", "Nginx", "Prometheus", "Grafana"],
        ),
        (
            "DevSecOps / Инженер информационной безопасности и пентест веб-приложений",
            "Аудит безопасности API, OWASP, SIEM, настройка WAF и интеграция сканеров в CI/CD.",
            "habr_career", "Хабр Карьера", MarketKind::Job, Region::Cis, Some((260_000, 390_000, true)), &["DevSecOps", "Pentest", "OWASP"],
        ),
        (
            "QA-инженер / Автоматизация тестирования (Playwright, Pytest, SDET)",
            "Написание E2E и API-автотестов на Playwright + Pytest, отчёты Allure и прогон в CI.",
            "hh_ru", "HeadHunter (hh.ru)", MarketKind::Job, Region::Cis, Some((150_000, 230_000, true)), &["QA Automation", "Playwright", "Pytest"],
        ),
        (
            "3D-визуализация товаров и интерьеров (3ds Max, Corona, 4K рендер)",
            "Фотореалистичная предметная визуализация линейки косметики и 2 интерьерных сцен для рекламы.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((28_000, 65_000, false)), &["3ds Max", "Corona", "3D-визуализация"],
        ),
        (
            "3D-моделирование персонажа и игровых ассетов в Blender / ZBrush",
            "Скульптинг, ретопология, UV-развёртка и PBR-текстурирование 5 low-poly моделей.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((24_000, 52_000, false)), &["Blender", "ZBrush", "3D моделирование"],
        ),
        (
            "Unity / Unreal Engine Game Developer (C# / мультиплеер)",
            "Разработка игровой механики, UI и оптимизация мобильной 3D-игры на Unity.",
            "freelancer", "Freelancer.com", MarketKind::Freelance, Region::Global, Some((55_000, 120_000, false)), &["Unity", "GameDev", "C#"],
        ),
        (
            "Data Engineer (Airflow, dbt, ClickHouse, Kafka)",
            "Построение корпоративного DWH и потоковых ETL-пайплайнов на Python, Spark и Airflow.",
            "habr_career", "Хабр Карьера", MarketKind::Job, Region::Cis, Some((250_000, 380_000, true)), &["Airflow", "ClickHouse", "Kafka", "SQL"],
        ),
        (
            "Копирайтер / сценарист для Telegram-канала и YouTube",
            "Написание экспертных статей, сценариев роликов и редактура контент-плана.",
            "fl_ru", "FL.ru", MarketKind::Freelance, Region::Cis, Some((15_000, 30_000, false)), &["Копирайтинг", "Сценарии"],
        ),
        (
            "Flutter Mobile Developer (iOS & Android)",
            "Разработка клиентского приложения доставки на Flutter/Dart с оплатой и push-уведомлениями.",
            "remoteok", "RemoteOK", MarketKind::Job, Region::Global, Some((260_000, 390_000, true)), &["Flutter", "iOS", "Android"],
        ),
    ];

    let orders: Vec<RawOrder> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let budget = r.6.map(|(mn, mx, monthly)| Budget {
                min_rub: Some(mn),
                max_rub: Some(mx),
                is_monthly: monthly,
                raw: format!("{mn}–{mx} ₽"),
            });
            RawOrder {
                id: make_order_id(r.2, "", r.0),
                title: r.0.to_string(),
                summary: r.1.to_string(),
                source_id: r.2.to_string(),
                source_name: r.3.to_string(),
                market: r.4,
                region: r.5,
                url: String::new(),
                budget,
                tags: r.7.iter().map(|t| t.to_string()).collect(),
                published_ts: ts - (i as i64 * 420),
            }
        })
        .collect();

    let sources = vec![
        SourceStatus {
            id: "habr_freelance".into(),
            name: "Хабр Фриланс".into(),
            url: "https://freelance.habr.com/tasks".into(),
            market: MarketKind::Freelance,
            region: Region::Cis,
            ok: true,
            fetched_count: orders.iter().filter(|o| o.source_id == "habr_freelance").count(),
            duration_ms: 0,
            error: Some("Базовый офлайн-срез до обновления".into()),
        },
        SourceStatus {
            id: "fl_ru".into(),
            name: "FL.ru".into(),
            url: "https://www.fl.ru/projects/".into(),
            market: MarketKind::Freelance,
            region: Region::Cis,
            ok: true,
            fetched_count: orders.iter().filter(|o| o.source_id == "fl_ru").count(),
            duration_ms: 0,
            error: Some("Базовый офлайн-срез до обновления".into()),
        },
        SourceStatus {
            id: "freelancer".into(),
            name: "Freelancer.com".into(),
            url: "https://www.freelancer.com/jobs/".into(),
            market: MarketKind::Freelance,
            region: Region::Global,
            ok: true,
            fetched_count: orders.iter().filter(|o| o.source_id == "freelancer").count(),
            duration_ms: 0,
            error: Some("Базовый офлайн-срез до обновления".into()),
        },
        SourceStatus {
            id: "hh_ru".into(),
            name: "HeadHunter (hh.ru)".into(),
            url: "https://hh.ru".into(),
            market: MarketKind::Job,
            region: Region::Cis,
            ok: true,
            fetched_count: orders.iter().filter(|o| o.source_id == "hh_ru").count(),
            duration_ms: 0,
            error: Some("Базовый офлайн-срез до обновления".into()),
        },
    ];

    MarketSnapshot {
        fetched_at_ts: ts,
        is_offline_baseline: true,
        orders,
        sources,
    }
}
