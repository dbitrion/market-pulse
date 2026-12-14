use crate::i18n::Lang;
use crate::learn::catalog::{find_guide_for_skill, ResourceKind, SkillGuide};
use crate::models::{EntryLevel, LearnHandoff};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillPriority {
    Core,
    Supporting,
    Bonus,
}

impl SkillPriority {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (SkillPriority::Core, Lang::Ru) => "База · учить первым",
            (SkillPriority::Core, Lang::En) => "Core · learn first",
            (SkillPriority::Supporting, Lang::Ru) => "Инструмент · второй шаг",
            (SkillPriority::Supporting, Lang::En) => "Supporting · next step",
            (SkillPriority::Bonus, Lang::Ru) => "Рост чека · усиление",
            (SkillPriority::Bonus, Lang::En) => "Growth edge · higher pay",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MatchedSkillPlan {
    pub raw_skill: String,
    pub priority: SkillPriority,
    pub guide: Option<&'static SkillGuide>,
    pub fallback_theory_url_ru: String,
    pub fallback_theory_url_en: String,
    pub fallback_practice_url_ru: String,
    pub fallback_practice_url_en: String,
}

#[derive(Debug, Clone)]
pub struct StudyStep {
    pub id: String,
    pub phase_ru: String,
    pub phase_en: String,
    pub title_ru: String,
    pub title_en: String,
    pub detail_ru: String,
    pub detail_en: String,
}

#[derive(Debug, Clone)]
pub struct LearningPlan {
    pub handoff: LearnHandoff,
    pub skills: Vec<MatchedSkillPlan>,
    pub steps: Vec<StudyStep>,
    pub practice_brief_ru: String,
    pub practice_brief_en: String,
    pub weekly_schedule_ru: String,
    pub weekly_schedule_en: String,
}

pub fn build_learning_plan(handoff: &LearnHandoff) -> LearningPlan {
    let title_lower = handoff.order_title.to_lowercase();
    let mut skills: Vec<MatchedSkillPlan> = Vec::new();
    let mut seen_guide_ids: HashSet<&'static str> = HashSet::new();

    for (idx, raw) in handoff.required_skills.iter().enumerate() {
        let guide = find_guide_for_skill(raw);
        if let Some(g) = guide {
            if !seen_guide_ids.insert(g.id) {
                continue;
            }
        }

        let in_title = raw
            .split('/')
            .any(|part| {
                let p = part.trim().to_lowercase();
                p.len() >= 2 && title_lower.contains(&p)
            });

        let priority = if in_title || idx < 2 {
            SkillPriority::Core
        } else if idx < 4 {
            SkillPriority::Supporting
        } else {
            SkillPriority::Bonus
        };

        let encoded = url::form_urlencoded::byte_serialize(raw.as_bytes()).collect::<String>();
        let fallback_theory_url_ru = format!("https://habr.com/ru/search/?q={encoded}");
        let fallback_theory_url_en = format!("https://roadmap.sh/search?q={encoded}");
        let fallback_practice_url_ru = format!("https://stepik.org/catalog/search?q={encoded}");
        let fallback_practice_url_en =
            format!("https://github.com/search?q={encoded}+beginner+project&type=repositories");

        skills.push(MatchedSkillPlan {
            raw_skill: raw.clone(),
            priority,
            guide,
            fallback_theory_url_ru,
            fallback_theory_url_en,
            fallback_practice_url_ru,
            fallback_practice_url_en,
        });
    }

    // Sort: Core first, then Supporting, then Bonus
    skills.sort_by_key(|s| match s.priority {
        SkillPriority::Core => 0,
        SkillPriority::Supporting => 1,
        SkillPriority::Bonus => 2,
    });

    let core_names: Vec<String> = skills
        .iter()
        .filter(|s| s.priority == SkillPriority::Core)
        .map(|s| s.raw_skill.clone())
        .collect();
    let core_str = if core_names.is_empty() {
        handoff.required_skills.join(", ")
    } else {
        core_names.join(", ")
    };

    let support_names: Vec<String> = skills
        .iter()
        .filter(|s| s.priority != SkillPriority::Core)
        .map(|s| s.raw_skill.clone())
        .collect();
    let support_str = if support_names.is_empty() {
        "портфолио и отработка скорости".to_string()
    } else {
        support_names.join(", ")
    };

    let key_prefix = format!("plan:{}", handoff.category_id);

    let mut steps = vec![
        StudyStep {
            id: format!("{key_prefix}:step1"),
            phase_ru: "Этап 1 · Теория".into(),
            phase_en: "Phase 1 · Theory".into(),
            title_ru: format!("Освоить фундамент: {core_str}"),
            title_en: format!("Master core fundamentals: {core_str}"),
            detail_ru: "Пройдите ссылки из блока «Теория» ниже, конспектируя только рабочие приёмы и сразу пробуя каждый пример руками.".into(),
            detail_en: "Work through the Theory links below, taking concise notes and reproducing every example hands-on.".into(),
        },
        StudyStep {
            id: format!("{key_prefix}:step2"),
            phase_ru: "Этап 2 · Тренажёры".into(),
            phase_en: "Phase 2 · Drills".into(),
            title_ru: "Набить руку на интерактивной практике".into(),
            title_en: "Build muscle memory with guided drills".into(),
            detail_ru: "Решите 10–15 типовых практических задач по ссылкам из блока «Практика», чтобы не тормозить на рутинных операциях.".into(),
            detail_en: "Complete 10–15 interactive drills from the Practice links below so fundamentals become second nature.".into(),
        },
        StudyStep {
            id: format!("{key_prefix}:step3"),
            phase_ru: "Этап 3 · Прототип заявки".into(),
            phase_en: "Phase 3 · Mock Order".into(),
            title_ru: "Сделать учебный проект точь-в-точь под эту заявку".into(),
            title_en: "Build a portfolio piece mirroring this exact posting".into(),
            detail_ru: format!(
                "Повторите ключевую задачу из заявки «{}», подключив {}. Оформите результат в кейс «до / после» или репозиторий с README.",
                handoff.order_title, support_str
            ),
            detail_en: format!(
                "Replicate the core deliverable of \"{}\" using {}. Package the result as a clean case study or documented repo.",
                handoff.order_title, support_str
            ),
        },
        StudyStep {
            id: format!("{key_prefix}:step4"),
            phase_ru: "Этап 4 · Выход на рынок".into(),
            phase_en: "Phase 4 · Landing Work".into(),
            title_ru: "Упаковать 3 кейса и начать откликаться".into(),
            title_en: "Package 3 portfolio pieces & start applying".into(),
            detail_ru: "Сделайте 2–3 вариации проекта под смежные задачи из этой категории. В отклике сразу прикладывайте релевантный пример и план решения.".into(),
            detail_en: "Create 2–3 variations for neighboring orders in this category. Lead every proposal with a relevant sample and a 3-bullet plan.".into(),
        },
    ];

    // Append category-specific roadmap items if present
    for (i, item) in handoff.category_roadmap_ru.iter().take(2).enumerate() {
        steps.push(StudyStep {
            id: format!("{key_prefix}:cat_{i}"),
            phase_ru: format!("Совет ниши #{}", i + 1),
            phase_en: format!("Niche Tip #{}", i + 1),
            title_ru: item.clone(),
            title_en: item.clone(),
            detail_ru: "Специфическая рекомендация для быстрого закрепления в выбранной категории.".into(),
            detail_en: "Targeted milestone for building traction in this specific market niche.".into(),
        });
    }

    let practice_brief_ru = format!(
        "Учебное задание под эту заявку: представьте, что клиент уже одобрил вас на задачу «{}». Выделите 3 главных результата, которые ожидает заказчик, соберите рабочий прототип с использованием ({}) и запишите короткую демонстрацию результата (скриншоты / видео / ссылка).",
        handoff.order_title, core_str
    );
    let practice_brief_en = format!(
        "Hands-on simulation: imagine the client just hired you for \"{}\". Define the 3 concrete deliverables expected, build a clean working prototype using ({}), and document the outcome (screenshots, demo video, or live repo).",
        handoff.order_title, core_str
    );

    let (weekly_schedule_ru, weekly_schedule_en) = match handoff.entry_level {
        EntryLevel::Low => (
            "Ритм 1.5 ч/день: 30% теория → 70% практика. Первые уверенные работы появятся за 2–4 недели.",
            "1.5 hrs/day rhythm: 30% theory → 70% practice. First client-ready portfolio pieces in 2–4 weeks.",
        ),
        EntryLevel::Medium => (
            "Ритм 2 ч/день: 1-й месяц база и тренажёры, 2–3-й месяц пет-проекты и имитация реальных заказов.",
            "2 hrs/day rhythm: Month 1 fundamentals & drills, Months 2–3 realistic mock projects & portfolio.",
        ),
        EntryLevel::High => (
            "Ритм 2–3 ч/день: системная теория, продакшен-архитектура, тесты/деплой и 2 глубоких пет-проекта.",
            "2–3 hrs/day rhythm: deep fundamentals, production architecture, tests/deploy, and 2 flagship projects.",
        ),
    };

    LearningPlan {
        handoff: handoff.clone(),
        skills,
        steps,
        practice_brief_ru,
        practice_brief_en,
        weekly_schedule_ru: weekly_schedule_ru.to_string(),
        weekly_schedule_en: weekly_schedule_en.to_string(),
    }
}

pub fn count_resources_by_kind(plan: &LearningPlan, kind: ResourceKind) -> usize {
    plan.skills
        .iter()
        .map(|s| {
            s.guide
                .map(|g| g.resources.iter().filter(|r| r.kind == kind).count())
                .unwrap_or(1)
        })
        .sum()
}
