use crate::models::{MarketKind, RawOrder, Region};
use crate::sources::{
    dedup_orders, make_order_id, parse_budget_from_text, parse_timestamp, strip_html,
    truncate_clean,
};
use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use reqwest::Client;

/// Collects balanced slices across FL.ru's main categories (Design, Programming/SQL,
/// Websites, Video/Audio, Marketing, Texts, 3D) concurrently.
pub async fn fetch_fl_ru_multi(client: &Client) -> Result<Vec<RawOrder>> {
    let urls = [
        "https://www.fl.ru/rss/all.xml",
        "https://www.fl.ru/rss/all.xml?category=2",  // Разработка сайтов
        "https://www.fl.ru/rss/all.xml?category=3",  // Дизайн и Арт (превью, WB/Ozon, UI/UX)
        "https://www.fl.ru/rss/all.xml?category=5",  // Программирование (SQL, боты, парсеры, 1С)
        "https://www.fl.ru/rss/all.xml?category=8",  // Тексты
        "https://www.fl.ru/rss/all.xml?category=9",  // 3D Графика
        "https://www.fl.ru/rss/all.xml?category=11", // Аудио/Видео (монтаж, Reels)
        "https://www.fl.ru/rss/all.xml?category=12", // Реклама и Маркетинг
    ];

    let mut handles = Vec::with_capacity(urls.len());
    for url in urls {
        let c = client.clone();
        handles.push(tokio::spawn(async move {
            fetch_rss_feed(
                &c,
                "fl_ru",
                "FL.ru",
                url,
                MarketKind::Freelance,
                Region::Cis,
                40,
                true,
            )
            .await
        }));
    }

    let mut combined = Vec::new();
    let mut last_err = None;
    for h in handles {
        match h.await {
            Ok(Ok(items)) => combined.extend(items),
            Ok(Err(e)) => last_err = Some(e),
            Err(e) => last_err = Some(anyhow::anyhow!(e)),
        }
    }

    if combined.is_empty() {
        if let Some(err) = last_err {
            return Err(err);
        }
    }

    Ok(dedup_orders(combined))
}

/// Collects multiple pages of Habr Career vacancies RSS for wider CIS digital labor coverage.
pub async fn fetch_habr_career_multi(client: &Client) -> Result<Vec<RawOrder>> {
    let urls = [
        "https://career.habr.com/vacancies/rss?page=1",
        "https://career.habr.com/vacancies/rss?page=2",
        "https://career.habr.com/vacancies/rss?page=3",
    ];

    let mut handles = Vec::with_capacity(urls.len());
    for url in urls {
        let c = client.clone();
        handles.push(tokio::spawn(async move {
            fetch_rss_feed(
                &c,
                "habr_career",
                "Хабр Карьера",
                url,
                MarketKind::Job,
                Region::Cis,
                50,
                true,
            )
            .await
        }));
    }

    let mut combined = Vec::new();
    let mut last_err = None;
    for h in handles {
        match h.await {
            Ok(Ok(items)) => combined.extend(items),
            Ok(Err(e)) => last_err = Some(e),
            Err(e) => last_err = Some(anyhow::anyhow!(e)),
        }
    }

    if combined.is_empty() {
        if let Some(err) = last_err {
            return Err(err);
        }
    }

    Ok(dedup_orders(combined))
}

#[allow(clippy::too_many_arguments)]
pub async fn fetch_rss_feed(
    client: &Client,
    source_id: &str,
    source_name: &str,
    feed_url: &str,
    market: MarketKind,
    region: Region,
    limit: usize,
    parse_desc_budget: bool,
) -> Result<Vec<RawOrder>> {
    let resp = client
        .get(feed_url)
        .header(
            "Accept",
            "application/rss+xml, application/xml, text/xml;q=0.9, */*;q=0.8",
        )
        .send()
        .await
        .with_context(|| format!("GET {feed_url}"))?;

    let status = resp.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {} от {}", status.as_u16(), source_name);
    }

    let body = resp.text().await.context("чтение RSS тела")?;
    Ok(parse_rss_or_atom(
        &body,
        source_id,
        source_name,
        market,
        region,
        limit,
        parse_desc_budget,
    ))
}

pub fn parse_rss_or_atom(
    xml: &str,
    source_id: &str,
    source_name: &str,
    market: MarketKind,
    region: Region,
    limit: usize,
    parse_desc_budget: bool,
) -> Vec<RawOrder> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    reader.config_mut().check_end_names = false;

    let mut orders = Vec::new();
    let mut in_item = false;
    let mut current_tag = String::new();

    let mut title = String::new();
    let mut link = String::new();
    let mut description = String::new();
    let mut pub_date = String::new();
    let mut budget_hint = String::new();
    let mut categories: Vec<String> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).to_lowercase();
                if name == "item" || name == "entry" {
                    in_item = true;
                    title.clear();
                    link.clear();
                    description.clear();
                    pub_date.clear();
                    budget_hint.clear();
                    categories.clear();
                    current_tag.clear();
                } else if in_item {
                    if name == "link" && link.is_empty() {
                        for attr in e.attributes().flatten() {
                            if attr.key.local_name().as_ref() == b"href" {
                                link = String::from_utf8_lossy(&attr.value).trim().to_string();
                            }
                        }
                    } else if name == "category" {
                        for attr in e.attributes().flatten() {
                            if attr.key.local_name().as_ref() == b"term"
                                || attr.key.local_name().as_ref() == b"label"
                            {
                                let val = strip_html(&String::from_utf8_lossy(&attr.value));
                                if !val.is_empty() {
                                    categories.push(val);
                                }
                            }
                        }
                    }
                    current_tag = name;
                }
            }
            Ok(Event::Empty(e)) => {
                if in_item {
                    let name = String::from_utf8_lossy(e.local_name().as_ref()).to_lowercase();
                    if name == "link" && link.is_empty() {
                        for attr in e.attributes().flatten() {
                            if attr.key.local_name().as_ref() == b"href" {
                                link = String::from_utf8_lossy(&attr.value).trim().to_string();
                            }
                        }
                    } else if name == "category" {
                        for attr in e.attributes().flatten() {
                            if attr.key.local_name().as_ref() == b"term"
                                || attr.key.local_name().as_ref() == b"label"
                            {
                                let val = strip_html(&String::from_utf8_lossy(&attr.value));
                                if !val.is_empty() {
                                    categories.push(val);
                                }
                            }
                        }
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if in_item {
                    let text = String::from_utf8_lossy(e.as_ref());
                    push_field(
                        &current_tag,
                        &text,
                        &mut title,
                        &mut link,
                        &mut description,
                        &mut pub_date,
                        &mut budget_hint,
                        &mut categories,
                    );
                }
            }
            Ok(Event::CData(e)) => {
                if in_item {
                    let text = String::from_utf8_lossy(e.as_ref());
                    push_field(
                        &current_tag,
                        &text,
                        &mut title,
                        &mut link,
                        &mut description,
                        &mut pub_date,
                        &mut budget_hint,
                        &mut categories,
                    );
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).to_lowercase();
                if (name == "item" || name == "entry") && in_item {
                    in_item = false;
                    let clean_title = strip_html(&title);
                    if !clean_title.is_empty() {
                        let clean_desc = strip_html(&description);
                        let clean_link = strip_html(&link);
                        let default_monthly = market == MarketKind::Job;
                        let budget = parse_budget_from_text(&budget_hint, default_monthly)
                            .or_else(|| parse_budget_from_text(&clean_title, default_monthly))
                            .or_else(|| {
                                if parse_desc_budget {
                                    parse_budget_from_text(&clean_desc, default_monthly)
                                } else {
                                    None
                                }
                            });

                        let clean_tags: Vec<String> = categories
                            .iter()
                            .flat_map(|c| c.split([',', '/', '|']))
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty() && s.len() <= 32)
                            .take(8)
                            .collect();

                        orders.push(RawOrder {
                            id: make_order_id(source_id, &clean_link, &clean_title),
                            title: truncate_clean(&clean_title, 180),
                            summary: truncate_clean(&clean_desc, 340),
                            source_id: source_id.to_string(),
                            source_name: source_name.to_string(),
                            market,
                            region,
                            url: clean_link,
                            budget,
                            tags: clean_tags,
                            published_ts: parse_timestamp(&pub_date),
                        });

                        if orders.len() >= limit {
                            break;
                        }
                    }
                } else if name == current_tag {
                    current_tag.clear();
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    orders
}

#[allow(clippy::too_many_arguments)]
fn push_field(
    tag: &str,
    text: &str,
    title: &mut String,
    link: &mut String,
    description: &mut String,
    pub_date: &mut String,
    budget_hint: &mut String,
    categories: &mut Vec<String>,
) {
    match tag {
        "title" => title.push_str(text),
        "link" | "guid" if link.is_empty() && text.trim().starts_with("http") => {
            link.push_str(text.trim());
        }
        "description" | "summary" | "encoded" | "content" => {
            if description.len() < 4000 {
                description.push_str(text);
            }
        }
        "pubdate" | "published" | "updated" | "date" => {
            if pub_date.is_empty() {
                pub_date.push_str(text.trim());
            }
        }
        "price" | "budget" | "salary" => budget_hint.push_str(text),
        "category" | "tag" | "skill" => {
            let cleaned = strip_html(text);
            if !cleaned.is_empty() {
                categories.push(cleaned);
            }
        }
        _ => {}
    }
}
