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
| `.env` | `dotenvy` |

## Struktur

```
server/
├── src/
│   ├── main.rs        # läser konfiguration, startar insamlaren och webbservern
│   ├── lib.rs         # modulerna och stationssignaturerna (NK = "Nkc", NR = "Nr")
│   ├── config.rs      # miljövariabler
│   ├── state.rs       # delad status för insamlingen, health-status
│   ├── timeutil.rs    # tidsstämplar (UTC) och lokal tid (Europe/Stockholm)
│   ├── assess.rs      # sätter ihop underlag ur databasen och anropar poängmodellen
│   ├── collector/     # mod (loop och felkategorier), query (XML), parse, pairing, ingest
│   ├── db/            # mod (anslutning och migrationer), models, queries
│   ├── prediction/    # mod (poängmodellen) och history, ren logik utan I/O
│   └── api/           # mod: HTTP-endpoints, CORS och rate limit
├── migrations/        # 0001_init.sql, 0002_continues.sql
├── tests/             # api_integration, real_captures och fixtures/
└── Cargo.toml
```

Ingen Dockerfile. Servern byggs och startas med `../run.sh`, se [DRIFT.md](DRIFT.md).

## Konfiguration

Miljövariabler, normalt från `.env` (mall: `.env.example`):

| Variabel | Standard | Betydelse |
|---|---|---|
| `TRAFIKVERKET_API_KEY` | (tom) | Utan nyckel startar servern men samlar inte in |
| `DATABASE_URL` | `sqlite://data/trainlookup.db` | Skapas om den saknas |
| `BIND_ADDR` | `127.0.0.1:8090` | Lyssningsadress |
| `OPERATOR` | `Mälartåg` | Filter på `ProductInformation.Description` |
| `FETCH_INTERVAL_SECS` | `60` | Sekunder mellan hämtningar |
| `TRUST_FORWARDED_FOR` | `true` | Läs klientadress ur `X-Forwarded-For` |
| `TRAFIKVERKET_URL` | `https://api.trafikinfo.trafikverket.se/v2/data.json` | Sällan aktuellt att ändra |

## Insamling

Körs som en egen `tokio`-task, en gång per `FETCH_INTERVAL_SECS`:

1. Skicka en fråga med tågannonser (avgångar och ankomster för `Nkc` och `Nr`) och `TrainStationMessage` (se [DATAKALLA.md](DATAKALLA.md)). Vid första start med tom databas hämtas ca 4 dygn bakåt.
2. Para ihop avgång och ankomst till en avgång `Nkc`↔`Nr`.
3. Uppdatera tågen i databasen.
4. Spara en ny observation **bara om** något har ändrats.
5. Räkna om bedömningarna för gårdagens, dagens och morgondagens avgångar.

Ett misslyckat anrop loggas och insamlingen fortsätter nästa gång. Tidpunkter för senaste försök och senaste lyckade hämtning sparas (och återställs vid omstart). API-nyckeln tas bort ur alla loggade fel.

## Databas

| Tabell | Innehåll |
|---|---|
| `departures` | trafikdygn, tågnummer, `from_sig`/`to_sig`, ordinarie och beräknad tid, faktisk tid, ankomsttider, inställd, avvikelser, `continues` (genomgående), utfall |
| `observations` | avgång, observationstid, beräknad tid, faktisk tid, inställd, avvikelse |
| `assessments` | avgång, tidpunkt, poäng, nivå, förklaring (ny rad när poäng eller nivå ändras) |
| `train_messages` | stationsmeddelanden med giltighetstid och berörda stationer |
| `collector_state` | senaste försök, senaste lyckade hämtning, senaste fel |

`departures` är unik på trafikdygn och tågnummer. Tider lagras i UTC. "Idag" och datum i API:et tolkas i `Europe/Stockholm`.

## API

Publikt, utan inloggning, endast `GET`, JSON och öppen CORS (alla ursprung). Tider är UTC, ISO 8601 med `Z`.

| Endpoint | Svar |
|---|---|
| `/api/departures?from=Nkc&to=Nr&date=YYYY-MM-DD` | Avgångar i en riktning. `date` är valfritt, standard är idag. |
| `/api/departures/{trafikdygn}/{tagnummer}` | Detaljer: förseningshistorik, tåg före, vändande tåg, historik, meddelanden och förklaring |
| `/api/health` | Serverns status och senaste lyckade insamling |

`from` och `to` ska vara `Nkc` eller `Nr` och olika (`Nk` accepteras som alias för `Nkc`). `date` måste ligga mellan 7 dygn bakåt och 1 dygn framåt. Tågnummer är 1–6 siffror.

Fel ges som `{"error": "..."}`: `400` för ogiltiga parametrar eller datum utanför intervallet, `404` om avgången inte finns, `429` vid för många anrop, `500` ("Internt fel") i övrigt.

### Lista

Exempel med påhittade värden:

```json
{
  "updatedAt": "2027-01-11T06:12:00Z",
  "date": "2027-01-11",
  "from": "Nkc",
  "to": "Nr",
  "departures": [
    {
      "trafficDate": "2027-01-11",
      "trainNumber": "1234",
      "from": "Nkc",
      "to": "Nr",
      "scheduled": "2027-01-11T06:30:00Z",
      "estimated": "2027-01-11T07:00:00Z",
      "actual": null,
      "scheduledArrival": "2027-01-11T06:58:00Z",
      "estimatedArrival": "2027-01-11T07:28:00Z",
      "delayMinutes": 30,
      "canceled": false,
      "departed": false,
      "score": 80,
      "level": "unlikely",
      "reasons": [
        "30 minuter försenat",
        "Tiden har skrivits upp 3 gånger",
        "Vändande tåg 1233 är inställt"
      ],
      "deviations": []
    }
  ]
}
```

- `updatedAt` är tidpunkten för senaste lyckade insamling (`null` om ingen än).
- `level` är `likely`, `uncertain`, `unlikely`, `canceled` eller `departed`. För `canceled` och `departed` är `score` `null`.
- `estimated`, `actual`, `scheduledArrival`, `estimatedArrival` och `delayMinutes` är `null` när värdet saknas.
- Utan `date` ingår även gårdagens tåg vars beräknade (annars ordinarie) tid är mindre än 1 timme gammal, så att sena tåg över midnatt inte försvinner. Listan är sorterad på ordinarie tid.

### Detalj

```json
{
  "updatedAt": "2027-01-11T06:12:00Z",
  "departure": { "...": "samma fält som en rad i listan" },
  "delayHistory": [
    { "observedAt": "2027-01-11T05:40:00Z", "estimated": "2027-01-11T06:40:00Z", "delayMinutes": 10, "canceled": false },
    { "observedAt": "2027-01-11T06:05:00Z", "estimated": "2027-01-11T07:00:00Z", "delayMinutes": 30, "canceled": false }
  ],
  "previousTrains": [
    {
      "trainNumber": "1232",
      "scheduled": "2027-01-11T05:30:00Z",
      "estimated": null,
      "actual": "2027-01-11T05:31:00Z",
      "delayMinutes": 1,
      "canceled": false,
      "departed": true
    }
  ],
  "turningTrain": {
    "trainNumber": "1233",
    "from": "Nr",
    "to": "Nkc",
    "scheduledArrival": "2027-01-11T06:10:00Z",
    "estimatedArrival": null,
    "actualArrival": null,
    "delayMinutes": null,
    "canceled": true
  },
  "history": {
    "daysWithData": 5,
    "canceledCount": 1,
    "used": true,
    "outcomes": [
      { "trafficDate": "2027-01-10", "trainNumber": "1234", "outcome": "departed", "delayMinutes": 3 },
      { "trafficDate": "2027-01-09", "trainNumber": "1234", "outcome": "canceled", "delayMinutes": null }
    ]
  },
  "messages": [
    {
      "relevant": true,
      "id": "abc123",
      "header": null,
      "text": "Stockholm-Norrköping via Nyköping: Stopp i tågtrafiken",
      "startTime": "2027-01-11T05:00:00Z",
      "endTime": null
    }
  ],
  "reasons": ["30 minuter försenat", "Tiden har skrivits upp 3 gånger", "Vändande tåg 1233 är inställt"]
}
```

- `previousTrains` är upp till tre tidigare avgångar i samma riktning samma trafikdygn (närmast först). Det närmaste används i poängen.
- `turningTrain` är `null` om inget vändande tåg hittas (regeln finns i [PREDIKTION.md](PREDIKTION.md)).
- `history.used` är `false` när färre än 3 dygn har känt utfall (då räknas historiken inte). `outcome` är `departed`, `canceled` eller `unknown`.
- `messages` är aktiva meddelanden för `Nkc` och `Nr`. `relevant` visar om meddelandet gav poäng för just detta tåg.
- För tidigare trafikdygn används den sparade bedömningen.

### Health

```json
{
  "status": "ok",
  "apiKeyConfigured": true,
  "collectorEnabled": true,
  "lastSuccessfulFetch": "2027-01-11T06:12:00Z",
  "lastAttempt": "2027-01-11T06:12:00Z",
  "lastError": null,
  "serverTime": "2027-01-11T06:12:20Z",
  "version": "0.1.0"
}
```

- `status`: `no_api_key` (ingen nyckel, ingen insamling), `degraded` (senaste försöket misslyckades, eller senaste lyckade hämtning är över 5 minuter gammal) eller `ok`.
- `lastError` är `null` eller en av kategorierna `timeout`, `network_error`, `parse_error`, `api_error` eller `http_status_NNN` (t.ex. `http_status_403`). Inga detaljer läcker ut.

## Skydd

API:et är öppet för alla, så:

- Anrop till API:et leder **aldrig** till anrop till Trafikverket. Allt svaras ur databasen.
- Rate limit per IP-adress: 30 anrop i en skur, därefter ett anrop var 500:e ms (`429` vid överskridning).
- Servern står bakom Caddy. Med `TRUST_FORWARDED_FOR=true` läses klientens adress ur `X-Forwarded-For`, men **bara** när anslutningen kommer från loopback (Caddy på samma maskin), och då används den **högraste** adressen, den som Caddy själv la till. Saknas eller är headern ogiltig, eller kommer anropet inte från loopback, används anslutningens adress. Utan detta delar alla samma gräns.
- Ogiltiga parametrar ger `400`. Frågor mot databasen görs alltid med bundna parametrar.
- API-nyckeln loggas aldrig och returneras aldrig.
