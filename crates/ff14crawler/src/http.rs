//! Lodestone HTTP client with retry logic.

use std::time::Duration;

use crate::constants::*;

pub fn lodestone_get(url: &str, timeout_sec: u64) -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(timeout_sec))
        .build()
        .map_err(|e| e.to_string())?;

    let mut delay = LODESTONE_HTTP_RETRY_DELAY_SEC;

    for attempt in 1..=LODESTONE_HTTP_RETRY_MAX {
        match client.get(url).send() {
            Ok(resp) => {
                let status = resp.status();
                if status.is_success() {
                    return resp.text().map_err(|e| e.to_string());
                }
                let code = status.as_u16();
                if is_transient(code) && attempt < LODESTONE_HTTP_RETRY_MAX {
                    eprintln!(
                        "FF14 World Watch: HTTP {code}, retry {attempt}/{}",
                        LODESTONE_HTTP_RETRY_MAX
                    );
                    std::thread::sleep(Duration::from_secs_f64(delay));
                    delay = (delay * 2.0).min(LODESTONE_HTTP_RETRY_DELAY_CAP_SEC);
                    continue;
                }
                return Err(format!("HTTP {code}"));
            }
            Err(e) => {
                if attempt < LODESTONE_HTTP_RETRY_MAX {
                    eprintln!(
                        "FF14 World Watch: {e}, retry {attempt}/{}",
                        LODESTONE_HTTP_RETRY_MAX
                    );
                    std::thread::sleep(Duration::from_secs_f64(delay));
                    delay = (delay * 2.0).min(LODESTONE_HTTP_RETRY_DELAY_CAP_SEC);
                    continue;
                }
                return Err(e.to_string());
            }
        }
    }
    Err("max retries exceeded".into())
}

fn is_transient(code: u16) -> bool {
    matches!(code, 408 | 429 | 500 | 502 | 503 | 504)
}
