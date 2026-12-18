# Roadmap

## Fas 0: dokumentation (klar)

Krav, datakälla, prognosmodell och arkitektur.

## Fas 1: servern samlar data

- Skaffa API-nyckel och verifiera exempelfrågan, stationssignaturerna och `InformationOwner`.
- Rust-insamlare som sparar till SQLite.
- Kör den på servern med Docker Compose.

Gör den här fasen först. Prognosen blir bättre ju längre insamlingen har pågått.

## Fas 2: API och prognos

- Publikt API med HTTPS och rate limit.
- Poängmodellen i [PREDIKTION.md](PREDIKTION.md) med enhetstester.

## Fas 3: Android-app

- Lista avgångar i båda riktningarna med färgkoder.
- Detaljvy med förklaring.

## Fas 4: bekvämlighet

- Notis när ett bevakat tåg byter risknivå eller ställs in. Hur notiserna ska skickas avgörs då.
- Eventuellt en widget på hemskärmen.

## Fas 5: förbättring

- Jämför bedömningar med utfall och justera vikterna.
