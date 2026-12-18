# Roadmap

## Fas 0: dokumentation (klar)

Krav, datakälla, prognosmodell och arkitektur.

## Fas 1: visa tåg

- Skaffa API-nyckel och verifiera exempelfrågan, stationssignaturerna och `InformationOwner`.
- Skapa Android-projektet.
- Lista avgångar i båda riktningarna med försening och inställd-status.

## Fas 2: historik

- Spara observationer i Room.
- Bakgrundsinsamling med WorkManager.

Bygg fasen tidigt. Prognosen blir bättre ju längre insamlingen har pågått.

## Fas 3: prognos

- Poängmodellen i [PREDIKTION.md](PREDIKTION.md) med enhetstester.
- Färgkoder och detaljvy med förklaring.

## Fas 4: bekvämlighet

- Notis när ett bevakat tåg byter risknivå eller ställs in.
- Eventuellt en widget på hemskärmen.

## Fas 5: förbättring

- Jämför bedömningar med utfall och justera vikterna.
