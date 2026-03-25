mod crawler;
mod indexer;
mod search;
mod storage;

use anyhow::Result;
use clap::{Parser, Subcommand};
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
            let pages = crawl_site(&seed_url, config).await?;
            save_pages(&output, &pages)?;
            println!("Crawled {} pages", pages.len());
            println!("Stored crawl data in {}", output);
        }
        Commands::Search { query, input } => {
            let pages = load_pages(&input)?;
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
