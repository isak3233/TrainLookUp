# Arkitektur

Appen är fristående: telefonen pratar direkt med Trafikverket. Ingen egen server.

```
Trafikverket API ──► Repository ──► Room (historik)
                         ▲               │
                   WorkManager           ▼
                                    Prognosmotor ──► ViewModel ──► Compose UI
```

## Teknikval

| Område | Val |
|---|---|
| Språk | Kotlin |
| UI | Jetpack Compose, Material 3 |
| Mönster | MVVM |
| Nätverk | OkHttp eller Retrofit: XML-fråga, JSON-svar |
| JSON | kotlinx.serialization |
| Lagring | Room |
| Bakgrundsjobb | WorkManager |
| SDK | `minSdk` 34, senaste stabila `targetSdk` |

## Paketstruktur

```
app/src/main/java/.../trainlookup/
├── data/
│   ├── api/         # Trafikverkets frågor och svar
│   ├── db/          # Room-entiteter och DAO
│   └── TrainRepository.kt
├── domain/          # Prognosmotor, ren Kotlin utan Android-beroenden
├── worker/          # Bakgrundsinsamling
└── ui/              # Compose-skärmar och ViewModels
```

Prognosmotorn hålls fri från Android så att den kan enhetstestas med påhittade scenarier.

## Datamodell

- `Departure`: tågnummer, trafikdygn, riktning, ordinarie tid, senaste status.
- `Observation`: koppling till `Departure`, observationstid, beräknad tid, inställd, avvikelsetext. En ny rad sparas när något har ändrats.
- `Assessment`: poäng, nivå och tidpunkt, för utvärdering senare.

## Bakgrundsinsamling

WorkManager kör periodiska jobb som tätast var 15:e minut, och Android kan fördröja dem för att spara batteri. Det innebär att enstaka uppskrivningar kan missas när appen är stängd. Slututfallet fångas ändå normalt.

Om det inte räcker kan man senare lägga till:

- tätare hämtning under valda pendlingstider, med en förgrundstjänst, eller
- en liten egen insamlare som körs dygnet runt på en dator eller server.

## Testning

- Enhetstester av prognosmotorn.
- Tolkning av sparade exempelsvar från API:et.
- Manuell test på telefonen mot Trafikverkets egen trafikinformation.
