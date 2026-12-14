use crate::models::{MarketKind, RawOrder, Region};
use crate::sources::{
    currency_to_rub, dedup_orders, make_order_id, now_ts, sanitize_budget, strip_html,
    truncate_clean,
};
use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct FlApiResponse {
    result: Option<FlResult>,
}

#[derive(Debug, Deserialize)]
struct FlResult {
    #[serde(default)]
    projects: Vec<FlProject>,
}

#[derive(Debug, Deserialize)]
struct FlProject {
    id: Option<u64>,
    #[serde(default)]
    title: String,
    #[serde(default)]
    preview_description: String,
    #[serde(default)]
    seo_url: String,
    submitdate: Option<i64>,
    #[serde(rename = "type")]
    project_type: Option<String>,
    budget: Option<FlBudget>,
    currency: Option<FlCurrency>,
    #[serde(default)]
    jobs: Vec<FlJobTag>,
}

#[derive(Debug, Deserialize)]
struct FlBudget {
    minimum: Option<f64>,
    maximum: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct FlCurrency {
    code: Option<String>,
    sign: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FlJobTag {
    name: Option<String>,
}

pub async fn fetch_freelancer_projects(client: &Client) -> Result<Vec<RawOrder>> {
    // Pull 2 consecutive active project pages concurrently (~160 live global freelance orders)
    let offsets = [0_usize, 80_usize];
    let mut handles = Vec::with_capacity(offsets.len());
    for offset in offsets {
        let c = client.clone();
        handles.push(tokio::spawn(async move { fetch_page(&c, offset).await }));
    }

    let mut all = Vec::new();
    let mut last_err = None;
    for h in handles {
        match h.await {
            Ok(Ok(items)) => all.extend(items),
            Ok(Err(e)) => last_err = Some(e),
            Err(e) => last_err = Some(anyhow::anyhow!(e)),
        }
    }

    if all.is_empty() {
        if let Some(err) = last_err {
            return Err(err);
        }
    }

    Ok(dedup_orders(all))
}

async fn fetch_page(client: &Client, offset: usize) -> Result<Vec<RawOrder>> {
    let url = format!(
        "https://www.freelancer.com/api/projects/0.1/projects/active/?limit=80&offset={offset}&job_details=true&compact=false&sort_field=time_submitted"
    );
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .context("запрос к Freelancer.com API")?;

    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {} от Freelancer.com", status.as_u16());
    }

    let payload: FlApiResponse = resp.json().await.context("разбор JSON Freelancer.com")?;
    let projects = payload.result.map(|r| r.projects).unwrap_or_default();
    let mut out = Vec::with_capacity(projects.len());

    for p in projects {
        let title = strip_html(&p.title);
        if title.is_empty() {
            continue;
        }
        let summary = truncate_clean(&strip_html(&p.preview_description), 320);

        let url = if !p.seo_url.is_empty() {
            format!(
                "https://www.freelancer.com/projects/{}",
                p.seo_url.trim_start_matches('/')
            )
        } else if let Some(id) = p.id {
            format!("https://www.freelancer.com/projects/{id}")
        } else {
            "https://www.freelancer.com/jobs/".to_string()
        };

        let is_hourly = p.project_type.as_deref() == Some("hourly");
        let budget = p.budget.and_then(|b| {
            let code = p
                .currency
                .as_ref()
                .and_then(|c| c.code.as_deref())
                .unwrap_or("USD");
            let sign = p
                .currency
                .as_ref()
                .and_then(|c| c.sign.as_deref())
                .unwrap_or("$");

            let mult = if is_hourly { 12.0 } else { 1.0 };
            let min_rub = b.minimum.and_then(|v| currency_to_rub(v * mult, code));
            let max_rub = b.maximum.and_then(|v| currency_to_rub(v * mult, code));
            let suffix = if is_hourly { "/ч" } else { "" };
            let raw = match (b.minimum, b.maximum) {
                (Some(a), Some(mx)) => {
                    format!("{sign}{}–{sign}{}{suffix} {code}", a as u64, mx as u64)
                }
                (Some(a), None) => format!("{sign}{}{suffix} {code}", a as u64),
                (None, Some(mx)) => format!("до {sign}{}{suffix} {code}", mx as u64),
                (None, None) => String::new(),
            };
            sanitize_budget(min_rub, max_rub, false, raw)
        });

        let tags: Vec<String> = p
            .jobs
            .into_iter()
            .filter_map(|j| j.name)
            .filter(|s| !s.is_empty())
            .take(8)
            .collect();

        out.push(RawOrder {
            id: make_order_id("freelancer", &url, &title),
            title: truncate_clean(&title, 180),
            summary,
            source_id: "freelancer".to_string(),
            source_name: "Freelancer.com".to_string(),
            market: MarketKind::Freelance,
            region: Region::Global,
            url,
            budget,
            tags,
            published_ts: p.submitdate.unwrap_or_else(now_ts),
        });
    }

    Ok(out)
}
