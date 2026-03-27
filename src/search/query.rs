use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use crate::indexer::inverted_index::{InvertedIndex, tokenize};
use crate::storage::db::PageData;
use serde_json::json;

pub fn search_query(query: &str, index: &InvertedIndex, pages: &[PageData]) -> Vec<String> {
    let tokens = tokenize(query);
    if tokens.is_empty() {
        // #region agent log
        crate::debug_log::log_ndjson(
            "H3_empty_query_tokens",
            "src/search/query.rs",
            "Tokenized query produced no tokens",
            json!({ "query": query }),
        );
        // #endregion agent log
        return Vec::new();
    }

    let mut per_token_sets: Vec<HashSet<String>> = Vec::new();
    let mut frequency_map: HashMap<String, usize> = HashMap::new();

    for token in &tokens {
        let Some(postings) = index.postings.get(token) else {
            // #region agent log
            crate::debug_log::log_ndjson(
                "H3_missing_token_in_index",
                "src/search/query.rs",
                "Query token not present in inverted index",
                json!({ "token": token }),
            );
            // #endregion agent log
            return Vec::new();
        };

        let urls = postings.keys().cloned().collect::<HashSet<_>>();
        per_token_sets.push(urls);

        for (url, freq) in postings {
            *frequency_map.entry(url.clone()).or_insert(0) += *freq;
        }
    }

    let mut intersection = per_token_sets[0].clone();
    for set in &per_token_sets[1..] {
        intersection = intersection.intersection(set).cloned().collect();
    }

    let depth_map = pages
        .iter()
        .map(|page| (page.url.clone(), page.depth))
        .collect::<HashMap<_, _>>();

    let mut scored = intersection.into_iter().collect::<Vec<_>>();
    scored.sort_by_key(|url| {
        let freq = *frequency_map.get(url).unwrap_or(&0);
        let depth = *depth_map.get(url).unwrap_or(&usize::MAX);
        (Reverse(freq), depth)
    });

    scored
}
