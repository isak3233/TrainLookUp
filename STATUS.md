# STATUS

## Plan

| # | Deluppgift | Utförare | Status |
|---|---|---|---|
| 1 | Rust-server (insamling, databas, prognos, API, tester) | Opus/ledaren | pågår |
| 2 | Android-app i `android/` | underagent `sonnet` | pågår |
| 3 | Bygga, testa och köra servern på `oracle` | ledaren | kvar |
| 4 | Uppdatera docs | ledaren | kvar |
| 5 | Slutgranskning | ledaren | kvar |

## Val

1. Koden skrivs på Macen, pushas till GitHub och hämtas till `~/projects/TrainLookUp` på servern.
2. Ingen Docker på servern: användaren `opc` saknar behörighet till Docker-socketen. Servern körs som en vanlig process med `run.sh` och överlever inte en omstart av maskinen.
3. Servern lyssnar bara på `127.0.0.1:8090`. Ingen ändring i system-Caddy, så API:et är inte publikt än.
4. API-nyckeln läses från `.env`. Utan nyckel startar servern men samlar inte in.
