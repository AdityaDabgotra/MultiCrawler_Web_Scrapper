use anyhow::{Result, anyhow};
use reqwest::Client;
use serde_json::json;

pub async fn fetch_html(client: &Client, url: &str) -> Result<String> {
    let response = match client.get(url).send().await {
        Ok(r) => r,
        Err(e) => {
            // #region agent log
            crate::debug_log::log_ndjson(
                "H1_http_fail",
                "src/crawler/fetcher.rs",
                "HTTP request failed",
                json!({ "url": url, "error": e.to_string() }),
            );
            // #endregion agent log
            return Err(e.into());
        }
    };
    let status = response.status();

    if !status.is_success() {
        // #region agent log
        crate::debug_log::log_ndjson(
            "H1_http_status_fail",
            "src/crawler/fetcher.rs",
            "Non-success HTTP status",
            json!({ "url": url, "status": status.as_u16() }),
        );
        // #endregion agent log
        return Err(anyhow!("Request failed for {} with status {}", url, status));
    }

    Ok(response.text().await?)
}
