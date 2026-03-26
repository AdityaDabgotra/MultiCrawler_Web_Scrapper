<h1 align="center">MultiCrawler Web Scrapper</h1>

<p align="center">
  <b>Rust CLI</b> that crawls web pages asynchronously, builds an in-memory inverted index, and lets you search the crawled content.
</p>

<details>
<summary><b>Quick description</b></summary>

Run `multicrawler crawl` to fetch pages (async workers), extract text (title + `<p>` content), store results as JSON, then run `multicrawler search` to query that stored data using an inverted index (AND matching + simple scoring).

</details>

<details>
<summary><b>Features</b></summary>

- Async/multi-worker crawling with depth limit (`--depth`) and rate limiting (`--rate-limit-ms`)
- Deduped URL visiting during a crawl
- HTML parsing:
  - Page title from `<title>`
  - Text from `<p>` tags (joined into one content string)
  - Extracts outbound links from `<a href="...">` (http/https only)
- Stores crawl results as JSON (`crawl_data.json` by default)
- Builds a basic inverted index:
  - `token -> url -> token_frequency_in_that_page`
- Searches with:
  - Tokenization + normalization (alphanumeric only, lowercase)
  - AND semantics (a result must contain all query tokens)
  - Ranking by (total token frequency, then smaller crawl depth)

</details>

<details>
<summary><b>Tech Stack</b></summary>

- `tokio` for async runtime + concurrent workers
- `reqwest` for HTTP fetching
- `scraper` for HTML parsing
- `url` for resolving relative links
- `serde`/`serde_json` for JSON storage
- `clap` for CLI argument parsing
- `anyhow` for error handling

</details>

## Installation

From the project root:

```bash
cargo build --release
```

Or run directly:

```bash
cargo run --release -- <args>
```

## Usage

<details>
<summary><b>1) Crawl a site</b></summary>

```bash
cargo run --release -- crawl <seed_url> --depth 2 --workers 8 --rate-limit-ms 250 --max-pages 50 --output crawl_data.json
```

Important CLI parameters:

- `<seed_url>` (required): starting URL
- `--depth` (default `2`): maximum crawl depth
- `--workers` (default `8`): number of async worker tasks
- `--rate-limit-ms` (default `250`): delay between requests per worker loop
- `--max-pages` (default `50`): stop after storing this many pages
- `--output` (default `crawl_data.json`): JSON file to write

What you will see:

- `Crawled X pages`
- `Stored crawl data in <output>`

</details>

<details>
<summary><b>2) Search crawled content</b></summary>

```bash
cargo run --release -- search "rust async" --input crawl_data.json
```

Outputs:

- If no matches: `No results for query: <query>`
- Otherwise:
  - `Top Results:`
  - a numbered list of matching URLs

</details>

## Output Format (JSON)

The crawler saves a `Vec<PageData>` to the output file.

Each item contains:

- `url`: page URL
- `title`: extracted `<title>` text (normalized whitespace)
- `content`: concatenated `<p>` text (normalized whitespace)
- `depth`: crawl depth of that page from the seed

Example shape:

```json
[
  {
    "url": "https://example.com/",
    "title": "Example Domain",
    "content": "Paragraph one. Paragraph two.",
    "depth": 0
  }
]
```

## How It Works

<details>
<summary><b>Crawling (what gets fetched/extracted)</b></summary>

1. Start with `seed_url` at depth `0`
2. Spawn `worker_count` async workers
3. Each worker:
   - pops a URL from the shared queue
   - fetches HTML
   - extracts:
     - page title (`<title>`)
     - page text from `<p>` tags
     - outgoing links from `<a href>`
   - pushes extracted links back into the queue for the next depth (until `max_depth`)
4. The crawl stops once `max_pages` is reached.

</details>

<details>
<summary><b>Indexing (inverted index)</b></summary>

When you run `search`:

- An inverted index is built from the loaded pages.
- For each page, the indexer:
  - builds `full_text = title + " " + content`
  - tokenizes `full_text` using the same rules as query tokenization
  - stores token frequencies per URL

Internal structure (conceptually):

- `postings[token][url] = frequency`

</details>

<details>
<summary><b>Searching + Ranking</b></summary>

For a query:

1. Tokenize the query into normalized tokens.
2. For each token, get the set of URLs that contain it.
3. Intersect URL sets across tokens (AND search).
4. Rank the remaining URLs by:
   - higher total token frequency first
   - then smaller crawl depth first

</details>

## Notes / Limitations

- Query matching uses an AND model: all query tokens must appear in the page.
- Only `<p>` tags are used for content extraction (not headings/lists/etc.).
- Links are followed only if they resolve to `http`/`https` URLs.
- Ranking is simple (frequency + depth); it is not a full PageRank/TF-IDF system.
- The index is rebuilt in memory each time you run `search` (it is not persisted).

## Future Improvements (optional ideas)

<details>
<summary><b>Potential upgrades</b></summary>

- Persist an index (faster repeat searches)
- Add phrase search and better ranking (TF-IDF, BM25)
- Improve extraction (title + main text detection, headings, lists)
- Respect robots.txt and add stronger politeness controls
- Use caching to avoid refetching unchanged pages

</details>

