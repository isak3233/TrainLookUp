# Servern (Rust)

Servern gör allt tungt: hämtar från Trafikverket, lagrar historik, räknar ut prognosen och delar ut resultatet via ett publikt API.

## Crates

| Område | Crate |
|---|---|
| Asynkron körning | `tokio` |
| Webbserver | `axum` |
| Anrop till Trafikverket | `reqwest` |
| JSON | `serde`, `serde_json` |
| Databas | `sqlx` med SQLite |
| Tid och tidszon | `chrono`, `chrono-tz` |
| Rate limiting | `tower_governor` |
| CORS | `tower-http` |
| Loggning | `tracing`, `tracing-subscriber` |

## Struktur

```
server/
├── src/
│   ├── main.rs        # startar insamlaren och webbservern
│   ├── collector/     # frågor till Trafikverket och tolkning av svar
│   ├── db/            # schema, migrationer och frågor
│   ├── prediction/    # poängmodellen, ren logik utan I/O
│   └── api/           # HTTP-endpoints
├── migrations/
├── Cargo.toml
└── Dockerfile
```

## Insamling

Körs som en egen `tokio`-task, en gång per minut:

1. Hämta avgångar och ankomster för `Nk` och `Nr` (se [DATAKALLA.md](DATAKALLA.md)).
2. Hämta aktiva `TrainMessage`.
3. Uppdatera tågen i databasen.
4. Spara en ny observation **bara om** något har ändrats.
5. Räkna om prognosen för kommande avgångar.

Ett misslyckat anrop loggas och insamlingen fortsätter nästa minut. Tidpunkten för senaste lyckade hämtning sparas.

## Databas

| Tabell | Innehåll |
|---|---|
| `departures` | trafikdygn, tågnummer, riktning, ordinarie tid, senaste status, slututfall |
| `observations` | avgång, observationstid, beräknad tid, faktisk tid, inställd, avvikelsetext |
| `assessments` | avgång, poäng, nivå, förklaring, tidpunkt (ny rad när bedömningen ändras) |
| `train_messages` | störningsmeddelanden med giltighetstid |

`departures` är unik på trafikdygn och tågnummer. Tider lagras i UTC. "Idag" och datum i API:et tolkas i `Europe/Stockholm`.

## API

Publikt, utan inloggning, endast `GET`, JSON och öppen CORS.

| Endpoint | Svar |
|---|---|
| `/api/departures?from=Nk&to=Nr&date=YYYY-MM-DD` | Avgångar i en riktning. `date` är valfritt, standard är idag. |
| `/api/departures/{trafikdygn}/{tagnummer}` | Detaljer: förseningshistorik, tågen före, historik och förklaring |
| `/api/health` | Serverns status och senaste lyckade insamling |

Exempel med påhittade värden:

```json
{
  "updatedAt": "2027-01-11T06:12:00Z",
  "departures": [
    {
      "trafficDate": "2027-01-11",
      "trainNumber": "1234",
      "from": "Nk",
      "to": "Nr",
      "scheduled": "2027-01-11T06:30:00Z",
      "estimated": "2027-01-11T07:00:00Z",
      "delayMinutes": 30,
      "canceled": false,
      "departed": false,
      "score": 80,
      "level": "unlikely",
      "reasons": [
        "30 minuter försenat",
        "Tiden har skrivits upp tre gånger",
        "Vändande tåg är inställt"
      ]
    }
  ]
}
```

`level` är `likely`, `uncertain`, `unlikely` eller `canceled`. Har tåget avgått visas det med `departed: true` utan poäng.

## Skydd

API:et är öppet för alla, så:

- Anrop till API:et leder **aldrig** till anrop till Trafikverket. Allt svaras ur databasen.
- Rate limit per IP-adress. Servern står bakom Caddy och måste därför läsa klientens adress ur `X-Forwarded-For`, annars delar alla samma gräns. Det är säkert bara om serverns port inte exponeras direkt.
- Ogiltiga parametrar ger `400`. Frågor mot databasen görs alltid med bundna parametrar.
- API-nyckeln loggas aldrig och returneras aldrig.
