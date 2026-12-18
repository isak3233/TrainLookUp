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

- Manuell uppdatering genom att dra nedåt.
- Automatisk uppdatering ungefär en gång i minuten när appen är öppen.
- Insamling i bakgrunden så att historik byggs upp även när appen är stängd.
- Tidpunkten för senaste lyckade hämtning visas alltid. Utan nät visas sparad data, tydligt markerad som gammal.

## Ej krav

- Publicering, inloggning, konton eller egen server.
- Andra sträckor eller operatörer.
- Biljettköp och reseplanering.
