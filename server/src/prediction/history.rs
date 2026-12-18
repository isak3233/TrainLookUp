//! Selection of comparable departures from the previous days (pure logic).
use super::{HISTORY_TIME_TOLERANCE_MIN, MIN_HISTORY_DAYS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Departed,
    Canceled,
    Unknown,
}

impl Outcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Outcome::Departed => "departed",
            Outcome::Canceled => "canceled",
            Outcome::Unknown => "unknown",
        }
    }
    pub fn from_db(s: Option<&str>) -> Self {
        match s {
            Some("departed") => Outcome::Departed,
            Some("canceled") => Outcome::Canceled,
            _ => Outcome::Unknown,
        }
    }
}

/// A departure on an earlier traffic date, same direction.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub traffic_date: String,
    pub train_number: String,
    /// Scheduled local time of day in minutes since midnight.
    pub time_of_day_min: i64,
    pub outcome: Outcome,
    pub delay_minutes: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HistorySummary {
    pub days_with_data: u32,
    pub canceled_count: u32,
}

impl HistorySummary {
    pub fn used(&self) -> bool {
        self.days_with_data >= MIN_HISTORY_DAYS
    }
}

/// One entry per traffic date, newest first. Allow 30 minutes for the same number. Same train number is preferred.
pub fn select_history(
    train_number: &str,
    time_of_day_min: i64,
    candidates: &[Candidate],
) -> Vec<Candidate> {
    let mut by_date: std::collections::BTreeMap<&str, (i64, &Candidate)> = Default::default();
    for c in candidates {
        let diff = (c.time_of_day_min - time_of_day_min).abs();
        let same = c.train_number == train_number;
        let diff = diff.min(1440 - diff);
        if diff > if same { 30 } else { HISTORY_TIME_TOLERANCE_MIN } {
            continue;
        }
        // lower rank is better: same number first, then closest time
        let rank = if same { -1 } else { diff };
        let e = by_date.entry(c.traffic_date.as_str()).or_insert((rank, c));
        if rank < e.0 {
            *e = (rank, c);
        }
    }
    by_date.values().rev().map(|(_, c)| (*c).clone()).collect()
}

pub fn summarize(entries: &[Candidate]) -> HistorySummary {
    let known: Vec<_> = entries
        .iter()
        .filter(|e| e.outcome != Outcome::Unknown)
        .collect();
    HistorySummary {
        days_with_data: known.len() as u32,
        canceled_count: known
            .iter()
            .filter(|e| e.outcome == Outcome::Canceled)
            .count() as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(date: &str, nr: &str, tod: i64, o: Outcome) -> Candidate {
        Candidate {
            traffic_date: date.into(),
            train_number: nr.into(),
            time_of_day_min: tod,
            outcome: o,
            delay_minutes: None,
        }
    }

    #[test]
    fn matches_time_and_picks_one_per_day() {
        let cands = vec![
            c("2027-01-10", "1234", 390, Outcome::Departed),
            c("2027-01-10", "9999", 391, Outcome::Canceled), // same day, other number: loses
            c("2027-01-09", "5555", 393, Outcome::Canceled), // time within 5 min
            c("2027-01-08", "5555", 420, Outcome::Departed), // too far
            c("2027-01-07", "1234", 420, Outcome::Departed),
            c("2027-01-06", "1234", 600, Outcome::Departed), // same number, other time
        ];
        let h = select_history("1234", 390, &cands);
        let dates: Vec<_> = h.iter().map(|e| e.traffic_date.as_str()).collect();
        assert_eq!(dates, ["2027-01-10", "2027-01-09", "2027-01-07"]);
        assert_eq!(h[0].train_number, "1234");
        let s = summarize(&h);
        assert_eq!(s.days_with_data, 3);
        assert_eq!(s.canceled_count, 1);
        assert!(s.used());
    }

    #[test]
    fn unknown_does_not_count() {
        let h = vec![
            c("2027-01-10", "1", 0, Outcome::Unknown),
            c("2027-01-09", "1", 0, Outcome::Departed),
        ];
        let s = summarize(&h);
        assert_eq!(s.days_with_data, 1);
        assert!(!s.used());
    }
}
