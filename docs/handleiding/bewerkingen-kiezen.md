# Bewerkingen kiezen

**Waarvoor?** In stap 2 van een taak kies je wat er op elke pagina moet gebeuren. Je kunt alles combineren.

- [Hoe het scherm werkt](#hoe-het-scherm-werkt)
- [Spellinglijst](#spellinglijst)
- [Doorverwijspagina's](#doorverwijspaginas)
- [Vaste correcties](#vaste-correcties)
- [Dode links](#dode-links)
- [AI-opdracht](#ai-opdracht)
- [Sjablonen en bestanden](#sjablonen-en-bestanden)
- [Categorieën en vaste tekst](#categorieën-en-vaste-tekst)
- [Codewoorden](#codewoorden)
- [Een eigen programma of module](#een-eigen-programma-of-module)
- [Pagina's overslaan of aanmaken](#paginas-overslaan-of-aanmaken)
- [Samenvatting](#samenvatting)
- [Regels uitproberen](#regels-uitproberen)
- [De volgorde](#de-volgorde)
- [Wat kan er misgaan?](#wat-kan-er-misgaan)

## Hoe het scherm werkt

Elk onderdeel kun je open- en dichtklappen. Bij wat je gebruikt, staat dat erbij. Wijzig je iets, dan staat bij stap 2 "(niet opgeslagen)". Klik op "Opslaan" of druk op Ctrl+S.

Zoeken en vervangen heeft een [eigen hoofdstuk](zoeken-en-vervangen.md).

## Spellinglijst

Sommige wiki's houden een pagina bij met veelgemaakte fouten, in regels die met `<Typo` beginnen.

1. Vul de titel van die pagina in.
2. Klik op "Laden". Je ziet hoeveel regels er zijn. Regels die hier niet werken, worden overgeslagen en geteld. Heb je de regels in een tekstbestand, neem ze dan over met "Regels of taak importeren".
3. Later haal je met "Bijwerken" de nieuwste versie op.

De spellinglijst raakt sjablonen, voetnoten, linkdoelen en citaten nooit aan. Staat een "fout" in de titel van de pagina zelf, dan is het waarschijnlijk een naam, en slaat de app die regel daar over.

## Doorverwijspagina's

Een link naar een doorverwijspagina brengt de lezer niet waar hij wil zijn. Vink "Links naar doorverwijspagina's laten oplossen" aan. Bij het beoordelen zie je dan elke link met zijn zin en de mogelijke pagina's. Je kiest er een, haalt de link weg, vult een andere pagina in, of laat hem staan.

- "Laat de AI per link een keuze voorstellen": alleen titels die op de doorverwijspagina staan, tellen.
- "Alleen deze doorverwijspagina's, één per regel": om er één af te werken. Haal bij stap 1 de pagina's op met "Links naar een pagina".

## Vaste correcties

Dit zijn kant-en-klare verbeteringen. "(cosmetisch)" betekent dat alleen de wikitekst verandert, niet wat de lezer ziet. Een taak slaat pagina's met alleen cosmetische wijzigingen standaard over, want veel wiki's willen zulke bewerkingen niet.

**Links en webadressen**

- "Dubbele haken rond externe links herstellen"
- "Webadressen zoals http//a.org en http://http://a.org herstellen"
- "Volledige Wikipedia-adressen in de tekst omzetten in gewone links" ¹
- "Leesbare links: [[Mercury_(planet)]] wordt [[Mercury (planet)]]" (cosmetisch)
- "Links vereenvoudigen: [[Mercury|Mercury]] wordt [[Mercury]]" (cosmetisch); haalt ook de spaties in [[Mercury | planeet]] weg
- "Links van een pagina naar zichzelf verwijderen"
- "Links en tags herstellen: [[Mercury||planet]], [[ Mercury ]], lege links en sjablonen, \<strike>"
- "Externe links als lijst"

**Voetnoten en bronnen**

- "Spatie tussen leesteken en voetnoot weghalen"
- "Voetnoten na de punt of komma" ³
- "Identieke voetnoten samenvoegen"
- "Voetnotenlijst toevoegen als de pagina voetnoten zonder lijst heeft" ² ³
- "Bronsjablonen: lege dubbele parameters weg, www.-adressen aanvullen"
- "Engelse datums in bronsjablonen: 3 May 2009 wordt 2009-05-03" ³
- "ISBN zo schrijven dat het een link wordt: ISBN-13: 978… wordt ISBN 978…"

**Tekst**

- "Datums: geen nul voor de dag, en de gewone hoofdletters in maandnamen" ³
- "Engelse datums: 3rd of March 2009 wordt 3 March 2009" ²
- "Dubbele woorden zoals 'de de' weghalen" ³
- "Titel vet in de eerste zin" ²
- "Spatie voor een komma, punt of ander leesteken weghalen": niet voor ; : ? en ! in het Frans, waar die spatie hoort
- "Gradentekens: 20 ºC wordt 20 °C"
- "Perioden met een liggend streepje: 1990-1995 wordt 1990–1995" ² ³
- "Geen regeleinde tussen getal en eenheid: 5&amp;nbsp;km" (cosmetisch) ²

**Categorieën**

- "Dubbele categorieën weghalen"
- "Gelijke sorteersleutels in alle categorieën vervangen door DEFAULTSORT" (cosmetisch)
- "Categorieën opschonen: spaties, hoofdletters en sorteersleutels die DEFAULTSORT al geeft" (cosmetisch) ²
- "Sorteersleutel en categorieën onderaan de pagina" (cosmetisch) ²

**Opmaak**

- "Foute regeleinden zoals \</br> herstellen"
- "Vet en cursief in wikitekst in plaats van \<b> en \<i>" (cosmetisch)
- "Gewone tekens in plaats van codes: &amp;eacute; wordt é" (cosmetisch)
- "Naamruimten in de taal van de wiki, in plaats van File, Image en Category" (cosmetisch)
- "Spaties rond kopjes gelijkmaken" (cosmetisch)
- "Spaties gelijktrekken in sjablonen met één parameter per regel" (cosmetisch)
- "Overtollige witregels, dubbele spaties en spaties op regeleinden weghalen" (cosmetisch); zet ook een ontbrekende witregel boven de categorieën

¹ Alleen op Wikipedia's.
² Zit niet in de knop "Opmaak opruimen" van [Eén pagina bewerken](een-pagina-bewerken.md), omdat niet elke wiki dit wil. Je kiest het per taak.
³ Alleen op wiki's waar dat de gewoonte is en waarvan de app de taal kent. Op de Franse Wikipedia bijvoorbeeld staat de voetnoot vóór de punt en krijgen jaartallen een koppelteken. De lijst toont alleen wat bij de wiki van de taak past.

De correcties volgen de wiki: 03 mei 2009 wordt 3 mei 2009 in het Nederlands en 3 Mei 2009 in het Indonesisch, en de voetnotenlijst is `{{Appendix}}` op de Nederlandstalige Wikipedia en "References" met `{{Reflist}}` op de Engelstalige. De app kent de gewoonten van de Wikipedia's in het Nederlands, Engels, Duits, Frans, Spaans, Italiaans, Portugees, Pools, Zweeds, Russisch, Japans, Chinees, Arabisch en Indonesisch. Op elke andere wiki leert de app de gewoontes als je die voor het eerst gebruikt: ze vraagt de wiki haar namen, en telt in vijftig artikelen hoe die voetnoten, datums en streepjes schrijven. Waar de artikelen het niet over eens zijn, laat ze weg.

## Dode links

Onder "Vaste correcties" staan ook twee vinkjes voor dode links. Ze maken het berekenen trager en werken op elke wiki.

- **In bronsjablonen:** het sjabloon krijgt een archieflink, een archiefdatum en, als de wiki dat heeft, de vermelding dat het adres dood is. De namen zijn die van de wiki, en de spelling en de datumnotatie die van het artikel: `archiefurl`, `archiefdatum` en `dodeurl=ja` in `{{Citeer web}}` op de Nederlandstalige Wikipedia, `archive-url`, `archive-date` en `url-status=dead` in `{{Cite web}}` op de Engelstalige.
- **Gewone externe links:** links tussen vierkante haken en voetnoten met alleen een adres. Die krijgen het archiefsjabloon van de wiki, zoals `{{Webarchive}}`, `{{Wayback}}` of `{{Webarchiv}}`. Op de Nederlandstalige, Franstalige en Poolse Wikipedia komt de archieflink in de plaats van het adres.

Kent de app de sjablonen van een wiki niet, dan herstelt ze alleen sjablonen met een Engelse naam, zoals `{{Cite web}}`, en gewone links. Een sjabloon dat de link als dood markeert, zoals `{{Dead link}}`, verdwijnt als er een archiefversie is. Antwoordt een gemarkeerde link weer, dan zie je een opmerking, zodat je hem kunt nakijken en de markering kunt weghalen.

Wat telt als dood?

| Wat de app ziet | Wat ze doet |
|---|---|
| de site zegt dat de pagina niet bestaat (HTTP 404 of 410) | archieflink zoeken en invullen |
| een diep adres stuurt door naar een start- of foutpagina, meerdere links sturen door naar dezelfde algemene pagina, of een als dood gemarkeerde link stuurt door naar een pagina over iets anders | archieflink invullen, met een waarschuwing om het na te kijken |
| het domein staat te koop | alleen een archiefversie van rond de bezochtdatum; anders een melding |
| de site reageert niet | een melding, geen wijziging |
| er is geen archiefversie | een melding, geen wijziging |

Bij een domein te koop is de app streng, omdat het intussen van iemand anders kan zijn geweest. Per pagina controleert ze de eerste zestig links. De archiefversies komen van de Wayback Machine.

## AI-opdracht

Schrijf in gewone taal wat de AI op elke pagina moet doen. Bijvoorbeeld: "Verander woorden als 'recent' in een jaartal als de voetnoot dat jaartal noemt. Wijzig anders niets."

- De AI geeft losse vervangingen terug. Je ziet elke wijziging voor ze wordt opgeslagen.
- Een wijziging telt alleen als de oude tekst precies één keer in de pagina staat.
- "Laat de AI leren uit wat ik in deze taak afkeurde of aanpaste": de zes recentste gaan als voorbeeld mee.
- Heel lange pagina's zijn te lang voor de AI. Je krijgt dan een melding.
- Automatisch opslaan kan niet met een AI-opdracht.

Hoe je AI instelt en wat het kost, staat in [AI gebruiken](ai-gebruiken.md).

## Sjablonen en bestanden

Klik op "Sjabloonactie toevoegen" en kies een actie:

| Actie | Gevolg |
|---|---|
| "Sjabloon toevoegen als het ontbreekt" | zet het bovenaan. Schrijf de parameters als `class=stub\|importance=low`. Op een overlegpagina komt het onder de andere sjablonen, of in het verzamelsjabloon van WikiProjecten. Staat het sjabloon er al, dan worden alleen ontbrekende of lege parameters ingevuld |
| "Parameter invullen als die leeg is" | bestaande waarden blijven staan |
| "Parameter altijd instellen" | overschrijft wat er stond |
| "Parameter hernoemen" | de waarde blijft. Bestaat de nieuwe naam al, dan gebeurt er niets |
| "Parameter verwijderen" | |
| "Sjabloon hernoemen" | alleen de naam in de tekst |
| "Sjabloon verwijderen" | met alles erin |
| "Sjabloon substitueren" | zet er `subst:` voor |

**Andere namen:** heeft een sjabloon verschillende namen, schrijf ze dan met `|` ertussen: `WikiProject Food|WP Food`. De actie werkt dan op allemaal.

**Een waarde uit hetzelfde sjabloon:** `%%param:year%%` geeft de waarde van de parameter `year`. Met een patroon erachter krijg je een deel: `%%param:date:(\d{4})%%` haalt het jaar uit een datum. Valt er niets in te vullen, dan blijft dat sjabloon zoals het is.

### De klasse van een artikel

Op de Engelse Wikipedia staat op de overlegpagina hoe goed een artikel is: de klasse, zoals Stub of B. Met `class=%%class%%` in een sjabloonactie op overlegpagina's vult de app die in. Ze kijkt hiernaar, in deze volgorde:

1. Heeft het verzamelsjabloon al een klasse, dan valt de parameter weg. De andere sjablonen nemen die klasse over.
2. Hebben andere sjablonen op de overlegpagina een klasse en zijn ze het eens, dan komt die er. Zijn ze het niet eens, dan valt de parameter weg.
3. Een doorverwijspagina wordt "Disambig", een artikel met de titel "List of…" wordt "List", en een artikel met een beginnetje-sjabloon en hoogstens 500 woorden wordt "Stub".

Anders is de klasse niet zeker, en zet "Sjabloon toevoegen als het ontbreekt" het sjabloon er zonder klasse. De andere sjabloonacties doen dan niets. Doorverwijzingen krijgen nooit een klasse.

**Een schatting:** `%%class:estimate%%` doet hetzelfde, en vraagt het anders aan een model van Wikimedia. Dat werkt alleen op de Engelse Wikipedia, en geeft Stub, Start, C of B: over hogere klassen beslissen mensen. Het model kijkt naar zaken als lengte, kopjes en voetnoten, niet of de tekst klopt. Daarom komt bij elke schatting een waarschuwing, en laat "Automatisch opslaan" die pagina's voor jou liggen.

### Sjablonen lezen, en bestanden

De app leest sjablonen met hun haken. Ook geneste sjablonen gaan dus goed. Dat is veiliger dan een reguliere expressie.

**Bestanden:** schrijf per regel `Old.jpg > New.jpg`. Dat werkt in afbeeldingen, galerijen en sjabloonparameters. Laat het deel na `>` leeg om het bestand te verwijderen. Schrijf daar `<!--` om het in commentaar te zetten.

## Links naar een site

Schrijf bij "Verwijder links naar deze sites" één site per regel, zoals `example.org`. Subdomeinen tellen mee. Met `example.org/shop` telt alleen dat deel van de site.

- Een voetnoot met alleen zo'n link verdwijnt, ook op de plaatsen waar ze opnieuw gebruikt wordt. Een voetnoot met nog een andere bron blijft, zonder de link.
- Een lijstregel of bronsjabloon dat alleen over de link gaat, verdwijnt.
- In lopende tekst blijven de woorden van de link staan.
- Een kopje waar niets meer onder staat, verdwijnt.
- Commentaar en `<nowiki>` blijven ongemoeid.

De pagina's vind je met de bron "Externe link" en `*.example.org`. Kijk goed bij het beoordelen: een zin kan nu een andere bron nodig hebben.

## Categorieën en vaste tekst

- **"Toevoegen, één per regel"**: na `|` komt de sorteersleutel, zoals `Writers|%%key%%`.
- **"Verwijderen, één per regel"**.
- **Vervangen:** per regel `Old > New`. Je kunt ook regels plakken van een pagina waar categorieën besproken worden: `* [[:Category:Old]] to [[:Category:New]]`. Staat er maar één categorie op de regel, dan wordt die verwijderd.
- **"Tekst vooraan"** en **"Tekst achteraan"**: komt op elke pagina. Met "De tekst achteraan voor de categorieën zetten" komt ze op de juiste plaats in een artikel.

## Codewoorden

Codewoorden vervangt de app per pagina door een waarde. Ze werken in regels, categorieën, sjabloonwaarden en vaste tekst.

| Codewoord | Wordt | Bij `Talk:London/Archive` |
|---|---|---|
| `%%title%%`, `%%titel%%`, `%%fullpagename%%` | de volledige titel | Talk:London/Archive |
| `%%pagename%%` | zonder naamruimte | London/Archive |
| `%%basepagename%%` | zonder laatste deel | London |
| `%%subpagename%%` | alleen het laatste deel | Archive |
| `%%namespace%%` | de naamruimte | Talk |
| `%%key%%` | sorteersleutel, zoals "Einstein, Albert" | |
| `%%server%%`, `%%servername%%`, `%%scriptpath%%` | adres van de wiki | |
| `%%datum%%` | vandaag, in de taal van de wiki, zoals 3 mei 2026 | |
| `%%wikidata:P569%%` | waarde van Wikidata, met link | |
| `%%wikidata:P569:text%%` | waarde van Wikidata, zonder link | |
| `%%quarry:kolom%%` | waarde uit een resultaat van [Quarry](lijsten-maken.md#quarry) | |
| `%%csv:kolom%%` | waarde uit [een eigen tabel](lijsten-maken.md#een-eigen-tabel) | |
| `%%class%%`, `%%class:estimate%%` | op overlegpagina's: [de klasse van het artikel](#de-klasse-van-een-artikel) | |
| `%%param:naam%%` | alleen in sjabloonacties: een andere parameter van hetzelfde sjabloon | |

Heeft Wikidata meerdere waarden, dan telt de recentste of wat niet voorbij is. Weet Wikidata niets of kan de app niet kiezen, dan vervalt de actie voor die pagina.

## Een eigen programma of module

Kan iets niet met regels, dan kan een programma op je computer het doen.

> Een programma of module draait met jouw rechten en kan dus alles wat jij ook kunt. Gebruik alleen iets dat je begrijpt en vertrouwt.

### Programma

Vul onder "Programma" het programma en de "Argumenten" in. Voor elke pagina krijgt het de wikitekst als invoer en geeft het de nieuwe wikitekst terug, in UTF-8. Een voorbeeld in Python:

```python
import sys
sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8")
text = sys.stdin.read()
new = text.replace("definately", "definitely")
if new == text:
    print("skip: nothing to do", file=sys.stderr)
else:
    print("summary: spelling", file=sys.stderr)
sys.stdout.write(new)
```

Programma: `python`. Argumenten: `"C:\scripts\edit.py" "%%title%%"`.

- Een regel `skip: reden` in de foutuitvoer slaat de pagina over. `summary: tekst` beschrijft de bewerking.
- Staat `%%file%%` in de argumenten, dan zet de app de tekst in een bestand op die plaats en leest ze het daarna weer.
- Een programma krijgt 60 seconden per pagina.
- Bevat een titel een teken dat een opdrachtregel (zoals cmd of PowerShell) als opdracht kan uitvoeren, dan start de app het programma niet.
- Uit een bestand dat je importeert, neemt de app nooit een programma over.

### Module voor AutoWikiBrowser

Heb je een module in C# of Visual Basic, plak de code dan in "Module voor AutoWikiBrowser (C# of Visual Basic)" en vink "Deze module op elke pagina uitvoeren" aan.

- Een fout in de code zie je met "Uitproberen", met het regelnummer.
- Een C#-module kan de meest gebruikte functies van AWB zelf (WikiFunctions) gebruiken. Voor andere, en voor Visual Basic, zet je bovenaan een regel met de plaats van dat bestand, zoals `// reference: C:\AWB\WikiFunctions.dll`. Zie [Modules](overstappen-van-autowikibrowser.md#modules).
- Reken op ongeveer een seconde extra per pagina.
- Op Windows werkt dit meteen. Op macOS en Linux moet PowerShell geïnstalleerd zijn.

## Pagina's overslaan of aanmaken

Onder "Pagina's overslaan" bepaal je welke pagina's niet aan de beurt komen.

**Op tekst:** "Alleen als de pagina dit bevat" en "Niet als de pagina dit bevat". Daarbij horen drie vinkjes: of het reguliere expressies zijn, of hoofdletters tellen, en of de app in het resultaat zoekt in plaats van in de oude tekst.

**Op sjabloon:** onder "Met een van deze sjablonen, één per regel" staan bij een nieuwe taak op de Nederlandstalige Wikipedia al Meebezig, In gebruik, Wiu, Wiu2 en Nuweg, en op de Engelstalige "In use" en "Under construction".

**Op grootte en tijd:** "Door iemand anders bewerkt in de laatste uren", "Korter dan (tekens)" en "Langer dan (tekens)". Nul betekent geen grens.

**Op soort pagina:** doorverwijzingen, doorverwijspagina's en "Pagina's zonder links overslaan". De eerste twee staan standaard aan. De wiki zelf zegt welke pagina's doorverwijspagina's zijn.

**Op resultaat:**

| Vinkje | Wanneer nuttig |
|---|---|
| "Overslaan als er alleen kleine of cosmetische wijzigingen zijn" | staat standaard aan |
| "Overslaan als er alleen vaste correcties zijn" | als die maar bijzaak zijn |
| "Overslaan als zoeken en vervangen niets wijzigde" | als je regels het doel zijn |
| "Overslaan als de spellinglijst niets wijzigde" | |
| "Overslaan als alleen spaties en regeleinden veranderen" | |
| "Overslaan als alleen hoofdletters veranderen" | |
| "Pagina's overslaan waarin Tekst nakijken geen fouten vindt" | om alleen pagina's met opmaakfouten te zien |

**Pagina's met `{{nobots}}`** slaat de app over. Zet dat alleen uit als je dat mag. Pagina's met `{{in use}}` slaat ze altijd over.

**Pagina's aanmaken:** kies bij "Pagina's die niet bestaan" "Ook aanmaken" of "Alleen pagina's aanmaken, bestaande overslaan". De tekst komt uit "Tekst vooraan" en "Tekst achteraan".

## Samenvatting

Bij "Bewerkingssamenvatting" schrijf je wat er op Wikipedia bij de bewerking komt. `%%actions%%` wordt de lijst met uitgevoerde wijzigingen. Laat je het veld zo, dan staat er bijvoorbeeld "definately → definitely". Je kunt combineren: `Spelling: %%actions%%`. Met "Als kleine bewerking markeren" is elke bewerking klein.

## Regels uitproberen

Onderaan probeer je de taak zonder iets op te slaan.

1. Vul een "Paginatitel" in en klik op "Tekst van deze pagina ophalen". Of klik op een van de titels bij "Uit je lijst:". Je kunt ook zelf tekst typen bij "Voorbeeldtekst".
2. Klik op "Uitproberen".
3. Je ziet het verschil, de samenvatting en waarschuwingen, of de reden waarom de pagina overgeslagen zou worden.

Dode links, doorverwijspagina's en de AI-opdracht doen hier niet mee.

## De volgorde

De app voert alles uit in deze volgorde. Elke stap werkt op het resultaat van de vorige:

1. programma, dan module
2. regels van "Zoeken en vervangen"
3. spellinglijst
4. vaste correcties
5. sjabloonacties, dan bestanden
6. categorieën: vervangen, verwijderen, toevoegen
7. tekst vooraan, dan tekst achteraan
8. regels met "Pas na alle andere stappen van de taak"
9. dode links
10. AI-opdracht
11. links naar doorverwijspagina's

## Wat kan er misgaan?

- **Elke pagina wordt overgeslagen.** Vaak staat er een vinkje aan dat niet past, zoals "Overslaan als zoeken en vervangen niets wijzigde" zonder regels. De app waarschuwt daarvoor in het rood.
- **"Het programma was niet klaar binnen 60 seconden."** Het programma wacht misschien op invoer. Laat het de tekst van standaardinvoer lezen.
- **"Het programma gaf geen UTF-8-tekst terug."** Stel in je script de uitvoer in op UTF-8.
