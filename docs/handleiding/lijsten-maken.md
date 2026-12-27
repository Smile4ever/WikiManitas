# Lijsten maken

**Waarvoor?** In stap 1 van een taak kies je op welke pagina's je bewerkingen komen. Je kunt bronnen combineren, filteren en vergelijken.

- [Pagina's ophalen](#paginas-ophalen)
- [Alle bronnen](#alle-bronnen)
- [Titels plakken of uit een bestand halen](#titels-plakken-of-uit-een-bestand-halen)
- [De lijst opkuisen](#de-lijst-opkuisen)
- [Sorteren, splitsen en exporteren](#sorteren-splitsen-en-exporteren)
- [Lijsten vergelijken](#lijsten-vergelijken)
- [Probleemlijst](#probleemlijst)
- [Wikidata als bron](#wikidata-als-bron)
- [Quarry](#quarry)
- [Een eigen tabel](#een-eigen-tabel)
- [Databasedump](#databasedump)
- [Wat kan er misgaan?](#wat-kan-er-misgaan)

## Pagina's ophalen

1. Kies een "Bron", bijvoorbeeld "Categorie".
2. Vink de "Naamruimten" aan. Standaard zijn dat alleen artikelen. Je kunt er meer aanvinken, en met "Ook hun overlegpagina's" komen de overlegpagina's erbij.
3. Vul in wat de bron vraagt, zoals de naam van de categorie.
4. Kies bij "Hoogstens" hoeveel pagina's je wilt. Standaard is dat 1000; het maximum is 1.000.000.
5. Klik op "Ophalen".

Rechts verschijnt de lijst. Klik op "Bewerkingen kiezen" of "Verder naar beoordelen" om door te gaan.

Bij de meeste bronnen kun je **meerdere namen tegelijk** opgeven, met `|` ertussen: `Bridges in London|Bridges in Paris`.

Bij een categorie kies je ook het "Aantal niveaus ondercategorieën", van 0 tot 100. Begin laag: na enkele niveaus kom je vaak bij heel andere onderwerpen uit.

### Wat met de resultaten?

Staat er al iets in de lijst, dan kies je wat er met de nieuwe pagina's gebeurt:

| Keuze | Gevolg |
|---|---|
| "Toevoegen aan de lijst" | ze komen erbij |
| "Alleen deze in de lijst houden" | wat niet in beide zit, verdwijnt |
| "Van de lijst halen" | wat de bron vindt, verdwijnt |

Zo maak je combinaties. Alle bruggen zonder infobox: haal eerst de categorie op, en haal daarna de pagina's met het sjabloon op met "Van de lijst halen".

Vindt de bron meer dan je maximum, dan klopt zo'n vergelijking niet. De app zegt dan dat je het maximum moet verhogen.

## Alle bronnen

### "Op onderwerp of titel"

| Bron | Wat je krijgt |
|---|---|
| "Categorie" | pagina's in een categorie, met ondercategorieën als je wilt |
| "Zoekopdracht" | wat de zoekfunctie van de wiki vindt. Alles wat daar werkt, werkt hier, zoals `insource:"currently"` |
| "Titels met" | titels met een bepaald woord |
| "Titels die beginnen met" | bijvoorbeeld `List of` |
| "Willekeurige artikelen" | een greep |
| "Alle pagina's" | in alfabetische volgorde, vanaf een titel die je kiest |
| "Pagina's zonder links naar andere talen" | |
| "Doorverwijspagina's" | |
| "Pagina's met een eigenschap" | een technische eigenschap, zoals `noindex` |

### "Op links en gebruik"

| Bron | Wat je krijgt |
|---|---|
| "Pagina's met een sjabloon" | waar een sjabloon gebruikt wordt |
| "Links naar een pagina" | pagina's die ernaar linken |
| "Links naar een pagina, ook via doorverwijzingen" | hetzelfde, met de omweg erbij |
| "Doorverwijzingen naar een pagina" | |
| "Pagina's met een bestand" | waar een afbeelding gebruikt wordt |
| "Externe link" | pagina's met een webadres, bijvoorbeeld `*.example.org` |

### "Wat op een pagina staat"

| Bron | Wat je krijgt |
|---|---|
| "Links op een pagina" | alle links |
| "Rode links op een pagina" | alleen wat nog niet bestaat. Handig om pagina's aan te maken |
| "Links op een pagina naar bestaande pagina's" | alleen wat bestaat |
| "Categorieën van een pagina" | ook zonder verborgen categorieën, of alleen de verborgen |
| "Bestanden op een pagina", "Sjablonen op een pagina" | |

### "Lijsten en bewerkingen"

| Bron | Wat je krijgt |
|---|---|
| "Probleemlijst (wikipagina)" | werk dat op een wikipagina staat: [zie hieronder](#probleemlijst) |
| "Onderhoudslijst van Wikipedia" | een van de speciale lijsten, zoals weespagina's, dubbele doorverwijzingen of korte pagina's |
| "Mijn volglijst" | je moet aangemeld zijn, met het recht om je volglijst te bekijken |
| "Bijdragen van een gebruiker" | |
| "Nieuwe pagina's", "Recente wijzigingen", "Nieuwe bestanden" | |
| "Beveiligde pagina's", "Alle doorverwijzingen" | je kunt vanaf een bepaalde titel beginnen |
| "Willekeurige doorverwijzingen", "Gebruikers" | |
| "Fouten van Check Wikipedia" | geef het nummer van de fout. De nummers staan op checkwiki.toolforge.org |
| "Pagina's met waarschijnlijk spelfouten" | geef een wikipagina met `<Typo>`-regels. De app zoekt naar foute woorden daaruit, elke keer andere. Kies in stap 2 dezelfde "Spellinglijst". Regels voor een deel van een woord, zonder `\b` aan beide kanten, zijn niet te zoeken |

### "Zoekopdrachten en bestanden"

| Bron | Wat je krijgt |
|---|---|
| "Zoekvraag op Wikidata" | [zie hieronder](#wikidata-als-bron) |
| "Zoekopdracht op Quarry" | [zie hieronder](#quarry) |
| "Eigen tabel (CSV)" | [zie hieronder](#een-eigen-tabel) |
| "Databasedump" | [zie hieronder](#databasedump) |
| "Links op een webpagina" | titels van een willekeurige webpagina, bijvoorbeeld van een hulpmiddel. Met een patroon haal je er iets anders uit: de eerste groep tussen haakjes is de titel |
| "Google, Bing of DuckDuckGo" | pagina's die een zoekmachine op deze wiki vindt. Klik op "Zoekopdracht openen": de resultaten komen in een apart venster. Klik daarna op "Pagina's uit het venster toevoegen". Ga daar voor meer resultaten naar de volgende pagina en voeg opnieuw toe. Niet op Android |

## Titels plakken of uit een bestand halen

Plak onder "Titels plakken" één titel per regel. Een `[[link]]` of een volledig adres mag ook. Klik op "Toevoegen". Heb je al een lijst, dan kun je ook "Alleen deze houden" of "Deze weghalen" kiezen.

Met "Tekstbestand openen" komen de titels uit een bestand (`.txt`, `.csv`, `.tsv` of `.list`) eerst in het veld. Zo zie je wat je toevoegt.

## De lijst opkuisen

In de lijst zelf staan per titel drie knoppen: "Vooraan zetten" (↑), "Naar achteren" (↓) en "Van de lijst halen" (×). Met meer dan twaalf titels kun je er ook in zoeken.

Onder "Lijst filteren":

- **"Titel bevat (regex)"**: houd of verwijder titels die op een patroon passen. `\(` vindt bijvoorbeeld alle titels met een haakje.
- **"Wachtende pagina's"**: houd of verwijder pagina's in de aangevinkte naamruimten, pagina's die niet bestaan, of doorverwijzingen.
- **"Lijst leegmaken"**.
- **"Verwijderde pagina's terugzetten"**: haalde je te veel weg, dan komt alles terug, met voorstellen en concepten. Dat kan voor de laatste verwijdering, tot je de app sluit.

Onder "Overlegpagina's en doorverwijzingen" vervang je pagina's door hun overlegpagina's of omgekeerd, en doorverwijzingen door hun doel.

Pagina's die je al beoordeelde, blijven in het logboek.

## Sorteren, splitsen en exporteren

- **"Alfabetisch sorteren"** en **"Volgorde omkeren"**.
- **"Lijst exporteren"** als "Wikilinks", "Alleen titels" of "Tabel (CSV)". Het bestand komt in je map met downloads.
- **"Splitsen in taken"** verdeelt een lange lijst over meerdere taken met dezelfde bewerkingen. Bij "Pagina's per deel" kies je hoe groot ze zijn (standaard 500). Er komen hoogstens 100 taken.
- **"Deze pagina's verversen op de wiki"** laat de wiki de pagina's opnieuw opbouwen, bijvoorbeeld na een wijziging in een sjabloon. Aan de tekst verandert niets.

## Lijsten vergelijken

Heb je meer dan één taak, dan staat er "Vergelijken met een andere taak". Kies de andere taak en wat er moet gebeuren:

- "Alleen pagina's houden die daar ook in staan"
- "Pagina's weghalen die daar in staan"
- "Alle pagina's daarvan toevoegen"

## Probleemlijst

Veel onderhoudswerk staat op een wikipagina: een lijst met artikelen en wat eraan scheelt. De app kan zo'n pagina als takenlijst gebruiken.

1. Kies "Probleemlijst (wikipagina)" en geef de titel of het adres. Wil je maar één stuk, vul dan "Alleen onder dit kopje (optioneel)" in.
2. Klik op "Lijst ophalen". De app neemt de eerste link van elke regel met `*` of `#`, en van elke tabelrij. Doorgestreepte regels slaat ze over.
3. De rest van de regel verschijnt bij het beoordelen als "Probleem". Ze gaat ook mee naar de AI, bijvoorbeeld met de opdracht "Los het vermelde probleem op als dat zeker kan".

Later voegt "Lijst bijwerken" nieuwe punten toe, en haalt ze verdwenen punten weg die je nog niet behandelde.

Is het werk gepubliceerd, dan kun je afvinken op de wikipagina zelf, met "Van de lijst halen" of "Doorstrepen". De app maakt daar een voorstel voor, dat je zelf goedkeurt.

## Wikidata als bron

Kies "Zoekvraag op Wikidata" en schrijf voorwaarden, met `;` ertussen:

| Voorwaarde | Betekenis |
|---|---|
| `P27=Q145` | de eigenschap P27 (nationaliteit) heeft de waarde Q145 (Verenigd Koninkrijk) |
| `P31*=Q5` | de waarde, of een onderklasse ervan |
| `P18=` | de eigenschap P18 (afbeelding) ontbreekt |

`P31=Q5; P27=Q145; P18=` geeft dus Britten zonder afbeelding. Minstens één voorwaarde heeft een waarde nodig. De zoekvraag geeft hoogstens 50.000 pagina's. Ken je SPARQL, dan mag je ook een eigen query schrijven.

## Quarry

Quarry is een site van Wikimedia waar iedereen met SQL in een kopie van de database kan zoeken. Je hoeft zelf geen SQL te kennen.

### Een bestaand resultaat gebruiken

1. Kies "Zoekopdracht op Quarry" en plak het adres of nummer, zoals `https://quarry.wmcloud.org/query/12345`.
2. Klik op "Resultaat bekijken". Je ziet wanneer de zoekopdracht liep, over welke database ze gaat en welke kolommen er zijn.
3. Kijk na of bij "Kolom met de pagina" de juiste kolom staat. `page_title` herkent de app vanzelf, en `page_namespace` als naamruimte.
4. Klik op "Lijst ophalen".

De andere kolommen zie je bij het beoordelen. Je kunt ze ook gebruiken in je wijzigingen, met `%%quarry:kolom%%`: in regels, sjabloonwaarden, categorieën, vaste tekst en de AI-opdracht. Heeft een pagina daar geen waarde, dan vervalt die wijziging voor die pagina. Staat een pagina meer dan eens in het resultaat, dan telt de eerste rij; bij het beoordelen zie je hoogstens tien rijen.

### Zelf een zoekopdracht maken

1. Open "Zoekopdracht maken voor Quarry".
2. Vul een categorie in en kies "Welke artikelen?": "Zonder afbeelding", "Zonder Wikidata-item", "Korter dan een aantal bytes", "Een aantal jaren niet bewerkt", "Met een bepaald sjabloon", "Met rode links" of "Met links naar doorverwijspagina's". Ondercategorieën tellen niet mee.
3. Klik op "Zoekopdracht maken" en dan op "Uitvoeren op Quarry". Quarry opent in een apart venster, met alles ingevuld.
4. Meld je daar aan met je Wikimedia-account en klik zelf op "Submit Query". De app klikt nooit in jouw plaats en ziet je wachtwoord niet.
5. Is de zoekopdracht klaar, dan staat het resultaat in de app.

### Een zoekopdracht laten schrijven door de AI

Gebruik je AI, dan kun je in je eigen woorden beschrijven wat je zoekt:

1. Open "Zoekopdracht maken voor Quarry" en schrijf het bij "Beschrijf wat je zoekt", zoals "artikelen over Belgische politici zonder afbeelding, langste eerst".
2. Klik op "Zoekopdracht laten schrijven door de AI". De AI zoekt de namen van categorieën en sjablonen op de wiki op en legt uit wat de zoekopdracht vindt. De app waarschuwt voor namen die niet bestaan en voor kolommen die niet meer in de database staan.
3. Lees de uitleg en kijk de zoekopdracht na. Je kunt ze zelf aanpassen, of je beschrijving wijzigen en op "Deze zoekopdracht laten aanpassen door de AI" klikken.
4. Klik op "Uitvoeren op Quarry" en ga verder zoals hierboven. Mislukt de zoekopdracht daar, dan geeft "Zoekopdracht laten herstellen door de AI" de fout door aan de AI.

De AI kan fouten maken: bekijk de eerste pagina's van het resultaat voor je de lijst gebruikt. In de database staan geen tekst van pagina's en geen verklaringen van Wikidata; daar kan de AI hier dus niet op zoeken.

Goed om te weten:

- Wat je op Quarry uitvoert, is daar openbaar onder je gebruikersnaam.
- Is de zoekopdracht van iemand anders, klik dan op Quarry eerst op "Fork" voor je eigen kopie.
- "Opnieuw uitvoeren op Quarry" haalt verse gegevens op. Bij een resultaat van meer dan dertig dagen oud waarschuwt de app.
- Lukt het invullen niet, gebruik dan "Zoekopdracht kopiëren" en plak ze zelf.
- Een resultaat met meer dan 200.000 rijen weigert de app.
- Afvinken zoals bij een probleemlijst kan met Quarry niet.

## Een eigen tabel

Heb je een rekenblad met op elke rij een pagina, en daarachter gegevens voor die pagina?

1. Bewaar het rekenblad als CSV. Op de eerste regel moeten de namen van de kolommen staan.
2. Kies "Eigen tabel (CSV)" en klik op "Open een tabel". Komma's, puntkomma's, tabs en `|` tussen de kolommen werken allemaal.
3. Kijk na of "Kolom met de pagina" klopt en klik op "Lijst ophalen".

De andere kolommen zie je bij het beoordelen. In je bewerkingen geeft `%%csv:kolom%%` de waarde voor die pagina: in regels, sjabloonacties, categorieën, bestanden, vaste tekst, de bewerkingssamenvatting en de AI-opdracht. Een bewerking zonder waarde voor een pagina vervalt. In "Tekst vooraan" en "Tekst achteraan" blijft één lege cel gewoon leeg, zodat je hele nieuwe pagina's uit een tabel kunt maken.

Heeft een pagina meerdere rijen, dan telt de eerste.

## Databasedump

Een dump is een bestand met de tekst van alle pagina's. Daarin zoek je zonder de wiki te belasten, ook met patronen die de zoekfunctie niet aankan.

1. Kies "Databasedump". Met "Dumps van ... bekijken" open je de downloadpagina van je wiki, zoals <https://dumps.wikimedia.org/nlwiki/>. Je hebt een bestand nodig met "pages-articles" in de naam. Uitpakken is niet nodig.
2. Klik op "Bestand kiezen".
3. Vul minstens één voorwaarde in, zoals "Tekst bevat" of "Titel bevat". Met "Reguliere expressies" zijn het patronen.
4. Klik op "Dump doorzoeken". Dat kan een tijd duren.

Extra mogelijkheden:

- **"Alleen pagina's die deze taak zou wijzigen"** probeert je bewerkingen op elke pagina uit de dump. Zo krijg je een lijst zonder pagina's waar niets te doen is. Stel daarvoor eerst stap 2 in.
- **"Commentaar in de tekst negeren"** slaat over wat tussen `<!--` en `-->` staat.
- **"Meer voorwaarden"**: datum van de laatste bewerking, en het aantal tekens, woorden of links.

Een dump is altijd wat ouder dan de wiki. Dat geeft niet: voor een voorstel haalt de app de huidige tekst op.

## Wat kan er misgaan?

- **"Vul eerst een waarde in."** De bron heeft een naam of zoekterm nodig.
- **De lijst is korter dan verwacht.** Kijk naar "Hoogstens" en naar de aangevinkte naamruimten.
- **De volglijst komt niet.** Je botwachtwoord mist het recht om je volglijst te bekijken.
- **"Geen lijst gevonden. De app leest regels met * of # en tabelrijen waarin een link staat."** De probleemlijst heeft een andere vorm. Kopieer de titels dan zelf naar "Titels plakken".
