//! Pairs departure and arrival announcements into Nk<->Nr departures (pure logic).
use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};

use super::parse::{Activity, Announcement};
use crate::{NK, NR};

#[derive(Debug, Clone, PartialEq)]
pub struct PairedDeparture {
    pub traffic_date: NaiveDate,
    pub train_number: String,
    pub from: String,
    pub to: String,
    pub scheduled: DateTime<Utc>,
    pub estimated: Option<DateTime<Utc>>,
    pub actual: Option<DateTime<Utc>>,
    pub scheduled_arrival: DateTime<Utc>,
    pub estimated_arrival: Option<DateTime<Utc>>,
    pub actual_arrival: Option<DateTime<Utc>>,
    pub continues: bool,
    pub canceled: bool,
    pub deviations: Vec<String>,
}

pub fn pair(anns: &[Announcement]) -> Vec<PairedDeparture> {
    let mut groups: BTreeMap<(NaiveDate, &str), Vec<&Announcement>> = BTreeMap::new();
    for a in anns {
        if a.location == NK || a.location == NR {
            groups
                .entry((a.traffic_date, a.ident.as_str()))
                .or_default()
                .push(a);
        }
    }
    let mut out = Vec::new();
    for ((date, ident), group) in groups {
        'dirs: for (origin, dest) in [(NK, NR), (NR, NK)] {
            for dep in group
                .iter()
                .filter(|a| a.activity == Activity::Departure && a.location == origin)
            {
                if let Some(arr) = group.iter().find(|a| {
                    a.activity == Activity::Arrival
                        && a.location == dest
                        && a.advertised > dep.advertised
                }) {
                    let mut deviations = dep.deviations.clone();
                    for d in &arr.deviations {
                        if !deviations.contains(d) {
                            deviations.push(d.clone());
                        }
                    }
                    out.push(PairedDeparture {
                        traffic_date: date,
                        train_number: ident.to_string(),
                        from: origin.to_string(),
                        to: dest.to_string(),
                        scheduled: dep.advertised,
                        estimated: dep.estimated,
                        actual: dep.actual,
                        scheduled_arrival: arr.advertised,
                        estimated_arrival: arr.estimated,
                        actual_arrival: arr.actual,
                        continues: group
                            .iter()
                            .any(|a| a.activity == Activity::Departure && a.location == dest),
                        canceled: dep.canceled || arr.canceled,
                        deviations,
                    });
                    break 'dirs;
                }
            }
        }
    }
    out.sort_by_key(|d| (d.scheduled, d.train_number.clone()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeutil::parse_ts;

    fn ann(ident: &str, loc: &str, act: Activity, time: &str) -> Announcement {
        let t = parse_ts(time).unwrap();
        Announcement {
            ident: ident.into(),
            location: loc.into(),
            activity: act,
            advertised: t,
            estimated: None,
            actual: None,
            canceled: false,
            deviations: vec![],
            traffic_date: "2027-01-11".parse().unwrap(),
        }
    }

    #[test]
    fn pairs_both_directions_and_ignores_others() {
        let anns = vec![
            ann("1", "Nkc", Activity::Departure, "2027-01-11T06:00:00Z"),
            ann("1", "Nr", Activity::Arrival, "2027-01-11T06:40:00Z"),
            ann("2", "Nr", Activity::Departure, "2027-01-11T07:00:00Z"),
            ann("2", "Nkc", Activity::Arrival, "2027-01-11T07:40:00Z"),
            ann("2", "Nkc", Activity::Departure, "2027-01-11T07:42:00Z"),
            // only departs Nk, never reaches Nr in data
            ann("3", "Nkc", Activity::Departure, "2027-01-11T08:00:00Z"),
            // arrives Nr before it departs Nk: not Nk->Nr
            ann("4", "Nkc", Activity::Departure, "2027-01-11T09:00:00Z"),
            ann("4", "Nr", Activity::Arrival, "2027-01-11T08:00:00Z"),
            // other station
            ann("5", "Cst", Activity::Departure, "2027-01-11T09:00:00Z"),
        ];
        let p = pair(&anns);
        assert_eq!(p.len(), 2);
        assert_eq!((p[0].from.as_str(), p[0].to.as_str()), ("Nkc", "Nr"));
        assert!(!p[0].continues && p[1].continues);
        assert_eq!(p[0].train_number, "1");
        assert_eq!((p[1].from.as_str(), p[1].to.as_str()), ("Nr", "Nkc"));
        assert_eq!(
            p[1].scheduled_arrival,
            parse_ts("2027-01-11T07:40:00Z").unwrap()
        );
    }

    #[test]
    fn same_ident_on_different_dates_is_separate_and_cancel_propagates() {
        let mut a1 = ann("1", "Nkc", Activity::Departure, "2027-01-11T06:00:00Z");
        let mut a2 = ann("1", "Nr", Activity::Arrival, "2027-01-11T06:40:00Z");
        a2.canceled = true;
        a2.deviations = vec!["Inställd".into()];
        let mut b1 = a1.clone();
        let mut b2 = a2.clone();
        b1.traffic_date = "2027-01-12".parse().unwrap();
        b2.traffic_date = "2027-01-12".parse().unwrap();
        a1.deviations = vec!["Buss".into()];
        let p = pair(&[a1, a2, b1, b2]);
        assert_eq!(p.len(), 2);
        assert!(p[0].canceled);
        assert_eq!(p[0].deviations, vec!["Buss", "Inställd"]);
    }
}
