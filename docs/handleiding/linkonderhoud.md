# Linkonderhoud

**Waarvoor?** Webpagina's verdwijnen, en dan kan niemand de bron nog nakijken. Hier zoek je dode links en zet je er een archiefversie bij. Dat kan zelf, met voorstellen die je goedkeurt, of met InternetArchiveBot (IABot).

- [Pagina's kiezen](#paginas-kiezen)
- [Zelf nakijken](#zelf-nakijken)
- [Met IABot](#met-iabot)
- [Nakijken wat er wijzigde](#nakijken-wat-er-wijzigde)

## Pagina's kiezen

Plak titels, één per regel. Weet je niet welke, kies dan bij "Hoe wil je kiezen?" een manier:

- "Gemarkeerd met het sjabloon …": pagina's met het sjabloon dat deze wiki gebruikt voor dode links, zoals Dode link. Met "Onderwerp (optioneel)" krijg je alleen pagina's over dat onderwerp.
- "In de categorie …": hetzelfde voor de categorie van deze wiki, zoals Wikipedia:Onbereikbare externe link. Het aantal pagina's staat erbij.
- "Websites met veel dode links, uit het wikiproject": kies een website, met wat het project erover zegt. Alleen op de Nederlandstalige Wikipedia, waar het Wikiproject Linkonderhoud zo'n lijst bijhoudt.
- "Artikelen met veel links, uit het wikiproject": ook alleen op de Nederlandstalige Wikipedia
- "Met links naar een website": vul een adres in, zoals `www.example.org/news`. Zonder pad krijg je ook de subdomeinen. Handig als een website verhuisde of verdween.
- "Gelinkt vanaf een wikipagina, zoals een werklijst": alle artikelen waar die pagina naar linkt
- "Willekeurige artikelen"
- "Over een onderwerp"
- "Uit een categorie en haar ondercategorieën"
- "Pagina's die ik onlangs bewerkte"
- "Mijn volglijst"

Je ziet alleen de manieren die deze wiki heeft. De app zoekt het sjabloon en de categorie op via Wikidata. Onder de knop staan links naar de hulppagina, de categorie en het wikiproject.

Kies "Hoeveel pagina's?" (1 tot 500, standaard 10) en klik op "Pagina's voorstellen". De titels komen in de lijst. Haal weg wat je niet wilt, of klik nog eens voor meer. Je kunt ook de wachtende pagina's van een taak overnemen.

Bij [Artikelen beoordelen](artikelen-beoordelen.md) en [Wikidata](wikidata.md) staat dezelfde hulp, zonder de manieren voor dode links.

## Zelf nakijken

1. Klik op "Dode links zoeken". De app maakt een taak bij Botwijzigingen, genoemd naar de eerste pagina en het aantal andere.
2. Ze controleert de links en zoekt archiefversies bij de Wayback Machine.
3. Je bekijkt en beoordeelt elke pagina, zoals bij [andere botwijzigingen](botwijzigingen.md#een-voorstel-beoordelen).

Wat de app als dood ziet, en wat ze dan doet, staat bij [Dode links](bewerkingen-kiezen.md#dode-links). Dit werkt op elke wiki, met de bronsjablonen van die wiki.

## Met IABot

IABot is een bot van het Internet Archive. Hij kent veel sites en werkt op veel wiki's.

> IABot slaat zelf op, zonder voorstel vooraf. Daarom kan dit niet in proefmodus. Eén pagina wijzigt hij onder je eigen naam; meer pagina's gaan naar zijn wachtrij.

1. Kies pagina's en klik op "IABot openen". IABot opent in een tab, met de titels ingevuld. Boven de pagina zie je op welke site je bent. Wil je liever je eigen browser, kies dan "In mijn browser openen".
2. Meld je daar aan bij Wikimedia en start IABot zelf.
3. Bij veel pagina's kan "Titels kopiëren" handig zijn, om ze zelf te plakken.

IABot aanvaardt hoogstens 5000 pagina's per opdracht, en 500 als je minder dan 1000 bewerkingen hebt.

## Nakijken wat er wijzigde

Klik later op "Nakijken wat er wijzigde". Je ziet welke pagina's veranderden sinds je IABot opende, met een link naar het verschil. Een opdracht in de wachtrij kan lang duren.

Bewerkingen door IABot staan niet in het [Logboek](logboek.md), want de app deed ze niet zelf.

## Tips

- Een archieflink voor één bron? Vraag het de AI in de [editor](een-pagina-bewerken.md#ai-vragen).
- In één artikel dode links herstellen kan ook met de knop "Dode links herstellen" in de editor.

## Wat kan er misgaan?

- **De knoppen voor IABot zijn grijs.** Je staat in proefmodus, of je koos nog geen pagina's.
- **"Deze pagina's bestaan niet".** Verbeter de titels die erbij staan. IABot zou ze ook weigeren.
- **"Het Internet Archive reageerde niet."** Dat is meestal tijdelijk. Bereken het voorstel later opnieuw.
