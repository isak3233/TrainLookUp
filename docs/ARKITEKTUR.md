# Arkitektur

En Rust-server samlar in och lagrar all data. Android-appen är en tunn klient som bara visar det servern har räknat ut.

```
Trafikverket ◄──(var 60 s)── Rust-insamlare ──► SQLite
                                   │              │
                              Prognosmotor ◄──────┘
                                   │
                        Publikt HTTPS JSON-API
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
├── server/     # Rust, se SERVER.md
├── android/    # Kotlin-appen
├── docs/
└── docker-compose.yml
```

## Android-appen

| Område | Val |
|---|---|
| Språk | Kotlin |
| UI | Jetpack Compose, Material 3 |
| Mönster | MVVM |
| Nätverk | Retrofit och OkHttp |
| JSON | kotlinx.serialization |
| SDK | `minSdk` 34, senaste stabila `targetSdk` |

```
android/app/src/main/java/.../trainlookup/
├── data/    # API-klient, modeller och Repository
└── ui/      # Compose-skärmar och ViewModels
```

Appen kan spara det senaste svaret för att ha något att visa utan nät.

## Testning

- Enhetstester av prognosmotorn i Rust med påhittade scenarier.
- Tolkning av sparade exempelsvar från Trafikverket.
- Test av API:ets endpoints mot en testdatabas.
- Manuell test på telefonen mot Trafikverkets egen trafikinformation.
