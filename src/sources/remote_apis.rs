use crate::models::{MarketKind, RawOrder, Region};
use crate::sources::{
    currency_to_rub, make_order_id, now_ts, parse_budget_from_text, parse_timestamp,
    sanitize_budget, strip_html, truncate_clean,
};
use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

// --- Himalayas.app Public Jobs API ---
#[derive(Debug, Deserialize)]
struct HimalayasResp {
    #[serde(default)]
    jobs: Vec<HimalayasJob>,
}

#[derive(Debug, Deserialize)]
struct HimalayasJob {
    #[serde(default)]
    title: String,
    #[serde(default)]
    excerpt: String,
    #[serde(rename = "companyName", default)]
    company_name: String,
    #[serde(rename = "employmentType", default)]
    employment_type: String,
    #[serde(rename = "minSalary")]
    min_salary: Option<f64>,
    #[serde(rename = "maxSalary")]
    max_salary: Option<f64>,
    #[serde(rename = "salaryPeriod", default)]
    salary_period: String,
    currency: Option<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(rename = "applicationLink", default)]
    application_link: String,
    #[serde(default)]
    guid: String,
    #[serde(rename = "pubDate")]
    pub_date: Option<i64>,
}

pub async fn fetch_himalayas(client: &Client) -> Result<Vec<RawOrder>> {
    let url = "https://himalayas.app/jobs/api?limit=80";
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .context("запрос к Himalayas API")?;

    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {} от Himalayas", status.as_u16());
    }

    let payload: HimalayasResp = resp.json().await.context("разбор JSON Himalayas")?;
    let mut out = Vec::with_capacity(payload.jobs.len());

    for j in payload.jobs {
        let title = strip_html(&j.title);
        if title.is_empty() {
            continue;
        }
        let excerpt = strip_html(&j.excerpt);
        let summary = if j.company_name.is_empty() {
            truncate_clean(&excerpt, 320)
        } else {
            truncate_clean(&format!("{} · {}", j.company_name, excerpt), 320)
        };

        let is_contractor = j.employment_type.eq_ignore_ascii_case("contractor")
            || j.employment_type.eq_ignore_ascii_case("freelance");
        let market = if is_contractor {
            MarketKind::Freelance
        } else {
            MarketKind::Job
        };

        let cur = j.currency.as_deref().unwrap_or("USD");
        let period = j.salary_period.to_lowercase();
        let budget = match (j.min_salary, j.max_salary) {
            (a, b) if a.unwrap_or(0.0) > 0.0 || b.unwrap_or(0.0) > 0.0 => {
                let (mult, is_monthly) = match period.as_str() {
                    "hourly" => {
                        if is_contractor {
                            (16.0, false)
                        } else {
                            (160.0, true)
                        }
                    }
                    "monthly" => (1.0, true),
                    _ => (1.0 / 12.0, true), // yearly default
                };
                let min_rub = a.filter(|&v| v > 0.0).and_then(|v| currency_to_rub(v * mult, cur));
                let max_rub = b.filter(|&v| v > 0.0).and_then(|v| currency_to_rub(v * mult, cur));
                let raw = format!(
                    "{}–{} {} ({})",
                    a.unwrap_or(0.0) as u64,
                    b.unwrap_or(0.0) as u64,
                    cur,
                    if period.is_empty() { "yr" } else { &period }
                );
                sanitize_budget(min_rub, max_rub, is_monthly, raw)
            }
            _ => None,
        };

        let link = if !j.guid.is_empty() && j.guid.starts_with("http") {
            j.guid
        } else if !j.application_link.is_empty() {
            j.application_link
        } else {
            "https://himalayas.app/jobs".to_string()
        };

        let tags: Vec<String> = j
            .categories
            .into_iter()
            .map(|c| c.replace('-', " "))
            .take(6)
            .collect();

        out.push(RawOrder {
            id: make_order_id("himalayas", &link, &title),
            title: truncate_clean(&title, 180),
            summary,
            source_id: "himalayas".to_string(),
            source_name: "Himalayas".to_string(),
            market,
            region: Region::Global,
            url: link,
            budget,
            tags,
            published_ts: j.pub_date.unwrap_or_else(now_ts),
        });
    }

    Ok(out)
}

// --- Remotive API ---
#[derive(Debug, Deserialize)]
struct RemotiveResp {
    #[serde(default)]
    jobs: Vec<RemotiveJob>,
}

#[derive(Debug, Deserialize)]
struct RemotiveJob {
    #[serde(default)]
    title: String,
    #[serde(default)]
    company_name: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    url: String,
    #[serde(default)]
    salary: String,
    #[serde(default)]
    publication_date: String,
    #[serde(default)]
    description: String,
}

pub async fn fetch_remotive(client: &Client) -> Result<Vec<RawOrder>> {
    let url = "https://remotive.com/api/remote-jobs?limit=80";
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .context("запрос к Remotive API")?;

    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {} от Remotive", status.as_u16());
    }

    let payload: RemotiveResp = resp.json().await.context("разбор JSON Remotive")?;
    let mut out = Vec::with_capacity(payload.jobs.len());

    for j in payload.jobs {
        let title = strip_html(&j.title);
        if title.is_empty() {
            continue;
        }
        let desc = strip_html(&j.description);
        let summary = if j.company_name.is_empty() {
            truncate_clean(&desc, 320)
        } else {
            truncate_clean(&format!("{} · {}", j.company_name, desc), 320)
        };

        let mut tags = j.tags;
        if !j.category.is_empty() {
            tags.insert(0, j.category);
        }
        tags.truncate(8);

        let budget = if !j.salary.trim().is_empty() {
            parse_budget_from_text(&j.salary, true)
        } else {
            None
        };

        out.push(RawOrder {
            id: make_order_id("remotive", &j.url, &title),
            title: truncate_clean(&title, 180),
            summary,
            source_id: "remotive".to_string(),
            source_name: "Remotive".to_string(),
            market: MarketKind::Job,
            region: Region::Global,
            url: j.url,
            budget,
            tags,
            published_ts: parse_timestamp(&j.publication_date),
        });
    }

    Ok(out)
}

// --- RemoteOK API ---
#[derive(Debug, Deserialize)]
struct RemoteOkItem {
    position: Option<String>,
    company: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    url: Option<String>,
    apply_url: Option<String>,
    description: Option<String>,
    date: Option<String>,
    epoch: Option<i64>,
    salary_min: Option<f64>,
    salary_max: Option<f64>,
}

pub async fn fetch_remoteok(client: &Client) -> Result<Vec<RawOrder>> {
    let url = "https://remoteok.com/api";
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .context("запрос к RemoteOK API")?;

    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {} от RemoteOK", status.as_u16());
    }

    let items: Vec<RemoteOkItem> = resp.json().await.context("разбор JSON RemoteOK")?;
    let mut out = Vec::new();

    for item in items.into_iter().take(90) {
        let Some(pos) = item.position else {
            continue;
        };
        let title = strip_html(&pos);
        if title.is_empty() {
            continue;
        }

        let link = item
            .url
            .or(item.apply_url)
            .unwrap_or_else(|| "https://remoteok.com".to_string());
        let desc = strip_html(item.description.as_deref().unwrap_or(""));
        let company = item.company.unwrap_or_default();
        let summary = if company.is_empty() {
            truncate_clean(&desc, 320)
        } else {
            truncate_clean(&format!("{company} · {desc}"), 320)
        };

        // RemoteOK salaries are annual USD (filter out non-USD misfits like > $450k/yr)
        let valid_min = item.salary_min.filter(|&v| (12_000.0..=450_000.0).contains(&v));
        let valid_max = item.salary_max.filter(|&v| (12_000.0..=500_000.0).contains(&v));
        let budget = if valid_min.is_some() || valid_max.is_some() {
            let min_rub = valid_min.and_then(|v| currency_to_rub(v / 12.0, "USD"));
            let max_rub = valid_max.and_then(|v| currency_to_rub(v / 12.0, "USD"));
            let raw = match (valid_min, valid_max) {
                (Some(a), Some(b)) => format!(
                    "${}k–${}k/yr",
                    (a / 1000.0).round() as u64,
                    (b / 1000.0).round() as u64
                ),
                (Some(a), None) => format!("${}k/yr", (a / 1000.0).round() as u64),
                (None, Some(b)) => format!("до ${}k/yr", (b / 1000.0).round() as u64),
                (None, None) => String::new(),
            };
            sanitize_budget(min_rub, max_rub, true, raw)
        } else {
            None
        };

        let published_ts = item
            .epoch
            .unwrap_or_else(|| parse_timestamp(item.date.as_deref().unwrap_or("")));

        out.push(RawOrder {
            id: make_order_id("remoteok", &link, &title),
            title: truncate_clean(&title, 180),
            summary,
            source_id: "remoteok".to_string(),
            source_name: "RemoteOK".to_string(),
            market: MarketKind::Job,
            region: Region::Global,
            url: link,
            budget,
            tags: item.tags.into_iter().take(8).collect(),
            published_ts,
        });
    }

    Ok(out)
}

// --- Jobicy API ---
#[derive(Debug, Deserialize)]
struct JobicyResp {
    #[serde(default)]
    jobs: Vec<JobicyJob>,
}

#[derive(Debug, Deserialize)]
struct JobicyJob {
    #[serde(rename = "jobTitle", default)]
    job_title: String,
    #[serde(rename = "companyName", default)]
    company_name: String,
    #[serde(rename = "jobIndustry", default)]
    job_industry: Vec<String>,
    #[serde(rename = "jobExcerpt", default)]
    job_excerpt: String,
    #[serde(default)]
    url: String,
    #[serde(rename = "pubDate", default)]
    pub_date: String,
    #[serde(rename = "annualSalaryMin")]
    salary_min: Option<serde_json::Value>,
    #[serde(rename = "annualSalaryMax")]
    salary_max: Option<serde_json::Value>,
    #[serde(rename = "salaryCurrency")]
    salary_currency: Option<String>,
}

fn json_val_to_f64(v: &serde_json::Value) -> Option<f64> {
    match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

pub async fn fetch_jobicy(client: &Client) -> Result<Vec<RawOrder>> {
    let url = "https://jobicy.com/api/v2/remote-jobs?count=50";
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .context("запрос к Jobicy API")?;

    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {} от Jobicy", status.as_u16());
    }

    let payload: JobicyResp = resp.json().await.context("разбор JSON Jobicy")?;
    let mut out = Vec::with_capacity(payload.jobs.len());

    for j in payload.jobs {
        let title = strip_html(&j.job_title);
        if title.is_empty() {
            continue;
        }
        let excerpt = strip_html(&j.job_excerpt);
        let summary = if j.company_name.is_empty() {
            truncate_clean(&excerpt, 320)
        } else {
            truncate_clean(&format!("{} · {}", j.company_name, excerpt), 320)
        };

        let cur = j.salary_currency.as_deref().unwrap_or("USD");
        let min_v = j
            .salary_min
            .as_ref()
            .and_then(json_val_to_f64)
            .filter(|&v| (10_000.0..=500_000.0).contains(&v));
        let max_v = j
            .salary_max
            .as_ref()
            .and_then(json_val_to_f64)
            .filter(|&v| (10_000.0..=550_000.0).contains(&v));
        let budget = if min_v.is_some() || max_v.is_some() {
            let min_rub = min_v.and_then(|v| currency_to_rub(v / 12.0, cur));
            let max_rub = max_v.and_then(|v| currency_to_rub(v / 12.0, cur));
            sanitize_budget(
                min_rub,
                max_rub,
                true,
                format!(
                    "{}–{} {}/yr",
                    min_v.unwrap_or(0.0) as u64,
                    max_v.unwrap_or(0.0) as u64,
                    cur
                ),
            )
        } else {
            None
        };

        let tags: Vec<String> = j
            .job_industry
            .into_iter()
            .map(|s| strip_html(&s))
            .filter(|s| !s.is_empty())
            .take(6)
            .collect();

        out.push(RawOrder {
            id: make_order_id("jobicy", &j.url, &title),
            title: truncate_clean(&title, 180),
            summary,
            source_id: "jobicy".to_string(),
            source_name: "Jobicy".to_string(),
            market: MarketKind::Job,
            region: Region::Global,
            url: j.url,
            budget,
            tags,
            published_ts: parse_timestamp(&j.pub_date),
        });
    }

    Ok(out)
}

// --- Arbeitnow API ---
#[derive(Debug, Deserialize)]
struct ArbeitnowResp {
    #[serde(default)]
    data: Vec<ArbeitnowJob>,
}

#[derive(Debug, Deserialize)]
struct ArbeitnowJob {
    #[serde(default)]
    title: String,
    #[serde(default)]
    company_name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    tags: Vec<String>,
    created_at: Option<i64>,
}

pub async fn fetch_arbeitnow(client: &Client) -> Result<Vec<RawOrder>> {
    let url = "https://www.arbeitnow.com/api/job-board-api";
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .context("запрос к Arbeitnow API")?;

    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {} от Arbeitnow", status.as_u16());
    }

    let payload: ArbeitnowResp = resp.json().await.context("разбор JSON Arbeitnow")?;
    let mut out = Vec::new();

    for j in payload.data.into_iter().take(60) {
        let title = strip_html(&j.title);
        if title.is_empty() {
            continue;
        }
        let desc = strip_html(&j.description);
        let summary = if j.company_name.is_empty() {
            truncate_clean(&desc, 320)
        } else {
            truncate_clean(&format!("{} · {}", j.company_name, desc), 320)
        };

        out.push(RawOrder {
            id: make_order_id("arbeitnow", &j.url, &title),
            title: truncate_clean(&title, 180),
            summary,
            source_id: "arbeitnow".to_string(),
            source_name: "Arbeitnow".to_string(),
            market: MarketKind::Job,
            region: Region::Global,
            url: j.url,
            budget: None,
            tags: j.tags.into_iter().take(6).collect(),
            published_ts: j.created_at.unwrap_or_else(now_ts),
        });
    }

    Ok(out)
}
