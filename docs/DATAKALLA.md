# Datakälla: Trafikverkets öppna API

Trafikverket har ett öppet API för trafikinformation. Datan är licensierad under CC0. Ingen scraper behövs.

- Information: <https://www.trafikverket.se/e-tjanster/trafikverkets-oppna-api-for-trafikinformation/>
- Endpoint: `POST https://api.trafikinfo.trafikverket.se/v2/data.json`
- Frågan skickas som XML (`Content-Type: text/xml`), svaret kommer som JSON.

> Exemplen här är **inte testade** mot API:et, eftersom ingen API-nyckel finns än. Verifiera dem mot Trafikverkets datamodell innan de används i koden.

## API-nyckel

1. Registrera ett konto på Trafikverkets portal för öppna data och godkänn licensvillkoren.
2. Skapa en API-nyckel.
3. Lägg den i serverns `.env` (se [DRIFT.md](DRIFT.md)):

```properties
TRAFIKVERKET_API_KEY=din_nyckel
```

Nyckeln finns bara på servern. Den får aldrig committas och skickas aldrig till appen.

## Stationer

| Station | Signatur |
|---|---|
| Nyköping C | `Nk` |
| Norrköping C | `Nr` |

Verifiera signaturerna mot objekttypen `TrainStation`.

## Exempelfråga

Avgångar från Nyköping C:

```xml
<REQUEST>
  <LOGIN authenticationkey="DIN_NYCKEL"/>
  <QUERY objecttype="TrainAnnouncement" namespace="rail.trafficinfo"
         schemaversion="1.9" orderby="AdvertisedTimeAtLocation">
    <FILTER>
      <AND>
        <EQ name="LocationSignature" value="Nk"/>
        <EQ name="ActivityType" value="Avgang"/>
        <EQ name="InformationOwner" value="Mälartåg"/>
        <GT name="AdvertisedTimeAtLocation" value="$dateadd(-02:00:00)"/>
        <LT name="AdvertisedTimeAtLocation" value="$dateadd(1.00:00:00)"/>
      </AND>
    </FILTER>
  </QUERY>
</REQUEST>
```

Värdet på `InformationOwner` behöver bekräftas mot ett riktigt svar.

### Riktning

Filtrera inte riktningen på slutstation, eftersom tåget kan fortsätta förbi Norrköping eller Nyköping. Hämta i stället både avgångar och ankomster för `Nk` och `Nr`, och para ihop dem på tågnummer och trafikdygn. Ett tåg som lämnar `Nk` före det når `Nr` går mot Norrköping, och tvärtom.

## Viktiga fält

| Fält | Användning |
|---|---|
| `AdvertisedTrainIdent` | Tågnummer |
| `ScheduledDepartureDateTime` | Trafikdygn, ingår i tågets unika nyckel |
| `LocationSignature` | Station |
| `ActivityType` | `Avgang` eller `Ankomst` |
| `AdvertisedTimeAtLocation` | Ordinarie tid |
| `EstimatedTimeAtLocation` | Ny beräknad tid vid försening |
| `EstimatedTimeIsPreliminary` | Den beräknade tiden är preliminär |
| `TimeAtLocation` | Faktisk tid, när tåget har passerat |
| `Canceled` | Tåget är inställt på platsen |
| `Deviation` | Orsak eller avvikelse, t.ex. ersättningsbuss |
| `ModifiedTime` | När posten senast ändrades |

Störningsmeddelanden finns i objekttypen `TrainMessage`.

## Historik

API:et är gjort för aktuell trafik och går bara en begränsad tid bakåt. Servern måste därför spara utfallen själv. Undersök hur långt bakåt det går att hämta, så kan historiken fyllas på när servern startas första gången.

## Att tänka på

- Fråga inte oftare än nödvändigt. Servern hämtar en gång i minuten, oavsett hur många som använder API:et.
- Hämta bara de fält som behövs, med `<INCLUDE>`.
- API:et har stöd för att bara hämta ändringar (`changeid`) och för streaming. Det kan införas senare.
