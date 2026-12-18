# Arkitektur

En Rust-server samlar in och lagrar all data. Android-appen är en tunn klient som bara visar det servern har räknat ut.

```
Trafikverket ◄──(var 60 s)── Rust-insamlare ──► SQLite
                                   │              │
                              Prognosmotor ◄──────┘
                                   │
                    JSON-API (HTTPS via Caddy)
                                   │
                          Android-app (Compose)
```

## Ansvarsfördelning

| Server | App |
|---|---|
| API-nyckeln till Trafikverket | Vet bara serverns adress |
| Insamling dygnet runt | Hämtar när den är öppen |
| Historik | Ingen egen historik |
| Prognos och förklaring | Visar färg, text och detaljer |

Servern samlar in även när telefonen är avstängd, så uppskrivningar missas inte på grund av Androids batterisparande.

## Repostruktur

```
TrainLookUp/
├── server/       # Rust, se SERVER.md
├── android/      # Kotlin-appen (build-apk.sh, env.sh, .toolchain/ för aarch64)
├── docs/
├── data/         # databas, logg och pid-fil (gitignorerad)
├── run.sh        # start|stop|restart|status
├── .env.example  # mall för .env (gitignorerad)
└── STATUS.md
```

Servern körs som en vanlig process (ingen Docker, ingen docker-compose). Caddy på värden tar emot HTTPS och skickar vidare till `127.0.0.1:8090`, se [DRIFT.md](DRIFT.md).

## Android-appen

| Område | Val |
|---|---|
| Språk | Kotlin |
| UI | Jetpack Compose, Material 3 |
| Mönster | MVVM |
| Nätverk | Retrofit och OkHttp |
| JSON | kotlinx.serialization |
| SDK | `minSdk` 34, `targetSdk` 35 |

```
android/app/src/main/java/se/trainlookup/app/
├── data/    # TrainApi, Models, TrainRepository, Prefs
├── ui/      # Compose-skärmar och ViewModels
├── util/    # tidsformatering
├── AppContainer.kt
└── MainActivity.kt
```

Appen kan spara det senaste svaret för att ha något att visa utan nät.

## Testning

- Enhetstester av prognosmotorn i Rust med påhittade scenarier.
- Tolkning av sparade svar från Trafikverket: påhittade och riktiga (`server/tests/fixtures/`, se dess README).
- Test av API:ets endpoints mot en testdatabas (`server/tests/`).
- Enhetstester i appen (`./gradlew :app:testDebugUnitTest`).
- Manuell test på telefonen mot Trafikverkets egen trafikinformation.
