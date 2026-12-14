use crate::i18n::Lang;
use crate::learn::catalog::{ResourceItem, ResourceKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlueprintSection {
    Architecture,
    CodeMap,
    Engineering,
    Replicate,
    Surpass,
}

impl BlueprintSection {
    pub const ALL: [BlueprintSection; 5] = [
        BlueprintSection::Architecture,
        BlueprintSection::CodeMap,
        BlueprintSection::Engineering,
        BlueprintSection::Replicate,
        BlueprintSection::Surpass,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (BlueprintSection::Architecture, Lang::Ru) => "1. Архитектура и поток данных",
            (BlueprintSection::Architecture, Lang::En) => "1. Architecture & Data Flow",
            (BlueprintSection::CodeMap, Lang::Ru) => "2. Карта файлов и модулей",
            (BlueprintSection::CodeMap, Lang::En) => "2. Codebase Module Map",
            (BlueprintSection::Engineering, Lang::Ru) => "3. Инженерные решения",
            (BlueprintSection::Engineering, Lang::En) => "3. Engineering Deep-Dive",
            (BlueprintSection::Replicate, Lang::Ru) => "4. Как повторить этот код",
            (BlueprintSection::Replicate, Lang::En) => "4. How to Replicate This App",
            (BlueprintSection::Surpass, Lang::Ru) => "5. Как превзойти этот код",
            (BlueprintSection::Surpass, Lang::En) => "5. How to Surpass This Code",
        }
    }
}

pub struct PipelineStage {
    pub step: &'static str,
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub desc_ru: &'static str,
    pub desc_en: &'static str,
    pub tech: &'static str,
}

pub const PIPELINE_STAGES: &[PipelineStage] = &[
    PipelineStage {
        step: "01",
        title_ru: "Параллельный сбор с 9 площадок",
        title_en: "Concurrent Multi-Source Ingestion",
        desc_ru: "Асинхронный оркестратор запускает запросы к RSS-лентам (FL.ru, Хабр Карьера, We Work Remotely) и JSON API (Freelancer.com, Himalayas, RemoteOK, Remotive, Jobicy, Arbeitnow) одновременно через tokio::JoinSet с таймаутами и изоляцией ошибок.",
        desc_en: "An async orchestrator queries RSS feeds (FL.ru, Habr Career, We Work Remotely) and JSON APIs (Freelancer.com, Himalayas, RemoteOK, Remotive, Jobicy, Arbeitnow) simultaneously via tokio::JoinSet with per-source timeouts and fault isolation.",
        tech: "tokio · reqwest (rustls) · quick-xml · serde_json",
    },
    PipelineStage {
        step: "02",
        title_ru: "Очистка HTML, валют и дедупликация",
        title_en: "HTML Cleaning, Budget Parsing & Dedup",
        desc_ru: "Удаляются HTML-теги и сущности, выравнивается кодировка, извлекаются и нормализуются бюджеты (₽ / $ / € / годовые → месячные / почасовые → проектные) с защитой от шума вроде «$3B valuation». Дубли отсекаются по FNV-1a хешу.",
        desc_en: "Strips HTML tags/entities, fixes mojibake, extracts and normalizes budgets (RUB/USD/EUR, annual→monthly, hourly→project) while filtering noise like '$3B valuation'. Deduplicates via stable FNV-1a hashing.",
        tech: "regex · OnceLock · jiff · FNV-1a",
    },
    PipelineStage {
        step: "03",
        title_ru: "Билингвальная классификация и навыки",
        title_en: "Bilingual Intent Classification & Skills",
        desc_ru: "Движок оценивает каждую заявку по взвешенным правилам (заголовок ×3, теги ×2, описание ×1) с учётом границ слов (ExactWord / WordPrefix / Phrase), распределяет 100% заявок по 36 категориям (включая подразделы DevOps, 3D, QA, Data) и вычисляет требуемые навыки, медианы и индекс перспективности.",
        desc_en: "Scores every posting with weighted rules (title ×3, tags ×2, body ×1) using Unicode word-boundary matching (ExactWord / WordPrefix / Phrase), assigns 100% of orders across 36 categories (including DevOps, 3D, QA, and Data sub-tracks), and computes skills, medians, and prospect scores.",
        tech: "Zero-alloc Unicode matcher · Median stats",
    },
    PipelineStage {
        step: "04",
        title_ru: "Мгновенный локальный кэш + Двойной нативный GUI",
        title_en: "Instant Local Cache + Dual Native GUI",
        desc_ru: "Срез сохраняется в ~/.cache/market-pulse/snapshot.json для старта за 0 мс. Главный бинарник market-pulse (eframe/egui) передаёт выбранную заявку через JSON-handoff в дочернее приложение market-learn со своим интерфейсом обучения и планами.",
        desc_en: "Snapshots persist to ~/.cache/market-pulse/snapshot.json for instant startup. The main market-pulse binary hands off any clicked posting via structured JSON to the sibling market-learn companion GUI.",
        tech: "eframe · egui · Shared Rust lib · Process IPC",
    },
];

pub struct ModuleCard {
    pub path: &'static str,
    pub role_ru: &'static str,
    pub role_en: &'static str,
    pub why_ru: &'static str,
    pub why_en: &'static str,
}

pub const CODE_MODULES: &[ModuleCard] = &[
    ModuleCard {
        path: "src/models.rs",
        role_ru: "Доменные структуры данных и контракты",
        role_en: "Core domain types & IPC contracts",
        why_ru: "Единый источник правды: RawOrder, Budget, AnalyzedOrder, ClusterReport, MarketSnapshot и LearnHandoff для передачи данных между двумя приложениями.",
        why_en: "Single source of truth: RawOrder, Budget, AnalyzedOrder, ClusterReport, MarketSnapshot, and LearnHandoff shared across both binaries.",
    },
    ModuleCard {
        path: "src/sources/mod.rs + rss.rs + freelancer.rs + remote_apis.rs",
        role_ru: "Асинхронные сборщики, парсеры RSS/JSON и нормализатор бюджетов",
        role_en: "Async collectors, RSS/JSON parsers & budget normalizer",
        why_ru: "Каждый источник изолирован в отдельной задаче tokio::JoinSet. Если одна площадка падает или тормозит, остальные 8 спокойно отдают данные за 1–2 сек.",
        why_en: "Each source runs in an isolated tokio::JoinSet task. If one board fails or lags, the other 8 still finish cleanly in 1–2 seconds.",
    },
    ModuleCard {
        path: "src/taxonomy.rs",
        role_ru: "Билингвальный словарь 36 категорий, 10 сфер и ~70 навыков",
        role_en: "Bilingual taxonomy of 36 categories, 10 spheres & ~70 skills",
        why_ru: "Разделение на ExactWord (sql, ai, go, 3d), WordPrefix (превью, верстк, парсинг) и Phrase исключает ложные срабатывания без тяжёлых ML-моделей.",
        why_en: "Separating ExactWord (sql, ai, go, 3d), WordPrefix, and Phrase eliminates false positives at microsecond speed without heavy ML weights.",
    },
    ModuleCard {
        path: "src/analytics.rs",
        role_ru: "Аналитическое ядро: кластеры, медианы, индекс развития",
        role_en: "Analytics engine: clusters, medians & prospect score",
        why_ru: "Пересчитывает все 900+ заявок за ~2 мс прямо при вводе каждого символа в поиск, без лагов интерфейса.",
        why_en: "Re-analyzes 900+ orders in ~2ms on every keystroke in the search box so filtering feels instantaneous.",
    },
    ModuleCard {
        path: "src/ui/theme.rs + views.rs + mod.rs",
        role_ru: "Мягкий минималистичный интерфейс «Пульса Рынка»",
        role_en: "Soft minimalist GUI for Market Pulse",
        why_ru: "Кастомная палитра (Soft Oat Light / Soft Dusk Dark), статические шрифты Noto Sans, векторные шевроны вместо эмодзи, аккордеон категорий и headless-тест вёрстки.",
        why_en: "Custom warm palettes, static Noto Sans TTF typography, vector-painted chevrons, collapsible category accordion, and headless egui layout tests.",
    },
    ModuleCard {
        path: "src/learn/* + src/bin/market_learn.rs",
        role_ru: "Дочерняя программа «Пульс Знаний» (обучение + документация)",
        role_en: "Companion app 'Pulse Learn' (curricula + blueprint)",
        why_ru: "Собирается из того же Cargo-пакета как отдельный нативный бинарник market-learn, переиспользуя библиотеку market_pulse_core и запускаясь по кнопке Learn how.",
        why_en: "Built from the same Cargo package as a standalone market-learn binary reusing market_pulse_core, launched directly via the Learn how button.",
    },
];

pub struct DecisionCard {
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub body_ru: &'static str,
    pub body_en: &'static str,
}

pub const ENGINEERING_DECISIONS: &[DecisionCard] = &[
    DecisionCard {
        title_ru: "Почему Rust + eframe/egui, а не Electron?",
        title_en: "Why Rust + eframe/egui instead of Electron?",
        body_ru: "Один нативный бинарник весит ~18 МБ, стартует мгновенно, ест в 10 раз меньше RAM, нативно работает на Wayland/X11 и пересчитывает сотни заявок за пару миллисекунд.",
        body_en: "A single ~18 MB native binary starts instantly, uses a fraction of Electron's RAM, runs natively on Wayland/X11, and recomputes hundreds of orders in ~2ms.",
    },
    DecisionCard {
        title_ru: "Почему rustls вместо OpenSSL?",
        title_en: "Why rustls instead of system OpenSSL?",
        body_ru: "Флаг reqwest `rustls-tls` даёт чистый TLS на Rust без проблем совместимости версий libssl между дистрибутивами Linux и упрощает перенос на Windows/macOS.",
        body_en: "reqwest with `rustls-tls` provides pure-Rust TLS with zero libssl ABI headaches across Linux distros, Windows, and macOS.",
    },
    DecisionCard {
        title_ru: "Почему медиана, а не среднее арифметическое?",
        title_en: "Why medians instead of averages?",
        body_ru: "Одна выбросная вакансия на $500k или заказ за 500 ₽ ломают среднее. Медиана + раздельное хранение «заказ vs штат/мес» + фильтр «$3B valuation» дают честный ориентир оплаты.",
        body_en: "A single outlier posting wrecks an average. Separate project vs monthly medians plus valuation/perk filtering keep pay estimates honest.",
    },
    DecisionCard {
        title_ru: "Почему два бинарника в одном Cargo-пакете?",
        title_en: "Why two binaries inside one Cargo package?",
        body_ru: "Общая библиотека `src/lib.rs` гарантирует, что модели данных, классификатор навыков и палитра никогда не рассинхронизируются между `market-pulse` и `market-learn`, а `cargo build --release` собирает оба приложения разом.",
        body_en: "A shared `src/lib.rs` guarantees data types, skills, and theme primitives never drift between `market-pulse` and `market-learn`, while one `cargo build --release` builds both.",
    },
    DecisionCard {
        title_ru: "Почему важны headless-тесты интерфейса?",
        title_en: "Why headless GUI layout tests?",
        body_ru: "В immediate-mode UI (`egui`) легко нечаянно растянуть виджет за экран. Тест через `egui::Context::run` проверяет реальные прямоугольники виджетов за 0.03 сек без запуска окна.",
        body_en: "In immediate-mode UI (`egui`), layout overflows can hide content. Running `egui::Context::run` in `cargo test` verifies real widget bounds in 30ms without a display.",
    },
];

pub struct MasteryStage {
    pub num: &'static str,
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub goal_ru: &'static str,
    pub goal_en: &'static str,
    pub links: &'static [ResourceItem],
}

pub const REPLICATE_STAGES: &[MasteryStage] = &[
    MasteryStage {
        num: "1",
        title_ru: "База Rust: владение, enum, Result и итераторы",
        title_en: "Rust Core: Ownership, Enums, Result & Iterators",
        goal_ru: "Освойте struct/enum, заимствование, Option/Result, Vec/HashMap, замыкания и модульную структуру (lib.rs + bin). Это 80% кода бизнес-логики.",
        goal_en: "Master structs/enums, borrowing, Option/Result, collections, iterators, and lib/bin crates. That covers 80% of this codebase.",
        links: &[
            ResourceItem {
                title_ru: "Язык программирования Rust — Книга (RU)",
                title_en: "The Rust Book (Ch. 1–13)",
                url_ru: "https://doc.rust-lang.ru/book/",
                url_en: "https://doc.rust-lang.org/book/",
                kind: ResourceKind::Theory,
                note_ru: "Главный бесплатный учебник Rust полностью на русском.",
                note_en: "The official, definitive Rust textbook.",
                free: true,
            },
            ResourceItem {
                title_ru: "Практика Rust: первый проект из Русской Книги (RU)",
                title_en: "Rustlings Interactive Drills",
                url_ru: "https://doc.rust-lang.ru/book/ch02-00-guessing-game-tutorial.html",
                url_en: "https://github.com/rust-lang/rustlings",
                kind: ResourceKind::Practice,
                note_ru: "Пошаговая сборка первой CLI-программы с разбором владения, Result и типажей на русском.",
                note_en: "90+ bite-sized compiler-driven practice exercises.",
                free: true,
            },
            ResourceItem {
                title_ru: "Stepik — Практические курсы по Rust (RU)",
                title_en: "Exercism — Rust Track",
                url_ru: "https://stepik.org/catalog/search?q=Rust",
                url_en: "https://exercism.org/tracks/rust",
                kind: ResourceKind::Practice,
                note_ru: "Задачи на идиоматичный Rust с проверкой на русском.",
                note_en: "Idiomatic Rust problem track with unit tests.",
                free: true,
            },
        ],
    },
    MasteryStage {
        num: "2",
        title_ru: "Асинхронность, HTTP, JSON и XML-парсинг",
        title_en: "Async Rust, HTTP, JSON & XML Parsing",
        goal_ru: "Изучите tokio (spawn, JoinSet, каналы mpsc), reqwest (таймауты, заголовки), serde (derive Deserialize/Serialize) и потоковый разбор RSS через quick-xml.",
        goal_en: "Learn tokio (spawn, JoinSet, mpsc), reqwest (timeouts, headers), serde derive macros, and streaming RSS parsing with quick-xml.",
        links: &[
            ResourceItem {
                title_ru: "Хабр — Асинхронный Rust, Tokio и Serde (RU)",
                title_en: "Tokio Official Tutorial",
                url_ru: "https://habr.com/ru/hubs/rust/",
                url_en: "https://tokio.rs/tokio/tutorial",
                kind: ResourceKind::Theory,
                note_ru: "Русскоязычные разборы Tokio, reqwest, Serde и сетевого Rust.",
                note_en: "Step-by-step guide to async/await, tasks, and channels.",
                free: true,
            },
            ResourceItem {
                title_ru: "Хабр — Парсинг JSON/XML в Rust через Serde (RU)",
                title_en: "Serde Documentation",
                url_ru: "https://habr.com/ru/search/?q=rust+serde+reqwest",
                url_en: "https://serde.rs/",
                kind: ResourceKind::Theory,
                note_ru: "Примеры разбора внешних API и RSS на русском.",
                note_en: "Zero-boilerplate JSON serialization/deserialization.",
                free: true,
            },
            ResourceItem {
                title_ru: "Comprehensive Rust от Google (современный курс)",
                title_en: "Comprehensive Rust by Google",
                url_ru: "https://google.github.io/comprehensive-rust/",
                url_en: "https://google.github.io/comprehensive-rust/",
                kind: ResourceKind::Practice,
                note_ru: "Актуальный практический курс с упражнениями по асинхронности, конкуретности и современному Rust.",
                note_en: "Modern, actively maintained Rust curriculum with async & concurrency labs.",
                free: true,
            },
        ],
    },
    MasteryStage {
        num: "3",
        title_ru: "Нативный GUI на eframe / egui и дизайн систем",
        title_en: "Native Desktop GUI with eframe / egui",
        goal_ru: "Поймите парадигму Immediate Mode UI, Layout (horizontal vs columns vs top_down), ScrollArea, Painter (кастомная графика) и фоновые потоки через mpsc + ctx.request_repaint().",
        goal_en: "Understand Immediate Mode UI, layouts (horizontal vs columns vs top_down), ScrollArea, Painter primitives, and background threads with mpsc + ctx.request_repaint().",
        links: &[
            ResourceItem {
                title_ru: "Хабр — Нативный GUI на egui и Rust (RU)",
                title_en: "egui Official Documentation",
                url_ru: "https://habr.com/ru/search/?q=egui+rust",
                url_en: "https://docs.rs/egui/latest/egui/",
                kind: ResourceKind::Theory,
                note_ru: "Русскоязычные статьи и примеры создания интерфейсов на egui.",
                note_en: "API reference for widgets, Visuals, Frame, and Painter.",
                free: true,
            },
            ResourceItem {
                title_ru: "eframe Template (Стартовый шаблон проекта)",
                title_en: "eframe Starter Template",
                url_ru: "https://github.com/emilk/eframe_template",
                url_en: "https://github.com/emilk/eframe_template",
                kind: ResourceKind::Practice,
                note_ru: "Готовый каркас нативного и WASM-приложения на egui.",
                note_en: "Official boilerplate for native & WebAssembly egui apps.",
                free: true,
            },
            ResourceItem {
                title_ru: "egui Live Web Demo (Интерактивные виджеты)",
                title_en: "egui Live Web Demo",
                url_ru: "https://www.egui.rs/",
                url_en: "https://www.egui.rs/",
                kind: ResourceKind::Practice,
                note_ru: "Посмотрите все встроенные виджеты и их исходный код вживую.",
                note_en: "Explore interactive widgets and inspect their source.",
                free: true,
            },
        ],
    },
];

pub struct SurpassIdea {
    pub level: &'static str,
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub why_ru: &'static str,
    pub why_en: &'static str,
    pub crates: &'static str,
    pub learn_url_ru: &'static str,
    pub learn_url_en: &'static str,
    pub learn_label_ru: &'static str,
    pub learn_label_en: &'static str,
}

pub const SURPASS_IDEAS: &[SurpassIdea] = &[
    SurpassIdea {
        level: "PRO 01",
        title_ru: "Историческая база данных (SQLite) и графики трендов",
        title_en: "Historical SQLite Storage & Real Trend Charts",
        why_ru: "Вместо одного среза сохраняйте снимки рынка каждый день в SQLite. Тогда вы сможете строить графики «спрос на AI-агентов вырос на +42% за 30 дней» и ловить тренды раньше всех.",
        why_en: "Instead of a single snapshot, store daily market snapshots in SQLite to chart real growth velocity (e.g., '+42% demand over 30 days') and spot rising niches early.",
        crates: "rusqlite / sqlx · egui_plot",
        learn_url_ru: "https://habr.com/ru/search/?q=rusqlite+sqlx+rust",
        learn_url_en: "https://docs.rs/rusqlite/latest/rusqlite/",
        learn_label_ru: "Гайды SQLite на Rust (RU)",
        learn_label_en: "rusqlite Docs",
    },
    SurpassIdea {
        level: "PRO 02",
        title_ru: "Локальные ML-эмбеддинги и авто-кластеризация новых ниш",
        title_en: "Local ML Embeddings & Automatic Niche Discovery",
        why_ru: "Сейчас категории описаны правилами. Подключите локальные эмбеддинги (fastembed / candle / ONNX) + HDBSCAN/K-Means, и программа сама будет находить абсолютно новые типы заказов без ручных словарей!",
        why_en: "Replace or augment rule matching with local sentence embeddings (fastembed / candle) + clustering so the app automatically discovers brand-new emerging order types!",
        crates: "fastembed · candle-core · ort",
        learn_url_ru: "https://habr.com/ru/search/?q=rust+candle+embeddings",
        learn_url_en: "https://github.com/huggingface/candle",
        learn_label_ru: "ML и Candle на Rust (RU)",
        learn_label_en: "Hugging Face Candle (Rust ML)",
    },
    SurpassIdea {
        level: "PRO 03",
        title_ru: "Фоновый демон в трее и мгновенные уведомления о заказах",
        title_en: "System Tray Daemon & Instant Order Alerts",
        why_ru: "На фрилансе первые 3 отклика забирают заказ. Добавьте фоновый опрос раз в 5 минут + нативное desktop-уведомление, когда появляется свежий заказ по вашему фильтру с высоким бюджетом.",
        why_en: "On freelance boards, the first 3 proposals win. Add a 5-minute background poller + native desktop notification whenever a high-budget matching order lands.",
        crates: "tray-icon · notify-rust",
        learn_url_ru: "https://habr.com/ru/search/?q=rust+desktop+%D1%83%D0%B2%D0%B5%D0%B4%D0%BE%D0%BC%D0%BB%D0%B5%D0%BD%D0%B8%D1%8F",
        learn_url_en: "https://docs.rs/notify-rust/latest/notify_rust/",
        learn_label_ru: "Трей и уведомления Rust (RU)",
        learn_label_en: "notify-rust Docs",
    },
    SurpassIdea {
        level: "PRO 04",
        title_ru: "Личный калькулятор ROI обучения под ваш текущий стек",
        title_en: "Personal Skill-Gap & Learning ROI Calculator",
        why_ru: "Дайте пользователю отметить уже известные навыки — программа посчитает, какой ОДИН недостающий навык откроет максимум новых высокооплачиваемых заявок при минимальных часах учёбы.",
        why_en: "Let users check off skills they already know, then compute which SINGLE missing skill unlocks the highest jump in matching orders & median pay per study hour.",
        crates: "Bipartite set-cover / greedy ROI optimizer",
        learn_url_ru: "https://habr.com/ru/search/?q=rust+%D0%BF%D1%80%D0%BE%D0%B8%D0%B7%D0%B2%D0%BE%D0%B4%D0%B8%D1%82%D0%B5%D0%BB%D1%8C%D0%BD%D0%BE%D1%81%D1%82%D1%8C",
        learn_url_en: "https://nnethercote.github.io/perf-book/",
        learn_label_ru: "Оптимизация на Rust (RU)",
        learn_label_en: "The Rust Performance Book",
    },
    SurpassIdea {
        level: "PRO 05",
        title_ru: "Бенчмарки, property-based тестирование и веб-версия (WASM)",
        title_en: "Benchmarks, Property Fuzzing & WebAssembly Build",
        why_ru: "Прогоняйте парсеры RSS и бюджетов через тысячи случайных строк с `proptest`, измеряйте скорость в `criterion` и соберите ту же кодовую базу в WebAssembly, чтобы запускать её в браузере.",
        why_en: "Fuzz your RSS/budget parsers against thousands of weird inputs with `proptest`, benchmark with `criterion`, and compile the exact same egui app to WebAssembly.",
        crates: "proptest · criterion · trunk (WASM)",
        learn_url_ru: "https://habr.com/ru/search/?q=rust+webassembly+proptest",
        learn_url_en: "https://altsysrq.github.io/proptest-book/",
        learn_label_ru: "Тесты и WASM на Rust (RU)",
        learn_label_en: "The Proptest Book",
    },
];

pub fn blueprint_summary(lang: Lang) -> &'static str {
    lang.pick(
        "Здесь разобрано, как спроектирован «Пульс Рынка» на Rust, какие инженерные решения лежат под капотом, чему научиться шаг за шагом чтобы повторить этот код с нуля — и как вывести его на уровень продакшен-продукта.",
        "This blueprint breaks down how Market Pulse is architected in Rust, why each engineering choice was made, what to learn step-by-step to replicate it from scratch, and how to surpass it into a production-grade platform.",
    )
}
