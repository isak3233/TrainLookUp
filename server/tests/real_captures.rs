use trainlookup_server::{
    collector::{ingest, pairing, parse::parse_response},
    db,
};

#[tokio::test]
async fn real_departures() -> anyhow::Result<()> {
    let parsed = parse_response(include_str!(
        "fixtures/trafikverket_real_trainannouncement_2026-12-18.json"
    ))?;
    let paired = pairing::pair(&parsed.announcements);
    let pool = db::connect("sqlite::memory:").await?;
    ingest::ingest_departures(&pool, &paired, "2026-12-18T12:00:00Z".parse()?).await?;
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "SELECT traffic_date, from_sig, to_sig, scheduled, scheduled_arrival FROM departures",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(rows.len(), paired.len());
    for (_, _, _, dep, arr) in &rows {
        chrono::DateTime::parse_from_rfc3339(dep)?;
        chrono::DateTime::parse_from_rfc3339(arr)?;
    }
    // The capture ends partway through December 19.
    for day in 15..=18 {
        let date = format!("2026-12-{day}");
        for (from, to) in [("Nkc", "Nr"), ("Nr", "Nkc")] {
            let count = rows
                .iter()
                .filter(|(d, f, t, ..)| d == &date && f == from && t == to)
                .count();
            assert_eq!(count, 18, "{date} {from}->{to}");
        }
    }
    Ok(())
}

#[test]
fn station_messages_alongside_operative_events() {
    let parsed = parse_response(include_str!(
        "fixtures/trafikverket_real_messages_2026-12-18.json"
    ))
    .unwrap();
    let messages = parsed.messages.unwrap();
    assert_eq!(messages.len(), 15); // 19 station entries after merging duplicates.
    for code in ["Nkc", "Nr"] {
        assert!(messages.iter().any(|m| m.affected.iter().any(|s| s == code)
            && !m.text.is_empty()
            && m.start.is_some()));
    }
}
