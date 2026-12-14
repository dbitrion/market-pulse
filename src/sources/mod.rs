pub mod freelancer;
pub mod remote_apis;
pub mod rss;

use crate::models::{Budget, MarketKind, MarketSnapshot, RawOrder, Region, SourceStatus};
use jiff::Timestamp;
use regex::Regex;
use reqwest::Client;
use std::collections::HashSet;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tokio::task::JoinSet;

pub const USD_TO_RUB: f64 = 95.0;
pub const EUR_TO_RUB: f64 = 103.0;
pub const GBP_TO_RUB: f64 = 120.0;
pub const KZT_TO_RUB: f64 = 0.19;
pub const BYN_TO_RUB: f64 = 29.0;
pub const UAH_TO_RUB: f64 = 2.3;

pub fn currency_to_rub(amount: f64, currency: &str) -> Option<u64> {
    if amount <= 0.0 || !amount.is_finite() {
        return None;
    }
    let mult = match currency.trim().to_uppercase().as_str() {
        "RUB" | "RUR" | "₽" | "РУБ" | "РУБ." | "Р." | "Р" => 1.0,
        "USD" | "$" => USD_TO_RUB,
        "EUR" | "€" => EUR_TO_RUB,
        "GBP" | "£" => GBP_TO_RUB,
        "KZT" | "₸" => KZT_TO_RUB,
        "BYN" | "BYR" => BYN_TO_RUB,
        "UAH" | "₴" => UAH_TO_RUB,
        "CAD" => 68.0,
        "AUD" => 62.0,
        "INR" => 1.12,
        _ => return None,
    };
    let val = (amount * mult).round();
    if val < 200.0 || val > 50_000_000.0 {
        return None;
    }
    Some(val as u64)
}

pub fn sanitize_budget(min_rub: Option<u64>, max_rub: Option<u64>, is_monthly: bool, raw: String) -> Option<Budget> {
    let (lo, hi) = if is_monthly {
        (20_000_u64, 1_500_000_u64)
    } else {
        (500_u64, 1_500_000_u64)
    };
    let min_ok = min_rub.filter(|&v| v >= lo && v <= hi);
    let max_ok = max_rub.filter(|&v| v >= lo && v <= hi);
    if min_ok.is_none() && max_ok.is_none() {
        return None;
    }
    let (a, b) = match (min_ok, max_ok) {
        (Some(x), Some(y)) if x > y => (Some(y), Some(x)),
        pair => pair,
    };
    Some(Budget {
        min_rub: a,
        max_rub: b,
        is_monthly,
        raw,
    })
}

pub fn now_ts() -> i64 {
    Timestamp::now().as_second()
}

pub fn parse_timestamp(raw: &str) -> i64 {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return now_ts();
    }
    if let Ok(epoch) = trimmed.parse::<i64>() {
        if epoch > 1_000_000_000_000 {
            return epoch / 1000;
        }
        if epoch > 1_000_000_000 {
            return epoch;
        }
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return ts.as_second();
    }
    if trimmed.len() >= 24 {
        let bytes = trimmed.as_bytes();
        let tail = &bytes[bytes.len() - 5..];
        if (tail[0] == b'+' || tail[0] == b'-') && tail[1..].iter().all(|b| b.is_ascii_digit()) {
            let mut fixed = String::with_capacity(trimmed.len() + 1);
            fixed.push_str(&trimmed[..trimmed.len() - 2]);
            fixed.push(':');
            fixed.push_str(&trimmed[trimmed.len() - 2..]);
            if let Ok(ts) = fixed.parse::<Timestamp>() {
                return ts.as_second();
            }
        }
    }
    if let Ok(zdt) = jiff::fmt::rfc2822::parse(trimmed) {
        return zdt.timestamp().as_second();
    }
    now_ts()
}

pub fn strip_html(input: &str) -> String {
    static TAG_RE: OnceLock<Regex> = OnceLock::new();
    static WS_RE: OnceLock<Regex> = OnceLock::new();

    let tag_re = TAG_RE.get_or_init(|| Regex::new(r"(?s)<[^>]*>").expect("valid tag regex"));
    let ws_re = WS_RE.get_or_init(|| Regex::new(r"\s+").expect("valid ws regex"));

    let without_tags = tag_re.replace_all(input, " ");
    let decoded = decode_html_entities(&without_tags);
    ws_re.replace_all(decoded.trim(), " ").into_owned()
}

fn decode_html_entities(s: &str) -> String {
    let mut out = s
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&laquo;", "«")
        .replace("&raquo;", "»")
        .replace("&hellip;", "…")
        .replace("&bull;", "•")
        .replace("â€”", "—")
        .replace("â€“", "–")
        .replace("â€™", "'")
        .replace("â€œ", "\"")
        .replace("â€\u{9d}", "\"");

    static NUM_ENTITY_RE: OnceLock<Regex> = OnceLock::new();
    let num_re = NUM_ENTITY_RE
        .get_or_init(|| Regex::new(r"&#(x?[0-9a-fA-F]+);").expect("valid entity regex"));

    if out.contains("&#") {
        out = num_re
            .replace_all(&out, |caps: &regex::Captures| {
                let raw = &caps[1];
                let code = if let Some(hex) = raw.strip_prefix('x').or_else(|| raw.strip_prefix('X'))
                {
                    u32::from_str_radix(hex, 16).ok()
                } else {
                    raw.parse::<u32>().ok()
                };
                code.and_then(char::from_u32)
                    .map(|c| c.to_string())
                    .unwrap_or_default()
            })
            .into_owned();
    }
    out
}

pub fn truncate_clean(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    if let Some(pos) = out.rfind(' ') {
        if pos > max_chars / 2 {
            out.truncate(pos);
        }
    }
    out.push('…');
    out
}

pub fn parse_budget_from_text(text: &str, default_monthly: bool) -> Option<Budget> {
    static RUB_RANGE_RE: OnceLock<Regex> = OnceLock::new();
    static USD_RANGE_RE: OnceLock<Regex> = OnceLock::new();
    static EUR_RANGE_RE: OnceLock<Regex> = OnceLock::new();

    let rub_re = RUB_RANGE_RE.get_or_init(|| {
        Regex::new(
            r"(?i)(\d(?:[\d\s]{0,8}\d)?)\s*(?:(?:[-–—]|до)\s*(\d(?:[\d\s]{0,8}\d)?)\s*)?(?:₽|(?:руб\.?|р\.|rub)(?:[^\p{L}\d]|$))",
        )
        .expect("valid rub regex")
    });
    let usd_re = USD_RANGE_RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:\$\s*(\d(?:[\d,]{0,8}\d)?)(k?)(?:\s*[-–—]\s*\$?\s*(\d(?:[\d,]{0,8}\d)?)(k?))?)|(?:(\d(?:[\d,]{0,8}\d)?)(k?)(?:\s*[-–—]\s*(\d(?:[\d,]{0,8}\d)?)(k?))?\s*usd(?:[^\p{L}\d]|$))",
        )
        .expect("valid usd regex")
    });
    let eur_re = EUR_RANGE_RE.get_or_init(|| {
        Regex::new(r"(?i)€\s*(\d(?:[\d,]{0,8}\d)?)(k?)(?:\s*[-–—]\s*€?\s*(\d(?:[\d,]{0,8}\d)?)(k?))?")
            .expect("valid eur regex")
    });

    let parse_num = |raw: &str, is_k: bool| -> Option<f64> {
        let cleaned: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
        let v = cleaned.parse::<f64>().ok()?;
        Some(if is_k { v * 1000.0 } else { v })
    };

    let context_slice = |m_start: usize, m_end: usize| -> String {
        let mut s = m_start.saturating_sub(24);
        while s > 0 && !text.is_char_boundary(s) {
            s -= 1;
        }
        let mut e = (m_end + 32).min(text.len());
        while e < text.len() && !text.is_char_boundary(e) {
            e += 1;
        }
        text[s..e].to_lowercase()
    };

    if let Some(caps) = rub_re.captures(text) {
        let full = caps.get(0).unwrap();
        let ctx = context_slice(full.start(), full.end());
        let is_hourly = ctx.contains("/час") || ctx.contains("в час") || ctx.contains("/ч");
        let is_monthly = default_monthly || ctx.contains("/мес") || ctx.contains("в месяц");
        let mult = if is_hourly {
            if is_monthly { 160.0 } else { 10.0 }
        } else {
            1.0
        };
        let a = caps.get(1).and_then(|m| parse_num(m.as_str(), false));
        let b = caps.get(2).and_then(|m| parse_num(m.as_str(), false));
        let min_rub = a.and_then(|v| currency_to_rub(v * mult, "RUB"));
        let max_rub = b.and_then(|v| currency_to_rub(v * mult, "RUB"));
        if let Some(budget) = sanitize_budget(min_rub, max_rub, is_monthly, full.as_str().trim().to_string()) {
            return Some(budget);
        }
    }

    let normalize_fx = |val: f64, is_monthly: bool, ctx: &str| -> Option<f64> {
        let is_hourly = ctx.contains("/h")
            || ctx.contains("per hour")
            || ctx.contains("an hour")
            || ctx.contains("hourly")
            || ctx.contains("/hr");
        let is_yearly = ctx.contains("/yr")
            || ctx.contains("per year")
            || ctx.contains("a year")
            || ctx.contains("annual")
            || ctx.contains("yearly");

        if is_hourly {
            if val < 5.0 || val > 400.0 {
                return None;
            }
            return Some(if is_monthly { val * 160.0 } else { val * 12.0 });
        }
        if is_yearly || (is_monthly && val >= 20_000.0) {
            if val > 600_000.0 {
                return None;
            }
            return Some(val / 12.0);
        }
        if is_monthly && val < 450.0 {
            // Avoid tiny bonuses/perks or unmarked hourly figures being read as monthly salary
            return None;
        }
        Some(val)
    };

    for caps in usd_re.captures_iter(text) {
        let full = caps.get(0).unwrap();
        // Reject company valuations/funding like "$3B", "$50M", "$2T"
        if let Some(next_ch) = text[full.end()..].chars().next() {
            if matches!(next_ch, 'b' | 'B' | 'm' | 'M' | 't' | 'T') {
                continue;
            }
        }
        let ctx = context_slice(full.start(), full.end());
        if ctx.contains("billion") || ctx.contains("million") || ctx.contains("funding") || ctx.contains("raised") {
            continue;
        }
        let is_monthly = default_monthly
            || ctx.contains("/yr")
            || ctx.contains("per year")
            || ctx.contains("annual")
            || ctx.contains("/mo")
            || ctx.contains("per month");

        let a_k = caps
            .get(2)
            .or_else(|| caps.get(6))
            .map(|m| !m.as_str().is_empty())
            .unwrap_or(false);
        let b_k = caps
            .get(4)
            .or_else(|| caps.get(8))
            .map(|m| !m.as_str().is_empty())
            .unwrap_or(false);
        let a = caps
            .get(1)
            .or_else(|| caps.get(5))
            .and_then(|m| parse_num(m.as_str(), a_k))
            .and_then(|v| normalize_fx(v, is_monthly, &ctx));
        let b = caps
            .get(3)
            .or_else(|| caps.get(7))
            .and_then(|m| parse_num(m.as_str(), b_k))
            .and_then(|v| normalize_fx(v, is_monthly, &ctx));

        let min_rub = a.and_then(|v| currency_to_rub(v, "USD"));
        let max_rub = b.and_then(|v| currency_to_rub(v, "USD"));
        if let Some(budget) = sanitize_budget(min_rub, max_rub, is_monthly, full.as_str().trim().to_string()) {
            return Some(budget);
        }
    }

    for caps in eur_re.captures_iter(text) {
        let full = caps.get(0).unwrap();
        if let Some(next_ch) = text[full.end()..].chars().next() {
            if matches!(next_ch, 'b' | 'B' | 'm' | 'M' | 't' | 'T') {
                continue;
            }
        }
        let ctx = context_slice(full.start(), full.end());
        if ctx.contains("billion") || ctx.contains("million") || ctx.contains("funding") {
            continue;
        }
        let is_monthly = default_monthly
            || ctx.contains("/yr")
            || ctx.contains("per year")
            || ctx.contains("annual")
            || ctx.contains("/mo")
            || ctx.contains("per month");

        let a_k = caps.get(2).map(|m| !m.as_str().is_empty()).unwrap_or(false);
        let b_k = caps.get(4).map(|m| !m.as_str().is_empty()).unwrap_or(false);
        let a = caps
            .get(1)
            .and_then(|m| parse_num(m.as_str(), a_k))
            .and_then(|v| normalize_fx(v, is_monthly, &ctx));
        let b = caps
            .get(3)
            .and_then(|m| parse_num(m.as_str(), b_k))
            .and_then(|v| normalize_fx(v, is_monthly, &ctx));

        let min_rub = a.and_then(|v| currency_to_rub(v, "EUR"));
        let max_rub = b.and_then(|v| currency_to_rub(v, "EUR"));
        if let Some(budget) = sanitize_budget(min_rub, max_rub, is_monthly, full.as_str().trim().to_string()) {
            return Some(budget);
        }
    }

    None
}

pub fn make_order_id(source_id: &str, url: &str, title: &str) -> String {
    let key = if !url.is_empty() { url } else { title };
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in source_id.bytes().chain(b":".iter().copied()).chain(key.bytes()) {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{source_id}-{hash:016x}")
}

pub fn build_http_client() -> anyhow::Result<Client> {
    Ok(Client::builder()
        .user_agent("MarketPulse/0.1 (https://github.com/market-pulse; freelance-and-job-analytics)")
        .timeout(Duration::from_secs(14))
        .connect_timeout(Duration::from_secs(8))
        .build()?)
}

pub async fn fetch_all_sources() -> MarketSnapshot {
    let client = match build_http_client() {
        Ok(c) => c,
        Err(e) => {
            return MarketSnapshot {
                fetched_at_ts: now_ts(),
                is_offline_baseline: false,
                orders: Vec::new(),
                sources: vec![SourceStatus {
                    id: "http_init".into(),
                    name: "HTTP Client".into(),
                    url: String::new(),
                    market: MarketKind::Freelance,
                    region: Region::Global,
                    ok: false,
                    fetched_count: 0,
                    duration_ms: 0,
                    error: Some(e.to_string()),
                }],
            };
        }
    };

    type TaskOut = (SourceStatus, Vec<RawOrder>);
    let mut set: JoinSet<TaskOut> = JoinSet::new();

    // 1. FL.ru Multi-Category RSS (RU/CIS Freelance — Design, Video, Programming/SQL, Sites, Texts, 3D, Marketing)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = rss::fetch_fl_ru_multi(&c).await;
            wrap_result(
                "fl_ru",
                "FL.ru",
                "https://www.fl.ru/projects/",
                MarketKind::Freelance,
                Region::Cis,
                started,
                res,
            )
        });
    }

    // 2. Freelancer.com Active Projects API (Global Freelance — 2 pages)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = freelancer::fetch_freelancer_projects(&c).await;
            wrap_result(
                "freelancer",
                "Freelancer.com",
                "https://www.freelancer.com/jobs/",
                MarketKind::Freelance,
                Region::Global,
                started,
                res,
            )
        });
    }

    // 3. Habr Career Multi-Page RSS (RU/CIS IT, Design, Data & Digital Labor Market)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = rss::fetch_habr_career_multi(&c).await;
            wrap_result(
                "habr_career",
                "Хабр Карьера",
                "https://career.habr.com/vacancies",
                MarketKind::Job,
                Region::Cis,
                started,
                res,
            )
        });
    }

    // 4. Himalayas.app Public API (Global Remote & Contractor Roles with structured salaries)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = remote_apis::fetch_himalayas(&c).await;
            wrap_result(
                "himalayas",
                "Himalayas",
                "https://himalayas.app/jobs",
                MarketKind::Job,
                Region::Global,
                started,
                res,
            )
        });
    }

    // 5. Remotive Public API (Global Remote Tech/Design/Marketing)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = remote_apis::fetch_remotive(&c).await;
            wrap_result(
                "remotive",
                "Remotive",
                "https://remotive.com",
                MarketKind::Job,
                Region::Global,
                started,
                res,
            )
        });
    }

    // 6. RemoteOK Public API (Global Remote Jobs & Contracts)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = remote_apis::fetch_remoteok(&c).await;
            wrap_result(
                "remoteok",
                "RemoteOK",
                "https://remoteok.com",
                MarketKind::Job,
                Region::Global,
                started,
                res,
            )
        });
    }

    // 7. Jobicy Public API (Global Remote Jobs)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = remote_apis::fetch_jobicy(&c).await;
            wrap_result(
                "jobicy",
                "Jobicy",
                "https://jobicy.com",
                MarketKind::Job,
                Region::Global,
                started,
                res,
            )
        });
    }

    // 8. We Work Remotely RSS (Global Remote Jobs)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = rss::fetch_rss_feed(
                &c,
                "weworkremotely",
                "We Work Remotely",
                "https://weworkremotely.com/remote-jobs.rss",
                MarketKind::Job,
                Region::Global,
                60,
                false,
            )
            .await;
            wrap_result(
                "weworkremotely",
                "We Work Remotely",
                "https://weworkremotely.com",
                MarketKind::Job,
                Region::Global,
                started,
                res,
            )
        });
    }

    // 9. Arbeitnow Public API (EU/Global Tech & Remote Jobs)
    {
        let c = client.clone();
        set.spawn(async move {
            let started = Instant::now();
            let res = remote_apis::fetch_arbeitnow(&c).await;
            wrap_result(
                "arbeitnow",
                "Arbeitnow",
                "https://www.arbeitnow.com",
                MarketKind::Job,
                Region::Global,
                started,
                res,
            )
        });
    }

    let mut statuses = Vec::new();
    let mut all_orders = Vec::new();

    while let Some(joined) = set.join_next().await {
        if let Ok((status, orders)) = joined {
            statuses.push(status);
            all_orders.extend(orders);
        }
    }

    let source_order = |s: &SourceStatus| match (s.market, s.region) {
        (MarketKind::Freelance, Region::Cis) => 0,
        (MarketKind::Freelance, Region::Global) => 1,
        (MarketKind::Job, Region::Cis) => 2,
        (MarketKind::Job, Region::Global) => 3,
    };
    statuses.sort_by(|a, b| source_order(a).cmp(&source_order(b)).then(a.name.cmp(&b.name)));

    let deduped = dedup_orders(all_orders);

    MarketSnapshot {
        fetched_at_ts: now_ts(),
        is_offline_baseline: false,
        orders: deduped,
        sources: statuses,
    }
}

fn wrap_result(
    id: &str,
    name: &str,
    url: &str,
    market: MarketKind,
    region: Region,
    started: Instant,
    res: anyhow::Result<Vec<RawOrder>>,
) -> (SourceStatus, Vec<RawOrder>) {
    let duration_ms = started.elapsed().as_millis() as u64;
    match res {
        Ok(orders) => (
            SourceStatus {
                id: id.into(),
                name: name.into(),
                url: url.into(),
                market,
                region,
                ok: !orders.is_empty(),
                fetched_count: orders.len(),
                duration_ms,
                error: if orders.is_empty() {
                    Some("Пустой ответ площадки".into())
                } else {
                    None
                },
            },
            orders,
        ),
        Err(err) => (
            SourceStatus {
                id: id.into(),
                name: name.into(),
                url: url.into(),
                market,
                region,
                ok: false,
                fetched_count: 0,
                duration_ms,
                error: Some(truncate_clean(&err.to_string(), 140)),
            },
            Vec::new(),
        ),
    }
}

pub fn dedup_orders(mut orders: Vec<RawOrder>) -> Vec<RawOrder> {
    orders.sort_by(|a, b| b.published_ts.cmp(&a.published_ts));
    let mut seen_ids = HashSet::new();
    let mut seen_titles = HashSet::new();
    let mut out = Vec::with_capacity(orders.len());

    for o in orders {
        let title_norm = o.title.trim().to_lowercase();
        if title_norm.is_empty() {
            continue;
        }
        let title_key = format!("{}:{}", o.source_id, title_norm);
        if seen_ids.insert(o.id.clone()) && seen_titles.insert(title_key) {
            out.push(o);
        }
    }
    out
}
