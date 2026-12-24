# Wikidata

**Waarvoor?** Wikidata bewaart gegevens die alle Wikipedia's delen. Hier koppel je artikelen, vul je labels en beschrijvingen aan, vergelijk je een infobox en voeg je uitspraken met een bron toe.

- [Begrippen](#begrippen)
- [Een lijst artikelen nakijken](#een-lijst-artikelen-nakijken)
- [Koppelen of een nieuw item maken](#koppelen-of-een-nieuw-item-maken)
- [Vergelijken met de infobox](#vergelijken-met-de-infobox)
- [Een uitspraak toevoegen](#een-uitspraak-toevoegen)
- [Waarden in een artikel zetten](#waarden-in-een-artikel-zetten)
- [Botsingen en terugdraaien](#botsingen-en-terugdraaien)

![Een infobox vergelijken met Wikidata (Engelse schermtekst)](../screenshots/wikidata.png)

## Begrippen

- Een **item** is een onderwerp, met een nummer zoals Q1296 (Gent).
- Een **label** is de naam in een taal. Een **beschrijving** is een korte toelichting, zoals "stad in Oost-Vlaanderen".
- Een **uitspraak** is een gegeven: een eigenschap (P569, geboortedatum) met een waarde.

Schrijven op Wikidata kan alleen vanuit de standaardwiki. Het gebeurt altijd per stuk, na een klik.

## Een lijst artikelen nakijken

1. Kies "Wikidata" op het startscherm. Plak titels, laat ze voorstellen of neem ze over van een taak. Hoogstens 500 per keer.
2. Klik op "Nakijken op Wikidata".
3. Je ziet welke artikelen geen item, Nederlands label of Nederlandse beschrijving hebben. Met "Toon" kies je "Waar iets ontbreekt" of "Alle pagina's".
4. Vul aan en klik op "Opslaan". Enter bewaart de regel en gaat naar de volgende.

Wil je hulp bij de beschrijvingen, klik dan op de knop voor een AI-beschrijving. Lees elk voorstel na en bewaar het zelf. Een beschrijving is kort (hoogstens 250 tekens), begint meestal met een kleine letter en eindigt zonder punt.

Kijk je opnieuw na, dan blijft staan wat je typte en nog niet bewaarde.

## Koppelen of een nieuw item maken

Staat er "Niet gekoppeld aan Wikidata.", klik dan op "Item zoeken". De app zoekt op naam in het Nederlands en Engels, en op dezelfde titel in vier andere Wikipedia's.

- **Staat het juiste item erbij**, klik dan op "Koppelen". Kijk eerst na of het echt over hetzelfde onderwerp gaat.
- **Bestaat het nog niet**, zeg dan bij "Het nieuwe item is een" wat het is, zoals mens, gemeente of film. Vul een beschrijving in, klik op "Nieuw item maken" en bevestig met "Ja, bestaat nog niet".

> Een nieuw item kun je niet terugdraaien. Zoek dus goed.

## Vergelijken met de infobox

Klik in de lijst op "Infobox vergelijken", of in de editor op "Wikidata" en dan op "Vergelijken met de infobox". Elk herkend veld staat naast het item. Per veld kies je:

- "In het artikel zetten": de waarde van Wikidata komt in je tekst
- "Toevoegen op Wikidata": de waarde van het artikel komt op Wikidata, met een bron

Een verschil betekent niet dat Wikidata gelijk heeft. Kijk de bron na.

## Een uitspraak toevoegen

1. Klik op "Uitspraak toevoegen".
2. Kies een "Eigenschap", bijvoorbeeld inwonertal, en vul de waarde in.
3. Kies een "Bron" uit de voetnoten van het artikel, of "Ander adres".
4. Klik op "Toevoegen op Wikidata".

Een bron is verplicht, behalve bij afbeeldingen, "is een", de eigen website en identificatienummers. Wikipedia en Wikidata zelf zijn geen bron.

Staat er al een andere waarde, dan vraagt de app of je het zeker weet: "Toch toevoegen". Bij een nieuw getal met een datum kun je "Dit is de geldende waarde: geef ze voorrang" aanvinken. De oude waarde blijft staan.

Dit doe je beter op Wikidata zelf: coördinaten, datums van voor 1583 en getallen met een eenheid die de app niet kent.

## Waarden in een artikel zetten

**Met de hand.** De knop "Wikidata" in de editor toont elke waarde met datum en bron. Klik op een waarde om ze in te voegen. "Met voetnoot" zet de bron mee in het artikel. "Overgenomen van Wikipedia" telt niet als bron.

**In veel artikelen.** In een taak vult `%%wikidata:P569%%` als sjabloonwaarde het gegeven in. Zie [Codewoorden](bewerkingen-kiezen.md#codewoorden).

**Een lijst maken.** Met voorwaarden zoals `P27=Q31; P18=` haal je artikelen op. Zie [Wikidata als bron](lijsten-maken.md#wikidata-als-bron).

## Botsingen en terugdraaien

Veranderde iemand het item intussen, dan overschrijft de app niets. Je krijgt "Er staat intussen iets anders op Wikidata". Kijk het artikel opnieuw na.

Een bewerking van een bestaand item draai je terug vanuit het [Logboek](logboek.md).

## Wat kan er misgaan?

- **"Deze datum is onleesbaar."** Schrijf bijvoorbeeld 3 mei 1950, mei 1950 of 1950.
- **"Dit getal is onleesbaar."** Schrijf bijvoorbeeld 265.086 of 12,5: een punt voor duizendtallen, een komma voor decimalen.
- **"Dit staat al op Wikidata".** Er is niets te doen.
- **"De zoekvraag duurde te lang of mislukte."** Maak de voorwaarden strenger of verlaag het maximum.
