use crate::i18n::Lang;
use crate::learn::app_cache_dir;
use crate::learn::blueprint::{REPLICATE_STAGES, SURPASS_IDEAS};
use crate::learn::catalog::{ResourceKind, SKILL_GUIDES};
use crate::sources::now_ts;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum LinkHealth {
    Ok {
        status: u16,
        latency_ms: u64,
        redirected: bool,
        checked_at: i64,
    },
    Restricted {
        status: u16,
        checked_at: i64,
    },
    Outdated {
        reason_ru: String,
        reason_en: String,
        checked_at: i64,
    },
    Broken {
        status: Option<u16>,
        reason_ru: String,
        reason_en: String,
        checked_at: i64,
    },
}

impl LinkHealth {
    pub fn is_ok(&self) -> bool {
        matches!(self, LinkHealth::Ok { .. })
    }

    pub fn is_problem(&self) -> bool {
        matches!(self, LinkHealth::Broken { .. } | LinkHealth::Outdated { .. })
    }

    pub fn short_badge(&self, lang: Lang) -> String {
        match self {
            LinkHealth::Ok { latency_ms, .. } => {
                format!("{} · {} {}", lang.pick("Актуально", "Live"), latency_ms, lang.pick("мс", "ms"))
            }
            LinkHealth::Restricted { status, .. } => {
                format!("{} ({status})", lang.pick("Только в браузере", "Browser only"))
            }
            LinkHealth::Outdated { .. } => lang.pick("Устарело", "Outdated").to_string(),
            LinkHealth::Broken { status: Some(code), .. } => {
                format!("{} ({code})", lang.pick("Недоступно", "Broken"))
            }
            LinkHealth::Broken { status: None, .. } => {
                lang.pick("Нет ответа", "Unreachable").to_string()
            }
        }
    }

    pub fn detail(&self, lang: Lang) -> String {
        match self {
            LinkHealth::Ok { status, latency_ms, redirected, .. } => {
                let redir = if *redirected {
                    lang.pick(" (перенаправлено)", " (redirected)")
                } else {
                    ""
                };
                format!("HTTP {status} · {latency_ms} ms{redir}")
            }
            LinkHealth::Restricted { status, .. } => format!(
                "{} (HTTP {status})",
                lang.pick(
                    "Сайт защищён от авто-проверок — откройте напрямую в браузере",
                    "Site blocks automated bots — open directly in your browser"
                )
            ),
            LinkHealth::Outdated { reason_ru, reason_en, .. } => {
                lang.pick(reason_ru, reason_en).to_string()
            }
            LinkHealth::Broken { reason_ru, reason_en, .. } => {
                lang.pick(reason_ru, reason_en).to_string()
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LinkHealthReport {
    pub checked_at: i64,
    pub results: HashMap<String, LinkHealth>,
}

impl LinkHealthReport {
    pub fn counts(&self) -> (usize, usize, usize) {
        let mut ok = 0;
        let mut restricted = 0;
        let mut bad = 0;
        for v in self.results.values() {
            match v {
                LinkHealth::Ok { .. } => ok += 1,
                LinkHealth::Restricted { .. } => restricted += 1,
                LinkHealth::Outdated { .. } | LinkHealth::Broken { .. } => bad += 1,
            }
        }
        (ok, restricted, bad)
    }
}

pub fn link_health_cache_path() -> PathBuf {
    app_cache_dir().join("link_health.json")
}

pub fn load_link_health_cache() -> LinkHealthReport {
    let path = link_health_cache_path();
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_link_health_cache(report: &LinkHealthReport) -> anyhow::Result<()> {
    let path = link_health_cache_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(report)?)?;
    Ok(())
}

/// Collects all unique URLs for a given language (or both languages when `lang` is `None`).
pub fn collect_catalog_urls(lang: Option<Lang>) -> Vec<String> {
    let mut set = HashSet::new();
    let mut push = |u_ru: &str, u_en: &str| match lang {
        Some(Lang::Ru) => {
            set.insert(u_ru.to_string());
        }
        Some(Lang::En) => {
            set.insert(u_en.to_string());
        }
        None => {
            set.insert(u_ru.to_string());
            set.insert(u_en.to_string());
        }
    };

    for g in SKILL_GUIDES {
        for r in g.resources {
            push(r.url_ru, r.url_en);
        }
    }
    for st in REPLICATE_STAGES {
        for r in st.links {
            push(r.url_ru, r.url_en);
        }
    }
    for idea in SURPASS_IDEAS {
        push(idea.learn_url_ru, idea.learn_url_en);
    }

    let mut out: Vec<String> = set.into_iter().collect();
    out.sort();
    out
}

pub fn alternative_search_url(topic: &str, kind: ResourceKind, lang: Lang) -> String {
    let suffix = match (kind, lang) {
        (ResourceKind::Theory, Lang::Ru) => " руководство учебник 2026",
        (ResourceKind::Practice, Lang::Ru) => " практика тренажер задачи 2026",
        (ResourceKind::Theory, Lang::En) => " official tutorial guide 2026",
        (ResourceKind::Practice, Lang::En) => " interactive exercises practice project 2026",
    };
    let query = format!("{topic}{suffix}");
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    match (kind, lang) {
        (ResourceKind::Practice, Lang::Ru) => {
            let short_enc: String = url::form_urlencoded::byte_serialize(topic.as_bytes()).collect();
            format!("https://stepik.org/catalog/search?q={short_enc}")
        }
        (ResourceKind::Theory, Lang::Ru) => {
            format!("https://duckduckgo.com/?q={encoded}")
        }
        _ => format!("https://duckduckgo.com/?q={encoded}"),
    }
}

pub async fn check_urls_batch(urls: Vec<String>) -> LinkHealthReport {
    let client = match Client::builder()
        .user_agent("Mozilla/5.0 (X11; Linux x86_64; rv:132.0) Gecko/20100101 Firefox/132.0")
        .timeout(Duration::from_secs(9))
        .connect_timeout(Duration::from_secs(6))
        .redirect(reqwest::redirect::Policy::limited(6))
        .build()
    {
        Ok(c) => c,
        Err(_) => return LinkHealthReport::default(),
    };

    let sem = Arc::new(Semaphore::new(14));
    let mut set = JoinSet::new();

    for url in urls {
        let c = client.clone();
        let s = sem.clone();
        set.spawn(async move {
            let _permit = s.acquire_owned().await;
            let health = check_single_url(&c, &url).await;
            (url, health)
        });
    }

    let mut results = HashMap::new();
    while let Some(res) = set.join_next().await {
        if let Ok((url, health)) = res {
            results.insert(url, health);
        }
    }

    LinkHealthReport {
        checked_at: now_ts(),
        results,
    }
}

async fn check_single_url(client: &Client, url: &str) -> LinkHealth {
    let ts = now_ts();
    let started = Instant::now();

    // Static freshness check: flag known EOL / legacy methodology URLs immediately
    if let Some((reason_ru, reason_en)) = detect_outdated_url_pattern(url) {
        return LinkHealth::Outdated {
            reason_ru: reason_ru.to_string(),
            reason_en: reason_en.to_string(),
            checked_at: ts,
        };
    }

    let resp = match client
        .get(url)
        .header("Accept", "text/html,application/xhtml+xml,*/*;q=0.8")
        .header("Accept-Language", "ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            let is_timeout = e.is_timeout();
            return LinkHealth::Broken {
                status: None,
                reason_ru: if is_timeout {
                    "Таймаут соединения (сайт не ответил)".into()
                } else {
                    "Домен недоступен или соединение сброшено".into()
                },
                reason_en: if is_timeout {
                    "Connection timed out".into()
                } else {
                    "Host unreachable or connection reset".into()
                },
                checked_at: ts,
            };
        }
    };

    let status = resp.status().as_u16();
    let final_url = resp.url().as_str().to_string();
    let redirected = final_url.trim_end_matches('/') != url.trim_end_matches('/');
    let latency_ms = started.elapsed().as_millis() as u64;

    if status == 404 || status == 410 {
        return LinkHealth::Broken {
            status: Some(status),
            reason_ru: format!("Страница удалена или не найдена (HTTP {status})"),
            reason_en: format!("Page removed or not found (HTTP {status})"),
            checked_at: ts,
        };
    }

    if status == 401 || status == 403 || status == 429 || status == 451 {
        return LinkHealth::Restricted {
            status,
            checked_at: ts,
        };
    }

    if status >= 500 || status >= 400 {
        return LinkHealth::Broken {
            status: Some(status),
            reason_ru: format!("Ошибка сервера (HTTP {status})"),
            reason_en: format!("Server error (HTTP {status})"),
            checked_at: ts,
        };
    }

    // Stream up to first 24 KB to detect soft-404s or archived/deprecated pages cleanly
    let mut head_bytes = Vec::with_capacity(16_384);
    let mut resp = resp;
    while head_bytes.len() < 24_576 {
        match resp.chunk().await {
            Ok(Some(chunk)) => {
                let take = (24_576 - head_bytes.len()).min(chunk.len());
                head_bytes.extend_from_slice(&chunk[..take]);
            }
            _ => break,
        }
    }

    let head_str = String::from_utf8_lossy(&head_bytes).to_lowercase();
    let title = extract_html_title(&head_str).unwrap_or_default();

    // Soft-404 detection in <title>
    let soft_404_patterns = [
        "404",
        "page not found",
        "not found",
        "страница не найдена",
        "материал удален",
        "материал удалён",
        "закрылся навсегда",
        "error 404",
    ];
    if soft_404_patterns.iter().any(|p| title.contains(p)) {
        return LinkHealth::Broken {
            status: Some(404),
            reason_ru: "Страница существует, но помечена как удалённая (Soft-404)".into(),
            reason_en: "URL returned a soft-404 / removed page".into(),
            checked_at: ts,
        };
    }

    // Outdated/deprecated heuristic in title, final URL, or page banners
    let outdated_patterns = [
        "deprecated",
        "no longer maintained",
        "end of life",
        "legacy documentation",
        "archived documentation",
        "устарел",
        "архив курса",
        "поддержка прекращена",
    ];
    if outdated_patterns.iter().any(|p| title.contains(p))
        || detect_outdated_url_pattern(&final_url).is_some()
    {
        return LinkHealth::Outdated {
            reason_ru: "Материал помечен как устаревший / архивный (старая версия методики)".into(),
            reason_en: "Resource is marked deprecated or points to an outdated version".into(),
            checked_at: ts,
        };
    }

    LinkHealth::Ok {
        status,
        latency_ms,
        redirected,
        checked_at: ts,
    }
}

pub fn detect_outdated_url_pattern(url: &str) -> Option<(&'static str, &'static str)> {
    let low = url.to_lowercase();
    const LEGACY_PATTERNS: &[(&str, &str, &str)] = &[
        (
            "aspnet6",
            "Устаревшая версия ASP.NET 6 (EOL) — нужна актуальная документация .NET 8/9+",
            "Outdated ASP.NET 6 (EOL) — switch to current .NET 8/9+ docs",
        ),
        (
            "/python/2",
            "Устаревший Python 2 (поддержка прекращена)",
            "Outdated Python 2 guide (EOL)",
        ),
        (
            "python2",
            "Устаревший Python 2 (поддержка прекращена)",
            "Outdated Python 2 guide (EOL)",
        ),
        (
            "rust-lang-nursery.github.io/rust-cookbook",
            "Устаревший Rust Cookbook (рецепты эпохи Rust 2018, не обновляется)",
            "Unmaintained Rust 2018 Cookbook — use Comprehensive Rust or official docs",
        ),
        (
            "legacy.reactjs.org",
            "Устаревшая документация React (классовые компоненты) — используйте react.dev",
            "Legacy React docs — switch to react.dev",
        ),
        (
            "v2.vuejs.org",
            "Устаревший Vue 2 (EOL) — переходите на Vue 3",
            "Outdated Vue 2 (EOL) — use Vue 3 docs",
        ),
        (
            "angularjs.org",
            "Устаревший AngularJS 1.x (EOL)",
            "Outdated AngularJS 1.x (EOL)",
        ),
    ];

    for (needle, ru, en) in LEGACY_PATTERNS {
        if low.contains(needle) {
            return Some((ru, en));
        }
    }
    None
}

fn extract_html_title(html_lower: &str) -> Option<String> {
    let start = html_lower.find("<title")?;
    let after_open = html_lower[start..].find('>')? + start + 1;
    let end = html_lower[after_open..].find("</title>")? + after_open;
    Some(html_lower[after_open..end].trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_legacy_urls_and_catalog_has_none() {
        assert!(detect_outdated_url_pattern("https://metanit.com/sharp/aspnet6/").is_some());
        assert!(detect_outdated_url_pattern("https://rust-lang-nursery.github.io/rust-cookbook/").is_some());
        assert!(detect_outdated_url_pattern("https://learn.microsoft.com/ru-ru/aspnet/core/").is_none());

        for url in collect_catalog_urls(None) {
            assert!(
                detect_outdated_url_pattern(&url).is_none(),
                "Catalog still contains outdated URL: {url}"
            );
        }
    }

    #[test]
    fn alternative_search_url_respects_language() {
        let ru = alternative_search_url("PostgreSQL", ResourceKind::Practice, Lang::Ru);
        let en = alternative_search_url("PostgreSQL", ResourceKind::Practice, Lang::En);
        assert!(ru.contains("stepik.org"));
        assert!(en.contains("duckduckgo.com"));
        assert!(en.contains("2026"));
    }
}
