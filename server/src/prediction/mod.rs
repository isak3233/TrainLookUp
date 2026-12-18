//! Scoring model, pure logic without I/O. See docs/PREDIKTION.md.
//! All weights and limits are constants below; they are first guesses to be tuned with real data.
pub mod history;

use chrono::{DateTime, Utc};
pub use history::{HistorySummary, Outcome};

// --- Weights and limits -----------------------------------------------------------------
pub const DELAY_TIER1_MIN: i64 = 10;
pub const DELAY_TIER1_POINTS: i32 = 10;
pub const DELAY_TIER2_MIN: i64 = 20;
pub const DELAY_TIER2_POINTS: i32 = 20;
pub const DELAY_TIER3_MIN: i64 = 30;
pub const DELAY_TIER3_POINTS: i32 = 30;
/// Minimum delay (minutes) that is mentioned in the reasons at all.
pub const REASON_MIN_DELAY: i64 = 5;
/// Points for each write-up after the first, and the cap.
pub const WRITEUP_POINTS_EACH: i32 = 10;
pub const WRITEUP_MAX_POINTS: i32 = 30;
pub const PREVIOUS_CANCELED_POINTS: i32 = 20;
pub const TURNING_CANCELED_POINTS: i32 = 30;
pub const TURNING_DELAYED_MIN: i64 = 20;
pub const TURNING_DELAYED_POINTS: i32 = 15;
/// The turning train must arrive at the origin station at most this long before departure.
pub const TURNING_WINDOW_MINUTES: i64 = 90;
pub const HISTORY_DAYS: i64 = 7;
pub const MIN_HISTORY_DAYS: u32 = 3;
pub const HISTORY_MAX_POINTS: f64 = 30.0;
pub const HISTORY_TIME_TOLERANCE_MIN: i64 = 5;
pub const MESSAGE_POINTS: i32 = 10;
pub const MAX_SCORE: i32 = 100;
pub const LIKELY_MAX: i32 = 29;
pub const UNCERTAIN_MAX: i32 = 59;
// -----------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Likely,
    Uncertain,
    Unlikely,
    Canceled,
    Departed,
}

impl Level {
    pub fn as_str(&self) -> &'static str {
        match self {
            Level::Likely => "likely",
            Level::Uncertain => "uncertain",
            Level::Unlikely => "unlikely",
            Level::Canceled => "canceled",
            Level::Departed => "departed",
        }
    }
    pub fn from_score(score: i32) -> Self {
        if score <= LIKELY_MAX {
            Level::Likely
        } else if score <= UNCERTAIN_MAX {
            Level::Uncertain
        } else {
            Level::Unlikely
        }
    }
}

#[derive(Debug, Clone)]
pub struct PrevTrain {
    pub train_number: String,
    pub canceled: bool,
}

#[derive(Debug, Clone)]
pub struct TurningTrain {
    pub train_number: String,
    pub canceled: bool,
    /// Arrival delay at the turning station.
    pub delay_minutes: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct PredictionInput {
    pub scheduled: DateTime<Utc>,
    pub estimated: Option<DateTime<Utc>>,
    pub actual: Option<DateTime<Utc>>,
    pub canceled: bool,
    /// Number of times the estimate moved later.
    pub writeups: u32,
    pub previous: Option<PrevTrain>,
    pub turning: Option<TurningTrain>,
    pub history: HistorySummary,
    pub active_message: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assessment {
    pub score: Option<i32>,
    pub level: Level,
    pub reasons: Vec<String>,
}

fn minutes(n: i64) -> String {
    if n == 1 {
        "1 minut".to_string()
    } else {
        format!("{n} minuter")
    }
}

/// Counts how many times the estimate moved later. Ignore missing estimates and moves under two minutes.
pub fn count_writeups(scheduled: &DateTime<Utc>, estimates: &[Option<DateTime<Utc>>]) -> u32 {
    let mut prev = *scheduled;
    let mut n = 0;
    for &cur in estimates.iter().flatten() {
        if cur - prev >= chrono::Duration::minutes(2) {
            n += 1;
        }
        prev = cur;
    }
    n
}

fn delay_points(delay: i64) -> i32 {
    if delay >= DELAY_TIER3_MIN {
        DELAY_TIER3_POINTS
    } else if delay >= DELAY_TIER2_MIN {
        DELAY_TIER2_POINTS
    } else if delay >= DELAY_TIER1_MIN {
        DELAY_TIER1_POINTS
    } else {
        0
    }
}

pub fn assess(i: &PredictionInput) -> Assessment {
    if i.canceled {
        return Assessment {
            score: None,
            level: Level::Canceled,
            reasons: vec!["Inställt".into()],
        };
    }
    if let Some(actual) = i.actual {
        let d = (actual - i.scheduled).num_minutes();
        let reason = if d >= REASON_MIN_DELAY {
            format!("Avgick {} försenat", minutes(d))
        } else {
            "Har avgått".to_string()
        };
        return Assessment {
            score: None,
            level: Level::Departed,
            reasons: vec![reason],
        };
    }

    let mut score = 0;
    let mut reasons = Vec::new();

    let delay = i
        .estimated
        .map(|e| (e - i.scheduled).num_minutes())
        .unwrap_or(0)
        .max(0);
    score += delay_points(delay);
    if delay >= REASON_MIN_DELAY {
        reasons.push(format!("{} försenat", minutes(delay)));
    }

    if i.writeups >= 2 {
        let extra = ((i.writeups - 1) as i32 * WRITEUP_POINTS_EACH).min(WRITEUP_MAX_POINTS);
        score += extra;
        reasons.push(format!("Tiden har skrivits upp {} gånger", i.writeups));
    }

    if let Some(p) = &i.previous {
        if p.canceled {
            score += PREVIOUS_CANCELED_POINTS;
            reasons.push(format!("Föregående tåg ({}) är inställt", p.train_number));
        }
    }

    if let Some(t) = &i.turning {
        if t.canceled {
            score += TURNING_CANCELED_POINTS;
            reasons.push(format!("Vändande tåg {} är inställt", t.train_number));
        } else if let Some(d) = t.delay_minutes.filter(|d| *d >= TURNING_DELAYED_MIN) {
            score += TURNING_DELAYED_POINTS;
            reasons.push(format!(
                "Vändande tåg {} är {} försenat",
                t.train_number,
                minutes(d)
            ));
        }
    }

    let h = &i.history;
    if h.used() {
        let frac = h.canceled_count as f64 / h.days_with_data as f64;
        score += (frac * HISTORY_MAX_POINTS).round() as i32;
        reasons.push(format!(
            "{} av {} senaste dagarna inställt",
            h.canceled_count, h.days_with_data
        ));
    } else {
        let d = h.days_with_data;
        let unit = if d == 1 { "dag" } else { "dagar" };
        reasons.push(format!("För lite historik ({d} {unit})"));
    }

    if i.active_message {
        score += MESSAGE_POINTS;
        reasons.push("Aktivt störningsmeddelande".into());
    }

    let score = score.min(MAX_SCORE);
    let level = Level::from_score(score);
    if score == 0 && level == Level::Likely {
        reasons.insert(0, "Inga tecken på problem".into());
    }
    Assessment {
        score: Some(score),
        level,
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn t0() -> DateTime<Utc> {
        "2027-01-11T06:30:00Z".parse().unwrap()
    }

    fn base() -> PredictionInput {
        PredictionInput {
            scheduled: t0(),
            estimated: None,
            actual: None,
            canceled: false,
            writeups: 0,
            previous: None,
            turning: None,
            history: HistorySummary {
                days_with_data: 5,
                canceled_count: 0,
            },
            active_message: false,
        }
    }

    fn late(mut i: PredictionInput, m: i64) -> PredictionInput {
        i.estimated = Some(t0() + Duration::minutes(m));
        i
    }

    fn score(i: &PredictionInput) -> i32 {
        assess(i).score.unwrap()
    }

    #[test]
    fn documented_example_gives_80_unlikely() {
        let mut i = late(base(), 30);
        i.writeups = 3;
        i.turning = Some(TurningTrain {
            train_number: "1233".into(),
            canceled: true,
            delay_minutes: None,
        });
        let a = assess(&i);
        assert_eq!(a.score, Some(80));
        assert_eq!(a.level, Level::Unlikely);
        assert!(a.reasons.contains(&"30 minuter försenat".to_string()));
        assert!(a
            .reasons
            .contains(&"Tiden har skrivits upp 3 gånger".to_string()));
        assert!(a
            .reasons
            .contains(&"Vändande tåg 1233 är inställt".to_string()));
    }

    #[test]
    fn canceled_wins_over_everything() {
        let mut i = base();
        i.canceled = true;
        i.actual = Some(t0());
        let a = assess(&i);
        assert_eq!(a.level, Level::Canceled);
        assert_eq!(a.score, None);
    }

    #[test]
    fn departed_when_actual() {
        let mut i = base();
        i.actual = Some(t0() + Duration::minutes(12));
        let a = assess(&i);
        assert_eq!(a.level, Level::Departed);
        assert_eq!(a.score, None);
        assert_eq!(a.reasons, vec!["Avgick 12 minuter försenat"]);
    }

    #[test]
    fn delay_tiers() {
        assert_eq!(score(&base()), 0);
        assert_eq!(score(&late(base(), 9)), 0);
        assert_eq!(score(&late(base(), 10)), 10);
        assert_eq!(score(&late(base(), 19)), 10);
        assert_eq!(score(&late(base(), 20)), 20);
        assert_eq!(score(&late(base(), 29)), 20);
        assert_eq!(score(&late(base(), 30)), 30);
        assert_eq!(score(&late(base(), 90)), 30);
        assert_eq!(score(&late(base(), -3)), 0);
    }

    #[test]
    fn writeups_after_first_capped() {
        for (n, pts) in [(0, 0), (1, 0), (2, 10), (3, 20), (4, 30), (9, 30)] {
            let mut i = base();
            i.writeups = n;
            assert_eq!(score(&i), pts, "n={n}");
        }
    }

    #[test]
    fn previous_canceled() {
        let mut i = base();
        i.previous = Some(PrevTrain {
            train_number: "1232".into(),
            canceled: true,
        });
        let a = assess(&i);
        assert_eq!(a.score, Some(20));
        assert!(a
            .reasons
            .contains(&"Föregående tåg (1232) är inställt".to_string()));
        i.previous.as_mut().unwrap().canceled = false;
        assert_eq!(score(&i), 0);
    }

    #[test]
    fn turning_delayed_threshold() {
        let mk = |d| TurningTrain {
            train_number: "1233".into(),
            canceled: false,
            delay_minutes: d,
        };
        let mut i = base();
        i.turning = Some(mk(Some(19)));
        assert_eq!(score(&i), 0);
        i.turning = Some(mk(Some(25)));
        let a = assess(&i);
        assert_eq!(a.score, Some(15));
        assert!(a
            .reasons
            .contains(&"Vändande tåg 1233 är 25 minuter försenat".to_string()));
        i.turning = Some(mk(None));
        assert_eq!(score(&i), 0);
    }

    #[test]
    fn zero_score_prepends_reassurance_to_history() {
        let mut i = base();
        i.history.days_with_data = 3;
        let a = assess(&i);
        assert_eq!(a.score, Some(0));
        assert_eq!(a.level, Level::Likely);
        assert_eq!(
            a.reasons,
            ["Inga tecken på problem", "0 av 3 senaste dagarna inställt"]
        );
    }

    #[test]
    fn history_signal() {
        let mut i = base();
        i.history = HistorySummary {
            days_with_data: 5,
            canceled_count: 1,
        };
        let a = assess(&i);
        assert_eq!(a.score, Some(6));
        assert_eq!(a.reasons, ["1 av 5 senaste dagarna inställt"]);

        i.history = HistorySummary {
            days_with_data: 2,
            canceled_count: 2,
        };
        let a = assess(&i);
        assert_eq!(a.score, Some(0));
        assert!(a
            .reasons
            .contains(&"För lite historik (2 dagar)".to_string()));

        i.history = HistorySummary {
            days_with_data: 7,
            canceled_count: 7,
        };
        assert_eq!(score(&i), 30);
    }

    #[test]
    fn message_adds_ten() {
        let mut i = base();
        i.active_message = true;
        let a = assess(&i);
        assert_eq!(a.score, Some(10));
        assert!(a
            .reasons
            .contains(&"Aktivt störningsmeddelande".to_string()));
    }

    #[test]
    fn capped_at_100_and_levels() {
        let mut i = late(base(), 40);
        i.writeups = 5;
        i.previous = Some(PrevTrain {
            train_number: "1".into(),
            canceled: true,
        });
        i.turning = Some(TurningTrain {
            train_number: "2".into(),
            canceled: true,
            delay_minutes: None,
        });
        i.active_message = true;
        i.history = HistorySummary {
            days_with_data: 4,
            canceled_count: 4,
        };
        let a = assess(&i);
        assert_eq!(a.score, Some(100));
        assert_eq!(a.level, Level::Unlikely);

        assert_eq!(Level::from_score(0), Level::Likely);
        assert_eq!(Level::from_score(29), Level::Likely);
        assert_eq!(Level::from_score(30), Level::Uncertain);
        assert_eq!(Level::from_score(59), Level::Uncertain);
        assert_eq!(Level::from_score(60), Level::Unlikely);
        assert_eq!(Level::from_score(100), Level::Unlikely);
    }

    #[test]
    fn writeup_counting() {
        let s = t0();
        let m = |n: i64| Some(s + Duration::minutes(n));
        assert_eq!(count_writeups(&s, &[m(10), None, m(10), m(11), m(13)]), 2);
        assert_eq!(count_writeups(&s, &[]), 0);
        assert_eq!(count_writeups(&s, &[m(10)]), 1);
        assert_eq!(count_writeups(&s, &[m(10), m(10), m(20), m(30)]), 3);
        assert_eq!(count_writeups(&s, &[m(20), m(10), m(15)]), 2);
        assert_eq!(count_writeups(&s, &[None, m(5)]), 1);
    }
}
