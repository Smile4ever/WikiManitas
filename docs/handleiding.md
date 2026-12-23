# Handleiding van WikiManitas

Uitgebreide uitleg in het Nederlands. Installeren staat in de [README](../README.md) (Engels), bouwen en testen in [development.md](development.md) (Engels).

## Eerste gebruik

1. Vul bij Instellingen je botgebruikersnaam en botwachtwoord in (Speciaal:BotWachtwoorden).
2. Kies de AI-route, als je AI wilt gebruiken:
   - **Claude Code:** installeer het zelf en voer `claude auth login` uit. De app start `claude -p` en ziet je aanmeldgegevens niet.
   - **Anthropic API:** vul een sleutel in. API-tegoed van je Claude-abonnement werkt met een sleutel van de gekoppelde Console-organisatie.
   - Je kunt de API ook laten overnemen als Claude Code zijn limiet bereikt. Dat staat standaard uit.
3. Werk eerst in proefmodus. Die staat standaard aan en publiceert niets.

Botwachtwoord en API-sleutel staan in de sleutelbos van je systeem.

## Nieuwe versies

De app kijkt één keer per dag op GitHub of er een nieuwere versie is en meldt dat op het startscherm. Ze downloadt en installeert niets zelf. Uitzetten kan bij Instellingen, onder "Over WikiManitas".

## Startscherm en tabbladen

De app vraagt bij het opstarten wat je wilt doen. Elk onderdeel opent in een tabblad; `+` of Ctrl+T toont het startscherm opnieuw. Je tabbladen van de vorige keer staan ernaast.

Alleen het zichtbare tabblad is geladen. De andere onthouden enkel hun plaats; teksten en concepten staan in de database. In een test met 25 grote pagina's kwam er per tabblad ongeveer 1,5 MB bij.

### Andere wiki's

Elk nieuw tabblad begint op je standaardwiki (het API-adres bij Instellingen, normaal nl.wikipedia.org). Op het startscherm kies je voor dat tabblad een andere wiki, of voeg je er een toe met een taalcode (`fr`) of adres (`commons.wikimedia.org`). Alleen wiki's van Wikimedia worden aanvaard. Het tabblad krijgt een merkje, en rechtsboven staat op welke wiki je publiceert.

De wiki hoort bij de taak of pagina zelf en verandert niet meer. Plak je een adres van een andere wiki, dan weigert de app dat.

| Werkt op elke wiki | Alleen op de standaardwiki |
|---|---|
| botwijzigingen, vandalismebestrijding, losse pagina's, sjabloonhulp, Wikidata-gegevens in de editor, IABot | nieuw artikel, vertalen, artikelen beoordelen, labels op Wikidata aanvullen, verouderde zinnen, zelf dode links herstellen, correcties voor Nederlandse tekst |

- Bottoestemming geldt per wiki. Botwijzigingen op een andere wiki worden pas opgeslagen als je bij Instellingen bevestigt dat je bot daar toestemming heeft.
- Samenvattingen die de app zelf maakt, zijn op een andere wiki in het Engels. Bij terugdraaien gebruikt ze de standaardtekst van die wiki. Je kunt ze altijd aanpassen.
- De risicoscore bij vandalisme bestaat alleen voor Wikipedia's.

### Talen

Nederlands, Engels, Chinees, Hindi, Spaans, Arabisch, Frans, Bengaals, Portugees, Indonesisch en Urdu. Kies de taal op het startscherm of bij Instellingen; standaard volgt de app je systeem. Arabisch en Urdu lopen van rechts naar links, wikitekst blijft van links naar rechts.

Op de standaardwiki zijn artikeltekst, bewerkingssamenvattingen en berichten aan gebruikers altijd Nederlands, welke taal je ook kiest. De uitleg van de AI volgt de taal van de app. De vertalingen zijn gemaakt met AI en niet nagelezen door moedertaalsprekers. Zeldzame foutmeldingen staan nog in het Nederlands.

### Twee accounts

Botwijzigingen en verouderde zinnen gaan via je **botaccount**. Losse pagina's, vandalismebestrijding en berichten gaan via je **hoofdaccount**, altijd zonder botvlag. Vul je geen hoofdaccount in, dan gebruikt de app overal het botaccount. De noodrem geldt niet voor een apart hoofdaccount.

## Botwijzigingen

1. **Lijst:** haal pagina's op uit een categorie, zoekopdracht, sjabloon, links, externe link, bijdragen, titelbegin, nieuwe pagina's, recente wijzigingen, je volglijst, een onderhoudslijst van Wikipedia of een databasedump. Of plak titels.
2. **Bewerkingen:** kies wat er op elke pagina moet gebeuren.
3. **Beoordelen:** laat voorstellen berekenen. F1 toont alle sneltoetsen.

Onafgewerkte aanpassingen blijven bewaard als je van pagina of scherm wisselt of de app sluit. In de lijst staat er dan "Concept" bij. Wijzig je de taak, dan houden pagina's met een concept hun berekende voorstel; kies "Opnieuw berekenen" om het concept te laten vallen.

### Terugdraaien

Open een pagina onder "Gepubliceerd" en kies "Terugdraaien". Dat lukt alleen als latere bewerkingen niet in de weg zitten. Het werkt ook terwijl de noodrem opstaat, maar niet in proefmodus. Met "Alles terugdraaien" maak je alle bewerkingen van een taak ongedaan.

### Inzicht

De stap "Inzicht" toont per regel of onderdeel hoe vaak je het ongewijzigd goedkeurde, aanpaste, afkeurde of terugdraaide. Geef bij afkeuren een reden op: de AI krijgt je zes recentste afkeuringen en aanpassingen als voorbeeld mee. Je kunt dat per taak uitzetten.

### Dode links

De app controleert links in `{{Citeer web}}` en, als je dat aanvinkt, ook gewone externe links en voetnoten met alleen een adres. Dood is: HTTP 404 of 410, of een diep adres dat naar een start- of foutpagina doorstuurt. In dat laatste geval krijg je een waarschuwing om het na te kijken. Een site die niet reageert, wordt gemeld maar niet aangepast.

### Lijsten vergelijken

Kies bij "Wat met de resultaten?" of een bron de lijst aanvult, beperkt of inkort. Voorbeeld: haal categorie A op, en haal daarna sjabloon B op met "Uit de lijst halen". Je kunt ook vergelijken met een andere taak, sorteren, splitsen en exporteren.

### Probleemlijst

Kies bij stap 1 "Probleemlijst (wikipagina)" en geef de titel of het adres van een pagina met werk, eventueel met een kopje. De app neemt de eerste link van elke regel met `*` of `#` en van elke tabelrij; doorgestreepte regels slaat ze over. De rest van de regel verschijnt als "Probleem" bij het beoordelen en gaat mee naar de AI, bijvoorbeeld met de opdracht "Los het vermelde probleem op als dat zeker kan".

"Lijst bijwerken" voegt nieuwe punten toe en haalt verdwenen punten weg die je nog niet behandelde. Met "Van de lijst halen" of "Doorstrepen" maakt de app een voorstel om gepubliceerde pagina's op de wikipagina af te vinken. Ook dat keur je zelf goed.

### Databasedump

Download een bestand met "pages-articles" in de naam van https://dumps.wikimedia.org/nlwiki/. Uitpakken is niet nodig. Een dump is altijd wat ouder dan Wikipedia; de app rekent daarom op de huidige tekst. Gebruik hiervoor een geïnstalleerde versie; de snelle ontwikkelbuild is veel trager.

### Zoeken en vervangen

Onder "Meer" stel je per regel voorwaarden, herhaling en een sjabloon in. Een subregel werkt alleen op de tekst die de regel erboven vindt. Laat "Vervang door" daar leeg om die tekst zelf te behouden.

### Doorverwijspagina's

De app toont elke link naar een doorverwijspagina met zijn zin en de mogelijke pagina's. De AI kan een keuze voorstellen; alleen titels die op de doorverwijspagina staan, tellen.

### Overstappen van AWB

- Importeer een AWB-instellingenbestand: de gewone zoek-en-vervangregels worden overgenomen. Geavanceerde regels, C#-modules en andere instellingen niet; de app meldt het als er geavanceerde regels ontbreken.
- Spellingregels (`<Typo>`) laad je van een wikipagina of uit een bestand. .NET-patronen die hier niet werken, worden overgeslagen en geteld.
- `$1`, `${naam}` en `%%title%%`, `%%pagename%%`, `%%fullpagename%%` en `%%namespace%%` werken.
- Automatisch opslaan, plug-ins, en pagina's verplaatsen, verwijderen of beveiligen bestaan bewust niet.

## Vandalismebestrijding

1. Haal recente wijzigingen op, van alle artikelen of van je volglijst. Vink "Live volgen" aan om elke minuut aan te vullen.
2. De app sorteert op de risicoscore van Wikimedia (Lift Wing, `revertrisk-language-agnostic`). Die score zit er vaak naast.
3. Laat de AI de verdachte wijzigingen uitleggen, als je dat wilt.
4. Jij beslist. Terugdraaien geldt voor alle opeenvolgende wijzigingen van die gebruiker, en lukt alleen als er intussen niets veranderde.

Na een terugdraaiing kun je de maker een bericht sturen. Je leest en verstuurt het zelf. De app waarschuwt als je dezelfde pagina binnen 24 uur al terugdraaide.

Wikimedia bouwt adressen op api.wikimedia.org geleidelijk af. Werkt de score niet meer, pas dan het adres aan bij Instellingen.

**Quarry:** kies bij stap 1 "Zoekopdracht op Quarry" en plak het adres of nummer, zoals `https://quarry.wmcloud.org/query/12345`. Klik op "Resultaat bekijken": je ziet wanneer de zoekopdracht liep, over welke database ze gaat en welke kolommen er zijn. `page_title` wordt vanzelf de pagina en `page_namespace` de naamruimte; heet de kolom anders, kies ze dan zelf. Je kunt de pagina's toevoegen, of je lijst ermee versmallen.

De andere kolommen zie je bij het beoordelen. Met `%%quarry:kolom%%` gebruik je de waarde ook in je wijzigingen: in sjabloonparameters, zoek-en-vervangregels, categorieën, de tekst vooraan of achteraan en de AI-opdracht. Heeft een pagina daar geen waarde, dan vervalt die wijziging voor die pagina. Staat een pagina meer dan eens in het resultaat, dan telt de waarde van de eerste rij; bij het beoordelen zie je hoogstens tien rijen.

Onder "Zoekopdracht maken voor Quarry" stelt de app de SQL op. Met "Uitvoeren op Quarry" opent Quarry in een apart venster, met de zoekopdracht en de database ingevuld. Je meldt je daar aan met je Wikimedia-account en klikt zelf op "Submit Query"; de app klikt nooit in jouw plaats en ziet je wachtwoord niet. Is de zoekopdracht klaar, dan staat het resultaat in de app. Met "Opnieuw uitvoeren op Quarry" haal je verse gegevens op. Is de zoekopdracht van iemand anders, klik dan eerst op "Fork" voor je eigen kopie. Wat je op Quarry uitvoert, is daar openbaar onder je gebruikersnaam. Lukt het invullen niet, gebruik dan "Zoekopdracht kopiëren". Afvinken kan niet.

## Linkonderhoud en IABot

- **Zelf nakijken:** de app zoekt dode links en archiefversies en maakt voorstellen.
- **InternetArchiveBot:** opent IABot in een apart venster met de titels ingevuld. Je meldt je daar aan en start hem zelf. IABot slaat op zonder voorstel vooraf; daarom kan het niet in proefmodus. IABot verwerkt één pagina niet via zijn API, vandaar het venster.
- **Nakijken wat er wijzigde** toont welke pagina's veranderden sinds je IABot opende.

## Eén pagina bewerken

Editor met zoeken en vervangen (Ctrl+F), opmaak opruimen, dode links herstellen en een vrije opdracht voor de AI. Alles komt eerst in je tekst; Ctrl+Z maakt het ongedaan. Bewerkte iemand de pagina intussen, dan blijft je tekst staan en vergelijkt de app met de nieuwste versie.

Bestaat de pagina nog niet, dan kun je ze hier aanmaken.

### Sjabloonhulp

Knop "Sjabloon" boven de editor. Zet de cursor in een sjabloon om het bij te werken, of typ een naam om een nieuw in te voegen. De parameters komen uit TemplateData, met uitleg, verplichte velden en keuzelijsten. Heeft het sjabloon geen documentatie, dan leest de app de namen uit de code. Voor bekende parameters stelt ze waarden van Wikidata voor.

## Nieuw artikel

Alles komt samen in één tekst:

- **AI-chat:** vraag bronnen, een eerste versie of een wijziging. Je neemt een voorstel over of niet. De AI gebruikt alleen bronnen die jij toevoegde; de app meldt getallen die in geen enkele bron staan en verwijdert verzonnen voetnoten.
- **Zelf schrijven:** met opzet, voetnoten uit je bronnenlijst, sjabloonhulp en voorbeeld.
- **Vertaling:** nagekeken secties uit een andere taal zet je in dezelfde tekst.

Plaatsen kan in je kladblok of als artikel. Voor een artikel bevestig je dat je de hele tekst met de bronnen vergeleek.

## Wikidata

- **Nakijken:** geef een lijst artikelen. De app toont welke geen item, Nederlands label of Nederlandse beschrijving hebben. Je vult ze aan, met AI-voorstellen als je wilt, en bewaart per regel.
- **Als bron voor een takenlijst:** voorwaarden zoals `P27=Q31; P18=` of een eigen SPARQL-query.
- **In sjablonen:** `%%wikidata:P569%%` vult in een botbewerking de waarde van Wikidata in. Staan er meerdere, dan telt de recentste of wat niet voorbij is. Kan de app niet kiezen, dan slaat ze de actie over.
- **In de editor:** de knop "Wikidata" toont elke waarde met datum en bron. "Met voetnoot" zet de bron mee in het artikel. "Overgenomen van Wikipedia" telt niet als bron.
- **Vergelijken met de infobox:** zet elk herkend veld naast het item. Per veld kies je of de waarde van Wikidata in het artikel komt, of die van het artikel op Wikidata. Vanuit de lijst bij "Nakijken" open je dit met "Infobox vergelijken".
- **Uitspraak toevoegen:** kies een eigenschap, waarde, datum en een bron uit de voetnoten van het artikel. Een bron is verplicht, behalve bij afbeeldingen, "is een", de eigen website en identificatienummers. Coördinaten, datums van voor 1583 en getallen met een onbekende eenheid doe je op Wikidata zelf. Staat er al een oudere waarde, dan kun je een nieuw getal met datum voorrang geven; de oude waarde blijft staan.
- **Nieuw item:** pas nadat je zegt wat het is (mens, gemeente, film). De app zoekt eerst op naam in twee talen en op dezelfde titel in vier andere Wikipedia's. Een nieuw item kun je niet terugdraaien.
- **Botsingen en terugdraaien:** staat er intussen iets anders, dan overschrijft de app niets. Elke bewerking van een bestaand item draai je terug vanuit het Logboek.
- Schrijven op Wikidata kan alleen vanuit de standaardwiki en gebeurt altijd per stuk, na een klik.

## Artikelen beoordelen en verbeteren

1. Geef titels, of haal ze uit een categorie, Quarry of een taak. Hoogstens 200 per keer.
2. "Nakijken" zoekt zonder AI: alinea's zonder voetnoot, verouderde zinnen, een korte inleiding, lange alinea's, onderhoudssjablonen en een ontbrekende afbeelding, infobox, categorie of Wikidata-koppeling. Dode links kun je erbij aanvinken. De artikelen met de meeste werkpunten staan eerst.
3. "Ook door de AI laten nakijken" kijkt naar neutraliteit, structuur, leesbaarheid, tegenspraak en ontbrekende onderdelen. Punten met een citaat dat niet in het artikel staat, laat de app weg.
4. "Verbeteren" opent de editor met de werkpunten ernaast. Per punt toon je de plaats, vraag je een AI-voorstel of open je het passende hulpmiddel. Publiceren doe je zelf.

De app geeft geen cijfer en controleert geen feiten. Waar een bron nodig is, biedt ze geen AI-voorstel aan. Dit onderdeel werkt alleen op de standaardwiki.

## Artikel vertalen

1. Geef het adres of de titel van een artikel in een andere taal.
2. De app zet zonder AI om wat dat kan: links naar Nederlandse artikelen, categorieën, afbeeldingen, `cite web` en andere Engelse, Duitse en Franse bronsjablonen, en datums in bronnen. Wat ontbreekt op nlwiki staat onder "Niet overgenomen".
3. Vertaal per sectie zelf, of vraag een AI-ontwerp. Voetnoten en sjablonen gaan niet door de AI. De app meldt afwijkende getallen, ontbrekende voetnoten en verzonnen links.
4. Vink elke sectie aan als je ze met de bron vergeleek. Pas dan kun je ze als artikel plaatsen; in je kladblok kan het altijd, met uitgeschakelde categorieën.

De verplichte bronvermelding (`{{Bronvermelding anderstalige Wikipedia}}` met versie en datum) komt er vanzelf bij. Nlwiki heeft geen overeenstemming over AI-teksten en kan zulke artikelen verwijderen: lees `Wikipedia:AI en Wikipedia`. De samenvatting vermeldt daarom een AI-ontwerp.

## Logboek

Alles wat je vanuit de app publiceerde, met een link naar de wijziging en een knop om terug te draaien. Bewerkingen door IABot en berichten op overlegpagina's staan er niet in.

## Verouderde zinnen

Zoekt zinnen zoals "momenteel" en "zal in 2009" in je categorieën of in een databasedump. De AI stelt per zin een bijgewerkte of tijdvaste versie voor.

## Beveiligingen

- Er wordt alleen opgeslagen na een klik, één pagina tegelijk. Voor botwijzigingen geldt een instelbare pauze.
- Is een pagina intussen gewijzigd, dan wordt er niets opgeslagen en wordt het voorstel opnieuw berekend.
- Noodrem: schrijft iemand op de overlegpagina van je account, dan stopt het opslaan tot je het bericht als gelezen markeert.
- Pagina's met `{{nobots}}` of `{{meebezig}}` worden overgeslagen.
- Claude Code krijgt alleen webzoeken: geen bestanden, opdrachten, hooks of MCP-servers.
- Een AI-wijziging telt alleen als de oude tekst precies één keer voorkomt.
- Archiefversies komen van de Wayback Machine. Zonder archiefversie verandert er niets.
- AI-verbruik: stel bij Instellingen een grens in tokens of dollar per ronde in. De controle gebeurt na elke pagina of zin. Voor bedragen via de API vul je zelf de prijs van je model in.
