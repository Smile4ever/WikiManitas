# Veiligheid, privacy en reservekopieën

- [Hoe de app je beschermt](#hoe-de-app-je-beschermt)
- [De noodrem](#de-noodrem)
- [Wat staat waar?](#wat-staat-waar)
- [Wat gaat naar wie?](#wat-gaat-naar-wie)
- [Wat is openbaar?](#wat-is-openbaar)
- [Reservekopieën](#reservekopieën)
- [Alles verwijderen](#alles-verwijderen)

## Hoe de app je beschermt

**Tegen vergissingen**

- Er wordt alleen opgeslagen na een klik, één pagina tegelijk. De enige uitzondering is "Automatisch opslaan", dat je zelf start.
- Tussen twee bewerkingen zit een pauze, standaard vijf seconden. Je stelt ze in onder "Publiceren".
- Is een pagina intussen gewijzigd, dan wordt er niets opgeslagen en wordt het voorstel opnieuw berekend. Bij één pagina voegt de app beide bewerkingen samen als ze op verschillende plaatsen staan; jij kijkt na en publiceert opnieuw.
- Botwijzigingen slaan pagina's met `{{nobots}}` of `{{meebezig}}` over, en ook doorverwijspagina's. Dat laatste kun je uitzetten. Bij één pagina krijg je bij `{{meebezig}}` alleen een waarschuwing.
- Zonder archiefversie verandert er niets aan een dode link.

**Tegen de AI**

- De AI kan niet publiceren, je bestanden niet lezen en geen programma's starten. In een gesprek kan ze via de app openbare pagina's van Wikimedia-wiki's en webpagina's lezen, zonder je aanmelding en nooit in je lokale netwerk. Verder krijgen Claude Code en Codex alleen webzoeken en een hulpmiddel van de app voor archieflinks.
- Wat de AI in een gesprek voorstelt, zoals een bericht, gebeurt pas als je klikt. Je ziet eerst de volledige tekst.
- Een wijziging van de AI telt alleen als de oude tekst precies één keer voorkomt.

**Tegen anderen**

- Wachtwoorden en sleutels staan in de sleutelbos van je systeem.
- Programma's en modules uit een bestand van iemand anders worden weggelaten of uitgezet, tot je ze zelf aanzet.
- Voorbeelden van pagina's bevatten geen scripts. Websites openen in je browser, niet in de app. Uitzonderingen zijn Quarry, dat een eigen venster heeft, en IABot, dat een tab heeft. Die websites kunnen niets van de app gebruiken.
- Adressen uit een artikel of van de AI haalt de app alleen op als ze op het openbare internet staan, niet in je eigen netwerk.

> Een programma of module die je zelf aanzet, draait met jouw rechten. Gebruik alleen iets dat je vertrouwt.

## De noodrem

Schrijft iemand op de overlegpagina van je account voor botwijzigingen, dan stopt het opslaan. Bovenaan verschijnt wie schreef, met "Overlegpagina openen" en "Gelezen, verdergaan". Zo kan iedereen je bot stoppen als er iets misgaat. Terugdraaien blijft intussen mogelijk.

De noodrem geldt niet voor je bewerkingen met de hand. Uitzetten kan onder "Publiceren", maar op veel wiki's is zo'n noodrem verplicht voor bots.

## Wat staat waar?

| Wat | Waar |
|---|---|
| taken, lijsten, concepten, logboek, instellingen, AI-verbruik | het bestand `wikimanitas.db` in de map van de app |
| reservekopieën | de map `backups` daarnaast |
| botwachtwoorden, toestemming via de browser, API-sleutel, aanmeldingen bij een website via een extensie | de sleutelbos: Windows-referentiebeheer, Sleutelhanger op macOS, of de geheimendienst van je Linux-systeem |
| je eigen stukjes tekst, laatste redenen, geluid, breedte van de kolom | de opslag van het venster. Ze zitten niet in een reservekopie |
| wat je exporteert | je map met downloads |
| het gesprek met de AI in de editor en in AI-chat | in de database, tot je het gesprek verwijdert |
| het gesprek bij een nieuw artikel | in de database, tot je het artikel verwijdert |

De map van de app heet `org.itsafeature.WikiManitas`:

- **Windows:** in `%APPDATA%`
- **macOS:** in `~/Library/Application Support`
- **Linux:** in `~/.local/share`

De database is niet versleuteld. Wie op je computer in je account kan, kan ze lezen. Er staan geen wachtwoorden in.

## Wat gaat naar wie?

De app heeft geen eigen server en verzamelt geen statistieken. Ze praat met deze diensten:

| Dienst | Wanneer | Wat |
|---|---|---|
| Wikipedia en andere wiki's van Wikimedia | altijd | wat je opvraagt en publiceert. In elke vraag staan de naam en versie van de app en, als je een account hebt, je gebruikersnaam. Zo wil Wikimedia het |
| Wikidata, Wikimedia Commons, Citoid, Lift Wing | bij Wikidata, afbeeldingen, voetnoten, de risicoscore en de klasse van een artikel | je zoekvraag, het adres van de bron, of het nummer van een wijziging |
| Quarry, IABot | als je ze opent | wat je daar zelf doet |
| Check Wikipedia, een webpagina als bron | als je die bron kiest | het adres dat je opvraagt |
| websites uit bronnen | bij dode links, bronnen lezen, citaten controleren, en als de AI in een gesprek een webpagina leest | de app bezoekt die pagina, zoals een browser zou doen |
| Internet Archive | bij dode links en archieflinks | het adres van de bron |
| GitHub | één keer per dag, als dat aanstaat | niets over jou. De app leest het nummer van de nieuwste versie, en downloadt ze als dat aanstaat |
| addons.mozilla.org, greasyfork.org | als je "Catalogus" opent in de instellingen, en als je er daar een installeert | niets over jou. De app vraagt de extensies van haar catalogus op, in je taal |
| websites van een extensie | als je er een installeerde die internet gebruikt | wat de extensie stuurt, mogelijk met de tekst van de pagina, en je aanmelding bij die website als je je daar via de extensie hebt aangemeld. Je ziet de websites voor je ze installeert |
| Google, Bing of DuckDuckGo | als je er een lijst mee maakt | wat je zoekt. De zoekopdracht opent in een venster van de app, met de voorwaarden van die zoekmachine |
| Anthropic of OpenAI, wat je koos | alleen als je AI gebruikt | zie hieronder |

Elke dienst ziet, zoals bij elk internetverkeer, je IP-adres.

### Wat krijgt de AI?

| Onderdeel | Wat er meegaat |
|---|---|
| AI-opdracht in een taak | je opdracht, de titel en wikitekst van de pagina, het probleem uit een probleemlijst, en je laatste afkeuringen en aanpassingen met reden, als dat aanstaat |
| AI-chat | je vraag, het gesprek tot dan toe, de naam van je account, de wiki, en wat de AI daar opzoekt: pagina's, overlegpagina's, gebruikersnamen, bijdragen, logboeken en webpagina's. Vanuit Vandalismebestrijding ook de pagina, de bewerking en de gebruikersnaam |
| AI vragen in de editor | je vraag, de tekst, het gesprek tot dan toe, de laatste bewerkingen van de pagina met de gebruikersnamen, tijden, samenvattingen en gewijzigde regels, en wat de AI op de wiki en op webpagina's opzoekt |
| Zoekopdracht voor Quarry | je beschrijving, de wiki, de zoekopdracht tot dan toe en de fout van Quarry, en wat de AI op de wiki en op webpagina's opzoekt |
| Vandalisme | titel, samenvatting en de gewijzigde regels. Niet de gebruikersnaam, tenzij die in de samenvatting of tekst staat |
| Volglijst | om te sorteren: de titels, gebruikersnamen, samenvattingen en gewijzigde regels. Om te kiezen wat weg kan: wat je wilt houden, en de titels die je volgt. Je volglijst is verder privé |
| Nieuw artikel | je tekst, de inhoud van je bronnen en het gesprek |
| Vertalen | de sectie, zonder voetnoten en sjablonen |
| Artikelen beoordelen | titel en wikitekst |
| Verouderde zinnen | titel, alinea en zin |

Met Claude Code of Codex gaat dat via het programma op je computer, met de API rechtstreeks. Het komt bij Anthropic terecht, bij OpenAI als je Codex of hun API koos, of bij OpenRouter en de maker van het model als je dat koos; met een model op je eigen computer (Ollama) blijft het daar, en hun voorwaarden gelden. De app vraagt OpenAI om het gesprek niet te bewaren (`store: false`). Zet geen privégegevens in een opdracht.

Koos je "Geen AI", dan wordt er niets verstuurd.

## Wat is openbaar?

- Alles wat je publiceert, met je gebruikersnaam en het tijdstip. Ook na terugdraaien blijft het in de geschiedenis staan.
- Een bedankje.
- Een bericht op een overlegpagina.
- Zoekopdrachten die je op Quarry uitvoert.
- Een nieuwe kopie bij het Internet Archive, ook in proefmodus.

## Reservekopieën

De app maakt elke dag een kopie van je taken, concepten, logboek en instellingen. De laatste zeven blijven bewaard, of de laatste twee als de database groter is dan ongeveer 300 MB. Je vindt ze bij "Instellingen", onder "Opslag".

### Een kopie terugzetten

1. Kies bij "Reservekopie" een datum.
2. Klik op "Deze reservekopie terugzetten" en bevestig met "Ja, vervang wat ik nu heb".

Dat vervangt alles. Van wat je nu hebt, maakt de app eerst ook een kopie, zodat je terug kunt.

### Een kopie op een andere plaats

De dagelijkse kopieën staan op dezelfde schijf. Gaat die stuk, dan ben je alles kwijt. Klik daarom af en toe op "Reservekopie elders opslaan" en kies bijvoorbeeld een externe schijf. Wachtwoorden en sleutels zitten er niet in.

### Een kopie uit een bestand

"Reservekopie uit een bestand gebruiken" neemt taken, concepten en logboek over, maar **niet** de instellingen. Programma's en modules in taken worden uitgezet. Dat is voor je veiligheid: het bestand kan van iemand anders komen.

### Als de database beschadigd is

Dan zet de app bij het starten zelf de laatste goede kopie terug. Het beschadigde bestand blijft bewaard, met `damaged` in de naam.

### De database wordt groot

Met "Oude teksten wissen" haal je de volledige tekst weg van pagina's die je meer dan 30 dagen geleden afhandelde. Terugdraaien blijft mogelijk.

## Alles verwijderen

1. Meld je in de app af bij elk account. Zo verdwijnen de wachtwoorden uit de sleutelbos.
2. Wis bij "Instellingen", onder "AI", je sleutels met "Opgeslagen waarde wissen" en "Opgeslagen sleutels wissen".
3. Sluit de app, verwijder ze, en verwijder de map `org.itsafeature.WikiManitas`.
4. Trek op Wikipedia je botwachtwoord in bij Speciaal:BotWachtwoorden, of je toestemming bij Speciaal:OAuthManageMyGrants.
