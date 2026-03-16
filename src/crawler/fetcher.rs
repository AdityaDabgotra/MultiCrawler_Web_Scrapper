use anyhow::{Result, anyhow};
use reqwest::Client;

pub async fn fetch_html(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send().await?;
    let status = response.status();

    if !status.is_success() {
        return Err(anyhow!("Request failed for {} with status {}", url, status));
    }

    Ok(response.text().await?)
}
