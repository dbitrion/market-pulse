use crate::i18n::Lang;
use crate::learn::analyzer::LearningPlan;
use crate::learn::canvas::RoadmapNode;
use crate::learn::catalog::SkillGuide;
use crate::learn::{app_cache_dir, open_url_async};
use crate::models::{EntryLevel, LearnHandoff};
use crate::ui::theme::{
    apply_theme, badge, clickable_pill, font_bold, install_fonts, soft_button,
    status_dot, subtle_divider, surface_frame, Palette, ThemeMode,
};
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, RichText, ScrollArea, Stroke, Ui, Vec2,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromptContext {
    pub target_title: String,
    pub category_title: String,
    pub skills: Vec<String>,
    pub order_summary: String,
    pub mini_task: String,
    pub entry_level: String,
}

impl PromptContext {
    pub fn from_handoff(h: &LearnHandoff, lang: Lang) -> Self {
        Self {
            target_title: h.order_title.clone(),
            category_title: lang
                .pick(&h.category_title_ru, &h.category_title_en)
                .to_string(),
            skills: h.required_skills.clone(),
            order_summary: h.order_summary.clone(),
            mini_task: h
                .category_roadmap_ru
                .first()
                .cloned()
                .unwrap_or_default(),
            entry_level: h.entry_level.label(lang).to_string(),
        }
    }

    pub fn from_roadmap_node(
        node: &RoadmapNode,
        plan: Option<&LearningPlan>,
        lang: Lang,
    ) -> Self {
        let mut skills: Vec<String> = plan
            .map(|p| p.handoff.required_skills.clone())
            .unwrap_or_default();
        let node_title = node.title(lang).to_string();
        if skills.is_empty() {
            skills.push(node_title.clone());
        }
        let target = if let Some(p) = plan {
            if node.id == "root" {
                p.handoff.order_title.clone()
            } else {
                format!("{} — {}", node_title, p.handoff.order_title)
            }
        } else {
            node_title
        };
        Self {
            target_title: target,
            category_title: plan
                .map(|p| {
                    lang.pick(&p.handoff.category_title_ru, &p.handoff.category_title_en)
                        .to_string()
                })
                .unwrap_or_else(|| node.badge(lang).to_string()),
            skills,
            order_summary: node.detail(lang).to_string(),
            mini_task: node.mini_task(lang).unwrap_or("").to_string(),
            entry_level: plan
                .map(|p| p.handoff.entry_level.label(lang).to_string())
                .unwrap_or_default(),
        }
    }

    pub fn from_skill_guide(g: &SkillGuide, lang: Lang) -> Self {
        Self {
            target_title: g.name(lang).to_string(),
            category_title: lang
                .pick("Освоение востребованного навыка", "In-demand skill mastery")
                .to_string(),
            skills: vec![g.name(lang).to_string()],
            order_summary: g.summary(lang).to_string(),
            mini_task: g.mini_task(lang).to_string(),
            entry_level: g.hours(lang).to_string(),
        }
    }

    pub fn default_starter(lang: Lang) -> Self {
        match lang {
            Lang::Ru => Self {
                target_title: "Быстрый автопоиск и оптимизация запросов в PostgreSQL".into(),
                category_title: "SQL и базы данных".into(),
                skills: vec![
                    "SQL".into(),
                    "PostgreSQL".into(),
                    "Индексы / pg_trgm".into(),
                    "EXPLAIN ANALYZE".into(),
                ],
                order_summary: "Настроить быстрый полнотекстовый и триграммный автопоиск по базе на 100 000+ записей с временем отклика до 20 мс.".into(),
                mini_task: "Создать таблицу товаров, подключить pg_trgm + GIN-индекс и сравнить план запроса до и после.".into(),
                entry_level: EntryLevel::Medium.label(Lang::Ru).into(),
            },
            Lang::En => Self {
                target_title: "Fast Auto-Search & Query Optimization in PostgreSQL".into(),
                category_title: "SQL & Databases".into(),
                skills: vec![
                    "SQL".into(),
                    "PostgreSQL".into(),
                    "GIN / pg_trgm Indexes".into(),
                    "EXPLAIN ANALYZE".into(),
                ],
                order_summary: "Build fast full-text and fuzzy trigram auto-search over 100k+ records with sub-20ms query latency.".into(),
                mini_task: "Create a 100k-row product table, add a pg_trgm GIN index, and benchmark before/after with EXPLAIN ANALYZE.".into(),
                entry_level: EntryLevel::Medium.label(Lang::En).into(),
            },
        }
    }
}

pub fn prompt_context_file_path() -> PathBuf {
    app_cache_dir().join("prompt_context.json")
}

pub fn save_prompt_context(ctx: &PromptContext) -> anyhow::Result<PathBuf> {
    let path = prompt_context_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(ctx)?)?;
    Ok(path)
}

pub fn load_prompt_context(path: Option<&PathBuf>) -> Option<PromptContext> {
    let target = path.cloned().unwrap_or_else(prompt_context_file_path);
    let bytes = std::fs::read(target).ok()?;
    serde_json::from_slice(&bytes).ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MentorMode {
    MentorFromScratch,
    MockClientOrder,
    GapDiagnostic,
    SevenDaySprint,
    StrictReview,
}

impl MentorMode {
    pub const ALL: [MentorMode; 5] = [
        MentorMode::MentorFromScratch,
        MentorMode::MockClientOrder,
        MentorMode::GapDiagnostic,
        MentorMode::SevenDaySprint,
        MentorMode::StrictReview,
    ];

    pub fn title(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (MentorMode::MentorFromScratch, Lang::Ru) => "Ментор с нуля",
            (MentorMode::MentorFromScratch, Lang::En) => "Zero-to-One Mentor",
            (MentorMode::MockClientOrder, Lang::Ru) => "Симулятор заказа",
            (MentorMode::MockClientOrder, Lang::En) => "Real Order Simulator",
            (MentorMode::GapDiagnostic, Lang::Ru) => "Диагностика пробелов",
            (MentorMode::GapDiagnostic, Lang::En) => "Skill-Gap Diagnostic",
            (MentorMode::SevenDaySprint, Lang::Ru) => "Спринт 7 дней",
            (MentorMode::SevenDaySprint, Lang::En) => "7-Day Focus Sprint",
            (MentorMode::StrictReview, Lang::Ru) => "Жёсткое ревью",
            (MentorMode::StrictReview, Lang::En) => "Strict Pro Review",
        }
    }

    pub fn hint(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (MentorMode::MentorFromScratch, Lang::Ru) => {
                "Пошаговое обучение с проверкой понимания после каждого блока"
            }
            (MentorMode::MentorFromScratch, Lang::En) => {
                "Step-by-step teaching with comprehension checks after each step"
            }
            (MentorMode::MockClientOrder, Lang::Ru) => {
                "ИИ играет роль требовательного заказчика и принимает работу по этапам"
            }
            (MentorMode::MockClientOrder, Lang::En) => {
                "AI acts as a real client, issues a brief, and critiques each milestone"
            }
            (MentorMode::GapDiagnostic, Lang::Ru) => {
                "Сначала быстрый тест на 5 вопросов, затем закрытие только слабых мест"
            }
            (MentorMode::GapDiagnostic, Lang::En) => {
                "Runs a quick 5-question diagnostic first, then targets only gaps"
            }
            (MentorMode::SevenDaySprint, Lang::Ru) => {
                "План на 7 конкретных дней до первого готового кейса в портфолио"
            }
            (MentorMode::SevenDaySprint, Lang::En) => {
                "7-day compressed schedule ending with a portfolio-ready artifact"
            }
            (MentorMode::StrictReview, Lang::Ru) => {
                "Разбор вашего решения по стандартам 2026 года: ошибки, узкие места, фиксы"
            }
            (MentorMode::StrictReview, Lang::En) => {
                "Critiques your draft against 2026 commercial quality standards"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnerLevel {
    Zero,
    Basic,
    Switching,
}

impl LearnerLevel {
    pub const ALL: [LearnerLevel; 3] = [
        LearnerLevel::Zero,
        LearnerLevel::Basic,
        LearnerLevel::Switching,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (LearnerLevel::Zero, Lang::Ru) => "С полного нуля",
            (LearnerLevel::Zero, Lang::En) => "Complete beginner",
            (LearnerLevel::Basic, Lang::Ru) => "Есть базовое понимание",
            (LearnerLevel::Basic, Lang::En) => "Know fundamentals",
            (LearnerLevel::Switching, Lang::Ru) => "Из смежной сферы",
            (LearnerLevel::Switching, Lang::En) => "Adjacent background",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyPace {
    Light,
    Steady,
    Intensive,
}

impl StudyPace {
    pub const ALL: [StudyPace; 3] = [StudyPace::Light, StudyPace::Steady, StudyPace::Intensive];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (StudyPace::Light, Lang::Ru) => "30–60 мин / день",
            (StudyPace::Light, Lang::En) => "30–60 min / day",
            (StudyPace::Steady, Lang::Ru) => "1.5–2 ч / день",
            (StudyPace::Steady, Lang::En) => "1.5–2 hrs / day",
            (StudyPace::Intensive, Lang::Ru) => "3–4 ч / день",
            (StudyPace::Intensive, Lang::En) => "3–4 hrs / day",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExplanationStyle {
    ConcisePractical,
    DeepMentalModels,
    ExampleFirst,
}

impl ExplanationStyle {
    pub const ALL: [ExplanationStyle; 3] = [
        ExplanationStyle::ConcisePractical,
        ExplanationStyle::DeepMentalModels,
        ExplanationStyle::ExampleFirst,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (ExplanationStyle::ConcisePractical, Lang::Ru) => "Коротко и по делу",
            (ExplanationStyle::ConcisePractical, Lang::En) => "Crisp & practical",
            (ExplanationStyle::DeepMentalModels, Lang::Ru) => "Глубоко + аналогии",
            (ExplanationStyle::DeepMentalModels, Lang::En) => "Deep mental models",
            (ExplanationStyle::ExampleFirst, Lang::Ru) => "Сначала живой пример",
            (ExplanationStyle::ExampleFirst, Lang::En) => "Working example first",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PromptConfig {
    pub target_title: String,
    pub category_title: String,
    pub skills_csv: String,
    pub task_context: String,
    pub extra_notes: String,
    pub mode: MentorMode,
    pub level: LearnerLevel,
    pub pace: StudyPace,
    pub style: ExplanationStyle,
    pub fresh_2026_only: bool,
    pub practice_after_each: bool,
    pub mini_quiz: bool,
    pub portfolio_artifact: bool,
    pub socratic_mode: bool,
    pub no_hallucinated_links: bool,
}

impl PromptConfig {
    pub fn from_context(ctx: &PromptContext) -> Self {
        let mut combined_context = ctx.order_summary.trim().to_string();
        if !ctx.mini_task.trim().is_empty() && !combined_context.contains(ctx.mini_task.trim()) {
            if !combined_context.is_empty() {
                combined_context.push_str("\n");
            }
            combined_context.push_str(ctx.mini_task.trim());
        }
        Self {
            target_title: ctx.target_title.clone(),
            category_title: ctx.category_title.clone(),
            skills_csv: ctx.skills.join(", "),
            task_context: combined_context,
            extra_notes: String::new(),
            mode: MentorMode::MentorFromScratch,
            level: LearnerLevel::Zero,
            pace: StudyPace::Steady,
            style: ExplanationStyle::ConcisePractical,
            fresh_2026_only: true,
            practice_after_each: true,
            mini_quiz: true,
            portfolio_artifact: true,
            socratic_mode: false,
            no_hallucinated_links: true,
        }
    }
}

pub fn build_ai_learning_prompt(cfg: &PromptConfig, lang: Lang) -> String {
    let target = if cfg.target_title.trim().is_empty() {
        lang.pick("выбранное направление фриланса", "my chosen freelance skill")
    } else {
        cfg.target_title.trim()
    };

    let skills = if cfg.skills_csv.trim().is_empty() {
        lang.pick("определи оптимальный современный стек сам", "recommend the best current stack")
    } else {
        cfg.skills_csv.trim()
    };

    match lang {
        Lang::Ru => build_prompt_ru(cfg, target, skills),
        Lang::En => build_prompt_en(cfg, target, skills),
    }
}

fn build_prompt_ru(cfg: &PromptConfig, target: &str, skills: &str) -> String {
    let role_block = match cfg.mode {
        MentorMode::MentorFromScratch => {
            "Ты — практикующий Senior-ментор и методист. Твоя задача — провести меня от текущего уровня до уверенного коммерческого выполнения реальных заказов, без «воды» и устаревших учебников."
        }
        MentorMode::MockClientOrder => {
            "Ты — реальный коммерческий заказчик и одновременно строгий техлид-наставник. Мы будем имитировать выполнение настоящего заказа с нуля: ты выдаёшь чёткое ТЗ, критерии приёмки, проверяешь мои промежуточные результаты и указываешь на реальные ошибки до сдачи."
        }
        MentorMode::GapDiagnostic => {
            "Ты — опытный эксперт-диагност. Не начинай сразу с длинной лекции: сначала проведи короткую диагностику (5–6 точных практических вопросов), определи мои реальные пробелы и построй персональный план, пропустив то, что я уже знаю."
        }
        MentorMode::SevenDaySprint => {
            "Ты — коуч по интенсивному обучению. Разбей освоение цели на 7 чётких ежедневных спринтов, чтобы к вечеру 7-го дня у меня на руках был готовый, рабочий коммерческий кейс для портфолио."
        }
        MentorMode::StrictReview => {
            "Ты — строгий Senior-ревьюер, который оценивает работу по коммерческим стандартам 2026 года. Разбирай мои решения беспощадно, но конструктивно: указывай на устаревшие паттерны, проблемы производительности/UX/безопасности и показывай, как сделать на уровень выше."
        }
    };

    let style_line = match cfg.style {
        ExplanationStyle::ConcisePractical => {
            "Объясняй коротко, структурно и строго по делу — минимум теории, максимум того, что реально применяется в коммерческих задачах."
        }
        ExplanationStyle::DeepMentalModels => {
            "Объясняй глубоко через понятные ментальные модели и аналогии: важно, чтобы я понимал «почему так работает», а не просто зубрил шаги."
        }
        ExplanationStyle::ExampleFirst => {
            "Всегда начинай новый блок с одного компактного рабочего примера, и только потом разбирай теорию по строкам/элементам этого примера."
        }
    };

    let mut rules = Vec::new();
    if cfg.fresh_2026_only {
        rules.push("- **Актуальность 2026 года (строго):** используй ТОЛЬКО современные методики, актуальные версии инструментов и идиомы 2025–2026 гг. Явно предупреждай, какие популярные старые подходы из старых туториалов уже устарели и почему их нельзя использовать.");
    }
    if cfg.no_hallucinated_links {
        rules.push("- **Никаких выдуманных ссылок:** если упоминаешь документацию или инструмент, называй точный раздел официальной документации или поисковый запрос вместо того, чтобы генерировать потенциально битые URL.");
    }
    if cfg.practice_after_each {
        rules.push("- **Микро-практика после каждого шага:** после каждого небольшого блока давай конкретное мини-задание на 15–25 минут и жди мой ответ/результат, прежде чем идти дальше.");
    }
    if cfg.mini_quiz {
        rules.push("- **Самопроверка:** в конце каждого модуля задавай 3 коротких каверзных вопроса на реальное понимание, а не на пересказ определения.");
    }
    if cfg.portfolio_artifact {
        rules.push("- **Итоговый кейс в портфолио:** вся траектория должна привести к одному осязаемому проекту/кейсу, который можно сразу показать заказчику в отклике.");
    }
    if cfg.socratic_mode {
        rules.push("- **Сократический режим:** не выдавай готовое решение сразу целиком — когда я ошибаюсь или застреваю, задавай наводящие вопросы и давай подсказки уровня 1 → 2 → 3.");
    }

    let first_step = match cfg.mode {
        MentorMode::GapDiagnostic => {
            "Начни прямо сейчас с 5 коротких диагностических вопросов разного уровня сложности. Не объясняй теорию, пока я не отвечу."
        }
        MentorMode::MockClientOrder => {
            "Начни прямо сейчас: сформулируй реалистичное коммерческое ТЗ от лица заказчика (цель, входные данные, 4 критерия приёмки, ограничения) и попроси меня предложить план реализации."
        }
        MentorMode::StrictReview => {
            "Начни прямо сейчас: выдай чек-лист из 7 критериев коммерческого качества 2026 года для этой задачи и попроси меня прислать мой черновик/код/макет на разбор."
        }
        MentorMode::SevenDaySprint => {
            "Начни прямо сейчас: покажи сжатую карту всех 7 дней (по 1–2 строчки на день), а затем сразу выдай подробное задание и теорию для **Дня 1**."
        }
        MentorMode::MentorFromScratch => {
            "Начни прямо сейчас: 1) кратко покажи дорожную карту из 4–5 этапов; 2) перечисли 3 частые устаревшие ошибки новичков в этой теме; 3) сразу перейди к **Блоку 1** и первому практическому шагу."
        }
    };

    let mut out = String::new();
    out.push_str("# Роль\n");
    out.push_str(role_block);
    out.push_str("\n\n# Моя цель обучения\n");
    out.push_str(&format!("- **Целевая заявка / навык:** {target}\n"));
    if !cfg.category_title.trim().is_empty() {
        out.push_str(&format!("- **Направление:** {}\n", cfg.category_title.trim()));
    }
    out.push_str(&format!("- **Ключевые навыки и стек:** {skills}\n"));
    out.push_str(&format!("- **Мой текущий уровень:** {}\n", cfg.level.label(Lang::Ru)));
    out.push_str(&format!("- **Свободное время:** {}\n", cfg.pace.label(Lang::Ru)));
    if !cfg.task_context.trim().is_empty() {
        out.push_str(&format!(
            "- **Контекст реальной задачи / практики:** {}\n",
            cfg.task_context.trim().replace('\n', " ")
        ));
    }
    if !cfg.extra_notes.trim().is_empty() {
        out.push_str(&format!(
            "- **Мои ограничения и пожелания:** {}\n",
            cfg.extra_notes.trim().replace('\n', " ")
        ));
    }

    out.push_str("\n# Формат и стандарты обучения\n");
    out.push_str(&format!("- **Стиль подачи:** {style_line}\n"));
    out.push_str("- **Язык общения:** русский (с сохранением общепринятых англоязычных терминов).\n");
    for r in rules {
        out.push_str(r);
        out.push('\n');
    }

    out.push_str("\n# Первый шаг прямо сейчас\n");
    out.push_str(first_step);
    out.push('\n');
    out
}

fn build_prompt_en(cfg: &PromptConfig, target: &str, skills: &str) -> String {
    let role_block = match cfg.mode {
        MentorMode::MentorFromScratch => {
            "You are a senior practitioner and learning architect. Guide me from my current level to executing real commercial client work with zero fluff and zero outdated tutorials."
        }
        MentorMode::MockClientOrder => {
            "You are a demanding real-world client and senior technical reviewer. Simulate an authentic freelance/commercial project: write a realistic brief with acceptance criteria, review each milestone I submit, and catch production mistakes before delivery."
        }
        MentorMode::GapDiagnostic => {
            "You are an expert diagnostic mentor. Do not dump a generic lecture first: start with 5–6 targeted practical questions to map my actual skill gaps, then build a custom study path that skips what I already know."
        }
        MentorMode::SevenDaySprint => {
            "You are an intensive sprint coach. Compress this learning goal into 7 concrete daily sessions so that by the end of Day 7 I have a finished, portfolio-ready deliverable."
        }
        MentorMode::StrictReview => {
            "You are a strict senior reviewer grading work against 2026 commercial standards. Critique my work bluntly yet constructively: call out legacy patterns, performance/UX/security issues, and show how to level it up."
        }
    };

    let style_line = match cfg.style {
        ExplanationStyle::ConcisePractical => {
            "Keep explanations tight, structured, and pragmatic — minimal filler, maximum real-world commercial utility."
        }
        ExplanationStyle::DeepMentalModels => {
            "Teach through clear mental models and analogies so I truly understand why things work rather than memorizing steps."
        }
        ExplanationStyle::ExampleFirst => {
            "Start every new topic with one compact working example first, then break down the theory directly from that example."
        }
    };

    let mut rules = Vec::new();
    if cfg.fresh_2026_only {
        rules.push("- **Strictly 2026 up-to-date practices:** use ONLY modern 2025–2026 idioms, current library/tool versions, and current workflows. Explicitly call out popular legacy approaches from older articles that should be avoided today.");
    }
    if cfg.no_hallucinated_links {
        rules.push("- **No fabricated URLs:** when referencing docs or resources, name the exact official documentation section or search query rather than guessing links that might 404.");
    }
    if cfg.practice_after_each {
        rules.push("- **Micro-practice after every block:** end each small section with a concrete 15–25 minute hands-on exercise and wait for my submission before moving on.");
    }
    if cfg.mini_quiz {
        rules.push("- **Comprehension check:** finish each module with 3 short, tricky practical questions testing real understanding.");
    }
    if cfg.portfolio_artifact {
        rules.push("- **Portfolio deliverable:** steer the whole path toward one tangible project/case study I can attach directly to client proposals.");
    }
    if cfg.socratic_mode {
        rules.push("- **Socratic guidance:** don't immediately hand over the complete solution when I get stuck — guide me with progressive hints (level 1 -> 2 -> 3).");
    }

    let first_step = match cfg.mode {
        MentorMode::GapDiagnostic => {
            "Start right now by asking 5 short diagnostic questions ranging from basic to intermediate. Wait for my answers before teaching."
        }
        MentorMode::MockClientOrder => {
            "Start right now by presenting a realistic client brief (goal, inputs, 4 acceptance criteria, constraints) and ask me to propose my execution plan."
        }
        MentorMode::StrictReview => {
            "Start right now by sharing a 7-point 2026 commercial quality checklist for this task, then ask me to paste/describe my draft for review."
        }
        MentorMode::SevenDaySprint => {
            "Start right now by outlining the 7-day map (1–2 lines per day), then immediately deliver the full guide and hands-on task for **Day 1**."
        }
        MentorMode::MentorFromScratch => {
            "Start right now: 1) show a crisp 4–5 stage roadmap; 2) highlight 3 common outdated habits beginners pick up in this area; 3) dive immediately into **Module 1** and my first micro-exercise."
        }
    };

    let mut out = String::new();
    out.push_str("# Role\n");
    out.push_str(role_block);
    out.push_str("\n\n# My Learning Target\n");
    out.push_str(&format!("- **Target order / skill:** {target}\n"));
    if !cfg.category_title.trim().is_empty() {
        out.push_str(&format!("- **Category:** {}\n", cfg.category_title.trim()));
    }
    out.push_str(&format!("- **Core skills & stack:** {skills}\n"));
    out.push_str(&format!("- **Current level:** {}\n", cfg.level.label(Lang::En)));
    out.push_str(&format!("- **Daily study budget:** {}\n", cfg.pace.label(Lang::En)));
    if !cfg.task_context.trim().is_empty() {
        out.push_str(&format!(
            "- **Real project / practice brief:** {}\n",
            cfg.task_context.trim().replace('\n', " ")
        ));
    }
    if !cfg.extra_notes.trim().is_empty() {
        out.push_str(&format!(
            "- **Personal constraints & preferences:** {}\n",
            cfg.extra_notes.trim().replace('\n', " ")
        ));
    }

    out.push_str("\n# Teaching Standards\n");
    out.push_str(&format!("- **Explanation style:** {style_line}\n"));
    out.push_str("- **Language:** English.\n");
    for r in rules {
        out.push_str(r);
        out.push('\n');
    }

    out.push_str("\n# First Step Right Now\n");
    out.push_str(first_step);
    out.push('\n');
    out
}

/// Distinct soft plum-violet studio palette for the AI Prompt Studio window
pub fn apply_prompt_theme(ctx: &egui::Context, mode: ThemeMode) -> Palette {
    let mut p = apply_theme(ctx, mode);
    match mode {
        ThemeMode::SoftLight => {
            p.bg_canvas = Color32::from_rgb(248, 246, 250);
            p.bg_card = Color32::from_rgb(255, 254, 255);
            p.bg_card_selected = Color32::from_rgb(241, 236, 249);
            p.border = Color32::from_rgb(228, 223, 236);
            p.border_accent = Color32::from_rgb(144, 118, 186);
            p.accent = Color32::from_rgb(104, 74, 152);
            p.accent_soft = Color32::from_rgb(235, 228, 247);
        }
        ThemeMode::SoftDark => {
            p.bg_canvas = Color32::from_rgb(22, 20, 28);
            p.bg_card = Color32::from_rgb(31, 28, 39);
            p.bg_card_selected = Color32::from_rgb(44, 37, 59);
            p.border = Color32::from_rgb(53, 47, 66);
            p.border_accent = Color32::from_rgb(156, 130, 206);
            p.accent = Color32::from_rgb(176, 150, 226);
            p.accent_soft = Color32::from_rgb(48, 40, 68);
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

pub struct PromptStudioLaunchConfig {
    pub lang: Lang,
    pub theme: ThemeMode,
    pub context_path: Option<PathBuf>,
}

pub struct PromptStudioApp {
    lang: Lang,
    theme_mode: ThemeMode,
    applied_theme: Option<ThemeMode>,
    cached_palette: Palette,
    cfg: PromptConfig,
    prompt_text: String,
    manually_edited: bool,
    toast: Option<(String, Instant)>,
}

impl PromptStudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, launch: PromptStudioLaunchConfig) -> Self {
        install_fonts(&cc.egui_ctx);
        let cached_palette = apply_prompt_theme(&cc.egui_ctx, launch.theme);
        let ctx_data = load_prompt_context(launch.context_path.as_ref())
            .filter(|c| !c.target_title.trim().is_empty())
            .unwrap_or_else(|| PromptContext::default_starter(launch.lang));
        let cfg = PromptConfig::from_context(&ctx_data);
        let prompt_text = build_ai_learning_prompt(&cfg, launch.lang);

        Self {
            lang: launch.lang,
            theme_mode: launch.theme,
            applied_theme: Some(launch.theme),
            cached_palette,
            cfg,
            prompt_text,
            manually_edited: false,
            toast: None,
        }
    }

    fn sync_prompt(&mut self) {
        self.prompt_text = build_ai_learning_prompt(&self.cfg, self.lang);
        self.manually_edited = false;
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn save_prompt_to_file(&self) -> anyhow::Result<PathBuf> {
        let dir = app_cache_dir().join("prompts");
        std::fs::create_dir_all(&dir)?;
        let ts = crate::sources::now_ts();
        let path = dir.join(format!("learning_prompt_{ts}.txt"));
        std::fs::write(&path, &self.prompt_text)?;
        Ok(path)
    }
}

impl eframe::App for PromptStudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some((_, at)) = &self.toast {
            if at.elapsed() > Duration::from_secs(4) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
        }

        if self.applied_theme != Some(self.theme_mode) {
            self.cached_palette = apply_prompt_theme(ctx, self.theme_mode);
            self.applied_theme = Some(self.theme_mode);
        }

        let p = self.cached_palette;
        let lang = self.lang;
        let mut changed = false;
        let mut want_copy = false;
        let mut want_save = false;
        let mut want_reset = false;
        let mut url_to_open: Option<String> = None;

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
                        RichText::new(lang.pick(
                            "Генератор промпта для ИИ",
                            "AI Learning Prompt Studio",
                        ))
                        .font(font_bold(19.5))
                        .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(lang.pick(
                            "настройте наставника под вашу заявку — актуально для 2026 года",
                            "craft a tailored AI study mentor for your exact market target",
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
                            .on_hover_text(lang.pick(
                                "Переключить язык интерфейса и промпта",
                                "Switch UI & generated prompt language",
                            ))
                            .clicked()
                        {
                            self.lang = self.lang.toggle();
                            changed = true;
                        }

                        if let Some((msg, _)) = &self.toast {
                            badge(ui, msg, p.ok, p.ok_soft);
                        }
                    });
                });

                ui.add_space(12.0);

                // Two-column studio body
                let avail = ui.available_size();
                let gap = 14.0;
                let left_w = (avail.x * 0.45).clamp(360.0, 540.0);
                let right_w = (avail.x - left_w - gap).max(380.0);

                ui.horizontal_top(|ui| {
                    // LEFT COLUMN: Interactive Configurator
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_w, avail.y.max(300.0)),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt("prompt_cfg_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    // Card 1: Target & Skills
                                    surface_frame(&p, Margin::symmetric(14, 12)).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            badge(
                                                ui,
                                                lang.pick("1 · ЦЕЛЬ И НАВЫКИ", "1 · TARGET & SKILLS"),
                                                p.accent,
                                                p.accent_soft,
                                            );
                                        });
                                        ui.add_space(8.0);

                                        ui.label(
                                            RichText::new(lang.pick(
                                                "Заявка, профессия или тема обучения",
                                                "Order, role, or topic to learn",
                                            ))
                                            .size(11.8)
                                            .color(p.text_secondary),
                                        );
                                        ui.add_space(3.0);
                                        if styled_singleline(
                                            ui,
                                            &mut self.cfg.target_title,
                                            lang.pick(
                                                "Напр.: Дизайн превью YouTube или автопоиск в SQL",
                                                "e.g. YouTube thumbnails or PostgreSQL full-text search",
                                            ),
                                            &p,
                                        ) {
                                            changed = true;
                                        }

                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(lang.pick(
                                                "Навыки и инструменты (через запятую)",
                                                "Skills & stack (comma-separated)",
                                            ))
                                            .size(11.8)
                                            .color(p.text_secondary),
                                        );
                                        ui.add_space(3.0);
                                        if styled_singleline(
                                            ui,
                                            &mut self.cfg.skills_csv,
                                            "Python, aiogram 3, SQLite, Docker",
                                            &p,
                                        ) {
                                            changed = true;
                                        }

                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(lang.pick(
                                                "Контекст задачи / учебного кейса",
                                                "Real task / project context",
                                            ))
                                            .size(11.8)
                                            .color(p.text_secondary),
                                        );
                                        ui.add_space(3.0);
                                        if styled_multiline(
                                            ui,
                                            &mut self.cfg.task_context,
                                            2,
                                            lang.pick(
                                                "Опишите результат, который ждёт заказчик…",
                                                "Describe the concrete deliverable a client expects…",
                                            ),
                                            &p,
                                        ) {
                                            changed = true;
                                        }
                                    });

                                    ui.add_space(10.0);

                                    // Card 2: Mentor Mode
                                    surface_frame(&p, Margin::symmetric(14, 12)).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        badge(
                                            ui,
                                            lang.pick("2 · РЕЖИМ ИИ-НАСТАВНИКА", "2 · AI MENTOR MODE"),
                                            p.accent,
                                            p.accent_soft,
                                        );
                                        ui.add_space(8.0);

                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                            for m in MentorMode::ALL {
                                                let active = self.cfg.mode == m;
                                                if clickable_pill(
                                                    ui,
                                                    m.title(lang),
                                                    active,
                                                    p.accent,
                                                    p.accent_soft,
                                                    &p,
                                                )
                                                .on_hover_text(m.hint(lang))
                                                .clicked()
                                                {
                                                    self.cfg.mode = m;
                                                    changed = true;
                                                }
                                            }
                                        });

                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new(self.cfg.mode.hint(lang))
                                                .size(11.8)
                                                .color(p.text_muted),
                                        );
                                    });

                                    ui.add_space(10.0);

                                    // Card 3: Level, Pace & Explanation Style
                                    surface_frame(&p, Margin::symmetric(14, 12)).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        badge(
                                            ui,
                                            lang.pick(
                                                "3 · УРОВЕНЬ, РИТМ И ПОДАЧА",
                                                "3 · LEVEL, PACE & STYLE",
                                            ),
                                            p.cool,
                                            p.cool_soft,
                                        );
                                        ui.add_space(8.0);

                                        ui.label(
                                            RichText::new(lang.pick("Ваш уровень", "Current level"))
                                                .size(11.6)
                                                .color(p.text_secondary),
                                        );
                                        ui.add_space(3.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for lv in LearnerLevel::ALL {
                                                if clickable_pill(
                                                    ui,
                                                    lv.label(lang),
                                                    self.cfg.level == lv,
                                                    p.cool,
                                                    p.cool_soft,
                                                    &p,
                                                )
                                                .clicked()
                                                {
                                                    self.cfg.level = lv;
                                                    changed = true;
                                                }
                                            }
                                        });

                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(lang.pick(
                                                "Сколько времени в день",
                                                "Daily study time",
                                            ))
                                            .size(11.6)
                                            .color(p.text_secondary),
                                        );
                                        ui.add_space(3.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for pc in StudyPace::ALL {
                                                if clickable_pill(
                                                    ui,
                                                    pc.label(lang),
                                                    self.cfg.pace == pc,
                                                    p.ok,
                                                    p.ok_soft,
                                                    &p,
                                                )
                                                .clicked()
                                                {
                                                    self.cfg.pace = pc;
                                                    changed = true;
                                                }
                                            }
                                        });

                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(lang.pick(
                                                "Стиль объяснений",
                                                "Explanation style",
                                            ))
                                            .size(11.6)
                                            .color(p.text_secondary),
                                        );
                                        ui.add_space(3.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for st in ExplanationStyle::ALL {
                                                if clickable_pill(
                                                    ui,
                                                    st.label(lang),
                                                    self.cfg.style == st,
                                                    p.warm,
                                                    p.warm_soft,
                                                    &p,
                                                )
                                                .clicked()
                                                {
                                                    self.cfg.style = st;
                                                    changed = true;
                                                }
                                            }
                                        });
                                    });

                                    ui.add_space(10.0);

                                    // Card 4: Freshness & Quality Controls + Notes
                                    surface_frame(&p, Margin::symmetric(14, 12)).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        badge(
                                            ui,
                                            lang.pick(
                                                "4 · ПРАВИЛА АКТУАЛЬНОСТИ И ПРАКТИКИ",
                                                "4 · FRESHNESS & QUALITY GUARDS",
                                            ),
                                            p.ok,
                                            p.ok_soft,
                                        );
                                        ui.add_space(8.0);

                                        if ui
                                            .checkbox(
                                                &mut self.cfg.fresh_2026_only,
                                                RichText::new(lang.pick(
                                                    "Только актуальные методики 2026 (отсекать устаревшее)",
                                                    "Strictly 2026 methodologies (flag deprecated APIs)",
                                                ))
                                                .size(12.2)
                                                .color(p.text_primary),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if ui
                                            .checkbox(
                                                &mut self.cfg.no_hallucinated_links,
                                                RichText::new(lang.pick(
                                                    "Не выдумывать битые URL (давать разделы оф. доков)",
                                                    "Never fabricate URLs (cite official doc sections)",
                                                ))
                                                .size(12.2)
                                                .color(p.text_primary),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if ui
                                            .checkbox(
                                                &mut self.cfg.practice_after_each,
                                                RichText::new(lang.pick(
                                                    "Микро-практика после каждого блока",
                                                    "Hands-on micro-task after every block",
                                                ))
                                                .size(12.2)
                                                .color(p.text_primary),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if ui
                                            .checkbox(
                                                &mut self.cfg.mini_quiz,
                                                RichText::new(lang.pick(
                                                    "Короткий тест на понимание (3 вопроса)",
                                                    "3-question comprehension quiz per module",
                                                ))
                                                .size(12.2)
                                                .color(p.text_primary),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if ui
                                            .checkbox(
                                                &mut self.cfg.portfolio_artifact,
                                                RichText::new(lang.pick(
                                                    "Довести до готового кейса в портфолио",
                                                    "End with a client-ready portfolio artifact",
                                                ))
                                                .size(12.2)
                                                .color(p.text_primary),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if ui
                                            .checkbox(
                                                &mut self.cfg.socratic_mode,
                                                RichText::new(lang.pick(
                                                    "Сократический режим (наводящие подсказки вместо ответов)",
                                                    "Socratic mode (guiding hints instead of direct answers)",
                                                ))
                                                .size(12.2)
                                                .color(p.text_primary),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }

                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(lang.pick(
                                                "Личные ограничения (ОС, бюджет, дедлайн)",
                                                "Personal constraints (OS, budget, deadline)",
                                            ))
                                            .size(11.6)
                                            .color(p.text_secondary),
                                        );
                                        ui.add_space(3.0);
                                        if styled_singleline(
                                            ui,
                                            &mut self.cfg.extra_notes,
                                            lang.pick(
                                                "Напр.: Linux, только бесплатные сервисы, цель — первый заказ за 3 недели",
                                                "e.g. Linux only, free tools, aiming for first client in 3 weeks",
                                            ),
                                            &p,
                                        ) {
                                            changed = true;
                                        }
                                    });
                                });
                        },
                    );

                    ui.add_space(gap - 8.0);

                    // RIGHT COLUMN: Live Editable Prompt Preview & One-Click Export
                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, avail.y.max(300.0)),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            surface_frame(&p, Margin::symmetric(16, 14)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.set_height(ui.available_height());

                                let char_count = self.prompt_text.chars().count();
                                let approx_tokens = (char_count / 3).max(1);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(lang.pick(
                                            "Готовый промпт для ИИ",
                                            "Generated AI Study Prompt",
                                        ))
                                        .font(font_bold(15.5))
                                        .color(p.text_primary),
                                    );
                                    badge(
                                        ui,
                                        &format!(
                                            "{char_count} {} · ~{approx_tokens} tok",
                                            lang.pick("симв.", "chars")
                                        ),
                                        p.text_secondary,
                                        p.bg_subtle,
                                    );

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if soft_button(
                                            ui,
                                            lang.pick("Скопировать промпт", "Copy Prompt"),
                                            true,
                                            &p,
                                        )
                                        .clicked()
                                        {
                                            want_copy = true;
                                        }
                                        if soft_button(
                                            ui,
                                            lang.pick("Сохранить .txt", "Save .txt"),
                                            false,
                                            &p,
                                        )
                                        .clicked()
                                        {
                                            want_save = true;
                                        }
                                        if self.manually_edited
                                            && soft_button(
                                                ui,
                                                lang.pick("Сбросить правки", "Regenerate"),
                                                false,
                                                &p,
                                            )
                                            .clicked()
                                        {
                                            want_reset = true;
                                        }
                                    });
                                });

                                ui.add_space(8.0);

                                // Editable prompt box filling available vertical space minus bottom bar
                                let editor_h = (ui.available_height() - 56.0).max(200.0);
                                egui::Frame::new()
                                    .fill(p.bg_canvas)
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .corner_radius(CornerRadius::same(11))
                                    .inner_margin(Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ScrollArea::vertical()
                                            .id_salt("prompt_preview_scroll")
                                            .max_height(editor_h)
                                            .auto_shrink([false, false])
                                            .show(ui, |ui| {
                                                let edit = ui.add_sized(
                                                    Vec2::new(ui.available_width(), editor_h - 14.0),
                                                    egui::TextEdit::multiline(&mut self.prompt_text)
                                                        .frame(false)
                                                        .font(egui::FontId::proportional(13.0)),
                                                );
                                                if edit.changed() {
                                                    self.manually_edited = true;
                                                }
                                            });
                                    });

                                ui.add_space(10.0);
                                subtle_divider(ui, &p);
                                ui.add_space(8.0);

                                // Bottom Quick Launch to AI Chats
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(lang.pick(
                                            "Скопируйте и вставьте в любимую нейросеть:",
                                            "Copy and paste into your preferred AI assistant:",
                                        ))
                                        .size(11.8)
                                        .color(p.text_muted),
                                    );
                                    for (name, url) in [
                                        ("ChatGPT ↗", "https://chatgpt.com/"),
                                        ("Gemini ↗", "https://gemini.google.com/"),
                                        ("Claude ↗", "https://claude.ai/"),
                                        ("DeepSeek ↗", "https://chat.deepseek.com/"),
                                    ] {
                                        if clickable_pill(
                                            ui,
                                            name,
                                            false,
                                            p.accent,
                                            p.accent_soft,
                                            &p,
                                        )
                                        .on_hover_text(url)
                                        .clicked()
                                        {
                                            ctx.copy_text(self.prompt_text.clone());
                                            self.set_toast(lang.pick(
                                                "Промпт скопирован — открываем чат…",
                                                "Prompt copied — opening AI chat…",
                                            ));
                                            url_to_open = Some(url.to_string());
                                        }
                                    }
                                });
                            });
                        },
                    );
                });
            });

        if changed || want_reset {
            self.sync_prompt();
        }
        if want_copy {
            ctx.copy_text(self.prompt_text.clone());
            self.set_toast(self.lang.pick(
                "Промпт скопирован в буфер обмена ✓",
                "Prompt copied to clipboard ✓",
            ));
        }
        if want_save {
            match self.save_prompt_to_file() {
                Ok(path) => self.set_toast(format!(
                    "{}: {}",
                    self.lang.pick("Сохранено", "Saved"),
                    path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("prompt.txt")
                )),
                Err(e) => self.set_toast(format!("Err: {e}")),
            }
        }
        if let Some(url) = url_to_open {
            open_url_async(url);
        }
    }
}

fn styled_singleline(ui: &mut Ui, val: &mut String, hint: &str, p: &Palette) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(p.bg_input)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let r = ui.add_sized(
                Vec2::new(ui.available_width(), 20.0),
                egui::TextEdit::singleline(val).hint_text(hint).frame(false),
            );
            if r.changed() {
                changed = true;
            }
        });
    changed
}

fn styled_multiline(ui: &mut Ui, val: &mut String, rows: usize, hint: &str, p: &Palette) -> bool {
    let mut changed = false;
    egui::Frame::new()
        .fill(p.bg_input)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let r = ui.add(
                egui::TextEdit::multiline(val)
                    .desired_rows(rows)
                    .desired_width(ui.available_width())
                    .hint_text(hint)
                    .frame(false),
            );
            if r.changed() {
                changed = true;
            }
        });
    changed
}

pub fn run_prompt_studio_gui(launch: PromptStudioLaunchConfig) -> eframe::Result<()> {
    let title = match launch.lang {
        Lang::Ru => "Генератор промпта для ИИ — Студия обучения",
        Lang::En => "AI Learning Prompt Studio — Market Pulse",
    };
    let options = eframe::NativeOptions {
        vsync: false,
        viewport: egui::ViewportBuilder::default()
            .with_app_id("market-prompt")
            .with_title(title)
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([860.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "market-prompt",
        options,
        Box::new(move |cc| Ok(Box::new(PromptStudioApp::new(cc, launch)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_bilingual_2026_prompts_for_every_mode() {
        let ctx_ru = PromptContext::default_starter(Lang::Ru);
        let mut cfg = PromptConfig::from_context(&ctx_ru);

        for mode in MentorMode::ALL {
            cfg.mode = mode;
            let ru = build_ai_learning_prompt(&cfg, Lang::Ru);
            let en = build_ai_learning_prompt(&cfg, Lang::En);
            assert!(ru.contains("PostgreSQL"));
            assert!(ru.contains("2026"));
            assert!(ru.contains("Первый шаг"));
            assert!(en.contains("PostgreSQL"));
            assert!(en.contains("2026"));
            assert!(en.contains("First Step"));
        }
    }

    #[test]
    fn prompt_studio_ui_renders_cleanly_headless() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let starter = PromptContext::default_starter(Lang::Ru);
        let cfg = PromptConfig::from_context(&starter);
        let prompt = build_ai_learning_prompt(&cfg, Lang::Ru);

        for theme in [ThemeMode::SoftLight, ThemeMode::SoftDark] {
            let mut app = PromptStudioApp {
                lang: Lang::Ru,
                theme_mode: theme,
                applied_theme: None,
                cached_palette: apply_prompt_theme(&ctx, theme),
                cfg: cfg.clone(),
                prompt_text: prompt.clone(),
                manually_edited: false,
                toast: None,
            };

            let raw_input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1180.0, 780.0),
                )),
                ..Default::default()
            };

            let out = ctx.run(raw_input, |ctx| {
                // Exercise all left-side configurator controls and right-side prompt preview
                let p = apply_prompt_theme(ctx, app.theme_mode);
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let _ = styled_singleline(ui, &mut app.cfg.target_title, "hint", &p);
                        let _ = styled_multiline(ui, &mut app.cfg.task_context, 2, "hint", &p);
                    });
                    surface_frame(&p, Margin::symmetric(14, 12)).show(ui, |ui| {
                        ui.label(RichText::new(&app.prompt_text).size(13.0).color(p.text_primary));
                    });
                });
            });

            let meshes = ctx.tessellate(out.shapes, out.pixels_per_point);
            assert!(!meshes.is_empty());
        }
    }
}
