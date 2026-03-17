pub mod fetcher;
pub mod parser;

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow};
use reqwest::Client;
use tokio::sync::Mutex;
use tokio::time::sleep;
use url::Url;

use crate::storage::db::PageData;

#[derive(Debug, Clone, Copy)]
pub struct CrawlConfig {
    pub max_depth: usize,
    pub worker_count: usize,
    pub rate_limit_ms: u64,
    pub max_pages: usize,
}

#[derive(Debug)]
struct CrawlState {
    queue: VecDeque<(Url, usize)>,
    visited: HashSet<String>,
    in_flight: usize,
    pages: Vec<PageData>,
}

pub async fn crawl_site(seed_url: &str, config: CrawlConfig) -> Result<Vec<PageData>> {
    let seed = Url::parse(seed_url)?;
    let client = Client::builder()
        .user_agent("MultiCrawler/0.1 (Rust async crawler)")
        .build()?;

    let mut visited = HashSet::new();
    visited.insert(seed.to_string());

    let state = Arc::new(Mutex::new(CrawlState {
        queue: VecDeque::from([(seed, 0)]),
        visited,
        in_flight: 0,
        pages: Vec::new(),
    }));

    let mut handles = Vec::new();

    for _ in 0..config.worker_count {
        let state_ref = Arc::clone(&state);
        let client_ref = client.clone();
        let handle = tokio::spawn(async move {
            loop {
                let maybe_job = {
                    let mut state = state_ref.lock().await;

                    if state.pages.len() >= config.max_pages {
                        return Ok::<(), anyhow::Error>(());
                    }

                    if let Some(job) = state.queue.pop_front() {
                        state.in_flight += 1;
                        Some(job)
                    } else if state.in_flight == 0 {
                        None
                    } else {
                        drop(state);
                        sleep(Duration::from_millis(50)).await;
                        continue;
                    }
                };

                let (url, depth) = match maybe_job {
                    Some(job) => job,
                    None => break,
                };

                let process_result = process_one_page(&client_ref, &url, depth, config.max_depth).await;

                {
                    let mut state = state_ref.lock().await;
                    state.in_flight = state.in_flight.saturating_sub(1);

                    if state.pages.len() >= config.max_pages {
                        continue;
                    }

                    if let Ok((page, links)) = process_result {
                        state.pages.push(page);

                        if depth < config.max_depth {
                            for link in links {
                                if state.pages.len() + state.queue.len() >= config.max_pages {
                                    break;
                                }

                                let as_string = link.to_string();
                                if state.visited.insert(as_string) {
                                    state.queue.push_back((link, depth + 1));
                                }
                            }
                        }
                    }
                }

                sleep(Duration::from_millis(config.rate_limit_ms)).await;
            }
            Ok::<(), anyhow::Error>(())
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await??;
    }

    let final_state = state.lock().await;
    if final_state.pages.is_empty() {
        return Err(anyhow!("No pages crawled. Check seed URL and network access."));
    }
    Ok(final_state.pages.clone())
}

async fn process_one_page(
    client: &Client,
    url: &Url,
    depth: usize,
    max_depth: usize,
) -> Result<(PageData, Vec<Url>)> {
    let html = fetcher::fetch_html(client, url.as_str()).await?;
    let parsed = parser::extract_page(url, &html)?;

    let links = if depth < max_depth {
        parsed.links
    } else {
        Vec::new()
    };

    let page = PageData {
        url: url.to_string(),
        title: parsed.title,
        content: parsed.content,
        depth,
    };

    Ok((page, links))
}
