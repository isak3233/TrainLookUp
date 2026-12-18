KLART

# STATUS

Allt byggt, testat och kört direkt på Oracle-servern (aarch64, Oracle Linux 9) i `~/projects/TrainLookUp`.

## Slutrapport

- **Server** (`server/`, Rust/axum/sqlx): körs nu på `127.0.0.1:8090` med riktig data från Trafikverket (`./run.sh start|stop|restart|status`). 43 tester gröna (enhets-, integrations- och tester mot riktiga sparade svar), `cargo clippy --all-targets` ren. Hämtar varje minut, fyller på ca 4 dygn historik vid start, prognos enligt `docs/PREDIKTION.md`, read-only JSON-API enligt `docs/SERVER.md`. Utan nyckel startar den och `/api/health` visar `status: "no_api_key"` (testat).
- **App** (`android/`, Kotlin/Compose/Material 3/MVVM): `android/build-apk.sh` bygger `android/app/build/outputs/apk/debug/app-debug.apk` här på aarch64 (minSdk 34, targetSdk 35), appens enhetstester gröna. Verktygen ligger i `android/.toolchain/` (gitignorerad).
- **Docs** uppdaterade så att de stämmer med det som byggts (ingen Docker, `Nkc`, verifierade frågor, faktiskt JSON-format, bygge på aarch64).

### Inte verifierat
- Appen är **inte körd** på en telefon eller emulator (ingen emulator på aarch64-servern). Den är bara byggd och enhetstestad. Installera med `adb install -r app-debug.apk` och sätt `SERVER_URL` i `android/local.properties` innan bygget.
- API:et är inte publikt än (se Caddy nedan). Appen tillåter okrypterad HTTP bara mot 127.0.0.1/localhost/10.0.2.2.
- Prognosvikterna är startgissningar; inga inställda tåg på sträckan syntes under passet, så inställt-vägarna är testade med påhittade testdata.
- aapt2 för arm64 kommer från tredjepartsprojektet github.com/lzhiyong/android-sdk-tools (35.0.2, statiskt länkad), inte från Google.
- Servern överlever inte en omstart av maskinen (ingen systemtjänst enligt KBK-gränserna). Starta om med `./run.sh start`.
- `sqlite3` finns inte installerat; säkerhetskopiering enligt `docs/DRIFT.md` kräver att det installeras, eller att servern stoppas medan filen kopieras.

### Caddy-block för ägaren (systemets Caddyfile, ändras inte av passet)

```
tag.example.se {
    reverse_proxy 127.0.0.1:8090
}
```

Byt domänen, ladda om Caddy (`sudo systemctl reload caddy`) och sätt sedan `SERVER_URL=https://tag.example.se/` i `android/local.properties` och bygg om appen. Caddy sätter `X-Forwarded-For`; servern litar bara på den när anropet kommer från loopback och tar den högraste adressen.

## Plan och utförare

| # | Deluppgift | Utförare | Status |
|---|---|---|---|
| 1 | API-kontrakt | ledaren (Opus) | klar |
| 2 | Rust-server | underagent `sonnet` (startad före kvotregeln) | klar |
| 3 | Android-app | underagent `sonnet` (startad före kvotregeln) | klar |
| 4 | Android-verktyg på aarch64 | ledaren | klar |
| 5 | Verifiering mot Trafikverkets API | ledaren | klar |
| 6 | Anpassning till verkligheten (`Nkc`, testdata, historik, meddelanden) | Codex | klar |
| 7 | Oberoende granskning | Antigravity (claude-opus-5-5-high) | klar, 13 fynd |
| 8 | Rätta granskningsfynd | Codex | klar, alla 13 |
| 9 | Docs | Antigravity (claude-sonnet-5-5-medium) | klar |
| 10 | Slutkontroll | ledaren | klar |

## Val

0. Under passet kom regeln att spara Claude-kvot: Codex och Antigravity skrev all kod efter det. Antigravitys Gemini-kvot var slut, så Claude-modeller inne i agy användes.
1. Ingen Docker: `opc` saknar behörighet. Servern körs som vanlig process via `run.sh`.
2. Servern lyssnar bara på `127.0.0.1:8090`. System-Caddy ändras inte.
3. API-nyckeln läses från `.env` (gitignorerad), loggas aldrig och returneras aldrig. `/api/health` visar bara en felkategori.
4. Stationskoder i API:et är Trafikverkets riktiga: `Nkc` och `Nr` (`Nk` accepteras som alias).
5. Störningssignalen (+10) räknas bara för meddelanden som rör sträckan och beskriver en störning; alla stationsmeddelanden visas ändå i detaljvyn med flaggan `relevant`.
6. Android-verktyg i `android/.toolchain/`, inte i systemet.

## Verifierat mot Trafikverkets riktiga API (2026-12-18)

- Nyköping C har den annonserade signaturen **`Nkc`**. `Nk` finns som `TrainStation` men har inga `TrainAnnouncement`. Norrköping C är `Nr`.
- Mälartåg har `InformationOwner` = `Mälardalstrafik AB` och `ProductInformation.Description` = `Mälartåg`. Filtret på `ProductInformation.Description` fungerar.
- Mälartåg är den enda produkt som stannar på både `Nkc` och `Nr`: ca 36 tåg per dygn, de flesta Norrköping–Stockholm C via Nyköping.
- `TrainMessage` finns inte längre. Ersätts av `TrainStationMessage` (1.0, `LocationCode`) och `OperativeEvent` (`ols.open`, 1.0).
- API:et ger ca 3,5 dygn bakåt.
- Riktiga svar sparade som testdata i `server/tests/fixtures/*_real_*` (utan nyckel).
