use std::fs::OpenOptions;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

const LOG_PATH: &str = r"d:\COLLEGE\first\PROJECT\GOOD\MultiCrawler_Web_Scrapper\.cursor\debug.log";
const RUN_ID: &str = "pre-fix";

static LOG_COUNTER: AtomicUsize = AtomicUsize::new(0);

pub fn log_ndjson(
    hypothesis_id: &str,
    location: &str,
    message: &str,
    data: serde_json::Value,
) {
    let _ = (|| -> std::io::Result<()> {
        let ts_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();

        let n = LOG_COUNTER.fetch_add(1, Ordering::Relaxed);
        let id = format!("log_{}_{}", ts_ms, n);

        let payload = json!({
            "id": id,
            "timestamp": ts_ms,
            "runId": RUN_ID,
            "hypothesisId": hypothesis_id,
            "location": location,
            "message": message,
            "data": data
        });

        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(LOG_PATH)?;
        writeln!(f, "{}", payload)?;
        Ok(())
    })();
}

