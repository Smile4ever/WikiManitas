# Botwijzigingen

**Waarvoor?** Dezelfde bewerking op veel pagina's: een spelfout, een hernoemde categorie, een sjabloon dat verandert. De app rekent per pagina een voorstel uit. Jij keurt het goed of af.

- [Hoe een taak werkt](#hoe-een-taak-werkt)
- [Taken beheren](#taken-beheren)
- [Voorstellen berekenen](#voorstellen-berekenen)
- [Een voorstel beoordelen](#een-voorstel-beoordelen)
- [Automatisch opslaan](#automatisch-opslaan)
- [Terugdraaien](#terugdraaien)
- [Inzicht](#inzicht)
- [Hernoemen, verwijderen en beveiligen](#hernoemen-verwijderen-en-beveiligen)
- [Een taak starten vanaf een snelkoppeling](#een-taak-starten-vanaf-een-snelkoppeling)
- [Tips](#tips)
- [Wat kan er misgaan?](#wat-kan-er-misgaan)

![Een voorstel beoordelen (Engelse schermtekst)](../screenshots/review.png)

## Hoe een taak werkt

Een taak is een lijst pagina's met de bewerkingen die je erop wilt doen. Bovenaan staan de stappen:

1. **"1. Lijst"**: welke pagina's? Zie [Lijsten maken](lijsten-maken.md).
2. **"2. Bewerkingen"**: wat moet er gebeuren? Zie [Bewerkingen kiezen](bewerkingen-kiezen.md) en [Zoeken en vervangen](zoeken-en-vervangen.md).
3. **"3. Beoordelen"**: voorstellen laten berekenen en goedkeuren of afkeuren. Dat staat in dit hoofdstuk.

Daarnaast is er **"Inzicht"**, dat toont wat goed werkte. Met Alt+1 tot Alt+4 spring je van de ene stap naar de andere.

## Taken beheren

Het onderdeel opent met "Taken": per taak de eerste pagina's, het aantal pagina's en hoeveel er te beoordelen zijn. Klik op een taak om ze te openen.

- **Nieuw:** klik op "Nieuwe taak". Ze krijgt de naam van haar eerste bron, zoals "Categorie: Bridges". Klik op de titel om ze te hernoemen. Een naam die je zelf typte, blijft staan.
- **Importeren:** neemt een taak van iemand anders (`.json`), een instellingenbestand van AutoWikiBrowser (`.xml`) of een tekstbestand (`.txt`) over.
- **Verwijderen:** wat je met de taak publiceerde, blijft in het logboek staan.
- **Terug naar de lijst:** klik op "Alle taken".

Elk tabblad is één taak. Een nieuwe taak of een kopie krijgt een eigen tabblad als er al een taak open is.

Bij stap 2 staan nog knoppen voor de hele taak: "Opslaan", "Wijzigingen weggooien", "Kopiëren", "Exporteren" en "Verwijderen". "Exporteren" zet de taak als `.json` in je map met downloads, zonder de paginalijst.

## Voorstellen berekenen

1. Ga naar "3. Beoordelen".
2. Kies bij "Tot er zoveel klaarstaan" hoeveel voorstellen je in één ronde wilt. Standaard zijn dat er 25, hoogstens 1000.
3. Klik op "Voorstellen berekenen", of druk op F5.

De app haalt telkens de huidige tekst op, past je bewerkingen toe en legt pagina's met een wijziging klaar. Pagina's waar niets te doen is, komen bij "Overgeslagen". Het eerste voorstel verschijnt zodra het er is; je hoeft niet te wachten. Met "Stoppen" stop je.

Heb je een [AI-opdracht](bewerkingen-kiezen.md#ai-opdracht), dan heet het veld "Pagina's per ronde". Het telt dan alle pagina's die de AI bekijkt, ook die zonder wijziging, want elke pagina kost gebruik.

Heb je het laatste voorstel behandeld, dan begint de volgende ronde vanzelf. Met AI niet: dan klik je zelf.

## Een voorstel beoordelen

Links staan de pagina's, rechts het verschil. Boven het verschil zie je wat er gebeurde, bijvoorbeeld "definately → definitely".

| Wat wil je? | Doe dit |
|---|---|
| Het is goed | "Goedkeuren en publiceren" (G of Ctrl+Enter). In proefmodus heet de knop "Goedkeuren (proef)". |
| Het is niet goed | "Afkeuren" (A). Vul eventueel "Reden bij afkeuren (optioneel)" in. |
| Eén wijziging klopt niet | Klik in het verschil op die wijziging om alleen die ongedaan te maken, of op ↶ voor de hele regel. |
| Je wilt iets anders verbeteren | "Bewerken" (B), of klik op een regelnummer om naar die regel te gaan. Alle [hulpmiddelen van de editor](een-pagina-bewerken.md) die daar passen, werken ook hier. |
| Je wilt zien hoe het eruitziet | "Voorbeeld" (V) |
| Je wilt weten wie wat deed | "Geschiedenis" (H) |
| De pagina is intussen veranderd | "Opnieuw berekenen" |

Verder zie je er:

- **"Bewerkingssamenvatting"**: je kunt ze per pagina aanpassen. Enter in dit veld keurt goed.
- **"Kleine bewerking"**: markeert de bewerking als klein.
- **Waarschuwingen** in een gekleurd vak, bijvoorbeeld als er een voetnoot verdween. In de lijst staat dan "Let op." Lees ze altijd; zie [Problemen oplossen](problemen-oplossen.md#waarschuwingen-bij-een-voorstel).
- **"De regels opnieuw toepassen"**: verschijnt als je de tekst zelf aanpast, en voert de regels van de taak nog eens uit op jouw versie.
- **"Terug naar de berekende tekst"**: laat je eigen aanpassingen vallen.

### Concepten

Pas je een voorstel aan, dan bewaart de app dat vanzelf als je van pagina of scherm wisselt of de app sluit. In de lijst staat er dan "Concept" bij. Wijzig je later de taak, dan houden pagina's met een concept hun berekende voorstel. Kies "Opnieuw berekenen" om het concept te laten vallen.

### Te snel geklikt?

Keurde je iets te snel af, klik dan onder de lijst op "Terugzetten", of druk op Ctrl+Z.

### Wat wil je zien?

Bij "Tonen" kies je welke pagina's in de lijst staan. Alleen wat voorkomt, staat erbij:

| Keuze | Betekenis |
|---|---|
| "Te beoordelen" | wacht op jou |
| "Goedgekeurd (proef)" | goedgekeurd in proefmodus, niet gepubliceerd |
| "Gepubliceerd" | staat op de wiki |
| "Teruggedraaid" | door jou weer ongedaan gemaakt |
| "Afgekeurd" | met je reden erbij |
| "Overgeslagen" | niet gewijzigd, met de reden |
| "Fout" | er ging iets mis, met de melding |

- Met meer dan acht pagina's verschijnt een zoekveld. Een lijst toont hoogstens 500 pagina's.
- Is er geen voorstel om te beoordelen, zoals bij "Overgeslagen"? Met "Bewerken" open je de pagina in de editor, in een eigen tabblad, zodat je het zelf kunt oplossen. De pagina blijft in deze lijst staan.
- "Alles opnieuw berekenen" zet alle pagina's van die lijst terug in de wachtrij. Handig als je je regels veranderde.
- "Logboek exporteren" zet een tabel (`.csv`) met alle behandelde pagina's in je map met downloads.

## Automatisch opslaan

Vertrouw je je regels, dan hoef je niet elke pagina zelf goed te keuren.

> Beoordeel eerst zelf een aantal voorstellen. De meeste wiki's staan automatische bewerkingen alleen toe voor goedgekeurde botaccounts.

1. Vul in tot hoeveel pagina's je wilt gaan.
2. Klik op "Automatisch opslaan". Je ziet met welk account dat gebeurt.
3. Bevestig. De app berekent voorstellen en slaat ze meteen op.

Zo werkt het:

- Pagina's met een waarschuwing, een concept of een open keuze slaat de app niet op. Die blijven bij "Te beoordelen" staan.
- Het werkt niet met een AI-opdracht en niet voor links naar doorverwijspagina's. De knop staat er dan niet.
- De pauze tussen twee bewerkingen en de noodrem gelden ook hier.
- "Stoppen" stopt meteen, ook tijdens de pauze.
- Na drie fouten op rij stopt de app vanzelf.
- Is Wikipedia even niet bereikbaar, dan probeert de app het elke minuut opnieuw, een half uur lang.
- In proefmodus wordt er niets gepubliceerd. Zo zie je eerst wat er zou gebeuren.

### De computer daarna uitzetten

Terwijl het loopt, kies je bij "Als dit klaar is": "Niets doen", "De computer in slaapstand zetten" of "De computer afsluiten". Aan het einde krijg je zestig seconden om te annuleren. Stopte je zelf, of ging er iets mis, dan blijft de computer aan. Houd het tabblad open, anders gebeurt er niets.

Op Windows gaat de computer niet vanzelf in slaapstand zolang een taak loopt. Het scherm mag wel uitgaan. Op macOS en Linux stel je dat zelf in.

## Terugdraaien

**Eén pagina:** kies bij "Tonen" "Gepubliceerd", open de pagina en klik op "Terugdraaien". Bevestig met "Ja, terugdraaien op Wikipedia".

**De hele taak:** kies "Gepubliceerd" en klik op "Alles terugdraaien". Tussen de bewerkingen zit dezelfde pauze.

Terugdraaien lukt alleen als latere bewerkingen niet in de weg zitten. Het werkt ook terwijl de noodrem opstaat, maar niet in proefmodus.

## Inzicht

"Inzicht" toont per regel of onderdeel hoe vaak je het "Ongewijzigd goed" vond, het aanpaste, afkeurde of terugdraaide. In de kolom "Meteen goed" staat een percentage. Staat er ", nakijken" bij, dan was minder dan de helft meteen goed, bij minstens vijf pagina's. Kijk zo'n regel na.

Daaronder staan je redenen van afkeuring. De AI krijgt je zes recentste afkeuringen en aanpassingen als voorbeeld mee, dus een duidelijke reden helpt. Je kunt dat per taak uitzetten.

## Hernoemen, verwijderen en beveiligen

Boven elke pagina staan links: "Pagina", "Logboeken", "Links naar deze pagina" en "Volgen". Met "Hernoemen, verwijderen of beveiligen" open je een venstertje:

- **Hernoemen:** "Nieuwe titel", en de vinkjes "Ook de overlegpagina hernoemen" en "Geen doorverwijzing achterlaten".
- **Verwijderen:** alleen een reden.
- **Beveiligen:** "Wie mag bewerken", "Wie mag hernoemen" en "Hoelang". Dit vervangt de huidige beveiliging.

"Reden voor het logboek" is altijd verplicht. Klik op "Uitvoeren" en bevestig.

Dit gebeurt meteen op de wiki, met je account voor bewerkingen met de hand. In proefmodus gebeurt er niets. Verwijderen en beveiligen kan alleen een moderator, en je botwachtwoord of toestemming via de browser moet dat recht hebben.

## Een taak starten vanaf een snelkoppeling

Geef de app een taaknaam mee bij het starten:

- `--task "Naam van de taak"` opent die taak.
- `--task "Naam van de taak" --start` berekent ook meteen voorstellen.

In Windows klik je met de rechtermuisknop op de snelkoppeling, kies je Eigenschappen en zet je dit achteraan in het vak Doel. Opslaan gebeurt zo nooit vanzelf. Bestaat de taak niet, dan zegt de app dat er geen taak met die naam is.

## Tips

- Begin met een korte lijst van tien pagina's. Klopt alles, haal dan de rest op.
- Met G, A en de pijltjes gaat beoordelen snel, zonder muis. Zie [Sneltoetsen](sneltoetsen.md).
- Wil je de bewerkingen verdelen over dagen, gebruik dan "Splitsen in taken" bij stap 1.
- Geef een regel een omschrijving. Die komt in de samenvatting, en dat leest beter dan "x → y".

## Wat kan er misgaan?

- **"Geen pagina gewijzigd".** Alle pagina's zijn overgeslagen. Kies bij "Tonen" "Overgeslagen" en lees de reden. Vaak zit de tekst in een sjabloon of voetnoot: zie [Beschermde tekst](zoeken-en-vervangen.md#beschermde-tekst).
- **De knop om goed te keuren is grijs.** De samenvatting is leeg, er is niets gewijzigd, of je keurde de pagina al goed in proefmodus. Naast de knoppen staat waarom.
- **De pagina staat weer in de wachtrij.** Iemand bewerkte ze intussen. Er is niets opgeslagen; laat het voorstel opnieuw berekenen.
- **Het opslaan stopt na een bericht op je overlegpagina.** Dat is de noodrem. Lees het bericht en klik op "Gelezen, verdergaan".
