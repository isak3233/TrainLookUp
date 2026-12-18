//! Glues the database to the pure prediction model.
use anyhow::Result;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use sqlx::SqlitePool;

use crate::db::models::*;
use crate::db::queries;
use crate::prediction::history::{select_history, summarize, Candidate, HistorySummary, Outcome};
use crate::prediction::{
    assess, count_writeups, Assessment, PredictionInput, PrevTrain, TurningTrain, HISTORY_DAYS,
    TURNING_WINDOW_MINUTES,
};
use crate::timeutil::{local_date, local_minutes_of_day, parse_ts, ts};

/// Everything the detail endpoint shows besides the departure itself.
pub struct Context {
    pub previous: Vec<DepRow>,
    pub turning: Option<DepRow>,
    pub history_entries: Vec<Candidate>,
    pub history: HistorySummary,
    pub messages: Vec<MessageRow>,
    pub observations: Vec<ObsRow>,
}

pub struct Computed {
    pub assessment: Assessment,
    pub ctx: Context,
}

pub async fn load_context(pool: &SqlitePool, dep: &DepRow, now: DateTime<Utc>) -> Result<Context> {
    let previous = queries::previous_departures(pool, dep, 3).await?;
    let window_start = ts(&(dep.sched() - Duration::minutes(TURNING_WINDOW_MINUTES)));
    let turning = queries::turning_train(pool, dep, &window_start).await?;

    let date = NaiveDate::parse_from_str(&dep.traffic_date, "%Y-%m-%d")?;
    let rows = queries::history_candidates(
        pool,
        &dep.from_sig,
        &dep.to_sig,
        &(date - Duration::days(HISTORY_DAYS)).to_string(),
        &date.to_string(),
    )
    .await?;
    let cands: Vec<Candidate> = rows
        .iter()
        .filter_map(|r| {
            let s = parse_ts(&r.scheduled)?;
            Some(Candidate {
                traffic_date: r.traffic_date.clone(),
                train_number: r.train_number.clone(),
                time_of_day_min: local_minutes_of_day(&s),
                outcome: Outcome::from_db(r.outcome.as_deref()),
                delay_minutes: r.outcome_delay_minutes,
            })
        })
        .collect();
    let history_entries = select_history(
        &dep.train_number,
        local_minutes_of_day(&dep.sched()),
        &cands,
    );
    let history = summarize(&history_entries);
    let messages = queries::active_messages(pool, &ts(&now)).await?;
    let observations = queries::observations(pool, dep.id).await?;
    Ok(Context {
        previous,
        turning,
        history_entries,
        history,
        messages,
        observations,
    })
}

pub fn build_input(dep: &DepRow, ctx: &Context) -> PredictionInput {
    let sched = dep.sched();
    let estimates: Vec<Option<DateTime<Utc>>> = ctx
        .observations
        .iter()
        .map(|o| o.estimated.as_deref().and_then(parse_ts))
        .collect();
    PredictionInput {
        scheduled: sched,
        estimated: dep.est(),
        actual: dep.act(),
        canceled: dep.is_canceled(),
        writeups: count_writeups(&sched, &estimates),
        previous: ctx.previous.first().map(|p| PrevTrain {
            train_number: p.train_number.clone(),
            canceled: p.is_canceled(),
        }),
        turning: ctx.turning.as_ref().map(|t| TurningTrain {
            train_number: t.train_number.clone(),
            canceled: t.is_canceled(),
            delay_minutes: t.arrival_delay_minutes(),
        }),
        history: ctx.history.clone(),
        active_message: ctx
            .messages
            .iter()
            .any(|m| message_relevant(&m.text, &dep.train_number)),
    }
}

pub async fn compute(pool: &SqlitePool, dep: &DepRow, now: DateTime<Utc>) -> Result<Computed> {
    let ctx = load_context(pool, dep, now).await?;
    let assessment = assess(&build_input(dep, &ctx));
    Ok(Computed { assessment, ctx })
}

/// Assessment for a row that is already canceled or departed (no context needed).
pub fn finished_assessment(dep: &DepRow) -> Option<Assessment> {
    if !dep.is_canceled() && !dep.is_departed() {
        return None;
    }
    Some(assess(&PredictionInput {
        scheduled: dep.sched(),
        estimated: dep.est(),
        actual: dep.act(),
        canceled: dep.is_canceled(),
        writeups: 0,
        previous: None,
        turning: None,
        history: HistorySummary::default(),
        active_message: false,
    }))
}

/// Recomputes assessments for yesterday's, today's and tomorrow's departures; stores a new row only when
/// score or level changed (if only the reasons changed, the latest row is updated in place).
pub async fn recompute(pool: &SqlitePool, now: DateTime<Utc>) -> Result<usize> {
    let today = local_date(&now);
    let dates = vec![
        (today - Duration::days(1)).to_string(),
        today.to_string(),
        (today + Duration::days(1)).to_string(),
    ];
    let rows = queries::departures_for_dates(pool, &dates).await?;
    let mut inserted = 0;
    for dep in rows {
        let a = match finished_assessment(&dep) {
            Some(a) => a,
            None => compute(pool, &dep, now).await?.assessment,
        };
        let reasons = serde_json::to_string(&a.reasons)?;
        let latest = queries::latest_assessment(pool, dep.id).await?;
        let same = latest
            .as_ref()
            .is_some_and(|l| l.score == a.score.map(|s| s as i64) && l.level == a.level.as_str());
        if same {
            let l = latest.unwrap();
            if l.reasons != reasons {
                sqlx::query("UPDATE assessments SET reasons = ? WHERE id = ?")
                    .bind(&reasons)
                    .bind(l.id)
                    .execute(pool)
                    .await?;
            }
        } else {
            sqlx::query(
                "INSERT INTO assessments (departure_id, assessed_at, score, level, reasons) \
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(dep.id)
            .bind(ts(&now))
            .bind(a.score)
            .bind(a.level.as_str())
            .bind(&reasons)
            .execute(pool)
            .await?;
            inserted += 1;
        }
    }
    Ok(inserted)
}

pub(crate) fn message_relevant(text: &str, train: &str) -> bool {
    let text = text.to_lowercase();
    let disruption = [
        "stopp",
        "försen",
        "inställ",
        "ersätt",
        "buss",
        "fel",
        "incident",
        "olycka",
        "begränsad",
        "stört",
    ]
    .iter()
    .any(|w| text.contains(w));
    disruption
        && (text.contains("nyköping")
            || (text.contains("norrköping") && text.contains("stockholm"))
            || text
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|word| word == train))
}

#[test]
fn station_message_relevance() {
    let relevant = |text| message_relevant(text, "247");
    assert!(!relevant(
        "Sala-Linköping: Stopp mellan Hälleforsnäs och Eskilstuna"
    ));
    assert!(relevant(
        "Stockholm-Norrköping via Nyköping: Stopp i tågtrafiken"
    ));
    assert!(!relevant("NYKÖPING"));
    assert!(relevant("NYKÖPING FÖRSENAT"));
    assert!(relevant("norrköping–STOCKHOLM stopp"));
    assert!(relevant("Tåg 247: inställt"));
    assert!(!relevant("Stopp Norrköping 1247 2470 A247 247_B"));
}
