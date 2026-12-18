# Prognos: går tåget?

Prognosen räknas ut på servern. Målet är en enkel och begriplig bedömning, inte en exakt sannolikhet. Alla vikter och gränser nedan är **startgissningar** som ska justeras när servern har samlat in riktig data.

## Säkra fall

Dessa avgörs direkt av Trafikverkets data, utan poängräkning:

- `Canceled = true` → **Inställt**.
- `TimeAtLocation` finns för avgången → **Har avgått**.

## Signaler

| Signal | Beskrivning |
|---|---|
| Försening nu | Beräknad tid minus ordinarie tid |
| Uppskrivningar | Antal gånger den beräknade tiden har flyttats fram, särskilt i 10-minuterssteg |
| Tåg före, samma riktning | Är de senaste avgångarna inställda eller kraftigt försenade? |
| Vändande tåg | Är det motriktade tåget, vars fordon sannolikt ska användas, försenat eller inställt? |
| Historik | Andel inställda för samma avgång de senaste 7 dagarna |
| Störningsmeddelande | Finns ett aktivt `TrainMessage` som rör sträckan? |

Uppskrivningarna syns bara om servern sparar varje ändring av den beräknade tiden, inte bara det senaste värdet.

Vilket tåg som vänder framgår inte säkert av datan. Börja med en tumregel (närmast föregående ankomst från motsatt håll) och kontrollera den mot verkligheten.

## Version 1: poängmodell

| Villkor | Poäng |
|---|---|
| Försening 10–19 min | +10 |
| Försening 20–29 min | +20 |
| Försening 30 min eller mer | +30 |
| Varje uppskrivning efter den första | +10 (max +30) |
| Föregående tåg i samma riktning inställt | +20 |
| Vändande tåg inställt | +30 |
| Vändande tåg minst 20 min försenat | +15 |
| Inställelseandel i historiken | andelen × 30 |
| Aktivt störningsmeddelande | +10 |

Summan begränsas till 100.

| Poäng | Bedömning |
|---|---|
| 0–29 | Går troligen |
| 30–59 | Osäkert |
| 60–100 | Går troligen inte |

Poängen visas som risknivå, **inte** som procent.

### Exempel

Tåget är 30 minuter försenat (+30), tiden har skrivits upp tre gånger (+20) och det vändande tåget är inställt (+30). Summa 80 → **Går troligen inte**.

## Historik att spara

Servern sparar i SQLite (se [SERVER.md](SERVER.md)), följande per tåg och trafikdygn:

- tågnummer, riktning och ordinarie tid
- varje observerad ändring av beräknad tid, med tidpunkt
- slututfall: avgått (med försening), inställt eller okänt

Om det finns färre än tre dagars data för en avgång tas historiksignalen inte med, och det visas i detaljvyn. Tågnummer kan skilja mellan vardagar, helger och tidtabellsskiften, så jämför på både tågnummer och ordinarie tid.

## Version 2: utvärdera och förbättra

1. Spara bedömningen tillsammans med det verkliga utfallet.
2. Räkna ut träffsäkerheten: hur ofta gick ett rött tåg ändå, och hur ofta ställdes ett grönt in?
3. Justera vikterna.
4. Med några månaders data kan en logistisk regression tränas, om den faktiskt slår reglerna.

Appen ska aldrig vara det enda underlaget för att strunta i att gå till tåget. Ett tåg som ser ut att bli inställt kan ändå gå.
