use std::sync::{Arc, RwLock};

use chrono::{DateTime, Duration, Utc};
use sqlx::SqlitePool;

use crate::config::Config;
use crate::db::queries;
use crate::timeutil::{parse_ts, ts};

#[derive(Debug, Clone, Default)]
pub struct CollectorStatus {
    pub last_success: Option<DateTime<Utc>>,
    pub last_attempt: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Arc<Config>,
    pub status: Arc<RwLock<CollectorStatus>>,
}

/// Seconds after which a successful fetch is considered stale.
pub const STALE_AFTER_SECS: i64 = 300;

impl AppState {
    /// Creates the state and restores collector status from the database.
    pub async fn new(pool: SqlitePool, config: Config) -> Self {
        let mut st = CollectorStatus::default();
        let get = |k: &'static str| {
            let pool = pool.clone();
            async move { queries::get_state(&pool, k).await.ok().flatten() }
        };
        st.last_success = get("last_success").await.and_then(|s| parse_ts(&s));
        st.last_attempt = get("last_attempt").await.and_then(|s| parse_ts(&s));
        st.last_error = get("last_error").await.filter(|s| !s.is_empty());
        AppState {
            pool,
            config: Arc::new(config),
            status: Arc::new(RwLock::new(st)),
        }
    }

    pub fn status(&self) -> CollectorStatus {
        self.status.read().unwrap().clone()
    }

    pub async fn record_attempt(&self, now: DateTime<Utc>, result: Result<(), String>) {
        {
            let mut s = self.status.write().unwrap();
            s.last_attempt = Some(now);
            match &result {
                Ok(()) => {
                    s.last_success = Some(now);
                    s.last_error = None;
                }
                Err(e) => s.last_error = Some(e.clone()),
            }
        }
        let _ = queries::set_state(&self.pool, "last_attempt", &ts(&now)).await;
        match result {
            Ok(()) => {
                let _ = queries::set_state(&self.pool, "last_success", &ts(&now)).await;
                let _ = queries::set_state(&self.pool, "last_error", "").await;
            }
            Err(e) => {
                let _ = queries::set_state(&self.pool, "last_error", &e).await;
            }
        }
    }
}

/// Health status string: "no_api_key", "degraded" or "ok".
pub fn health_status(enabled: bool, st: &CollectorStatus, now: DateTime<Utc>) -> &'static str {
    if !enabled {
        return "no_api_key";
    }
    if st.last_error.is_some() {
        return "degraded";
    }
    if let Some(s) = st.last_success {
        if now - s > Duration::seconds(STALE_AFTER_SECS) {
            return "degraded";
        }
    }
    "ok"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_states() {
        let now = parse_ts("2027-01-11T06:00:00Z").unwrap();
        let mut st = CollectorStatus::default();
        assert_eq!(health_status(false, &st, now), "no_api_key");
        assert_eq!(health_status(true, &st, now), "ok");
        st.last_success = Some(now - Duration::seconds(30));
        assert_eq!(health_status(true, &st, now), "ok");
        st.last_success = Some(now - Duration::seconds(600));
        assert_eq!(health_status(true, &st, now), "degraded");
        st.last_success = Some(now);
        st.last_error = Some("x".into());
        assert_eq!(health_status(true, &st, now), "degraded");
    }
}
