use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use chrono_tz::Europe::Stockholm;

/// Format used everywhere in DB and API: UTC, whole seconds, trailing Z.
pub fn ts(d: &DateTime<Utc>) -> String {
    d.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn parse_ts(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

/// Parses a time from Trafikverket: RFC 3339 with offset, or a naive local (Stockholm) time.
pub fn parse_api_time(s: &str) -> Option<DateTime<Utc>> {
    if let Some(d) = parse_ts(s) {
        return Some(d);
    }
    let naive = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f").ok()?;
    Stockholm
        .from_local_datetime(&naive)
        .earliest()
        .map(|d| d.with_timezone(&Utc))
}

/// The calendar date in Europe/Stockholm.
pub fn local_date(d: &DateTime<Utc>) -> NaiveDate {
    d.with_timezone(&Stockholm).date_naive()
}

/// Minutes since local midnight in Europe/Stockholm.
pub fn local_minutes_of_day(d: &DateTime<Utc>) -> i64 {
    let l = d.with_timezone(&Stockholm);
    (l.hour() * 60 + l.minute()) as i64
}

/// Whole minutes from a to b (b - a).
pub fn minutes_between(a: &DateTime<Utc>, b: &DateTime<Utc>) -> i64 {
    (*b - *a).num_minutes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_offsets_to_utc() {
        let d = parse_api_time("2027-01-11T07:30:00.000+01:00").unwrap();
        assert_eq!(ts(&d), "2027-01-11T06:30:00Z");
    }

    #[test]
    fn parses_naive_as_stockholm() {
        let d = parse_api_time("2027-07-11T07:30:00").unwrap();
        assert_eq!(ts(&d), "2027-07-11T05:30:00Z");
    }

    #[test]
    fn local_date_crosses_midnight() {
        let d = parse_ts("2027-01-10T23:30:00Z").unwrap();
        assert_eq!(local_date(&d).to_string(), "2027-01-11");
        assert_eq!(local_minutes_of_day(&d), 30);
    }
}
