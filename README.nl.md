<img src="merk/logo.svg" width="96" alt="">

# WikiManitas

**handy tools for Wikipedia editors**

*[English](README.md)*

Desktopapp (Tauri 2, Svelte 5, Rust) om veel Wikipedia-pagina's na elkaar te verbeteren, als alternatief voor AutoWikiBrowser. Je bekijkt elke wijziging voor ze wordt opgeslagen.

## Starten

Nodig: Rust, Node 20.19+ of 22.12+ en de [systeemvereisten van Tauri](https://v2.tauri.app/start/prerequisites/).

```
npm install
npm run quick      # snelle build zonder installer: src-tauri/target/debug/wikimanitas
npm start          # ontwikkelmodus met automatisch herladen
npm run release    # volledige release met installer
```

## Eerste gebruik

1. Vul bij Instellingen je botgebruikersnaam en botwachtwoord in (Speciaal:BotWachtwoorden).
2. Kies de AI-route, als je AI wilt gebruiken:
   - **Claude Code:** installeer het zelf en voer `claude auth login` uit. De app start `claude -p` en ziet je aanmeldgegevens niet.
   - **Anthropic API:** vul een sleutel in. API-tegoed van je Claude-abonnement werkt met een sleutel van de gekoppelde Console-organisatie.
   - Je kunt de API ook laten overnemen als Claude Code zijn limiet bereikt. Dat staat standaard uit.
3. Werk eerst in proefmodus. Die staat standaard aan en publiceert niets.

Botwachtwoord en API-sleutel staan in de sleutelbos van je systeem.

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

Kies bij stap 1 "Probleemlijst (wikipagina of Quarry)" en geef de titel of het adres van een pagina met werk, eventueel met een kopje. De app neemt de eerste link van elke regel met `*` of `#` en van elke tabelrij; doorgestreepte regels slaat ze over. De rest van de regel verschijnt als "Probleem" bij het beoordelen en gaat mee naar de AI, bijvoorbeeld met de opdracht "Los het vermelde probleem op als dat zeker kan".

"Lijst bijwerken" voegt nieuwe punten toe en haalt verdwenen punten weg die je nog niet behandelde. Met "Van de lijst halen" of "Doorstrepen" maakt de app een voorstel om gepubliceerde pagina's op de wikipagina af te vinken. Ook dat keur je zelf goed.

### Databasedump

Download een bestand met "pages-articles" in de naam van https://dumps.wikimedia.org/nlwiki/. Uitpakken is niet nodig. Een dump is altijd wat ouder dan Wikipedia; de app rekent daarom op de huidige tekst. Gebruik de releaseversie (`npm run release`), want de snelle build is hiervoor veel trager.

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

**Quarry:** plak het adres van een query, zoals `https://quarry.wmcloud.org/query/12345`. De app leest het laatste resultaat: `page_title` wordt de pagina, `page_namespace` de naamruimte, en de andere kolommen zie je bij het beoordelen. Voer de query op Quarry zelf opnieuw uit om verse gegevens te krijgen. Afvinken kan daar niet.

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

## Installers zonder eigen computer

Zet de map op GitHub en start onder Actions de workflow "Installers". Die bouwt voor Windows, macOS en Linux. De installers zijn niet ondertekend, dus Windows en macOS waarschuwen bij het openen.

## Testen

```
cd src-tauri && cargo test --lib
npm run quick && TAURI_DRIVER=tauri-driver python3 test/e2e.py
```

De tweede test bedient de echte app tegen `test/nep_server.py`. Nodig: `tauri-driver`, `WebKitWebDriver` (Linux) en `claude` in je PATH. Er gaat niets naar Wikipedia of Anthropic.

## Vertalen van de app

De Nederlandse tekst in de code is de sleutel; bij het bouwen haalt `i18n-plugin.js` de teksten uit de schermen. De vertalingen staan in `src/talen/<code>.json`. `node sleutels.mjs` meldt per taal wat ontbreekt. Meldingen uit de Rust-kern die vertaald worden, staan in `i18n-kern.txt`. Zet tekst voor Wikipedia in `nl(...)`, dan blijft ze Nederlands.

## Code

| Bestand | Taak |
|---|---|
| `werkbank.rs` | taken, wachtrij, berekenen en goedkeuren |
| `regels.rs` | zoek en vervang, correcties, categorieën, AWB-import |
| `sjablonen.rs` | sjablonen, parameters en bestanden |
| `doorverwijs.rs` | links naar doorverwijspagina's |
| `dump.rs`, `bz2.rs` | databasedump doorzoeken, uitpakken op alle kernen |
| `probleemlijst.rs` | werklijsten op een wikipagina lezen en afvinken |
| `vandaal.rs` | recente wijzigingen, risicoscore, AI-oordeel, terugdraaien |
| `vertaal.rs` | artikelen uit een andere taal omzetten, vertalen en plaatsen |
| `beoordeling.rs` | werkpunten van een artikel, met en zonder AI |
| `artikel.rs` | nieuw artikel: bronnen, chat, voorstellen en plaatsen |
| `wikidata.rs` | items, labels, SPARQL en waarden voor sjablonen |
| `wdschrijf.rs` | schrijven op Wikidata, terugdraaien en de infobox vergelijken |
| `sjabloonhulp.rs` | parameters uit TemplateData of code |
| `iabot.rs` | venster van InternetArchiveBot |
| `links.rs` | dode links en archiefversies |
| `scan.rs` | verouderde zinnen en beschermde delen herkennen |
| `wiki.rs` | MediaWiki API: lijsten, lezen, opslaan |
| `ai.rs`, `claude_code.rs` | de twee AI-routes |
| `bron.rs`, `voorstel.rs` | citaatcontrole, voetnoot, waarschuwingen |
| `db.rs` | SQLite |
