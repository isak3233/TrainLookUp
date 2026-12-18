# Roadmap

## Fas 0: dokumentation (klar)

Krav, datakälla, prognosmodell och arkitektur.

## Fas 1: servern samlar data (klar)

- API-nyckel skaffad, frågan, stationssignaturerna (`Nkc`, `Nr`) och operatörsfiltret verifierade mot riktiga API:et.
- Rust-insamlare som sparar till SQLite, med historik ca 4 dygn bakåt vid första start.
- Körs med `./run.sh` på `127.0.0.1:8090`, utan Docker.

## Fas 2: API och prognos (klar)

- API med rate limit per IP, `X-Forwarded-For` bakom proxy och öppen CORS.
- Poängmodellen i [PREDIKTION.md](PREDIKTION.md) med enhetstester.
- Kvar: publik HTTPS via Caddy. Ägaren lägger till blocket i [DRIFT.md](DRIFT.md) i systemets Caddyfile.

## Fas 3: Android-app (klar)

- Lista avgångar i båda riktningarna med färgkoder.
- Detaljvy med förklaring.
- Bygget fungerar på aarch64 med `android/build-apk.sh`, enhetstester gröna.
- Kvar: installera på telefonen och prova mot publik HTTPS-adress.

## Fas 4: bekvämlighet (kvar)

- Notis när ett bevakat tåg byter risknivå eller ställs in. Hur notiserna ska skickas avgörs då.
- Eventuellt en widget på hemskärmen.
- Starta servern automatiskt efter omstart av maskinen (idag manuellt med `./run.sh start`).

## Fas 5: förbättring (kvar)

- Jämför bedömningar med utfall och justera vikterna.
- Eventuellt `OperativeEvent` som extra signal, och `changeid`/streaming mot Trafikverket.
