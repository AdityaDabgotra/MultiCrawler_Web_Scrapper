use std::fs;
use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageData {
    pub url: String,
    pub title: String,
    pub content: String,
    pub depth: usize,
}

pub fn save_pages<P: AsRef<Path>>(path: P, pages: &[PageData]) -> Result<()> {
    let json = serde_json::to_string_pretty(pages)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn load_pages<P: AsRef<Path>>(path: P) -> Result<Vec<PageData>> {
    let raw = fs::read_to_string(path)?;
    let pages = serde_json::from_str::<Vec<PageData>>(&raw)?;
    Ok(pages)
}
