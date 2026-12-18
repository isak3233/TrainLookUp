//! Tolerant parsing of Trafikverket's JSON response into plain structs.
use anyhow::{anyhow, Result};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::Value;

use crate::timeutil::{local_date, parse_api_time};

#[derive(Deserialize, Default)]
struct ApiResponse {
    #[serde(rename = "RESPONSE")]
    response: ResponseBody,
}
#[derive(Deserialize, Default)]
struct ResponseBody {
    #[serde(rename = "RESULT")]
    result: Vec<ResultItem>,
}
#[derive(Deserialize, Default)]
struct ResultItem {
    #[serde(rename = "TrainAnnouncement")]
    announcements: Option<Vec<RawAnnouncement>>,
    #[serde(rename = "TrainStationMessage")]
    messages: Option<Vec<RawMessage>>,
    #[serde(rename = "ERROR")]
    error: Option<Value>,
}
#[derive(Deserialize, Default)]
struct RawDeviation {
    #[serde(rename = "Description")]
    description: Option<String>,
}
#[derive(Deserialize, Default)]
struct RawAnnouncement {
    #[serde(rename = "Deleted")]
    deleted: Option<bool>,
    #[serde(rename = "AdvertisedTrainIdent")]
    ident: Option<String>,
    #[serde(rename = "ActivityType")]
    activity: Option<String>,
    #[serde(rename = "LocationSignature")]
    location: Option<String>,
    #[serde(rename = "AdvertisedTimeAtLocation")]
    advertised: Option<String>,
    #[serde(rename = "EstimatedTimeAtLocation")]
    estimated: Option<String>,
    #[serde(rename = "TimeAtLocation")]
    actual: Option<String>,
    #[serde(rename = "Canceled")]
    canceled: Option<bool>,
    #[serde(rename = "Deviation")]
    deviation: Option<Vec<RawDeviation>>,
    #[serde(rename = "ScheduledDepartureDateTime")]
    scheduled_departure: Option<String>,
}
#[derive(Deserialize, Default)]
struct RawMessage {
    #[serde(rename = "Id")]
    id: Option<Value>,
    #[serde(rename = "FreeText")]
    text: Option<String>,
    #[serde(rename = "StartDateTime")]
    start: Option<String>,
    #[serde(rename = "EndDateTime")]
    end: Option<String>,
    #[serde(rename = "LocationCode")]
    location: Option<Value>,
    #[serde(rename = "Deleted")]
    deleted: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Departure,
    Arrival,
}

#[derive(Debug, Clone)]
pub struct Announcement {
    pub ident: String,
    pub location: String,
    pub activity: Activity,
    pub advertised: DateTime<Utc>,
    pub estimated: Option<DateTime<Utc>>,
    pub actual: Option<DateTime<Utc>>,
    pub canceled: bool,
    pub deviations: Vec<String>,
    /// Local (Europe/Stockholm) date of the train's scheduled departure.
    pub traffic_date: NaiveDate,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: String,
    pub header: Option<String>,
    pub text: String,
    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,
    /// Station signatures mentioned.
    pub affected: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Parsed {
    pub announcements: Vec<Announcement>,
    /// None when the response had no TrainMessage block at all.
    pub messages: Option<Vec<Message>>,
}

fn collect_strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| collect_strings(x, out)),
        Value::Object(o) => o.values().for_each(|x| collect_strings(x, out)),
        _ => {}
    }
}

fn normalize(r: RawAnnouncement) -> Option<Announcement> {
    if r.deleted == Some(true) {
        return None;
    }
    let activity = match r.activity.as_deref()? {
        "Avgang" => Activity::Departure,
        "Ankomst" => Activity::Arrival,
        _ => return None,
    };
    let advertised = parse_api_time(r.advertised.as_deref()?)?;
    let sched_dep = r
        .scheduled_departure
        .as_deref()
        .and_then(parse_api_time)
        .unwrap_or(advertised);
    Some(Announcement {
        ident: r.ident?.trim().to_string(),
        location: r.location?,
        activity,
        advertised,
        estimated: r.estimated.as_deref().and_then(parse_api_time),
        actual: r.actual.as_deref().and_then(parse_api_time),
        canceled: r.canceled.unwrap_or(false),
        deviations: r
            .deviation
            .unwrap_or_default()
            .into_iter()
            .filter_map(|d| d.description)
            .filter(|d| !d.is_empty())
            .collect(),
        traffic_date: local_date(&sched_dep),
    })
}

fn normalize_message(r: RawMessage) -> Option<Message> {
    let id = match r.id? {
        Value::String(s) => s,
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    if r.deleted.unwrap_or(false) {
        return None;
    }
    let mut affected = Vec::new();
    if let Some(a) = &r.location {
        collect_strings(a, &mut affected);
    }
    Some(Message {
        id,
        header: None,
        text: r.text.unwrap_or_default().trim().to_string(),
        start: r.start.as_deref().and_then(parse_api_time),
        end: r.end.as_deref().and_then(parse_api_time),
        affected,
    })
}

/// The same text is published once per station; merge those into one message.
fn merge_duplicates(msgs: Vec<Message>) -> Vec<Message> {
    let mut out: Vec<Message> = Vec::new();
    for m in msgs {
        match out
            .iter_mut()
            .find(|o| o.text == m.text && o.start == m.start && o.end == m.end)
        {
            Some(o) => {
                for a in m.affected {
                    if !o.affected.contains(&a) {
                        o.affected.push(a);
                    }
                }
            }
            None => out.push(m),
        }
    }
    out
}

pub fn parse_response(body: &str) -> Result<Parsed> {
    let resp: ApiResponse =
        serde_json::from_str(body).map_err(|e| anyhow!(e).context("Kunde inte tolka svaret"))?;
    let items = resp.response.result;
    let mut parsed = Parsed::default();
    for item in items {
        if let Some(e) = item.error {
            return Err(anyhow!("Trafikverket svarade med fel: {e}"));
        }
        if let Some(a) = item.announcements {
            parsed
                .announcements
                .extend(a.into_iter().filter_map(normalize));
        }
        if let Some(m) = item.messages {
            parsed
                .messages
                .get_or_insert_with(Vec::new)
                .extend(m.into_iter().filter_map(normalize_message));
        }
    }
    if let Some(msgs) = parsed.messages.take() {
        parsed.messages = Some(merge_duplicates(msgs));
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeutil::ts;

    #[test]
    fn parses_tolerantly() {
        let body = r#"{"RESPONSE":{"RESULT":[{"TrainAnnouncement":[
          {"AdvertisedTrainIdent":"1234","ActivityType":"Avgang","LocationSignature":"Nkc",
           "AdvertisedTimeAtLocation":"2027-01-11T07:30:00.000+01:00",
           "EstimatedTimeAtLocation":"2027-01-11T08:00:00.000+01:00",
           "ScheduledDepartureDateTime":"2027-01-11T07:30:00.000+01:00",
           "Deviation":[{"Code":"X","Description":"Ersättningsbuss"}],"Unknown":{"a":1}},
          {"ActivityType":"Avgang"},
          {"Deleted":true,"AdvertisedTrainIdent":"2","ActivityType":"Avgang","LocationSignature":"Nkc","AdvertisedTimeAtLocation":"2027-01-11T07:30:00Z"},
          {"AdvertisedTrainIdent":"1","ActivityType":"Genomfart","LocationSignature":"Nkc","AdvertisedTimeAtLocation":"2027-01-11T07:30:00.000+01:00"}
        ]},{"TrainStationMessage":[{"Id":"abc","FreeText":"H","LocationCode":"Nkc"},
            {"Id":"abd","FreeText":"H","LocationCode":"Nr"},
            {"Id":12,"FreeText":"T","LocationCode":"Nr"},
            {"Id":13,"FreeText":"gone","LocationCode":"Nr","Deleted":true}]}]}}"#;
        let p = parse_response(body).unwrap();
        assert_eq!(p.announcements.len(), 1);
        let a = &p.announcements[0];
        assert_eq!(ts(&a.advertised), "2027-01-11T06:30:00Z");
        assert_eq!(ts(&a.estimated.unwrap()), "2027-01-11T07:00:00Z");
        assert_eq!(a.deviations, vec!["Ersättningsbuss"]);
        assert!(!a.canceled);
        assert_eq!(a.traffic_date.to_string(), "2027-01-11");
        let m = p.messages.unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].affected, vec!["Nkc", "Nr"]);
        assert_eq!(m[0].text, "H");
        assert_eq!(m[1].id, "12");
        assert_eq!(m[1].affected, vec!["Nr"]);
    }

    #[test]
    fn error_and_garbage() {
        assert!(parse_response("not json").is_err());
        assert!(
            parse_response(r#"{"RESPONSE":{"RESULT":[{"ERROR":{"MESSAGE":"bad"}}]}}"#).is_err()
        );
        assert!(parse_response("{}").is_err());
        let p = parse_response(r#"{"RESPONSE":{"RESULT":[{"TrainAnnouncement":[]}]}}"#).unwrap();
        assert!(p.messages.is_none());
    }
}
