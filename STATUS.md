# STATUS

Allt byggs och körs direkt på Oracle-servern (aarch64, Oracle Linux 9) i `~/projects/TrainLookUp`.

## Plan

| # | Deluppgift | Utförare | Status |
|---|---|---|---|
| 1 | API-kontrakt (JSON-format för list, detalj, health) | ledaren (Opus) | klar, se nedan |
| 2 | Rust-server i `server/`: insamling, SQLite, prognos, API, tester, exempelsvar | underagent `sonnet` | pågår |
| 3 | Android-app i `android/` (Kotlin, Compose) | underagent `sonnet` | klar: `android/build-apk.sh` bygger `app-debug.apk` på aarch64, 8/8 enhetstester gröna. Måste ändras till `Nkc` (Codex) |
| 4 | Android-verktyg på aarch64: JDK, SDK, aapt2 för arm64, inom projektmappen | ledaren | klar: Temurin JDK 17, SDK platform 35 + build-tools 35.0.0, Gradle 8.11.1, aapt2 arm64 (statisk, från github.com/lzhiyong/android-sdk-tools 35.0.2) i `android/.toolchain/` |
| 5 | Bygga APK (byggfel rättas av Codex), köra servern med `run.sh` på 127.0.0.1:8090 | Codex / ledaren kör | pågår |
| 6 | Uppdatera docs så att de stämmer | Antigravity (Codex reserv) | kvar |
| 7 | Kodgranskning server + app | Antigravity (granskar), Codex rättar | kvar |
| 8 | Slutkontroll | ledaren | kvar |

## Val

0. Ny regel under passet: spara Claude-kvot, Codex och Antigravity skriver all kod. Server (2) och app (3) var redan startade som `sonnet`-underagenter innan regeln kom; servern får bli klar, men allt därefter (byggfel, rättningar, docs, granskning) går till Codex/Antigravity. Gemini-kvoten i Antigravity är slut, så agy körs med en Claude/GPT-modell.

1. Ingen Docker: `opc` saknar behörighet till Docker. Servern körs som vanlig process via `run.sh` och överlever inte en omstart av maskinen.
2. Servern lyssnar bara på `127.0.0.1:8090`. System-Caddy ändras inte; Caddy-block för ägaren finns nedan när servern är klar.
3. API-nyckeln läses från `.env` (gitignorerad). Utan nyckel startar servern, samlar inte in, och `/api/health` visar `apiKeyConfigured: false`.
4. Operatörsfiltret (`Mälartåg`) är konfigurerbart via `.env` eftersom värdet inte är verifierat mot ett riktigt svar.
5. Android-verktyg (JDK, SDK, Gradle-cache) läggs i `android/.toolchain/` (gitignorerad), inte i systemet.

## API-kontrakt

Tider i UTC, ISO 8601 med `Z`. `level`: `likely`, `uncertain`, `unlikely`, `canceled`, `departed`.

- `GET /api/departures?from=Nk&to=Nr&date=YYYY-MM-DD` → `{updatedAt, date, from, to, departures: [Departure]}`
- `GET /api/departures/{trafficDate}/{trainNumber}` → detalj (se `docs/SERVER.md`)
- `GET /api/health` → `{status, apiKeyConfigured, collectorEnabled, lastSuccessfulFetch, lastAttempt, lastError, serverTime, version}`

## Verifierat mot Trafikverkets riktiga API (2026-12-18)

- Nyköping C har den annonserade signaturen **`Nkc`**. `Nk` finns som `TrainStation` men har inga `TrainAnnouncement`. Norrköping C är `Nr`. API:et och appen använder därför `Nkc` och `Nr`.
- Mälartåg har `InformationOwner` = `Mälardalstrafik AB` och `ProductInformation.Description` = `Mälartåg`. Filtret `EQ ProductInformation.Description = Mälartåg` fungerar.
- Mälartåg är den enda produkt som stannar på både `Nkc` och `Nr`: ca 36 tåg per dygn, de flesta Norrköping–Stockholm C via Nyköping.
- `TrainMessage` finns inte längre ("ObjectType 'TrainMessage' does not exists"). Ersätts av `TrainStationMessage` (schemaversion 1.0, filter `LocationCode` IN `Nkc,Nr`) och `OperativeEvent` (namespace `ols.open`, schemaversion 1.0; `EventState` 1 = aktiv).
- API:et ger ca 3,5 dygn bakåt (äldsta posten 2026-12-15 04:47 vid fråga 10 dygn bakåt). Det kan fylla på historiken vid första start.
- Riktiga svar sparas som testdata i `server/tests/fixtures/` (utan nyckel).

## Läge

- Server: körs på 127.0.0.1:8090 med riktig data (`./run.sh status`). Historik fylls på 4 dygn bakåt vid start. 38 tester gröna.
- Antigravity (claude-opus-5-5-high) gjorde en oberoende granskning: 13 fynd (vändande tåg, tåg efter midnatt, X-Forwarded-For, uppskrivningar, historikmatchning, inaktuell-varning, cache, meddelanden, felexponering i health, datumintervall, Deleted, detaljvyns uppdatering).
- Codex rättar granskningsfynden nu.
- Kvar: granska Codex rättningar, docs (Antigravity), Caddy-block, slutrapport.
