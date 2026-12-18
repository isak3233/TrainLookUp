//! Writes paired departures and messages to the database.
use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use super::pairing::PairedDeparture;
use super::parse::Message;
use crate::timeutil::{minutes_between, ts};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct IngestStats {
    pub departures: usize,
    pub observations: usize,
}

type LatestObs = (Option<String>, Option<String>, i64, String);

pub async fn ingest_departures(
    pool: &SqlitePool,
    deps: &[PairedDeparture],
    now: DateTime<Utc>,
) -> Result<IngestStats> {
    let mut stats = IngestStats::default();
    let mut tx = pool.begin().await?;
    let now_s = ts(&now);
    for d in deps {
        let (outcome, outcome_delay): (Option<&str>, Option<i64>) = if d.canceled {
            (Some("canceled"), None)
        } else if let Some(a) = d.actual {
            (Some("departed"), Some(minutes_between(&d.scheduled, &a)))
        } else {
            (None, None)
        };
        let estimated = d.estimated.as_ref().map(ts);
        let actual = d.actual.as_ref().map(ts);
        let deviations = serde_json::to_string(&d.deviations)?;
        let (id,): (i64,) = sqlx::query_as(
            "INSERT INTO departures (traffic_date, train_number, from_sig, to_sig, scheduled, \
               scheduled_arrival, estimated, actual, estimated_arrival, actual_arrival, canceled, \
               deviations, outcome, outcome_delay_minutes, created_at, updated_at, continues) \
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?) \
             ON CONFLICT(traffic_date, train_number) DO UPDATE SET continues = excluded.continues, \
               from_sig = excluded.from_sig, to_sig = excluded.to_sig, scheduled = excluded.scheduled, \
               scheduled_arrival = excluded.scheduled_arrival, estimated = excluded.estimated, \
               actual = excluded.actual, estimated_arrival = excluded.estimated_arrival, \
               actual_arrival = excluded.actual_arrival, canceled = excluded.canceled, \
               deviations = excluded.deviations, outcome = excluded.outcome, \
               outcome_delay_minutes = excluded.outcome_delay_minutes, updated_at = excluded.updated_at \
             RETURNING id",
        )
        .bind(d.traffic_date.to_string())
        .bind(&d.train_number)
        .bind(&d.from)
        .bind(&d.to)
        .bind(ts(&d.scheduled))
        .bind(ts(&d.scheduled_arrival))
        .bind(&estimated)
        .bind(&actual)
        .bind(d.estimated_arrival.as_ref().map(ts))
        .bind(d.actual_arrival.as_ref().map(ts))
        .bind(d.canceled as i64)
        .bind(&deviations)
        .bind(outcome)
        .bind(outcome_delay)
        .bind(&now_s)
        .bind(&now_s)
        .bind(d.continues)
        .fetch_one(&mut *tx)
        .await?;
        stats.departures += 1;

        let latest: Option<LatestObs> = sqlx::query_as(
            "SELECT estimated, actual, canceled, deviation FROM observations \
             WHERE departure_id = ? ORDER BY id DESC LIMIT 1",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        let current: LatestObs = (
            estimated.clone(),
            actual.clone(),
            d.canceled as i64,
            deviations.clone(),
        );
        if latest.as_ref() != Some(&current) {
            sqlx::query(
                "INSERT INTO observations (departure_id, observed_at, estimated, actual, canceled, deviation) \
                 VALUES (?,?,?,?,?,?)",
            )
            .bind(id)
            .bind(&now_s)
            .bind(&estimated)
            .bind(&actual)
            .bind(d.canceled as i64)
            .bind(&deviations)
            .execute(&mut *tx)
            .await?;
            stats.observations += 1;
        }
    }
    tx.commit().await?;
    Ok(stats)
}

/// Stores the active messages and removes those no longer reported.
pub async fn ingest_messages(
    pool: &SqlitePool,
    msgs: &[Message],
    now: DateTime<Utc>,
) -> Result<()> {
    let mut tx = pool.begin().await?;
    let now_s = ts(&now);
    for m in msgs {
        let affected = format!(",{},", m.affected.join(","));
        sqlx::query(
            "INSERT INTO train_messages (id, header, text, start_time, end_time, affected, seen_at) \
             VALUES (?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET header = excluded.header, \
             text = excluded.text, start_time = excluded.start_time, end_time = excluded.end_time, \
             affected = excluded.affected, seen_at = excluded.seen_at",
        )
        .bind(&m.id)
        .bind(&m.header)
        .bind(&m.text)
        .bind(m.start.as_ref().map(ts))
        .bind(m.end.as_ref().map(ts))
        .bind(affected)
        .bind(&now_s)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query("DELETE FROM train_messages WHERE seen_at < ?")
        .bind(&now_s)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
