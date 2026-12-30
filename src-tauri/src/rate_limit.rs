use reqwest::header::HeaderMap;
use serde::Serialize;
use std::{
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Default, Copy, Clone, Serialize)]
pub struct Rate {
    pub until: u64,
    pub remaining: Option<u64>,
    pub reset: Option<u64>,
}

#[derive(Default)]
pub struct Limiter(Mutex<Rate>);
impl Limiter {
    pub fn snapshot(&self) -> Rate {
        *self.0.lock().unwrap()
    }
    pub fn ready(&self) -> Result<(), String> {
        if self.snapshot().until > now() {
            Err("RATE_LIMIT".into())
        } else {
            Ok(())
        }
    }
    pub fn update(&self, headers: &HeaderMap, limited: bool) -> Rate {
        let text = |k: &str| headers.get(k).and_then(|v| v.to_str().ok());
        let num = |k: &str| text(k).and_then(|v| v.parse::<u64>().ok());
        let t = now();
        let reset = num("x-ratelimit-reset").filter(|v| *v > t);
        let mut rate = self.0.lock().unwrap();
        rate.remaining = num("x-ratelimit-remaining");
        rate.reset = reset;
        if limited {
            let retry = num("retry-after").map(|s| t.saturating_add(s)).or_else(|| {
                text("retry-after")
                    .and_then(|v| httpdate::parse_http_date(v).ok())
                    .and_then(|d| d.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
            });
            rate.until = rate
                .until
                .max(retry.filter(|v| *v > t).or(reset).unwrap_or(t + 60));
        }
        *rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_headers_and_late_responses_do_not_break_backoff() {
        let limiter = Limiter::default();
        let mut headers = HeaderMap::new();
        assert!(limiter.update(&headers, false).remaining.is_none());
        assert!(limiter.ready().is_ok());
        headers.insert("retry-after", "90".parse().unwrap());
        let start = now();
        let deadline = limiter.update(&headers, true).until;
        assert!(deadline >= start + 90);
        assert_eq!(limiter.update(&HeaderMap::new(), false).until, deadline);
        assert!(limiter.ready().is_err());
        let fallback = Limiter::default();
        assert!(fallback.update(&HeaderMap::new(), true).until >= start + 60);
    }
}
