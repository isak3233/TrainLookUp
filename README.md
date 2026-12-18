# TrainLookUp

En privat Android-app som visar Mälartåg mellan **Nyköping C** och **Norrköping C** och uppskattar vilka tåg som troligen går och vilka som troligen ställs in.

> **Status:** endast dokumentation. Ingen kod är skriven än.

## Problemet

Ett försenat Mälartåg får ofta förseningen uppskriven i steg om 10 minuter, för att till sist ställas in. Appen ska göra det möjligt att se det mönstret tidigt, baserat på:

1. hur avgången har gått de senaste dagarna, och
2. status för tågen före det aktuella tåget.

## Avgränsningar

- Körs på en Google Pixel 7 Pro.
- Endast för eget bruk. Publiceras inte på Google Play eller någon annanstans.
- Endast Mälartåg på sträckan Nyköping C – Norrköping C, i båda riktningarna.

## Datakälla

Trafikverkets öppna API. Det är gratis och kräver en personlig API-nyckel, så ingen scraper behövs. Se [docs/DATAKALLA.md](docs/DATAKALLA.md).

## Dokumentation

| Dokument | Innehåll |
|---|---|
| [docs/KRAV.md](docs/KRAV.md) | Vad appen ska göra |
| [docs/DATAKALLA.md](docs/DATAKALLA.md) | Trafikverkets API, fält och exempelfråga |
| [docs/PREDIKTION.md](docs/PREDIKTION.md) | Hur risken för inställt tåg beräknas |
| [docs/ARKITEKTUR.md](docs/ARKITEKTUR.md) | Teknikval och struktur |
| [docs/BYGGA-OCH-INSTALLERA.md](docs/BYGGA-OCH-INSTALLERA.md) | Bygga APK och installera på telefonen |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Byggordning |
