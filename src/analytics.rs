use crate::models::{
    AnalyzedOrder, ClusterReport, EntryLevel, FilterState, MarketAnalytics, MarketKind,
    MarketSnapshot, ProfitableCluster, ProfitableOrder, RawOrder, SortMode, Sphere, SphereReport,
};
use crate::taxonomy::{matches_rule, ArchetypeDef, ARCHETYPES, OTHER_ARCHETYPE, SKILL_LEXICON};
use std::collections::HashMap;

pub fn classify_order(order: &RawOrder) -> Option<&'static ArchetypeDef> {
    let title_l = order.title.to_lowercase();
    let tags_l = order.tags.join(" ").to_lowercase();
    let summary_l = order.summary.to_lowercase();

    let mut best: Option<(&'static ArchetypeDef, u32)> = None;

    for def in ARCHETYPES {
        let mut score: u32 = 0;
        for rule in def.rules {
            if matches_rule(&title_l, rule) {
                score += rule.weight * 3;
            } else if !tags_l.is_empty() && matches_rule(&tags_l, rule) {
                score += rule.weight * 2;
            } else if !summary_l.is_empty() && matches_rule(&summary_l, rule) {
                score += rule.weight;
            }
        }
        if score >= 6 {
            if best.map(|(_, s)| score > s).unwrap_or(true) {
                best = Some((def, score));
            }
        }
    }

    best.map(|(def, _)| def)
}

pub fn extract_skills(order: &RawOrder) -> Vec<&'static str> {
    let combined = format!(
        "{} {} {}",
        order.title,
        order.tags.join(" "),
        order.summary
    )
    .to_lowercase();

    let mut out = Vec::new();
    for skill in SKILL_LEXICON {
        if skill.aliases.iter().any(|r| matches_rule(&combined, r)) {
            out.push(skill.display);
        }
    }
    out
}

/// Builds a clean, human-readable required skills list for EVERY order:
/// 1. Detected technologies/skills from the bilingual lexicon
/// 2. Clean platform tags from the listing (if not noisy boilerplate)
/// 3. Fallback canonical skills of the matched category so no order is left without guidance
fn push_unique_skill(skills: &mut Vec<String>, cand: &str) {
    let cleaned = cand.trim();
    if cleaned.is_empty() || cleaned.len() > 28 {
        return;
    }
    let low = cleaned.to_lowercase();
    if matches!(
        low.as_str(),
        "remote"
            | "удалённо"
            | "удаленно"
            | "full-time"
            | "part-time"
            | "contract"
            | "other"
            | "all"
            | "worldwide"
            | "usa"
            | "uk"
            | "europe"
            | "digital nomad"
            | "non tech"
            | "exec"
    ) {
        return;
    }
    if !skills
        .iter()
        .any(|s| s.eq_ignore_ascii_case(cleaned) || s.to_lowercase() == low)
    {
        skills.push(cleaned.to_string());
    }
}

pub fn build_required_skills(
    order: &RawOrder,
    lexicon_skills: &[&'static str],
    def: &'static ArchetypeDef,
) -> Vec<String> {
    let mut skills: Vec<String> = Vec::with_capacity(6);

    for &sk in lexicon_skills {
        push_unique_skill(&mut skills, sk);
    }

    for tag in &order.tags {
        if skills.len() >= 6 {
            break;
        }
        push_unique_skill(&mut skills, tag);
    }

    if skills.len() < 2 {
        for &fallback in def.default_skills {
            if skills.len() >= 4 {
                break;
            }
            push_unique_skill(&mut skills, fallback);
        }
    }

    skills.truncate(6);
    skills
}

pub fn analyze_market(snapshot: &MarketSnapshot, filters: &FilterState) -> MarketAnalytics {
    let query_l = filters.query.trim().to_lowercase();
    let query_tokens: Vec<&str> = query_l.split_whitespace().collect();

    let mut analyzed_list: Vec<(AnalyzedOrder, &'static ArchetypeDef, Vec<&'static str>)> =
        Vec::new();

    for order in &snapshot.orders {
        if filters.disabled_sources.contains(&order.source_id) {
            continue;
        }
        if let Some(m) = filters.market {
            if order.market != m {
                continue;
            }
        }
        if let Some(r) = filters.region {
            if order.region != r {
                continue;
            }
        }

        let def = classify_order(order).unwrap_or(&OTHER_ARCHETYPE);

        if let Some(sp) = filters.sphere {
            if def.sphere != sp {
                continue;
            }
        }

        let lex_skills = extract_skills(order);
        let required_skills = build_required_skills(order, &lex_skills, def);

        if !query_tokens.is_empty() {
            let haystack = format!(
                "{} {} {} {} {} {} {} {}",
                order.title,
                order.summary,
                order.tags.join(" "),
                order.source_name,
                def.title,
                def.subtitle,
                def.sphere.label_ru(),
                required_skills.join(" ")
            )
            .to_lowercase();
            if !query_tokens.iter().all(|t| haystack.contains(t)) {
                continue;
            }
        }

        let analyzed = AnalyzedOrder {
            order: order.clone(),
            category_id: def.id.to_string(),
            category_title: def.title.to_string(),
            sphere: def.sphere,
            required_skills,
        };
        analyzed_list.push((analyzed, def, lex_skills));
    }

    let total_orders = analyzed_list.len();
    let freelance_orders = analyzed_list
        .iter()
        .filter(|(a, _, _)| a.order.market == MarketKind::Freelance)
        .count();
    let job_orders = total_orders.saturating_sub(freelance_orders);

    struct Bucket {
        def: &'static ArchetypeDef,
        orders: Vec<AnalyzedOrder>,
        freelance_count: usize,
        job_count: usize,
        project_budgets: Vec<u64>,
        salary_budgets: Vec<u64>,
        source_counts: HashMap<String, usize>,
        skill_counts: HashMap<&'static str, usize>,
    }

    let mut buckets: HashMap<&'static str, Bucket> = HashMap::new();
    let mut global_skills: HashMap<&'static str, usize> = HashMap::new();

    for (analyzed, def, lex_skills) in &analyzed_list {
        for &sk in lex_skills {
            *global_skills.entry(sk).or_insert(0) += 1;
        }

        let b = buckets.entry(def.id).or_insert_with(|| Bucket {
            def,
            orders: Vec::new(),
            freelance_count: 0,
            job_count: 0,
            project_budgets: Vec::new(),
            salary_budgets: Vec::new(),
            source_counts: HashMap::new(),
            skill_counts: HashMap::new(),
        });

        if analyzed.order.market == MarketKind::Freelance {
            b.freelance_count += 1;
        } else {
            b.job_count += 1;
        }

        if let Some(budget) = &analyzed.order.budget {
            if let Some(mid) = budget.midpoint_rub() {
                if budget.is_monthly {
                    b.salary_budgets.push(mid);
                } else {
                    b.project_budgets.push(mid);
                }
            }
        }

        *b.source_counts
            .entry(analyzed.order.source_name.clone())
            .or_insert(0) += 1;
        for &sk in lex_skills {
            *b.skill_counts.entry(sk).or_insert(0) += 1;
        }
        b.orders.push(analyzed.clone());
    }

    let max_bucket_count = buckets
        .values()
        .filter(|b| b.def.id != OTHER_ARCHETYPE.id)
        .map(|b| b.orders.len())
        .max()
        .or_else(|| buckets.values().map(|b| b.orders.len()).max())
        .unwrap_or(1)
        .max(1);

    let denom = total_orders.max(1);

    let mut clusters: Vec<ClusterReport> = buckets
        .into_values()
        .map(|mut b| {
            let count = b.orders.len();
            let share_pct = (count as f32 / denom as f32) * 100.0;
            let median_project_rub = median(&mut b.project_budgets);
            let median_salary_rub = median(&mut b.salary_budgets);

            let mut source_breakdown: Vec<(String, usize)> = b.source_counts.into_iter().collect();
            source_breakdown.sort_by(|a, c| c.1.cmp(&a.1).then(a.0.cmp(&c.0)));

            let mut top_skills: Vec<(String, usize)> = b
                .skill_counts
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect();
            top_skills.sort_by(|a, c| c.1.cmp(&a.1).then(a.0.cmp(&c.0)));
            top_skills.truncate(8);

            // Keep ALL orders inside the category! Sort newest & budgeted first.
            b.orders.sort_by(|x, y| {
                let x_has_budget = x.order.budget.is_some();
                let y_has_budget = y.order.budget.is_some();
                y_has_budget
                    .cmp(&x_has_budget)
                    .then(y.order.published_ts.cmp(&x.order.published_ts))
            });

            let prospect_score = if b.def.id == OTHER_ARCHETYPE.id {
                45
            } else {
                compute_prospect_score(
                    count,
                    max_bucket_count,
                    source_breakdown.len(),
                    b.freelance_count > 0 && b.job_count > 0,
                    median_project_rub,
                    median_salary_rub,
                    b.def.entry_level,
                )
            };

            ClusterReport {
                archetype_id: b.def.id.to_string(),
                title: b.def.title.to_string(),
                subtitle: b.def.subtitle.to_string(),
                sphere: b.def.sphere,
                entry_level: b.def.entry_level,
                time_to_start: b.def.time_to_start.to_string(),
                why_in_demand: b.def.why_in_demand.to_string(),
                roadmap: b.def.roadmap.iter().map(|s| s.to_string()).collect(),
                default_skills: b.def.default_skills.iter().map(|s| s.to_string()).collect(),
                count,
                freelance_count: b.freelance_count,
                job_count: b.job_count,
                share_pct,
                median_project_rub,
                median_salary_rub,
                prospect_score,
                source_breakdown,
                top_skills,
                orders: b.orders,
            }
        })
        .collect();

    // Always place "other_tasks" at the very bottom so concrete specializations stay first
    let is_other = |c: &ClusterReport| c.archetype_id == OTHER_ARCHETYPE.id;
    match filters.sort {
        SortMode::Frequency => {
            clusters.sort_by(|a, b| {
                is_other(a)
                    .cmp(&is_other(b))
                    .then(b.count.cmp(&a.count))
                    .then(b.prospect_score.cmp(&a.prospect_score))
            });
        }
        SortMode::ProspectScore => {
            clusters.sort_by(|a, b| {
                is_other(a)
                    .cmp(&is_other(b))
                    .then(b.prospect_score.cmp(&a.prospect_score))
                    .then(b.count.cmp(&a.count))
            });
        }
        SortMode::Budget => {
            let budget_key = |c: &ClusterReport| -> u64 {
                c.median_salary_rub
                    .or_else(|| c.median_project_rub.map(|p| p * 4))
                    .unwrap_or(0)
            };
            clusters.sort_by(|a, b| {
                is_other(a)
                    .cmp(&is_other(b))
                    .then(budget_key(b).cmp(&budget_key(a)))
                    .then(b.count.cmp(&a.count))
            });
        }
        SortMode::BeginnerFriendly => {
            clusters.sort_by(|a, b| {
                is_other(a)
                    .cmp(&is_other(b))
                    .then(a.entry_level.difficulty_rank().cmp(&b.entry_level.difficulty_rank()))
                    .then(b.count.cmp(&a.count))
            });
        }
    }

    // Sphere aggregation
    let mut sphere_reports: Vec<SphereReport> = Sphere::ALL
        .iter()
        .filter_map(|&sp| {
            let matching: Vec<&ClusterReport> =
                clusters.iter().filter(|c| c.sphere == sp).collect();
            let count: usize = matching.iter().map(|c| c.count).sum();
            if count == 0 {
                return None;
            }
            let freelance_count: usize = matching.iter().map(|c| c.freelance_count).sum();
            let job_count: usize = matching.iter().map(|c| c.job_count).sum();
            let share_pct = (count as f32 / denom as f32) * 100.0;

            let mut proj_vals: Vec<u64> = matching
                .iter()
                .filter_map(|c| c.median_project_rub)
                .collect();
            let mut sal_vals: Vec<u64> = matching
                .iter()
                .filter_map(|c| c.median_salary_rub)
                .collect();

            let mut top_archetypes: Vec<(String, usize)> = matching
                .iter()
                .filter(|c| c.archetype_id != OTHER_ARCHETYPE.id)
                .map(|c| (c.title.clone(), c.count))
                .collect();
            top_archetypes.sort_by(|a, b| b.1.cmp(&a.1));
            top_archetypes.truncate(4);

            let weighted: usize = matching
                .iter()
                .map(|c| c.prospect_score as usize * c.count)
                .sum();
            let avg_prospect = (weighted / count.max(1)).min(100) as u8;

            Some(SphereReport {
                sphere: sp,
                count,
                share_pct,
                freelance_count,
                job_count,
                median_project_rub: median(&mut proj_vals),
                median_salary_rub: median(&mut sal_vals),
                prospect_score: avg_prospect,
                top_archetypes,
            })
        })
        .collect();

    sphere_reports.sort_by(|a, b| {
        (a.sphere == Sphere::Other)
            .cmp(&(b.sphere == Sphere::Other))
            .then(b.count.cmp(&a.count))
    });

    let mut trending_keywords: Vec<(String, usize)> = global_skills
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    trending_keywords.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    trending_keywords.truncate(18);

    let mut filtered_orders: Vec<AnalyzedOrder> =
        analyzed_list.into_iter().map(|(a, _, _)| a).collect();
    filtered_orders.sort_by(|a, b| b.order.published_ts.cmp(&a.order.published_ts));

    // Build dedicated "Most Profitable" rankings (freelance projects, monthly salaries, and top niches)
    let mut profitable_projects: Vec<ProfitableOrder> = Vec::new();
    let mut profitable_salaries: Vec<ProfitableOrder> = Vec::new();
    for analyzed in &filtered_orders {
        if let Some(budget) = &analyzed.order.budget {
            if let Some(mid) = budget.midpoint_rub() {
                if mid > 0 {
                    let item = ProfitableOrder {
                        analyzed: analyzed.clone(),
                        effective_rub: mid,
                        is_monthly: budget.is_monthly,
                        budget_display: budget.format_compact_rub(),
                    };
                    if budget.is_monthly {
                        profitable_salaries.push(item);
                    } else {
                        profitable_projects.push(item);
                    }
                }
            }
        }
    }
    profitable_projects.sort_by(|a, b| {
        b.effective_rub
            .cmp(&a.effective_rub)
            .then(b.analyzed.order.published_ts.cmp(&a.analyzed.order.published_ts))
    });
    profitable_salaries.sort_by(|a, b| {
        b.effective_rub
            .cmp(&a.effective_rub)
            .then(b.analyzed.order.published_ts.cmp(&a.analyzed.order.published_ts))
    });

    let mut profitable_clusters: Vec<ProfitableCluster> = clusters
        .iter()
        .filter_map(|c| {
            let mut max_proj: Option<u64> = None;
            let mut max_sal: Option<u64> = None;
            let mut budgeted_count = 0usize;
            for ao in &c.orders {
                if let Some(b) = &ao.order.budget {
                    if let Some(mid) = b.midpoint_rub() {
                        if mid > 0 {
                            budgeted_count += 1;
                            if b.is_monthly {
                                max_sal = Some(max_sal.map_or(mid, |cur| cur.max(mid)));
                            } else {
                                max_proj = Some(max_proj.map_or(mid, |cur| cur.max(mid)));
                            }
                        }
                    }
                }
            }
            if budgeted_count == 0 {
                return None;
            }
            let sal_eq = c.median_salary_rub.unwrap_or(0);
            let proj_eq = c.median_project_rub.map(|p| p.saturating_mul(4)).unwrap_or(0);
            let earning_power_rub = sal_eq.max(proj_eq);
            let roi_score = compute_roi_score(
                earning_power_rub,
                c.count,
                max_bucket_count,
                c.entry_level,
            );
            let top_skills: Vec<String> = if !c.top_skills.is_empty() {
                c.top_skills.iter().take(5).map(|(s, _)| s.clone()).collect()
            } else {
                c.default_skills.iter().take(5).cloned().collect()
            };

            Some(ProfitableCluster {
                archetype_id: c.archetype_id.clone(),
                title: c.title.clone(),
                sphere: c.sphere,
                entry_level: c.entry_level,
                time_to_start: c.time_to_start.clone(),
                count: c.count,
                budgeted_count,
                median_project_rub: c.median_project_rub,
                max_project_rub: max_proj,
                median_salary_rub: c.median_salary_rub,
                max_salary_rub: max_sal,
                earning_power_rub,
                roi_score,
                top_skills,
            })
        })
        .collect();

    profitable_clusters.sort_by(|a, b| {
        let a_other = a.archetype_id == OTHER_ARCHETYPE.id;
        let b_other = b.archetype_id == OTHER_ARCHETYPE.id;
        a_other
            .cmp(&b_other)
            .then(b.earning_power_rub.cmp(&a.earning_power_rub))
            .then(b.count.cmp(&a.count))
    });

    MarketAnalytics {
        total_orders,
        freelance_orders,
        job_orders,
        clusters,
        spheres: sphere_reports,
        trending_keywords,
        filtered_orders,
        profitable_projects,
        profitable_salaries,
        profitable_clusters,
    }
}

fn compute_roi_score(
    earning_power_rub: u64,
    count: usize,
    max_count: usize,
    entry_level: EntryLevel,
) -> u8 {
    let pay_pts = ((earning_power_rub as f32 / 350_000.0).clamp(0.15, 1.0)) * 54.0;
    let access_pts = match entry_level {
        EntryLevel::Low => 27.0,
        EntryLevel::Medium => 17.0,
        EntryLevel::High => 8.0,
    };
    let demand_pts = ((count as f32 / max_count.max(1) as f32).clamp(0.0, 1.0)).sqrt() * 19.0;
    (pay_pts + access_pts + demand_pts)
        .round()
        .clamp(15.0, 99.0) as u8
}

fn median(values: &mut [u64]) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        Some(values[mid])
    } else {
        Some((values[mid - 1] + values[mid]) / 2)
    }
}

fn compute_prospect_score(
    count: usize,
    max_count: usize,
    source_diversity: usize,
    both_markets: bool,
    median_project_rub: Option<u64>,
    median_salary_rub: Option<u64>,
    entry_level: EntryLevel,
) -> u8 {
    let ratio = (count as f32 / max_count.max(1) as f32).clamp(0.0, 1.0);
    let demand_pts = ratio.sqrt() * 48.0;

    let source_pts =
        (source_diversity.min(5) as f32 / 5.0) * 14.0 + if both_markets { 8.0 } else { 3.0 };

    let budget_pts = if let Some(sal) = median_salary_rub {
        ((sal as f32 / 220_000.0).clamp(0.25, 1.0)) * 18.0
    } else if let Some(proj) = median_project_rub {
        ((proj as f32 / 45_000.0).clamp(0.25, 1.0)) * 16.0
    } else {
        9.0
    };

    let access_pts = match entry_level {
        EntryLevel::Low => 12.0,
        EntryLevel::Medium => 9.0,
        EntryLevel::High => 6.0,
    };

    (demand_pts + source_pts + budget_pts + access_pts)
        .round()
        .clamp(15.0, 99.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{MarketKind, Region};
    use crate::sources::parse_budget_from_text;

    fn mock_order(title: &str, summary: &str, tags: &[&str]) -> RawOrder {
        RawOrder {
            id: "test".into(),
            title: title.into(),
            summary: summary.into(),
            source_id: "test".into(),
            source_name: "Test".into(),
            market: MarketKind::Freelance,
            region: Region::Cis,
            url: "https://example.com".into(),
            budget: None,
            tags: tags.iter().map(|s| s.to_string()).collect(),
            published_ts: 1_700_000_000,
        }
    }

    #[test]
    fn classifies_user_example_thumbnail_request() {
        let o = mock_order(
            "Сделать красивый дизайн на превью видео YouTube",
            "Нужна кликабельная обложка для канала про технологии, Photoshop или Figma",
            &["Дизайн", "YouTube"],
        );
        let arch = classify_order(&o).expect("should match thumbnail archetype");
        assert_eq!(arch.id, "video_thumbnails");
    }

    #[test]
    fn classifies_user_example_sql_autosearch_request() {
        let o = mock_order(
            "Написать код для автопоиска в БД SQL",
            "PostgreSQL таблица на 200к строк, нужен быстрый полнотекстовый поиск и оптимизация запросов",
            &["SQL", "PostgreSQL"],
        );
        let arch = classify_order(&o).expect("should match sql archetype");
        assert_eq!(arch.id, "sql_databases");
    }

    #[test]
    fn classifies_telegram_bot_and_marketplace_cards() {
        let bot = mock_order(
            "Разработать Telegram-бота на Python aiogram с оплатой",
            "Нужен чат-бот для записи клиентов и выдачи доступа",
            &["Python", "Telegram"],
        );
        assert_eq!(classify_order(&bot).unwrap().id, "telegram_chatbots");

        let wb = mock_order(
            "Оформить инфографику для карточки товара Wildberries",
            "6 слайдов для нового товара на WB и Ozon",
            &["Инфографика"],
        );
        assert_eq!(classify_order(&wb).unwrap().id, "marketplace_cards");
    }

    #[test]
    fn word_boundary_prevents_false_positives() {
        let o = mock_order(
            "Good email campaign manager",
            "Wait for daily updates and build team morale",
            &[],
        );
        assert_ne!(classify_order(&o).map(|a| a.id), Some("ai_llm_integration"));
        assert_ne!(classify_order(&o).map(|a| a.id), Some("backend_dev"));
    }

    #[test]
    fn every_order_lands_in_a_category_with_required_skills() {
        let snap = crate::cache::offline_baseline_snapshot();
        let report = analyze_market(&snap, &FilterState::default());
        let sum_in_clusters: usize = report.clusters.iter().map(|c| c.orders.len()).sum();
        assert_eq!(sum_in_clusters, report.total_orders);
        for c in &report.clusters {
            for ao in &c.orders {
                assert!(
                    !ao.required_skills.is_empty(),
                    "order '{}' must have required skills",
                    ao.order.title
                );
            }
        }
    }

    #[test]
    fn extracts_rub_and_usd_budgets() {
        let b1 = parse_budget_from_text("Бюджет 15 000 - 25 000 ₽ за проект", false).unwrap();
        assert_eq!(b1.min_rub, Some(15_000));
        assert_eq!(b1.max_rub, Some(25_000));
        assert!(!b1.is_monthly);

        let b2 = parse_budget_from_text("Budget: $120 - $200", false).unwrap();
        assert!(b2.min_rub.unwrap() > 10_000);
        assert!(b2.max_rub.unwrap() > b2.min_rub.unwrap());

        let b3 = parse_budget_from_text("Salary: $120,000 - $144,000", true).unwrap();
        assert!(b3.is_monthly);
        assert!(b3.min_rub.unwrap() >= 900_000 && b3.min_rub.unwrap() <= 1_000_000);

        assert!(parse_budget_from_text("Backed by $3B valuation", true).is_none());
        assert!(parse_budget_from_text("Get $20 coffee credit", true).is_none());
    }

    #[test]
    fn classifies_devops_and_3d_subcategories_into_dedicated_spheres() {
        let cicd = mock_order(
            "Настроить CI/CD в GitLab CI и Docker Compose",
            "Нужен автодеплой бэкенда через Docker",
            &["Docker", "GitLab CI"],
        );
        let c1 = classify_order(&cicd).unwrap();
        assert_eq!(c1.id, "devops_cicd");
        assert_eq!(c1.sphere, Sphere::DevOpsCloud);

        let k8s = mock_order(
            "Cloud DevOps Engineer (Kubernetes, Terraform, AWS)",
            "Manage K8s clusters, Helm charts and Terraform IaC",
            &["Kubernetes", "Terraform", "AWS"],
        );
        let c2 = classify_order(&k8s).unwrap();
        assert_eq!(c2.id, "devops_k8s_cloud");
        assert_eq!(c2.sphere, Sphere::DevOpsCloud);

        let sre = mock_order(
            "Системный администратор Linux / SRE (Nginx, Prometheus, Grafana)",
            "Настройка серверов VPS, бэкапы и мониторинг",
            &["Linux", "SRE"],
        );
        let c3 = classify_order(&sre).unwrap();
        assert_eq!(c3.id, "devops_linux_sre");
        assert_eq!(c3.sphere, Sphere::DevOpsCloud);

        let sec = mock_order(
            "DevSecOps инженер / Пентест и аудит информационной безопасности",
            "OWASP, SIEM, защита API",
            &["DevSecOps", "Pentest"],
        );
        let c4 = classify_order(&sec).unwrap();
        assert_eq!(c4.id, "devops_secops");
        assert_eq!(c4.sphere, Sphere::DevOpsCloud);

        let m3d = mock_order(
            "3D-моделирование персонажа в Blender и ZBrush под 3D-печать",
            "Нужна STL модель и PBR текстуры",
            &["Blender", "ZBrush"],
        );
        let c5 = classify_order(&m3d).unwrap();
        assert_eq!(c5.id, "modeling_3d_blender");
        assert_eq!(c5.sphere, Sphere::Modeling3D);

        let archviz = mock_order(
            "3D-визуализация интерьера и товаров в 3ds Max + Corona",
            "Нужны фотореалистичные 4K рендеры",
            &["3ds Max", "Corona"],
        );
        let c6 = classify_order(&archviz).unwrap();
        assert_eq!(c6.id, "archviz_product_3d");
        assert_eq!(c6.sphere, Sphere::Modeling3D);

        let game = mock_order(
            "Разработка 3D игры на Unity / Unreal Engine (C#)",
            "Игровая механика и мультиплеер",
            &["Unity", "GameDev"],
        );
        let c7 = classify_order(&game).unwrap();
        assert_eq!(c7.id, "gamedev_engines");
        assert_eq!(c7.sphere, Sphere::Modeling3D);
    }

    #[test]
    fn ranks_most_profitable_orders_and_clusters_descending() {
        let snap = crate::cache::offline_baseline_snapshot();
        let report = analyze_market(&snap, &FilterState::default());

        assert!(!report.profitable_projects.is_empty());
        assert!(!report.profitable_salaries.is_empty());
        assert!(!report.profitable_clusters.is_empty());

        for w in report.profitable_projects.windows(2) {
            assert!(w[0].effective_rub >= w[1].effective_rub);
            assert!(!w[0].is_monthly);
        }
        for w in report.profitable_salaries.windows(2) {
            assert!(w[0].effective_rub >= w[1].effective_rub);
            assert!(w[0].is_monthly);
        }
        for w in report.profitable_clusters.windows(2) {
            assert!(w[0].earning_power_rub >= w[1].earning_power_rub);
        }
    }
}
