# Prognos: går tåget?

Prognosen räknas ut på servern ([prediction/mod.rs](../server/src/prediction/mod.rs) för poängen, [assess.rs](../server/src/assess.rs) för underlaget). Målet är en enkel och begriplig bedömning, inte en exakt sannolikhet. Alla vikter och gränser nedan är **startgissningar** som ska justeras när servern har samlat in mer data.

## Säkra fall

Dessa avgörs direkt av Trafikverkets data, utan poängräkning (`score` är `null`):

- `Canceled = true` → **Inställt** (`canceled`).
- `TimeAtLocation` finns för avgången → **Har avgått** (`departed`). Är den faktiska avgången minst 5 minuter sen står det "Avgick N minuter försenat".

Inställt går före avgått.

## Signaler

| Signal | Beskrivning |
|---|---|
| Försening nu | Beräknad tid minus ordinarie tid (aldrig negativ). Nämns i förklaringen från 5 min. |
| Uppskrivningar | Antal gånger den beräknade tiden flyttats fram minst 2 minuter jämfört med föregående beräknade tid (första jämförs mot ordinarie tid). Saknade värden hoppas över. |
| Föregående tåg | Det närmast föregående tåget i samma riktning samma trafikdygn är inställt. |
| Vändande tåg | Motriktat tåg som slutar på avgångsstationen, se nedan. |
| Historik | Andel inställda för samma avgång de senaste dagarna, se nedan. |
| Störningsmeddelande | Ett aktivt, relevant meddelande från `TrainStationMessage`. |

Uppskrivningarna kräver att servern sparar varje ändring av den beräknade tiden (tabellen `observations`), inte bara det senaste värdet.

### Vändande tåg

Tåget som ankommer till avgångsstationen från motsatt håll och sannolikt vänder till den här avgången. Regeln:

- motriktat tåg (`from`/`to` omvända) med ordinarie ankomst vid avgångsstationen **högst 90 minuter före** och **minst 5 minuter före** avgången,
- **genomgående tåg räknas bort**: ett tåg som fortsätter från ankomststationen (har egen avgång där) vänder inte,
- om flera passar väljs det med senast ankomst.

Är tåget inställt eller har ankomstförseningen minst 20 minuter ger det poäng.

### Historik

Utfall för samma riktning under de 7 trafikdygnen före (aktuellt dygn ej med). Per dygn väljs högst en avgång:

- samma tågnummer inom ±30 minuter från ordinarie klockslag (lokal tid), annars
- annat tågnummer inom ±5 minuter,
- samma tågnummer går före, därefter närmaste tid.

Dygn med okänt utfall räknas inte. Finns färre än 3 dygn med känt utfall tas historiksignalen inte med, och förklaringen visar "För lite historik (N dagar)".

### Störningsmeddelanden

Meddelanden som är giltiga nu och rör `Nkc` eller `Nr` hämtas från `TrainStationMessage`. Ett meddelande är **relevant** (`relevant: true` i detaljsvaret) om texten, oavsett versaler:

1. innehåller något av: `stopp`, `försen`, `inställ`, `ersätt`, `buss`, `fel`, `incident`, `olycka`, `begränsad`, `stört`, **och**
2. nämner `nyköping`, eller både `norrköping` och `stockholm`, eller tågnumret som ett helt ord (så `247` matchar inte `1247`).

Bara relevanta meddelanden ger poäng. Övriga visas men räknas inte.

## Poängmodell

| Villkor | Poäng |
|---|---|
| Försening 10–19 min | +10 |
| Försening 20–29 min | +20 |
| Försening 30 min eller mer | +30 |
| Varje uppskrivning efter den första | +10 (max +30) |
| Föregående tåg i samma riktning inställt | +20 |
| Vändande tåg inställt | +30 |
| Vändande tåg minst 20 min försenat (och ej inställt) | +15 |
| Inställelseandel i historiken | andelen × 30, avrundat |
| Relevant aktivt störningsmeddelande | +10 |

Summan begränsas till 100.

| Poäng | `level` | Bedömning |
|---|---|---|
| 0–29 | `likely` | Går troligen |
| 30–59 | `uncertain` | Osäkert |
| 60–100 | `unlikely` | Går troligen inte |

Poängen visas som risknivå, **inte** som procent. Vid poäng 0 läggs "Inga tecken på problem" först i förklaringen.

### Exempel

Tåget är 30 minuter försenat (+30), tiden har skrivits upp tre gånger (+20) och det vändande tåget är inställt (+30). Summa 80 → **Går troligen inte**.

## Omräkning

Servern räknar om bedömningarna för gårdagens, dagens och morgondagens avgångar efter varje lyckad hämtning. En ny rad i `assessments` sparas bara när poäng eller nivå ändras (ändras bara förklaringen uppdateras senaste raden). Gårdagens tåg vars beräknade tid ligger mindre än 1 timme bakåt visas fortfarande i dagens lista, så att sena tåg över midnatt inte försvinner.

## Historik att spara

Servern sparar i SQLite (se [SERVER.md](SERVER.md)), per tåg och trafikdygn:

- tågnummer, riktning och ordinarie tid
- varje observerad ändring av beräknad tid, med tidpunkt
- slututfall: avgått (med försening), inställt eller okänt

## Utvärdera och förbättra (kvar)

1. Spara bedömningen tillsammans med det verkliga utfallet (bedömningarna sparas redan).
2. Räkna ut träffsäkerheten: hur ofta gick ett rött tåg ändå, och hur ofta ställdes ett grönt in?
3. Justera vikterna.
4. Med några månaders data kan en logistisk regression tränas, om den faktiskt slår reglerna.

Appen ska aldrig vara det enda underlaget för att strunta i att gå till tåget. Ett tåg som ser ut att bli inställt kan ändå gå.
