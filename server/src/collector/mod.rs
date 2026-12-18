//! Periodic collection from Trafikverket.
pub mod ingest;
pub mod pairing;
pub mod parse;
pub mod query;

use std::time::Duration;

use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};

use crate::state::AppState;

/// Parses a response body, stores it and recomputes the assessments.
pub async fn process_body(state: &AppState, body: &str, now: DateTime<Utc>) -> Result<()> {
    let parsed = parse::parse_response(body)?;
    let paired = pairing::pair(&parsed.announcements);
    let stats = ingest::ingest_departures(&state.pool, &paired, now).await?;
    if let Some(msgs) = &parsed.messages {
        ingest::ingest_messages(&state.pool, msgs, now).await?;
    }
    let changed = crate::assess::recompute(&state.pool, now).await?;
    tracing::info!(
        announcements = parsed.announcements.len(),
        departures = stats.departures,
        new_observations = stats.observations,
        new_assessments = changed,
        "fetch processed"
    );
    Ok(())
}

async fn fetch_body(client: &reqwest::Client, state: &AppState, startup: bool) -> Result<String> {
    let key = state
        .config
        .api_key
        .as_deref()
        .ok_or_else(|| anyhow!("ingen API-nyckel"))?;
    let backfill = startup
        && sqlx::query_scalar::<_, bool>(
            "SELECT NOT EXISTS(SELECT 1 FROM departures WHERE scheduled <= ?)",
        )
        .bind(crate::timeutil::ts(
            &(Utc::now() - chrono::Duration::days(3)),
        ))
        .fetch_one(&state.pool)
        .await?;
    let xml = query::build_request(key, &state.config.operator, backfill);
    let resp = client
        .post(&state.config.trafikverket_url)
        .header("Content-Type", "text/xml")
        .body(xml)
        .send()
        .await?;
    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        let snippet: String = text.chars().take(200).collect();
        return Err(anyhow!("HTTP {status}: {snippet}"));
    }
    Ok(text)
}

/// One fetch cycle. Errors are recorded in the status (scrubbed of the key), never propagated.
async fn fetch_once(client: &reqwest::Client, state: &AppState, startup: bool) -> bool {
    let now = Utc::now();
    let result = match fetch_body(client, state, startup).await {
        Ok(body) => process_body(state, &body, now).await,
        Err(e) => Err(e),
    };
    let result = result.map_err(|e| state.config.scrub(&format!("{e:#}")));
    if let Err(e) = &result {
        tracing::warn!(error = %e, "fetch failed");
    }
    let success = result.is_ok();
    state.record_attempt(now, result).await;
    success
}

pub async fn run(state: AppState) {
    if !state.config.collector_enabled() {
        tracing::warn!("TRAFIKVERKET_API_KEY saknas: insamlingen är avstängd");
        return;
    }
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("TrainLookUp/0.1")
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!(error = %e, "could not build HTTP client");
            return;
        }
    };
    let mut ticker = tokio::time::interval(Duration::from_secs(state.config.fetch_interval_secs));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut startup = true;
    loop {
        ticker.tick().await;
        if fetch_once(&client, &state, startup).await {
            startup = false;
        }
    }
}
