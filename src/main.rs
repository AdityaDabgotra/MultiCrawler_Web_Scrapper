mod crawler;
mod indexer;
mod debug_log;
mod search;
mod storage;

use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::json;
use crawler::{CrawlConfig, crawl_site};
use indexer::inverted_index::InvertedIndex;
use search::query::search_query;
use storage::db::{load_pages, save_pages};

#[derive(Parser, Debug)]
#[command(name = "multicrawler")]
#[command(about = "Multi-threaded web crawler + search CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Crawl {
        seed_url: String,
        #[arg(long, default_value_t = 2)]
        depth: usize,
        #[arg(long, default_value_t = 8)]
        workers: usize,
        #[arg(long, default_value_t = 250)]
        rate_limit_ms: u64,
        #[arg(long, default_value_t = 50)]
        max_pages: usize,
        #[arg(long, default_value = "crawl_data.json")]
        output: String,
    },
    Search {
        query: String,
        #[arg(long, default_value = "crawl_data.json")]
        input: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Crawl {
            seed_url,
            depth,
            workers,
            rate_limit_ms,
            max_pages,
            output,
        } => {
            let config = CrawlConfig {
                max_depth: depth,
                worker_count: workers,
                rate_limit_ms,
                max_pages,
            };
            let pages = match crawl_site(&seed_url, config).await {
                Ok(p) => p,
                Err(e) => {
                    // #region agent log
                    crate::debug_log::log_ndjson(
                        "H1_crawl_zero_pages",
                        "src/main.rs",
                        "crawl_site returned error",
                        json!({ "seed_url": seed_url, "error": e.to_string() }),
                    );
                    // #endregion agent log
                    return Err(e);
                }
            };

            if let Err(e) = save_pages(&output, &pages) {
                // #region agent log
                crate::debug_log::log_ndjson(
                    "H5_storage_io",
                    "src/main.rs",
                    "save_pages failed",
                    json!({ "output": output, "error": e.to_string() }),
                );
                // #endregion agent log
                return Err(e);
            }
            println!("Crawled {} pages", pages.len());
            println!("Stored crawl data in {}", output);
        }
        Commands::Search { query, input } => {
            let pages = match load_pages(&input) {
                Ok(p) => p,
                Err(e) => {
                    // #region agent log
                    crate::debug_log::log_ndjson(
                        "H5_storage_io",
                        "src/main.rs",
                        "load_pages failed",
                        json!({ "input": input, "error": e.to_string() }),
                    );
                    // #endregion agent log
                    return Err(e);
                }
            };
            let index = InvertedIndex::build(&pages);
            let results = search_query(&query, &index, &pages);

            if results.is_empty() {
                println!("No results for query: {}", query);
            } else {
                println!("Top Results:");
                for (rank, url) in results.iter().enumerate() {
                    println!("{}. {}", rank + 1, url);
                }
            }
        }
    }

    Ok(())
}
