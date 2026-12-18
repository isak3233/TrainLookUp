use chrono::{DateTime, Utc};
use sqlx::FromRow;

use crate::timeutil::{minutes_between, parse_ts};

#[derive(Debug, Clone, FromRow)]
pub struct DepRow {
    pub id: i64,
    pub traffic_date: String,
    pub train_number: String,
    pub from_sig: String,
    pub to_sig: String,
    pub scheduled: String,
    pub scheduled_arrival: Option<String>,
    pub estimated: Option<String>,
    pub actual: Option<String>,
    pub estimated_arrival: Option<String>,
    pub actual_arrival: Option<String>,
    pub canceled: i64,
    pub deviations: String,
    pub outcome: Option<String>,
    pub outcome_delay_minutes: Option<i64>,
}

fn opt(s: &Option<String>) -> Option<DateTime<Utc>> {
    s.as_deref().and_then(parse_ts)
}

impl DepRow {
    pub fn sched(&self) -> DateTime<Utc> {
        parse_ts(&self.scheduled).unwrap_or_default()
    }
    pub fn est(&self) -> Option<DateTime<Utc>> {
        opt(&self.estimated)
    }
    pub fn act(&self) -> Option<DateTime<Utc>> {
        opt(&self.actual)
    }
    pub fn is_canceled(&self) -> bool {
        self.canceled != 0
    }
    pub fn is_departed(&self) -> bool {
        self.actual.is_some() && !self.is_canceled()
    }
    /// (actual or estimated) - scheduled, whole minutes.
    pub fn delay_minutes(&self) -> Option<i64> {
        let t = self.act().or_else(|| self.est())?;
        Some(minutes_between(&self.sched(), &t))
    }
    /// Delay at the arrival station.
    pub fn arrival_delay_minutes(&self) -> Option<i64> {
        let s = opt(&self.scheduled_arrival)?;
        let t = opt(&self.actual_arrival).or_else(|| opt(&self.estimated_arrival))?;
        Some(minutes_between(&s, &t))
    }
    pub fn deviation_list(&self) -> Vec<String> {
        serde_json::from_str(&self.deviations).unwrap_or_default()
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct ObsRow {
    pub observed_at: String,
    pub estimated: Option<String>,
    pub actual: Option<String>,
    pub canceled: i64,
    pub deviation: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct MessageRow {
    pub id: String,
    pub header: Option<String>,
    pub text: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct StoredAssessment {
    pub id: i64,
    pub departure_id: i64,
    pub score: Option<i64>,
    pub level: String,
    pub reasons: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct HistRow {
    pub traffic_date: String,
    pub train_number: String,
    pub scheduled: String,
    pub outcome: Option<String>,
    pub outcome_delay_minutes: Option<i64>,
}
