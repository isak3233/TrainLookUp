# Datakälla: Trafikverkets öppna API

Trafikverket har ett öppet API för trafikinformation. Datan är licensierad under CC0. Ingen scraper behövs.

- Information: <https://www.trafikverket.se/e-tjanster/trafikverkets-oppna-api-for-trafikinformation/>
- Endpoint: `POST https://api.trafikinfo.trafikverket.se/v2/data.json`
- Frågan skickas som XML (`Content-Type: text/xml`), svaret kommer som JSON.

Frågan och fälten nedan är verifierade mot det riktiga API:et (2026-12-18). Riktiga svar finns som testdata i `server/tests/fixtures/`.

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
| Nyköping C | `Nkc` |
| Norrköping C | `Nr` |

`Nk` finns som `TrainStation` men har inga `TrainAnnouncement`. Använd `Nkc`.

## Operatör

Mälartåg filtreras på `ProductInformation.Description` = `Mälartåg`. `InformationOwner` är bolaget (`Mälardalstrafik AB`) och duger inte som filter. Mälartåg är den enda produkten som stannar på både `Nkc` och `Nr`: ca 36 tåg per dygn, de flesta Norrköping–Stockholm C via Nyköping.

## Fråga

Servern skickar en fråga med två delar: tågannonser och stationsmeddelanden. Tidsfönstret är 12 timmar bakåt och 1 dygn framåt. Vid första start är det 4 dygn bakåt (se Historik).

```xml
<REQUEST>
  <LOGIN authenticationkey="DIN_NYCKEL"/>
  <QUERY objecttype="TrainAnnouncement" namespace="rail.trafficinfo"
         schemaversion="1.9" orderby="AdvertisedTimeAtLocation">
    <FILTER>
      <AND>
        <EQ name="Deleted" value="false"/>
        <IN name="LocationSignature" value="Nkc,Nr"/>
        <IN name="ActivityType" value="Avgang,Ankomst"/>
        <EQ name="ProductInformation.Description" value="Mälartåg"/>
        <GT name="AdvertisedTimeAtLocation" value="$dateadd(-12:00:00)"/>
        <LT name="AdvertisedTimeAtLocation" value="$dateadd(1.00:00:00)"/>
      </AND>
    </FILTER>
    <INCLUDE>AdvertisedTrainIdent</INCLUDE>
    <INCLUDE>ActivityType</INCLUDE>
    <INCLUDE>LocationSignature</INCLUDE>
    <INCLUDE>AdvertisedTimeAtLocation</INCLUDE>
    <INCLUDE>EstimatedTimeAtLocation</INCLUDE>
    <INCLUDE>EstimatedTimeIsPreliminary</INCLUDE>
    <INCLUDE>TimeAtLocation</INCLUDE>
    <INCLUDE>Canceled</INCLUDE>
    <INCLUDE>Deleted</INCLUDE>
    <INCLUDE>Deviation</INCLUDE>
    <INCLUDE>ScheduledDepartureDateTime</INCLUDE>
    <INCLUDE>ModifiedTime</INCLUDE>
  </QUERY>
  <QUERY objecttype="TrainStationMessage" schemaversion="1.0">
    <FILTER>
      <IN name="LocationCode" value="Nkc,Nr"/>
    </FILTER>
    <INCLUDE>Id</INCLUDE>
    <INCLUDE>LocationCode</INCLUDE>
    <INCLUDE>StartDateTime</INCLUDE>
    <INCLUDE>EndDateTime</INCLUDE>
    <INCLUDE>FreeText</INCLUDE>
    <INCLUDE>Deleted</INCLUDE>
  </QUERY>
</REQUEST>
```

Operatörsnamnet kan ändras med `OPERATOR` i `.env`.

### Riktning

Filtrera inte riktningen på slutstation, eftersom tåget kan fortsätta förbi Norrköping eller Nyköping. Servern hämtar i stället både avgångar och ankomster för `Nkc` och `Nr`, och paras ihop på tågnummer och trafikdygn. Ett tåg som lämnar `Nkc` före det når `Nr` går mot Norrköping, och tvärtom. Avgår tåget också från slutstationen markeras det som genomgående (`continues`), det vill säga att det inte vänder där.

## Viktiga fält

| Fält | Användning |
|---|---|
| `AdvertisedTrainIdent` | Tågnummer |
| `ScheduledDepartureDateTime` | Trafikdygn, ingår i tågets unika nyckel |
| `LocationSignature` | Station |
| `ActivityType` | `Avgang` eller `Ankomst` (`Genomfart` ignoreras) |
| `AdvertisedTimeAtLocation` | Ordinarie tid |
| `EstimatedTimeAtLocation` | Ny beräknad tid vid försening |
| `EstimatedTimeIsPreliminary` | Den beräknade tiden är preliminär |
| `TimeAtLocation` | Faktisk tid, när tåget har passerat |
| `Canceled` | Tåget är inställt på platsen |
| `Deleted` | Posten är borttagen (filtreras bort i frågan) |
| `Deviation` | Orsak eller avvikelse, t.ex. ersättningsbuss |
| `ModifiedTime` | När posten senast ändrades |

## Störningsmeddelanden

`TrainMessage` finns inte längre i API:et ("ObjectType 'TrainMessage' does not exists"). Meddelanden hämtas i stället från `TrainStationMessage` (schemaversion 1.0, filter `LocationCode` `Nkc,Nr`). `OperativeEvent` (namespace `ols.open`, `EventState` 1 = aktiv) finns också men används inte.

Servern sparar meddelanden som är giltiga nu och rör `Nkc` eller `Nr`. Vilka som räknas som relevanta för ett visst tåg avgörs av en regel i servern, se [PREDIKTION.md](PREDIKTION.md).

## Historik

API:et ger ca 3,5 dygn bakåt (äldsta posten var 2026-12-15 04:47 vid fråga 10 dygn bakåt). Servern måste därför spara utfallen själv. Är databasen tom (inga avgångar äldre än 3 dygn) vid start hämtas ca 4 dygn bakåt, så att historiken fylls på direkt.

## Att tänka på

- Fråga inte oftare än nödvändigt. Servern hämtar en gång i minuten, oavsett hur många som använder API:et.
- Hämta bara de fält som behövs, med `<INCLUDE>`.
- API:et har stöd för att bara hämta ändringar (`changeid`) och för streaming. Det kan införas senare.
