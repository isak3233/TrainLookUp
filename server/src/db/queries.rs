use std::collections::HashMap;

use anyhow::Result;
use sqlx::SqlitePool;

use super::models::*;

const DEP_COLS: &str = "id, traffic_date, train_number, from_sig, to_sig, scheduled, scheduled_arrival, \
    estimated, actual, estimated_arrival, actual_arrival, canceled, deviations, outcome, outcome_delay_minutes";

pub async fn get_state(pool: &SqlitePool, key: &str) -> Result<Option<String>> {
    let r: Option<(Option<String>,)> =
        sqlx::query_as("SELECT value FROM collector_state WHERE key = ?")
            .bind(key)
            .fetch_optional(pool)
            .await?;
    Ok(r.and_then(|r| r.0))
}

pub async fn set_state(pool: &SqlitePool, key: &str, value: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO collector_state (key, value) VALUES (?, ?) \
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_departure(
    pool: &SqlitePool,
    traffic_date: &str,
    train_number: &str,
) -> Result<Option<DepRow>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {DEP_COLS} FROM departures WHERE traffic_date = ? AND train_number = ?"
    ))
    .bind(traffic_date)
    .bind(train_number)
    .fetch_optional(pool)
    .await?)
}

pub async fn list_departures(
    pool: &SqlitePool,
    traffic_date: &str,
    from: &str,
    to: &str,
) -> Result<Vec<DepRow>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {DEP_COLS} FROM departures WHERE traffic_date = ? AND from_sig = ? AND to_sig = ? \
         ORDER BY scheduled, train_number"
    ))
    .bind(traffic_date)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?)
}

pub async fn departures_for_dates(pool: &SqlitePool, dates: &[String]) -> Result<Vec<DepRow>> {
    let mut all = Vec::new();
    for d in dates {
        let rows: Vec<DepRow> = sqlx::query_as(&format!(
            "SELECT {DEP_COLS} FROM departures WHERE traffic_date = ? ORDER BY scheduled"
        ))
        .bind(d)
        .fetch_all(pool)
        .await?;
        all.extend(rows);
    }
    Ok(all)
}

/// Up to `limit` earlier departures in the same direction on the same traffic date, nearest first.
pub async fn previous_departures(
    pool: &SqlitePool,
    dep: &DepRow,
    limit: i64,
) -> Result<Vec<DepRow>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {DEP_COLS} FROM departures WHERE traffic_date = ? AND from_sig = ? AND to_sig = ? \
         AND scheduled < ? ORDER BY scheduled DESC LIMIT ?"
    ))
    .bind(&dep.traffic_date)
    .bind(&dep.from_sig)
    .bind(&dep.to_sig)
    .bind(&dep.scheduled)
    .bind(limit)
    .fetch_all(pool)
    .await?)
}

/// Opposite-direction train arriving at this departure's origin, terminating at least five minutes before departure.
pub async fn turning_train(
    pool: &SqlitePool,
    dep: &DepRow,
    window_start: &str,
) -> Result<Option<DepRow>> {
    Ok(sqlx::query_as(&format!(
        "SELECT {DEP_COLS} FROM departures WHERE from_sig = ? AND to_sig = ? \
         AND scheduled_arrival IS NOT NULL AND scheduled_arrival >= ? AND continues = 0 AND scheduled_arrival < ? AND scheduled_arrival <= ? \
         ORDER BY scheduled_arrival DESC LIMIT 1"
    ))
    .bind(&dep.to_sig)
    .bind(&dep.from_sig)
    .bind(window_start)
    .bind(&dep.scheduled)
    .bind(crate::timeutil::ts(&(dep.sched() - chrono::Duration::minutes(5))))
    .fetch_optional(pool)
    .await?)
}

pub async fn history_candidates(
    pool: &SqlitePool,
    from: &str,
    to: &str,
    date_from: &str,
    date_before: &str,
) -> Result<Vec<HistRow>> {
    Ok(sqlx::query_as(
        "SELECT traffic_date, train_number, scheduled, outcome, outcome_delay_minutes FROM departures \
         WHERE from_sig = ? AND to_sig = ? AND traffic_date >= ? AND traffic_date < ?",
    )
    .bind(from)
    .bind(to)
    .bind(date_from)
    .bind(date_before)
    .fetch_all(pool)
    .await?)
}

pub async fn observations(pool: &SqlitePool, dep_id: i64) -> Result<Vec<ObsRow>> {
    Ok(sqlx::query_as(
        "SELECT observed_at, estimated, actual, canceled, deviation FROM observations \
         WHERE departure_id = ? ORDER BY id",
    )
    .bind(dep_id)
    .fetch_all(pool)
    .await?)
}

/// Messages currently valid and touching Nk or Nr.
pub async fn active_messages(pool: &SqlitePool, now: &str) -> Result<Vec<MessageRow>> {
    Ok(sqlx::query_as(
        "SELECT id, header, text, start_time, end_time FROM train_messages \
         WHERE (start_time IS NULL OR start_time <= ?) AND (end_time IS NULL OR end_time >= ?) \
         AND (affected LIKE ? OR affected LIKE ?) ORDER BY start_time, id",
    )
    .bind(now)
    .bind(now)
    .bind(format!("%,{},%", crate::NK))
    .bind(format!("%,{},%", crate::NR))
    .fetch_all(pool)
    .await?)
}

pub async fn latest_assessment(pool: &SqlitePool, dep_id: i64) -> Result<Option<StoredAssessment>> {
    Ok(sqlx::query_as(
        "SELECT id, departure_id, score, level, reasons FROM assessments \
         WHERE departure_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(dep_id)
    .fetch_optional(pool)
    .await?)
}

pub async fn latest_assessments(
    pool: &SqlitePool,
    traffic_date: &str,
    from: &str,
    to: &str,
) -> Result<HashMap<i64, StoredAssessment>> {
    let rows: Vec<StoredAssessment> = sqlx::query_as(
        "SELECT a.id, a.departure_id, a.score, a.level, a.reasons FROM assessments a WHERE a.id IN ( \
           SELECT MAX(a2.id) FROM assessments a2 JOIN departures d ON d.id = a2.departure_id \
           WHERE d.traffic_date = ? AND d.from_sig = ? AND d.to_sig = ? GROUP BY a2.departure_id)",
    )
    .bind(traffic_date)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| (r.departure_id, r)).collect())
}
