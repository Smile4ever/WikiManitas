# Wikidata

**Waarvoor?** Wikidata bewaart gegevens die alle Wikipedia's delen. Hier koppel je artikelen, vul je labels en beschrijvingen aan, vergelijk je een infobox en voeg je verklaringen met een bron toe.

- [Begrippen](#begrippen)
- [Een lijst artikelen nakijken](#een-lijst-artikelen-nakijken)
- [Koppelen of een nieuw item maken](#koppelen-of-een-nieuw-item-maken)
- [Vergelijken met de infobox](#vergelijken-met-de-infobox)
- [Een verklaring toevoegen](#een-verklaring-toevoegen)
- [Een heel item openen](#een-heel-item-openen)
- [Waarden in een artikel zetten](#waarden-in-een-artikel-zetten)
- [Botsingen en terugdraaien](#botsingen-en-terugdraaien)

![Een infobox vergelijken met Wikidata (Engelse schermtekst)](../screenshots/wikidata.png)

## Begrippen

- Een **item** is een onderwerp, met een nummer zoals Q84 (London).
- Een **label** is de naam in een taal. Een **beschrijving** is een korte toelichting, zoals "capital of the United Kingdom".
- Een **verklaring** is een gegeven: een eigenschap (P569, geboortedatum) met een waarde.

Dit werkt op elke wiki. De wiki van het tabblad bepaalt de taal: op de Franstalige Wikipedia vul je Franse labels en beschrijvingen in, en zie je datums en getallen op zijn Frans. Opslaan gebeurt altijd per stuk, na een klik.

Woorden in een WikiWoordenboek hebben geen items op Wikidata. Die kun je dus niet koppelen.

## Een lijst artikelen nakijken

1. Kies "Wikidata" op het startscherm. Plak titels, laat ze voorstellen of neem ze over van een taak. Hoogstens 500 per keer.
2. Klik op "Nakijken op Wikidata".
3. Je ziet welke artikelen geen item hebben, of geen label of beschrijving in de taal van de wiki. Met "Tonen" kies je "Waar iets ontbreekt" of "Alle pagina's".
4. Vul aan en klik op "Opslaan". Enter bewaart de regel en gaat naar de volgende.

Wil je hulp bij de beschrijvingen, klik dan op de knop voor een AI-beschrijving. Lees elk voorstel na en bewaar het zelf. Een beschrijving is kort (hoogstens 250 tekens), begint meestal met een kleine letter en eindigt zonder punt.

Kijk je opnieuw na, dan blijft staan wat je typte en nog niet bewaarde.

## Koppelen of een nieuw item maken

Staat er "Niet gekoppeld aan Wikidata.", klik dan op "Item zoeken". De app zoekt op naam in de taal van de wiki en in het Engels, en op dezelfde titel in vier andere Wikipedia's.

- **Staat het juiste item erbij**, klik dan op "Koppelen". Kijk eerst na of het echt over hetzelfde onderwerp gaat.
- **Bestaat het nog niet**, zeg dan bij "Het nieuwe item is een" wat het is, zoals mens, gemeente of film. Vul een beschrijving in, klik op "Nieuw item maken" en bevestig met "Ja, bestaat nog niet".

> Een nieuw item kun je niet terugdraaien. Zoek dus goed.

## Vergelijken met de infobox

Klik in de lijst op "Infobox vergelijken", of in de editor op "Wikidata" en dan op "Vergelijken met de infobox". Elk herkend veld staat naast het item. Per veld kies je:

- "In het artikel zetten": de waarde van Wikidata komt in je tekst
- "Toevoegen op Wikidata": de waarde van het artikel komt op Wikidata, met een bron

Een verschil betekent niet dat Wikidata gelijk heeft. Kijk de bron na.

De app kent de gebruikelijke namen van velden in het Nederlands, Engels, Duits, Frans, Spaans, Italiaans, Portugees, Pools, Zweeds, Russisch, Japans, Chinees, Arabisch en Indonesisch. Ze herkent ook een veld dat precies zo heet als een eigenschap die het item heeft. Velden waarvan ze niet zeker is, laat ze weg. Op andere wiki's zie je dus minder velden, en op de Italiaanstalige Wikipedia wordt het sjabloon `Bio` niet vergeleken.

"Kijk zelf na" betekent dat de app de waarde niet kan lezen, bijvoorbeeld een datum in een taal die ze niet kent, of een getal in een andere eenheid.

Buiten de Nederlandstalige Wikipedia komt een getal in de infobox zonder teken voor duizendtallen en zonder voetnoot, omdat veel sjablonen ermee rekenen.

## Een verklaring toevoegen

1. Klik op "Verklaring toevoegen".
2. Kies een "Eigenschap", bijvoorbeeld inwonertal, en vul de waarde in.
3. Kies een "Bron" uit de voetnoten van het artikel, of "Ander adres".
4. Klik op "Toevoegen op Wikidata".

Schrijf getallen zoals op je wiki: `265.086` op de Nederlandstalige Wikipedia, `265,086` op de Engelstalige. `265086` kan altijd.

Een bron is verplicht, behalve bij afbeeldingen, "is een", de eigen website en identificatiecodes. Wikipedia en Wikidata zelf zijn geen bron.

Staat er al een andere waarde, dan vraagt de app of je het zeker weet: "Toch toevoegen". Bij een nieuw getal met een datum kun je "Dit is de geldende waarde: geef ze voorrang" aanvinken. De oude waarde blijft staan.

Voor coördinaten, datums van voor 1583, getallen met een andere eenheid en meer kwalificaties [open je het hele item](#een-heel-item-openen).

## Een heel item openen

Je ziet en wijzigt alles van een item: de namen in elke taal, de verklaringen met hun kwalificaties en bronnen, en de pagina's op wiki's. Zo open je er een:

- vul een naam of nummer in bij "Een item openen" op het scherm Wikidata
- typ het nummer, zoals `Q1296`, op het startscherm of bij "Ga naar"
- klik op de naam van het item in de lijst of in de editor
- [open het vanuit je browser](startscherm-en-tabbladen.md#een-pagina-openen-vanuit-je-browser)

![Een item: namen in enkele talen, en de verklaringen (Engelse schermtekst)](../screenshots/item.png)

**Namen.** Je ziet de talen die je waarschijnlijk nodig hebt. "Alle talen tonen" toont de rest, en met "Taal toevoegen" voeg je er een toe. "Alle talen" is voor een naam die overal dezelfde is, zoals die van een persoon. Zet bij "Ook bekend als" een `|` tussen twee namen. Elke taal heeft een eigen knop "Opslaan".

**Verklaringen.** Klik op "Bewerken" naast een waarde. Je kunt de waarde, de rang, de kwalificaties en de bronnen wijzigen. Wat je niet aanraakt, gaat precies zo terug als het was. Met "Waarde toevoegen" zet je er een bij, met "Verklaring toevoegen" kies je eerst een eigenschap. Een nieuwe verklaring heeft een bron nodig.

![Een verklaring wijzigen: waarde, rang, kwalificaties en bronnen (Engelse schermtekst)](../screenshots/item-statement.png)

- De rang "Voorkeur" betekent dat dit de huidige of beste waarde is. "Afgekeurd" is voor een waarde die een bron wel geeft, maar die fout is. Verwijder geen oude waarde die ooit klopte: geef de nieuwe "Voorkeur".
- Schrijf een datum als `1950-05-03`, `1950-05` of `1950`. Bij een datum van voor 1583 kun je de juliaanse kalender kiezen.
- Schrijf een getal zonder teken voor duizendtallen: `265086` of `12.5`.
- Schrijf coördinaten als `51.0536, 3.7253`.

**Pagina's op wiki's.** Hier koppel je de pagina van elke wiki, bijvoorbeeld `dewiki` en "London".

Elke "Opslaan" is een aparte bewerking, die je vanuit het [Logboek](logboek.md) kunt terugdraaien. In proefmodus wordt niets opgeslagen en blijft staan wat je typte.

Dit kan alleen op Wikidata zelf: decennia en eeuwen, datums van voor onze jaartelling, lexemen, items samenvoegen, en een item maken dat niet bij een artikel hoort.

## Waarden in een artikel zetten

**Met de hand.** De knop "Wikidata" in de editor toont elke waarde met datum en bron. Klik op een waarde om ze in te voegen. "Met voetnoot" zet de bron mee in het artikel, met het bronsjabloon van de wiki. Kent de app dat sjabloon niet, dan schrijft ze het adres en de titel. "Overgenomen van Wikipedia" telt niet als bron.

**In veel artikelen.** In een taak vult `%%wikidata:P569%%` als sjabloonwaarde het gegeven in. Zie [Codewoorden](bewerkingen-kiezen.md#codewoorden).

**Een lijst maken.** Met voorwaarden zoals `P27=Q31; P18=` haal je artikelen op. Zie [Wikidata als bron](lijsten-maken.md#wikidata-als-bron).

## Botsingen en terugdraaien

Veranderde iemand het item intussen, dan overschrijft de app niets. Je krijgt "Er staat intussen iets anders op Wikidata". Kijk het artikel opnieuw na.

Een bewerking van een bestaand item draai je terug vanuit het [Logboek](logboek.md).

## Wat kan er misgaan?

- **"Deze datum is onleesbaar."** Schrijf bijvoorbeeld 1950-05-03, 1950-05 of 1950. Een datum in woorden kan ook, zoals 3 mei 1950, als de app de maanden in de taal van de wiki kent.
- **"Dit getal is onleesbaar."** Schrijf bijvoorbeeld 265086 of 12,5. Kan het in de taal van de wiki twee dingen betekenen, dan vraagt de app wat je bedoelt.
- **"Dit staat al op Wikidata".** Er is niets te doen.
- **"De zoekvraag duurde te lang of mislukte."** Maak de voorwaarden strenger of verlaag het maximum.
