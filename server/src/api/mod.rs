//! HTTP API: GET only, JSON, answered from the database (never calls Trafikverket).
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{header::HeaderMap, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use serde::Serialize;
use tower_governor::governor::GovernorConfigBuilder;
use tower_governor::key_extractor::KeyExtractor;
use tower_governor::{GovernorError, GovernorLayer};
use tower_http::cors::{Any, CorsLayer};

use crate::assess;
use crate::db::models::DepRow;
use crate::db::queries;
use crate::prediction::{Assessment, Level};
use crate::state::{health_status, AppState};
use crate::timeutil::{local_date, ts};
use crate::{NK, NR};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/departures", get(list_departures))
        .route(
            "/api/departures/{traffic_date}/{train_number}",
            get(departure_detail),
        )
        .route("/api/health", get(health))
        .with_state(state)
}

/// Adds CORS (any origin, GET) and per-IP rate limiting.
pub fn protect(router: Router, trust_forwarded_for: bool) -> Router {
    let cfg = GovernorConfigBuilder::default()
        .per_millisecond(500)
        .burst_size(30)
        .key_extractor(ClientIp {
            trust_forwarded_for,
        })
        .finish()
        .expect("valid rate limit config");
    let cfg = Arc::new(cfg);
    let limiter = cfg.limiter().clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            limiter.retain_recent();
        }
    });
    router.layer(GovernorLayer::new(cfg)).layer(
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET]),
    )
}

#[derive(Clone)]
pub struct ClientIp {
    pub trust_forwarded_for: bool,
}

/// Client address: last hop of X-Forwarded-For when trusted, else the peer address.
pub fn client_ip(headers: &HeaderMap, peer: Option<IpAddr>, trust: bool) -> Option<IpAddr> {
    if trust && peer.is_some_and(|ip| ip.is_loopback()) {
        let last = headers
            .get_all("x-forwarded-for")
            .iter()
            .next_back()
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit(',').next())
            .and_then(|v| v.trim().parse::<IpAddr>().ok());
        if last.is_some() {
            return last;
        }
    }
    peer
}

impl KeyExtractor for ClientIp {
    type Key = IpAddr;
    fn extract<T>(&self, req: &Request<T>) -> Result<IpAddr, GovernorError> {
        let peer = req
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip());
        client_ip(req.headers(), peer, self.trust_forwarded_for)
            .ok_or(GovernorError::UnableToExtractKey)
    }
}

// ---- errors ----------------------------------------------------------------------------

pub struct ApiError(StatusCode, String);

impl ApiError {
    fn bad(msg: &str) -> Self {
        ApiError(StatusCode::BAD_REQUEST, msg.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        tracing::error!(error = %e, "internal error");
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Internt fel".into())
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        anyhow::Error::from(e).into()
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;

// ---- validation --------------------------------------------------------------------------

fn parse_station(s: Option<&String>, name: &str) -> Result<&'static str, ApiError> {
    match s.map(|s| s.as_str()) {
        Some(v) if v.eq_ignore_ascii_case(NK) || v.eq_ignore_ascii_case("Nk") => Ok(NK),
        Some(v) if v.eq_ignore_ascii_case(NR) => Ok(NR),
        _ => Err(ApiError::bad(&format!(
            "Ogiltigt värde för '{name}' (Nk eller Nr)"
        ))),
    }
}

fn parse_date(s: &str) -> Result<NaiveDate, ApiError> {
    if s.len() != 10 {
        return Err(ApiError::bad("Ogiltigt datum (YYYY-MM-DD)"));
    }
    let date = NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|_| ApiError::bad("Ogiltigt datum (YYYY-MM-DD)"))?;
    if !(-7..=1).contains(&(date - local_date(&Utc::now())).num_days()) {
        return Err(ApiError::bad("Datum utanför tillåtet intervall"));
    }
    Ok(date)
}

fn check_train_number(s: &str) -> Result<(), ApiError> {
    if s.is_empty() || s.len() > 6 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ApiError::bad("Ogiltigt tågnummer"));
    }
    Ok(())
}

// ---- DTOs --------------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DepartureDto {
    traffic_date: String,
    train_number: String,
    from: String,
    to: String,
    scheduled: String,
    estimated: Option<String>,
    actual: Option<String>,
    scheduled_arrival: Option<String>,
    estimated_arrival: Option<String>,
    delay_minutes: Option<i64>,
    canceled: bool,
    departed: bool,
    score: Option<i32>,
    level: &'static str,
    reasons: Vec<String>,
    deviations: Vec<String>,
}

fn departure_dto(d: &DepRow, a: &Assessment) -> DepartureDto {
    DepartureDto {
        traffic_date: d.traffic_date.clone(),
        train_number: d.train_number.clone(),
        from: d.from_sig.clone(),
        to: d.to_sig.clone(),
        scheduled: d.scheduled.clone(),
        estimated: d.estimated.clone(),
        actual: d.actual.clone(),
        scheduled_arrival: d.scheduled_arrival.clone(),
        estimated_arrival: d.estimated_arrival.clone(),
        delay_minutes: d.delay_minutes(),
        canceled: d.is_canceled(),
        departed: d.is_departed(),
        score: a.score,
        level: a.level.as_str(),
        reasons: a.reasons.clone(),
        deviations: d.deviation_list(),
    }
}

fn stored_assessment(s: &crate::db::models::StoredAssessment) -> Assessment {
    Assessment {
        score: s.score.map(|v| v as i32),
        level: level_from_str(&s.level),
        reasons: serde_json::from_str(&s.reasons).unwrap_or_default(),
    }
}

fn level_from_str(s: &str) -> Level {
    match s {
        "uncertain" => Level::Uncertain,
        "unlikely" => Level::Unlikely,
        "canceled" => Level::Canceled,
        "departed" => Level::Departed,
        _ => Level::Likely,
    }
}

fn updated_at(state: &AppState) -> Option<String> {
    state.status().last_success.as_ref().map(ts)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListResponse {
    updated_at: Option<String>,
    date: String,
    from: &'static str,
    to: &'static str,
    departures: Vec<DepartureDto>,
}

async fn list_departures(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult<ListResponse> {
    let from = parse_station(q.get("from"), "from")?;
    let to = parse_station(q.get("to"), "to")?;
    if from == to {
        return Err(ApiError::bad("'from' och 'to' måste vara olika"));
    }
    let now = Utc::now();
    let date = match q.get("date") {
        Some(d) => parse_date(d)?,
        None => local_date(&now),
    };
    let date_s = date.to_string();
    let mut rows = queries::list_departures(&state.pool, &date_s, from, to).await?;
    let mut stored = queries::latest_assessments(&state.pool, &date_s, from, to).await?;
    if !q.contains_key("date") {
        let yesterday = (date - chrono::Duration::days(1)).to_string();
        let prior = queries::list_departures(&state.pool, &yesterday, from, to).await?;
        rows.extend(
            prior.into_iter().filter(|d| {
                d.est().unwrap_or_else(|| d.sched()) >= now - chrono::Duration::hours(1)
            }),
        );
        stored.extend(queries::latest_assessments(&state.pool, &yesterday, from, to).await?);
        rows.sort_by(|a, b| a.scheduled.cmp(&b.scheduled));
    }
    let mut departures = Vec::with_capacity(rows.len());
    for r in &rows {
        let a = if let Some(a) = assess::finished_assessment(r) {
            a
        } else if let Some(s) = stored.get(&r.id) {
            stored_assessment(s)
        } else {
            if date < local_date(&now) {
                continue;
            }
            assess::compute(&state.pool, r, now).await?.assessment
        };
        departures.push(departure_dto(r, &a));
    }
    Ok(Json(ListResponse {
        updated_at: updated_at(&state),
        date: date_s,
        from,
        to,
        departures,
    }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DelayPoint {
    observed_at: String,
    estimated: Option<String>,
    delay_minutes: Option<i64>,
    canceled: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviousTrain {
    train_number: String,
    scheduled: String,
    estimated: Option<String>,
    actual: Option<String>,
    delay_minutes: Option<i64>,
    canceled: bool,
    departed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TurningDto {
    train_number: String,
    from: String,
    to: String,
    scheduled_arrival: Option<String>,
    estimated_arrival: Option<String>,
    actual_arrival: Option<String>,
    delay_minutes: Option<i64>,
    canceled: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OutcomeDto {
    traffic_date: String,
    train_number: String,
    outcome: &'static str,
    delay_minutes: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HistoryDto {
    days_with_data: u32,
    canceled_count: u32,
    used: bool,
    outcomes: Vec<OutcomeDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MessageDto {
    relevant: bool,
    id: String,
    header: Option<String>,
    text: String,
    start_time: Option<String>,
    end_time: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DetailResponse {
    updated_at: Option<String>,
    departure: DepartureDto,
    delay_history: Vec<DelayPoint>,
    previous_trains: Vec<PreviousTrain>,
    turning_train: Option<TurningDto>,
    history: HistoryDto,
    messages: Vec<MessageDto>,
    reasons: Vec<String>,
}

async fn departure_detail(
    State(state): State<AppState>,
    Path((traffic_date, train_number)): Path<(String, String)>,
) -> ApiResult<DetailResponse> {
    let date = parse_date(&traffic_date)?.to_string();
    check_train_number(&train_number)?;
    let dep = queries::get_departure(&state.pool, &date, &train_number)
        .await?
        .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "Avgången hittades inte".into()))?;
    let now = Utc::now();
    let c = if date < local_date(&now).to_string() {
        let assessment = if let Some(a) = assess::finished_assessment(&dep) {
            a
        } else {
            let s = queries::latest_assessment(&state.pool, dep.id)
                .await?
                .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "Bedömning saknas".into()))?;
            stored_assessment(&s)
        };
        assess::Computed {
            assessment,
            ctx: assess::load_context(&state.pool, &dep, now).await?,
        }
    } else {
        assess::compute(&state.pool, &dep, now).await?
    };
    let sched = dep.sched();

    let delay_history = c
        .ctx
        .observations
        .iter()
        .map(|o| {
            let est = o.estimated.as_deref().and_then(crate::timeutil::parse_ts);
            DelayPoint {
                observed_at: o.observed_at.clone(),
                estimated: o.estimated.clone(),
                delay_minutes: est.map(|e| crate::timeutil::minutes_between(&sched, &e)),
                canceled: o.canceled != 0,
            }
        })
        .collect();
    let previous_trains = c
        .ctx
        .previous
        .iter()
        .map(|p| PreviousTrain {
            train_number: p.train_number.clone(),
            scheduled: p.scheduled.clone(),
            estimated: p.estimated.clone(),
            actual: p.actual.clone(),
            delay_minutes: p.delay_minutes(),
            canceled: p.is_canceled(),
            departed: p.is_departed(),
        })
        .collect();
    let turning_train = c.ctx.turning.as_ref().map(|t| TurningDto {
        train_number: t.train_number.clone(),
        from: t.from_sig.clone(),
        to: t.to_sig.clone(),
        scheduled_arrival: t.scheduled_arrival.clone(),
        estimated_arrival: t.estimated_arrival.clone(),
        actual_arrival: t.actual_arrival.clone(),
        delay_minutes: t.arrival_delay_minutes(),
        canceled: t.is_canceled(),
    });
    let history = HistoryDto {
        days_with_data: c.ctx.history.days_with_data,
        canceled_count: c.ctx.history.canceled_count,
        used: c.ctx.history.used(),
        outcomes: c
            .ctx
            .history_entries
            .iter()
            .map(|e| OutcomeDto {
                traffic_date: e.traffic_date.clone(),
                train_number: e.train_number.clone(),
                outcome: e.outcome.as_str(),
                delay_minutes: e.delay_minutes,
            })
            .collect(),
    };
    let messages = c
        .ctx
        .messages
        .iter()
        .map(|m| MessageDto {
            relevant: assess::message_relevant(&m.text, &train_number),
            id: m.id.clone(),
            header: m.header.clone(),
            text: m.text.clone(),
            start_time: m.start_time.clone(),
            end_time: m.end_time.clone(),
        })
        .collect();
    Ok(Json(DetailResponse {
        updated_at: updated_at(&state),
        departure: departure_dto(&dep, &c.assessment),
        delay_history,
        previous_trains,
        turning_train,
        history,
        messages,
        reasons: c.assessment.reasons.clone(),
    }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Health {
    status: &'static str,
    api_key_configured: bool,
    collector_enabled: bool,
    last_successful_fetch: Option<String>,
    last_attempt: Option<String>,
    last_error: Option<String>,
    server_time: String,
    version: &'static str,
}

async fn health(State(state): State<AppState>) -> Json<Health> {
    let now = Utc::now();
    let st = state.status();
    let enabled = state.config.collector_enabled();
    Json(Health {
        status: health_status(enabled, &st, now),
        api_key_configured: enabled,
        collector_enabled: enabled,
        last_successful_fetch: st.last_success.as_ref().map(ts),
        last_attempt: st.last_attempt.as_ref().map(ts),
        last_error: st.last_error.as_ref().map(|e| match e.as_str() {
            "timeout" | "parse_error" | "network_error" | "api_error" => e.clone(),
            s if s
                .strip_prefix("http_status_")
                .is_some_and(|v| v.len() == 3 && v.bytes().all(|b| b.is_ascii_digit())) =>
            {
                e.clone()
            }
            _ => "api_error".into(),
        }),
        server_time: ts(&now),
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_ip_rules() {
        let mut h = HeaderMap::new();
        h.insert("x-forwarded-for", "203.0.113.5, 10.0.0.1".parse().unwrap());
        let peer: Option<IpAddr> = Some("127.0.0.1".parse().unwrap());
        assert_eq!(client_ip(&h, peer, true), Some("10.0.0.1".parse().unwrap()));
        let remote = Some("192.0.2.1".parse().unwrap());
        assert_eq!(client_ip(&h, remote, true), remote);
        assert_eq!(client_ip(&h, None, true), None);
        assert_eq!(client_ip(&h, peer, false), peer);
        h.insert("x-forwarded-for", "garbage".parse().unwrap());
        assert_eq!(client_ip(&h, peer, true), peer);
    }

    #[test]
    fn validation() {
        assert!(check_train_number("1234").is_ok());
        assert!(check_train_number("1234567").is_err());
        assert!(check_train_number("12a").is_err());
        assert!(check_train_number("").is_err());
        for n in [-8, -7, 0, 1, 2] {
            let date = local_date(&Utc::now()) + chrono::Duration::days(n);
            assert_eq!(parse_date(&date.to_string()).is_ok(), (-7..=1).contains(&n));
        }
        assert!(parse_date("2027-13-11").is_err());
        assert!(parse_date("2027-1-1").is_err());
    }
}
