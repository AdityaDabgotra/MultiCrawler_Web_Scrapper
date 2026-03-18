use anyhow::Result;
use scraper::{Html, Selector};
use url::Url;

pub struct ParsedPage {
    pub title: String,
    pub content: String,
    pub links: Vec<Url>,
}

pub fn extract_page(base_url: &Url, html: &str) -> Result<ParsedPage> {
    let document = Html::parse_document(html);
    let title_selector = Selector::parse("title").expect("valid selector");
    let p_selector = Selector::parse("p").expect("valid selector");
    let a_selector = Selector::parse("a").expect("valid selector");

    let title = document
        .select(&title_selector)
        .next()
        .map(|node| normalize_whitespace(&node.text().collect::<Vec<_>>().join(" ")))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Untitled".to_string());

    let paragraphs = document
        .select(&p_selector)
        .map(|node| normalize_whitespace(&node.text().collect::<Vec<_>>().join(" ")))
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>();

    let content = paragraphs.join(" ");

    let mut links = Vec::new();
    for anchor in document.select(&a_selector) {
        if let Some(href) = anchor.value().attr("href")
            && let Ok(url) = base_url.join(href)
            && (url.scheme() == "http" || url.scheme() == "https")
        {
            links.push(url);
        }
    }

    Ok(ParsedPage {
        title,
        content,
        links,
    })
}

fn normalize_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}
