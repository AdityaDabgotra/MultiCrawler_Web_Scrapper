use std::collections::HashMap;

use crate::storage::db::PageData;

#[derive(Debug, Clone)]
pub struct InvertedIndex {
    // token -> (url -> token frequency in that page)
    pub postings: HashMap<String, HashMap<String, usize>>,
}

impl InvertedIndex {
    pub fn build(pages: &[PageData]) -> Self {
        let mut postings: HashMap<String, HashMap<String, usize>> = HashMap::new();

        for page in pages {
            let mut full_text = page.title.clone();
            full_text.push(' ');
            full_text.push_str(&page.content);

            for token in tokenize(&full_text) {
                let url_postings = postings.entry(token).or_default();
                *url_postings.entry(page.url.clone()).or_insert(0) += 1;
            }
        }

        Self { postings }
    }
}

pub fn tokenize(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(normalize_token)
        .filter(|token| !token.is_empty())
        .collect()
}

fn normalize_token(token: &str) -> String {
    token
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}
