use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use sqlx::PgPool;

use crate::{
    error::{AppError, AppResult},
    security::client::client_ip,
    state::AppState,
};

/// Sliding-window limiter stored in PostgreSQL, so that it holds across restarts and
/// across several API instances. Used for everything that touches authentication.
#[derive(Clone)]
pub struct DbLimiter {
    pool: PgPool,
}

impl DbLimiter {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Number of events recorded for (bucket, subject) during the window, and the
    /// seconds until the oldest of them leaves the window.
    pub async fn count(&self, bucket: &str, subject: &str, window: Duration) -> AppResult<(i64, u64)> {
        let secs = window.as_secs() as f64;
        let row: (i64, Option<f64>) = sqlx::query_as(
            "SELECT count(*), extract(epoch FROM min(created_at) + make_interval(secs => $3) - now())::float8
             FROM rate_events
             WHERE bucket = $1 AND subject = $2 AND created_at > now() - make_interval(secs => $3)",
        )
        .bind(bucket)
        .bind(subject)
        .bind(secs)
        .fetch_one(&self.pool)
        .await?;
        let retry = row.1.unwrap_or(0.0).ceil().max(1.0) as u64;
        Ok((row.0, retry))
    }

    pub async fn record(&self, bucket: &str, subject: &str) -> AppResult<()> {
        sqlx::query("INSERT INTO rate_events (bucket, subject) VALUES ($1, $2)")
            .bind(bucket)
            .bind(subject)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Fails with 429 if the limit is already reached.
    pub async fn ensure_below(&self, bucket: &str, subject: &str, limit: i64, window: Duration) -> AppResult<()> {
        let (n, retry) = self.count(bucket, subject, window).await?;
        if n >= limit {
            return Err(AppError::TooManyRequests { retry_after_secs: retry });
        }
        Ok(())
    }

    /// Checks the limit, then counts this attempt.
    pub async fn hit(&self, bucket: &str, subject: &str, limit: i64, window: Duration) -> AppResult<()> {
        self.ensure_below(bucket, subject, limit, window).await?;
        self.record(bucket, subject).await
    }

    pub async fn clear(&self, bucket: &str, subject: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM rate_events WHERE bucket = $1 AND subject = $2")
            .bind(bucket)
            .bind(subject)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

/// Coarse limit on the whole API, per IP, kept in memory (fixed one-minute windows).
#[derive(Clone)]
pub struct IpLimiter {
    per_minute: u32,
    windows: Arc<Mutex<HashMap<IpAddr, (Instant, u32)>>>,
}

impl IpLimiter {
    pub fn new(per_minute: u32) -> Self {
        Self { per_minute, windows: Arc::new(Mutex::new(HashMap::new())) }
    }

    /// Returns the seconds to wait when the IP is over its limit.
    pub fn check(&self, ip: IpAddr) -> Option<u64> {
        let now = Instant::now();
        let mut map = self.windows.lock().expect("limiter lock");
        if map.len() > 50_000 {
            map.retain(|_, (start, _)| now.duration_since(*start) < Duration::from_secs(60));
        }
        let entry = map.entry(ip).or_insert((now, 0));
        if now.duration_since(entry.0) >= Duration::from_secs(60) {
            *entry = (now, 0);
        }
        entry.1 += 1;
        if entry.1 > self.per_minute {
            Some(60u64.saturating_sub(now.duration_since(entry.0).as_secs()).max(1))
        } else {
            None
        }
    }
}

pub async fn ip_limit_middleware(State(state): State<AppState>, req: Request, next: Next) -> Result<Response, AppError> {
    let ip = client_ip(&req, state.config.trusted_proxy_hops);
    if let Some(retry) = state.ip_limiter.check(ip) {
        return Err(AppError::TooManyRequests { retry_after_secs: retry });
    }
    Ok(next.run(req).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_limiter_blocks_after_limit() {
        let l = IpLimiter::new(3);
        let ip: IpAddr = "10.0.0.1".parse().unwrap();
        assert!(l.check(ip).is_none());
        assert!(l.check(ip).is_none());
        assert!(l.check(ip).is_none());
        assert!(l.check(ip).is_some());
        // Another IP is not affected.
        assert!(l.check("10.0.0.2".parse().unwrap()).is_none());
    }
}
