# Krav

## Huvudvy: avgångar

- Val av riktning: Nyköping C → Norrköping C eller Norrköping C → Nyköping C.
- Lista över dagens kommande Mälartåg i vald riktning.
- Varje rad visar:
  - tågnummer
  - ordinarie avgångstid
  - beräknad avgångstid, om tåget är försenat
  - bedömning med färg **och** text

| Färg | Text | Betydelse |
|---|---|---|
| Grön | Går troligen | Låg risk |
| Gul | Osäkert | Tecken på problem |
| Röd | Går troligen inte | Hög risk |
| Grå | Inställt | Trafikverket har markerat tåget som inställt |

"Inställt" är fakta från Trafikverket och ska aldrig blandas ihop med appens egen gissning.

## Detaljvy för ett tåg

- Ordinarie och beräknad tid.
- Hur förseningen har ändrats över tid, till exempel `+10 → +20 → +30`.
- Status för tågen före.
- Utfall för samma avgång de senaste dagarna.
- Störningsmeddelanden från Trafikverket.
- **Varför** bedömningen blev som den blev, i klartext.

## Uppdatering

- Servern samlar in data dygnet runt, oavsett om appen är öppen.
- Appen hämtar från servern. Manuell uppdatering genom att dra nedåt.
- Automatisk uppdatering ungefär en gång i minuten när appen är öppen.
- Tidpunkten för serverns senaste lyckade insamling visas alltid, så att gammal data inte tas för aktuell.
- Utan nät visas senast sparade svar, tydligt markerat som gammalt.

## API

- Publikt och utan inloggning. Andra får använda det.
- Endast läsning.

## Ej krav

- Publicering av appen, inloggning eller konton.
- Andra sträckor eller operatörer.
- Biljettköp och reseplanering.
