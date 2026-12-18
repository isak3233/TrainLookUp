use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainlookup_server::{api, collector, config::Config, db, state::AppState};

const SAMPLE_1: &str = include_str!("fixtures/trafikverket_sample_1.json");
const SAMPLE_2: &str = include_str!("fixtures/trafikverket_sample_2_writeup.json");

fn today() -> chrono::NaiveDate {
    trainlookup_server::timeutil::local_date(&Utc::now())
}

fn fixture_dates(s: &str) -> String {
    let date = today();
    s.replace("2027-01-10", "{yesterday}")
        .replace("2027-01-11", &date.to_string())
        .replace("{yesterday}", &(date - chrono::Duration::days(1)).to_string())
}

fn now() -> DateTime<Utc> {
    fixture_dates("2027-01-11T05:00:00Z").parse().unwrap()
}

async fn new_state(config: Config) -> AppState {
    let pool = db::connect("sqlite::memory:").await.unwrap();
    AppState::new(pool, config).await
}

async fn get(state: &AppState, uri: &str) -> (StatusCode, Value) {
    let app = api::router(state.clone());
    let resp = app
        .oneshot(
            Request::builder()
                .uri(fixture_dates(uri))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn ingest(state: &AppState, body: &str) {
    collector::process_body(state, &fixture_dates(body), now())
        .await
        .unwrap();
}

fn find<'a>(deps: &'a Value, nr: &str) -> &'a Value {
    deps.as_array()
        .unwrap()
        .iter()
        .find(|d| d["trainNumber"] == nr)
        .unwrap_or_else(|| panic!("train {nr} missing"))
}

#[tokio::test]
async fn starts_without_key_and_health_says_so() {
    let state = new_state(Config::for_test()).await;
    let (st, h) = get(&state, "/api/health").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(h["status"], "no_api_key");
    assert_eq!(h["apiKeyConfigured"], false);
    assert_eq!(h["collectorEnabled"], false);
    assert!(h["lastSuccessfulFetch"].is_null());
    assert_eq!(h["version"], "0.1.0");
    assert!(h["serverTime"].as_str().unwrap().ends_with('Z'));
    // empty list still valid
    let (st, l) = get(&state, "/api/departures?from=Nkc&to=Nr&date=2027-01-11").await;
    assert_eq!(st, StatusCode::OK);
    assert!(l["updatedAt"].is_null());
    assert_eq!(l["departures"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn ingest_fixture_and_serve_all_endpoints() {
    let state = new_state(Config::for_test()).await;
    ingest(&state, SAMPLE_1).await;

    let (st, l) = get(&state, "/api/departures?from=Nkc&to=Nr&date=2027-01-11").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(l["date"], fixture_dates("2027-01-11"));
    assert_eq!(l["from"], "Nkc");
    assert_eq!(l["to"], "Nr");
    assert_eq!(l["updatedAt"], fixture_dates("2027-01-11T05:00:00Z"));
    let deps = &l["departures"];
    let nrs: Vec<_> = deps
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["trainNumber"].as_str().unwrap())
        .collect();
    assert_eq!(nrs, ["1232", "1234", "1236", "1238"]); // sorted, 9001/9002 ignored

    let d1232 = find(deps, "1232");
    assert_eq!(d1232["level"], "canceled");
    assert_eq!(d1232["canceled"], true);
    assert!(d1232["score"].is_null());

    let d1234 = find(deps, "1234");
    assert_eq!(d1234["scheduled"], fixture_dates("2027-01-11T05:30:00Z"));
    assert_eq!(d1234["estimated"], fixture_dates("2027-01-11T06:00:00Z"));
    assert_eq!(
        d1234["scheduledArrival"],
        fixture_dates("2027-01-11T06:05:00Z")
    );
    assert_eq!(
        d1234["estimatedArrival"],
        fixture_dates("2027-01-11T06:35:00Z")
    );
    assert_eq!(d1234["delayMinutes"], 30);
    assert_eq!(d1234["departed"], false);
    assert_eq!(d1234["score"], 90); // 30 delay + 20 previous + 30 turning + 10 message
    assert_eq!(d1234["level"], "unlikely");
    assert_eq!(d1234["deviations"][0], "Ersättningsbuss");
    let reasons: Vec<&str> = d1234["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    assert!(reasons.contains(&"30 minuter försenat"));
    assert!(reasons.contains(&"Föregående tåg (1232) är inställt"));
    assert!(reasons.contains(&"Vändande tåg 1233 är inställt"));
    assert!(reasons.contains(&"Aktivt störningsmeddelande"));

    let d1236 = find(deps, "1236");
    assert_eq!(d1236["level"], "departed");
    assert_eq!(d1236["departed"], true);
    assert_eq!(d1236["actual"], fixture_dates("2027-01-11T06:31:00Z"));
    assert!(d1236["score"].is_null());

    let d1238 = find(deps, "1238");
    assert_eq!(d1238["level"], "likely");
    assert_eq!(d1238["score"], 10);

    // other direction
    let (_, r) = get(&state, "/api/departures?from=Nr&to=Nkc&date=2027-01-11").await;
    let nrs: Vec<_> = r["departures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["trainNumber"].as_str().unwrap())
        .collect();
    assert_eq!(nrs, ["1233", "1235", "1237"]);

    // detail
    let (st, d) = get(&state, "/api/departures/2027-01-11/1234").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(d["departure"]["trainNumber"], "1234");
    assert_eq!(d["delayHistory"].as_array().unwrap().len(), 1);
    assert_eq!(d["delayHistory"][0]["delayMinutes"], 30);
    assert_eq!(d["previousTrains"][0]["trainNumber"], "1232");
    assert_eq!(d["previousTrains"][0]["canceled"], true);
    assert_eq!(d["turningTrain"]["trainNumber"], "1233");
    assert_eq!(d["turningTrain"]["from"], "Nr");
    assert_eq!(d["turningTrain"]["to"], "Nkc");
    assert_eq!(d["turningTrain"]["canceled"], true);
    assert_eq!(d["history"]["daysWithData"], 0);
    assert_eq!(d["history"]["used"], false);
    assert!(d["history"]["outcomes"].as_array().unwrap().is_empty());
    assert_eq!(d["messages"][0]["id"], "7a1f-nkc");
    assert!(d["messages"][0]["header"].is_null());
    assert_eq!(d["messages"].as_array().unwrap().len(), 1); // one per station merged
    assert!(d["messages"][0]["startTime"].is_string());
    assert!(d["messages"][0]["endTime"].is_null());
    assert_eq!(d["reasons"], d["departure"]["reasons"]);
    assert_eq!(d["updatedAt"], fixture_dates("2027-01-11T05:00:00Z"));

    // health
    let (_, h) = get(&state, "/api/health").await;
    assert_eq!(
        h["lastSuccessfulFetch"],
        fixture_dates("2027-01-11T05:00:00Z")
    );
}

#[tokio::test]
async fn observations_only_on_change_and_writeups_counted() {
    let state = new_state(Config::for_test()).await;
    ingest(&state, SAMPLE_1).await;
    ingest(&state, SAMPLE_1).await; // identical: no new observations
    let (_, d) = get(&state, "/api/departures/2027-01-11/1234").await;
    assert_eq!(d["delayHistory"].as_array().unwrap().len(), 1);

    ingest(&state, SAMPLE_2).await;
    let (_, d) = get(&state, "/api/departures/2027-01-11/1234").await;
    let hist = d["delayHistory"].as_array().unwrap();
    assert_eq!(hist.len(), 2);
    assert_eq!(hist[1]["delayMinutes"], 40);
    assert_eq!(d["departure"]["score"], 100);
    assert!(d["reasons"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r == "Tiden har skrivits upp 2 gånger"));

    // list reflects the stored (recomputed) assessment
    let (_, l) = get(&state, "/api/departures?from=Nkc&to=Nr&date=2027-01-11").await;
    assert_eq!(find(&l["departures"], "1234")["score"], 100);

    // assessments stored only when changed: 1234 changed twice (90 -> 100), others once
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM assessments")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(n, 7 + 1); // seven departures + one change for 1234
}

#[tokio::test]
async fn bad_requests_and_not_found() {
    let state = new_state(Config::for_test()).await;
    for uri in [
        "/api/departures",
        "/api/departures?from=Nkc",
        "/api/departures?from=Nkc&to=Nkc",
        "/api/departures?from=Xx&to=Nr",
        "/api/departures?from=Nkc&to=Nr&date=2027-02-30",
        "/api/departures?from=Nkc&to=Nr&date=garbage",
        "/api/departures?from=Nkc%27%3B--&to=Nr",
        "/api/departures/2027-01-11/12a4",
        "/api/departures/2027-01-11/1234567",
        "/api/departures/bad-date/1234",
    ] {
        let (st, b) = get(&state, uri).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{uri}");
        assert!(b["error"].is_string(), "{uri}");
    }
    let (st, b) = get(&state, "/api/departures/2027-01-11/1234").await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert!(b["error"].is_string());
    // default date works
    let (st, _) = get(&state, "/api/departures?from=Nkc&to=Nr").await;
    assert_eq!(st, StatusCode::OK);
}

#[tokio::test]
async fn failed_attempt_is_degraded_and_scrubbed() {
    let mut config = Config::for_test();
    config.api_key = Some("topsecretkey".into());
    let state = new_state(config).await;
    state
        .record_attempt(now(), Err(state.config.scrub("HTTP 401 topsecretkey")))
        .await;
    let (_, h) = get(&state, "/api/health").await;
    assert_eq!(h["status"], "degraded");
    assert_eq!(h["apiKeyConfigured"], true);
    let e = h["lastError"].as_str().unwrap();
    assert_eq!(e, "api_error");
}

#[tokio::test]
async fn nk_alias_maps_to_nkc() {
    let state = new_state(Config::for_test()).await;
    let (st, l) = get(&state, "/api/departures?from=Nk&to=Nr&date=2027-01-11").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(l["from"], "Nkc");
}

#[tokio::test]
async fn backfilled_outcomes_and_unrelated_station_message() {
    let state = new_state(Config::for_test()).await;
    let sample = SAMPLE_1.replace("Nyköping C", "Sala");
    ingest(&state, &sample).await;
    ingest(&state, &sample.replace("2027-01-11", "2027-01-10")).await;
    for (train, outcome) in [("1232", "canceled"), ("1236", "departed")] {
        let (_, detail) = get(&state, &format!("/api/departures/2027-01-11/{train}")).await;
        assert_eq!(detail["history"]["daysWithData"], 1);
        let entry = &detail["history"]["outcomes"][0];
        assert_eq!(entry["outcome"], outcome);
        assert_eq!(entry["delayMinutes"].is_number(), outcome == "departed");
    }
    let (_, detail) = get(&state, "/api/departures/2027-01-11/1234").await;
    assert_eq!(detail["messages"][0]["relevant"], false);
    assert_eq!(detail["departure"]["score"], 80);
}

#[tokio::test]
async fn recompute_failure_preserves_success() {
    let state = new_state(Config::for_test()).await;
    sqlx::query("DROP TABLE assessments")
        .execute(&state.pool)
        .await
        .unwrap();
    ingest(&state, SAMPLE_1).await;
    assert_eq!(state.status().last_success, Some(now()));
}

#[tokio::test]
async fn yesterday_late_estimate_is_visible_and_recomputed() {
    let state = new_state(Config::for_test()).await;
    let yesterday = (today() - chrono::Duration::days(1)).to_string();
    let body = fixture_dates(&SAMPLE_1.replace("2027-01-11", "2027-01-10"));
    let body = body.replace(
        &format!("{yesterday}T07:00:00.000+01:00"),
        &Utc::now().to_rfc3339(),
    );
    collector::process_body(&state, &body, Utc::now())
        .await
        .unwrap();
    let (_, list) = get(&state, "/api/departures?from=Nkc&to=Nr").await;
    assert_eq!(list["departures"].as_array().unwrap().len(), 1);
    assert_eq!(find(&list["departures"], "1234")["trafficDate"], yesterday);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assessments")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert!(n > 0);
}

#[tokio::test]
async fn turnaround_excludes_through_trains_and_short_connections() {
    let state = new_state(Config::for_test()).await;
    ingest(&state, SAMPLE_1).await;
    let dep = db::queries::get_departure(&state.pool, &today().to_string(), "1234")
        .await
        .unwrap()
        .unwrap();
    for (minutes, continues, expected) in [(5, false, true), (4, false, false), (5, true, false)] {
        sqlx::query(
            "UPDATE departures SET scheduled_arrival=?, continues=? WHERE train_number='1233'",
        )
        .bind(trainlookup_server::timeutil::ts(
            &(dep.sched() - chrono::Duration::minutes(minutes)),
        ))
        .bind(continues)
        .execute(&state.pool)
        .await
        .unwrap();
        let turn =
            db::queries::turning_train(&state.pool, &dep, &fixture_dates("2027-01-11T04:00:00Z"))
                .await
                .unwrap();
        assert_eq!(turn.is_some(), expected);
    }
}
