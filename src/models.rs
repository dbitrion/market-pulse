use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MarketKind {
    Freelance,
    Job,
}

impl MarketKind {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (MarketKind::Freelance, Lang::Ru) => "Фриланс",
            (MarketKind::Freelance, Lang::En) => "Freelance",
            (MarketKind::Job, Lang::Ru) => "Вакансия",
            (MarketKind::Job, Lang::En) => "Job",
        }
    }

    pub fn plural(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (MarketKind::Freelance, Lang::Ru) => "Фриланс",
            (MarketKind::Freelance, Lang::En) => "Freelance",
            (MarketKind::Job, Lang::Ru) => "Вакансии",
            (MarketKind::Job, Lang::En) => "Jobs",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Region {
    Cis,
    Global,
}

impl Region {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Region::Cis, Lang::Ru) => "РФ / СНГ",
            (Region::Cis, Lang::En) => "RU / CIS",
            (Region::Global, Lang::Ru) => "Мир",
            (Region::Global, Lang::En) => "Global",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sphere {
    DesignVisual,
    VideoContent,
    DataSql,
    BotsAi,
    WebApps,
    DevOpsCloud,
    Modeling3D,
    QaTesting,
    MarketingBiz,
    #[serde(other)]
    Other,
}

impl Sphere {
    pub const ALL: [Sphere; 10] = [
        Sphere::DesignVisual,
        Sphere::VideoContent,
        Sphere::DataSql,
        Sphere::BotsAi,
        Sphere::WebApps,
        Sphere::DevOpsCloud,
        Sphere::Modeling3D,
        Sphere::QaTesting,
        Sphere::MarketingBiz,
        Sphere::Other,
    ];

    pub fn label_ru(self) -> &'static str {
        self.label(Lang::Ru)
    }

    pub fn short_ru(self) -> &'static str {
        self.short(Lang::Ru)
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Sphere::DesignVisual, Lang::Ru) => "Дизайн и визуал",
            (Sphere::DesignVisual, Lang::En) => "Design & Visual",
            (Sphere::VideoContent, Lang::Ru) => "Видео и контент",
            (Sphere::VideoContent, Lang::En) => "Video & Content",
            (Sphere::DataSql, Lang::Ru) => "Данные и SQL",
            (Sphere::DataSql, Lang::En) => "Data & SQL",
            (Sphere::BotsAi, Lang::Ru) => "Боты и AI",
            (Sphere::BotsAi, Lang::En) => "Bots & AI",
            (Sphere::WebApps, Lang::Ru) => "Веб и код",
            (Sphere::WebApps, Lang::En) => "Web & Software",
            (Sphere::DevOpsCloud, Lang::Ru) => "DevOps, облака и ИБ",
            (Sphere::DevOpsCloud, Lang::En) => "DevOps, Cloud & Security",
            (Sphere::Modeling3D, Lang::Ru) => "3D, игры и CAD",
            (Sphere::Modeling3D, Lang::En) => "3D, GameDev & CAD",
            (Sphere::QaTesting, Lang::Ru) => "QA и тестирование",
            (Sphere::QaTesting, Lang::En) => "QA & Testing",
            (Sphere::MarketingBiz, Lang::Ru) => "Маркетинг и бизнес",
            (Sphere::MarketingBiz, Lang::En) => "Marketing & Business",
            (Sphere::Other, Lang::Ru) => "Другие ниши",
            (Sphere::Other, Lang::En) => "Other Niches",
        }
    }

    pub fn short(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Sphere::DesignVisual, Lang::Ru) => "Дизайн",
            (Sphere::DesignVisual, Lang::En) => "Design",
            (Sphere::VideoContent, Lang::Ru) => "Видео и тексты",
            (Sphere::VideoContent, Lang::En) => "Video & Copy",
            (Sphere::DataSql, Lang::Ru) => "SQL и данные",
            (Sphere::DataSql, Lang::En) => "Data & SQL",
            (Sphere::BotsAi, Lang::Ru) => "Боты и AI",
            (Sphere::BotsAi, Lang::En) => "Bots & AI",
            (Sphere::WebApps, Lang::Ru) => "Веб и код",
            (Sphere::WebApps, Lang::En) => "Web & Code",
            (Sphere::DevOpsCloud, Lang::Ru) => "DevOps и ИБ",
            (Sphere::DevOpsCloud, Lang::En) => "DevOps & Sec",
            (Sphere::Modeling3D, Lang::Ru) => "3D и игры",
            (Sphere::Modeling3D, Lang::En) => "3D & Games",
            (Sphere::QaTesting, Lang::Ru) => "QA / Тесты",
            (Sphere::QaTesting, Lang::En) => "QA / Tests",
            (Sphere::MarketingBiz, Lang::Ru) => "Маркетинг и бизнес",
            (Sphere::MarketingBiz, Lang::En) => "Marketing & Biz",
            (Sphere::Other, Lang::Ru) => "Другое",
            (Sphere::Other, Lang::En) => "Other",
        }
    }

    pub fn description(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Sphere::DesignVisual, Lang::Ru) => "Обложки видео, карточки маркетплейсов, UI/UX интерфейсы и айдентика",
            (Sphere::DesignVisual, Lang::En) => "Video thumbnails, e-commerce cards, UI/UX interfaces, and brand identity",
            (Sphere::VideoContent, Lang::Ru) => "Монтаж Reels/Shorts/YouTube, моушн, озвучка, сценарии и копирайтинг",
            (Sphere::VideoContent, Lang::En) => "Reels/Shorts/YouTube editing, motion graphics, voiceover, scripts, and copywriting",
            (Sphere::DataSql, Lang::Ru) => "Базы данных, SQL-поиск, парсинг сайтов, аналитика, BI-дашборды и DWH/ETL",
            (Sphere::DataSql, Lang::En) => "Databases, SQL search, web scraping, BI dashboards, and Data Engineering/ETL",
            (Sphere::BotsAi, Lang::Ru) => "Telegram-боты, Mini Apps, LLM-агенты, RAG, Machine Learning и Computer Vision",
            (Sphere::BotsAi, Lang::En) => "Telegram bots, Mini Apps, LLM agents, RAG, Machine Learning, and Computer Vision",
            (Sphere::WebApps, Lang::Ru) => "Лендинги, сайты, Frontend, Backend, мобильные приложения и системный код (C++/Rust/Web3)",
            (Sphere::WebApps, Lang::En) => "Websites, Frontend, Backend, mobile apps, and systems/embedded/Web3 software",
            (Sphere::DevOpsCloud, Lang::Ru) => "CI/CD и Docker, Kubernetes и облака (Terraform/AWS), Linux/SRE-мониторинг и кибербезопасность",
            (Sphere::DevOpsCloud, Lang::En) => "CI/CD & Docker, Kubernetes & Cloud IaC (Terraform/AWS), Linux/SRE, and DevSecOps/Cybersecurity",
            (Sphere::Modeling3D, Lang::Ru) => "3D-моделирование в Blender/Maya, визуализация товаров и интерьеров, Unity/Unreal/Roblox и чертежи CAD",
            (Sphere::Modeling3D, Lang::En) => "3D modeling (Blender/Maya), product/arch visualization, Unity/Unreal/Roblox gamedev, and CAD drafting",
            (Sphere::QaTesting, Lang::Ru) => "Ручное тестирование, API-проверки (Postman), E2E-автотесты (Playwright/Pytest) и нагрузочное тестирование",
            (Sphere::QaTesting, Lang::En) => "Manual QA, API testing (Postman), automated E2E/SDET pipelines (Playwright/Pytest), and load testing",
            (Sphere::MarketingBiz, Lang::Ru) => "Таргет, SEO, продажи, продакт-менеджмент, 1С, CRM, финансы и HR",
            (Sphere::MarketingBiz, Lang::En) => "Paid ads, SEO, sales, product management, ERP/CRM, finance, and HR",
            (Sphere::Other, Lang::Ru) => "Узкоспециализированные и нестандартные проектные заявки с бирж",
            (Sphere::Other, Lang::En) => "Specialized cross-domain orders and niche freelance listings",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryLevel {
    Low,
    Medium,
    High,
}

impl EntryLevel {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (EntryLevel::Low, Lang::Ru) => "Низкий порог",
            (EntryLevel::Low, Lang::En) => "Beginner-friendly",
            (EntryLevel::Medium, Lang::Ru) => "Средний порог",
            (EntryLevel::Medium, Lang::En) => "Intermediate",
            (EntryLevel::High, Lang::Ru) => "Высокий порог",
            (EntryLevel::High, Lang::En) => "Advanced",
        }
    }

    pub fn short_ru(self) -> &'static str {
        self.short(Lang::Ru)
    }

    pub fn short(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (EntryLevel::Low, Lang::Ru) => "Новичок",
            (EntryLevel::Low, Lang::En) => "Beginner",
            (EntryLevel::Medium, Lang::Ru) => "Средний",
            (EntryLevel::Medium, Lang::En) => "Mid",
            (EntryLevel::High, Lang::Ru) => "Профи",
            (EntryLevel::High, Lang::En) => "Senior",
        }
    }

    pub fn difficulty_rank(self) -> u8 {
        match self {
            EntryLevel::Low => 1,
            EntryLevel::Medium => 2,
            EntryLevel::High => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub min_rub: Option<u64>,
    pub max_rub: Option<u64>,
    pub is_monthly: bool,
    pub raw: String,
}

impl Budget {
    pub fn midpoint_rub(&self) -> Option<u64> {
        match (self.min_rub, self.max_rub) {
            (Some(a), Some(b)) => Some((a + b) / 2),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    pub fn format_compact_rub(&self) -> String {
        let suffix = if self.is_monthly { " ₽/мес" } else { " ₽" };
        match (self.min_rub, self.max_rub) {
            (Some(a), Some(b)) if a != b => {
                format!("{}–{}{}", format_thousands(a), format_thousands(b), suffix)
            }
            (Some(a), _) => format!("{}{}", format_thousands(a), suffix),
            (None, Some(b)) => format!("до {}{}", format_thousands(b), suffix),
            (None, None) => self.raw.clone(),
        }
    }
}

pub fn format_thousands(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (idx, &b) in bytes.iter().enumerate() {
        let rem = bytes.len() - idx;
        if idx > 0 && rem % 3 == 0 {
            out.push(' ');
        }
        out.push(b as char);
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawOrder {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub source_id: String,
    pub source_name: String,
    pub market: MarketKind,
    pub region: Region,
    pub url: String,
    pub budget: Option<Budget>,
    pub tags: Vec<String>,
    pub published_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceStatus {
    pub id: String,
    pub name: String,
    pub url: String,
    pub market: MarketKind,
    pub region: Region,
    pub ok: bool,
    pub fetched_count: usize,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSnapshot {
    pub fetched_at_ts: i64,
    pub is_offline_baseline: bool,
    pub orders: Vec<RawOrder>,
    pub sources: Vec<SourceStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Frequency,
    ProspectScore,
    Budget,
    BeginnerFriendly,
}

impl SortMode {
    pub const ALL: [SortMode; 4] = [
        SortMode::Frequency,
        SortMode::ProspectScore,
        SortMode::Budget,
        SortMode::BeginnerFriendly,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (SortMode::Frequency, Lang::Ru) => "По частоте",
            (SortMode::Frequency, Lang::En) => "Most frequent",
            (SortMode::ProspectScore, Lang::Ru) => "Перспективность",
            (SortMode::ProspectScore, Lang::En) => "Growth index",
            (SortMode::Budget, Lang::Ru) => "По бюджету",
            (SortMode::Budget, Lang::En) => "Highest budget",
            (SortMode::BeginnerFriendly, Lang::Ru) => "Для новичков",
            (SortMode::BeginnerFriendly, Lang::En) => "Beginner friendly",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FilterState {
    pub query: String,
    pub market: Option<MarketKind>,
    pub region: Option<Region>,
    pub sphere: Option<Sphere>,
    pub disabled_sources: HashSet<String>,
    pub sort: SortMode,
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            query: String::new(),
            market: None,
            region: None,
            sphere: None,
            disabled_sources: HashSet::new(),
            sort: SortMode::Frequency,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AnalyzedOrder {
    pub order: RawOrder,
    pub category_id: String,
    pub category_title: String,
    pub sphere: Sphere,
    pub required_skills: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ClusterReport {
    pub archetype_id: String,
    pub title: String,
    pub subtitle: String,
    pub sphere: Sphere,
    pub entry_level: EntryLevel,
    pub time_to_start: String,
    pub why_in_demand: String,
    pub roadmap: Vec<String>,
    pub default_skills: Vec<String>,
    pub count: usize,
    pub freelance_count: usize,
    pub job_count: usize,
    pub share_pct: f32,
    pub median_project_rub: Option<u64>,
    pub median_salary_rub: Option<u64>,
    pub prospect_score: u8,
    pub source_breakdown: Vec<(String, usize)>,
    pub top_skills: Vec<(String, usize)>,
    pub orders: Vec<AnalyzedOrder>,
}

#[derive(Debug, Clone)]
pub struct SphereReport {
    pub sphere: Sphere,
    pub count: usize,
    pub share_pct: f32,
    pub freelance_count: usize,
    pub job_count: usize,
    pub median_project_rub: Option<u64>,
    pub median_salary_rub: Option<u64>,
    pub prospect_score: u8,
    pub top_archetypes: Vec<(String, usize)>,
}

#[derive(Debug, Clone)]
pub struct ProfitableOrder {
    pub analyzed: AnalyzedOrder,
    pub effective_rub: u64,
    pub is_monthly: bool,
    pub budget_display: String,
}

#[derive(Debug, Clone)]
pub struct ProfitableCluster {
    pub archetype_id: String,
    pub title: String,
    pub sphere: Sphere,
    pub entry_level: EntryLevel,
    pub time_to_start: String,
    pub count: usize,
    pub budgeted_count: usize,
    pub median_project_rub: Option<u64>,
    pub max_project_rub: Option<u64>,
    pub median_salary_rub: Option<u64>,
    pub max_salary_rub: Option<u64>,
    pub earning_power_rub: u64,
    pub roi_score: u8,
    pub top_skills: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MarketAnalytics {
    pub total_orders: usize,
    pub freelance_orders: usize,
    pub job_orders: usize,
    pub clusters: Vec<ClusterReport>,
    pub spheres: Vec<SphereReport>,
    pub trending_keywords: Vec<(String, usize)>,
    pub filtered_orders: Vec<AnalyzedOrder>,
    pub profitable_projects: Vec<ProfitableOrder>,
    pub profitable_salaries: Vec<ProfitableOrder>,
    pub profitable_clusters: Vec<ProfitableCluster>,
}

/// Structured handoff payload written by `market-pulse` when the user clicks "Learn how"
/// on a specific order or category, then opened by the companion `market-learn` application.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearnHandoff {
    pub order_title: String,
    pub order_summary: String,
    pub order_url: String,
    pub source_name: String,
    pub market: MarketKind,
    pub region: Region,
    pub budget_display: Option<String>,
    pub category_id: String,
    pub category_title_ru: String,
    pub category_title_en: String,
    pub sphere: Sphere,
    pub entry_level: EntryLevel,
    pub time_to_start_ru: String,
    pub time_to_start_en: String,
    pub required_skills: Vec<String>,
    pub category_roadmap_ru: Vec<String>,
}
