# TrainLookUp

En privat Android-app med en egen Rust-server, som visar Mälartåg mellan **Nyköping C** och **Norrköping C** och uppskattar vilka tåg som troligen går och vilka som troligen ställs in.

> **Status:** servern och Android-appen är byggda. Servern körs på `127.0.0.1:8090` med riktig data. Publik HTTPS via Caddy återstår.

## Problemet

Ett försenat Mälartåg får ofta förseningen uppskriven i steg om 10 minuter, för att till sist ställas in. Appen ska göra det möjligt att se det mönstret tidigt, baserat på:

1. hur avgången har gått de senaste dagarna, och
2. status för tågen före det aktuella tåget.

## Avgränsningar

- Appen körs på en Google Pixel 7 Pro, är för eget bruk och publiceras inte.
- Servern har ett publikt API som andra får använda.
- Endast Mälartåg på sträckan Nyköping C – Norrköping C, i båda riktningarna.

## Så hänger det ihop

Rust-servern hämtar data från Trafikverkets öppna API varje minut, sparar historiken i SQLite och räknar ut prognosen. Appen hämtar resultatet från serverns API. Servern körs som en vanlig process med `./run.sh`.

Trafikverkets API är gratis men kräver en personlig API-nyckel, så ingen scraper behövs.

## Dokumentation

| Dokument | Innehåll |
|---|---|
| [docs/KRAV.md](docs/KRAV.md) | Vad appen ska göra |
| [docs/DATAKALLA.md](docs/DATAKALLA.md) | Trafikverkets API, fält och verifierad fråga |
| [docs/PREDIKTION.md](docs/PREDIKTION.md) | Hur risken för inställt tåg beräknas |
| [docs/ARKITEKTUR.md](docs/ARKITEKTUR.md) | Teknikval och struktur |
| [docs/SERVER.md](docs/SERVER.md) | Rust-servern, databas och API |
| [docs/DRIFT.md](docs/DRIFT.md) | Köra servern med `./run.sh` |
| [docs/BYGGA-OCH-INSTALLERA.md](docs/BYGGA-OCH-INSTALLERA.md) | Bygga APK och installera på telefonen |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Byggordning |
