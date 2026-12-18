# STATUS

Allt byggs och körs direkt på Oracle-servern (aarch64, Oracle Linux 9) i `~/projects/TrainLookUp`.

## Plan

| # | Deluppgift | Utförare | Status |
|---|---|---|---|
| 1 | API-kontrakt (JSON-format för list, detalj, health) | ledaren (Opus) | klar, se nedan |
| 2 | Rust-server i `server/`: insamling, SQLite, prognos, API, tester, exempelsvar | underagent `sonnet` | pågår |
| 3 | Android-app i `android/` (Kotlin, Compose) | underagent `sonnet` | pågår |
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
