# Vandalismebestrijding

**Waarvoor?** Recente wijzigingen nakijken, de verdachte eerst. Je draait terug wat niet deugt, verbetert wat beter kan, en bedankt wie goed werk levert.

- [Stap voor stap](#stap-voor-stap)
- [Welke wijzigingen zie je?](#welke-wijzigingen-zie-je)
- [Wat weet je over de wijziging?](#wat-weet-je-over-de-wijziging)
- [Beslissen](#beslissen)
- [Een bericht sturen](#een-bericht-sturen)
- [Hulp van de AI](#hulp-van-de-ai)
- [Als iemand je voor was](#als-iemand-je-voor-was)
- [Een vergissing herstellen](#een-vergissing-herstellen)

![Vandalismebestrijding (Engelse schermtekst)](../screenshots/vandalism.png)

## Stap voor stap

1. Open "Vandalismebestrijding". De recente wijzigingen worden meteen opgehaald.
2. Links staan ze gesorteerd op risico, hoogste eerst. Klik er een aan.
3. Rechts zie je het verschil en daaronder de pagina na de wijziging.
4. Kies: "Terugdraaien" (T), "In orde" (O) of "Bewerken" (B).
5. De volgende wijziging verschijnt. Met de pijltjes of J en K loop je door de lijst.

> De risicoscore komt van Wikimedia (Lift Wing, `revertrisk-language-agnostic`) en schat hoe waarschijnlijk een wijziging teruggedraaid wordt. Ze zit er vaak naast. Kijk altijd zelf.

## Welke wijzigingen zie je?

| Keuze | Betekenis |
|---|---|
| "Alle artikelen" of "Mijn volglijst" | alleen gewone artikelen, zonder bewerkingen van bots |
| "Aantal" | 1 tot 500, standaard 100 |
| "Alleen zonder account" | alleen bewerkingen van mensen die niet aangemeld waren |
| "Alleen wat nog niet gecontroleerd is" | zie [Controleren](#controleren); alleen als jij dat mag |
| "Live volgen" | vult de lijst elke minuut aan |
| "Wijzigingen ophalen" | haalt de nieuwste op |

Verander je een van de eerste drie, dan haalt de app de lijst opnieuw op. Wat de AI al beoordeelde, blijft staan zolang de wijziging in de lijst zit.

Een risico van 90% of meer valt op in de lijst. De score bestaat alleen voor Wikipedia's, niet voor zusterprojecten.

## Wat weet je over de wijziging?

Onder de titel staat wie de wijziging deed, en wat de app over die gebruiker weet:

- sinds wanneer het account bestaat
- of het geblokkeerd is
- hoeveel van de laatste vijftig bewerkingen teruggedraaid zijn
- de laatste onderwerpen op de overlegpagina. Zo zie je of iemand al gewaarschuwd is

Met "Andere wijzigingen van" en de naam zie je ook wat die gebruiker elders deed. Zijn er meerdere bewerkingen teruggedraaid, dan opent "Blokkade aanvragen" de verzoekpagina voor moderatoren in je browser. Die knop is er op de wiki's waarvan de app die pagina kent: Wikipedia in het Nederlands, Engels, eenvoudig Engels, Duits, Frans, Spaans, Italiaans, Portugees, Pools, Zweeds, Russisch, Japans, Chinees, Arabisch, Indonesisch, Catalaans en Noors, en Wikimedia Commons.

## Beslissen

**"Terugdraaien"** haalt alle opeenvolgende wijzigingen van die gebruiker weg. Zijn het er meer dan één, dan zegt de app hoeveel. Het lukt alleen als er intussen niets veranderde. Je kunt de "Samenvatting bij terugdraaien" aanpassen. De app stelt de standaardtekst van de wiki voor, in de taal van die wiki. In proefmodus heet de knop "Terugdraaien (proef)" en gebeurt er niets op de wiki.

**"In orde"** haalt de wijziging uit de lijst. Er verandert niets op de wiki, behalve als er "In orde, gecontroleerd" op de knop staat.

**"Bewerken"** opent de pagina in een eigen tabblad, met het AI-oordeel ernaast als dat er is. Handig voor een wijziging die niet weg moet maar wel beter kan.

**"In orde & bewerken"** doet beide: de wijziging gaat uit de lijst en de pagina gaat open.

**"Bedanken"** stuurt de maker een bedankje. Dat is openbaar en kun je niet ongedaan maken, dus de eerste keer vraagt de app een bevestiging: "Ja, openbaar bedanken". Daarna volstaat één klik. Daarna geldt de wijziging als in orde. Bots kun je niet bedanken.

### Als er niets is om naar terug te gaan

Heeft alleen deze gebruiker de pagina bewerkt, bijvoorbeeld bij een nieuw artikel, dan is terugdraaien onmogelijk. Je ziet de laatste wijziging en kunt ze goedkeuren, bewerken of bedanken. Hoort de pagina niet op Wikipedia, vraag daar dan verwijdering aan.

De app kijkt hoogstens vijftig bewerkingen terug. Zijn die allemaal van dezelfde gebruiker, draai dan terug op Wikipedia zelf.

## Controleren

Op sommige wiki's, zoals de Nederlandstalige Wikipedia, markeren bewerkers wijzigingen als gecontroleerd. Anderen hoeven ze dan niet nog eens na te kijken. Mag jouw account dat, dan toont de lijst "Nog niet gecontroleerd" en heet de knop "In orde, gecontroleerd". Eén klik markeert de wijziging dan ook als gecontroleerd, samen met de andere opeenvolgende wijzigingen van die gebruiker. "Terugdraaien" en "In orde & bewerken" doen dat ook.

Iedereen kan dat in het logboek van de wiki zien, en het is niet ongedaan te maken: "Terugzetten" zet de wijziging alleen terug in jouw lijst. In proefmodus wordt er niets gemarkeerd.

## Een bericht sturen

Na het terugdraaien vraagt de app of je uitleg wilt geven. Klik op "Bericht schrijven". Je leest en verstuurt het zelf, met "Plaatsen op overlegpagina". Wil je niet, kies dan "Niet sturen".

Het voorgestelde onderwerp en de eerste zin zijn in de taal van de wiki. De app kent ze in veertien talen; in een andere taal krijg je een Engels onderwerp en schrijf je de tekst zelf.

Eindigt de voorgestelde tekst met een onafgewerkte zin, maak die dan eerst af. Noemde de AI de wijziging vandalisme, dan stelt de app geen bericht voor.

## Hulp van de AI

- **Eén wijziging:** klik op "AI-oordeel". De AI zegt "Vandalisme", "Goedbedoeld", "In orde" of "Onzeker", met uitleg.
- **Meerdere tegelijk:** kies bij "AI vanaf risico (%)" vanaf welke score (standaard 50) en klik op de knop om de AI ze te laten bekijken. Op die knop staat hoeveel het er zijn.
- **Je eigen vraag:** klik op "AI vragen". Er opent een gesprek over deze wijziging. De AI kan ook andere bewerkingen van de gebruiker en de overlegpagina's bekijken, en een bericht voorstellen. Zie [AI-chat](ai-gebruiken.md#ai-chat).

Doet de AI een suggestie, dan zet "Uitwerken in de editor" ze om in concrete wijzigingen. Je kiest per wijziging of ze in de tekst komt. Er wordt niets gepubliceerd voor je zelf op "Publiceren" klikt.

De AI beslist nooit. Terugdraaien doe jij.

## Als iemand je voor was

Bewerkte iemand de pagina na deze wijziging, dan kan gewoon terugdraaien niet meer. De app zoekt uit hoe het zit:

- **De wijziging is al weg.** Je hoeft niets te doen: klik op "Uit de lijst" of "In orde".
- **De wijziging staat er misschien nog.** Dan heb je drie knoppen:
  - "Nieuwste wijziging bekijken" toont wat er het laatst gebeurde.
  - "In de editor ongedaan maken" haalt alleen die ene wijziging uit de nieuwste tekst. Wat anderen daarna schreven, blijft staan.
  - "Vergelijken met ervoor, op Wikipedia" opent het verschil in je browser.

## Een vergissing herstellen

- **Te snel op "In orde" geklikt:** "Terugzetten" onder de lijst zet de laatste wijziging terug.
- **Ten onrechte teruggedraaid:** klik boven de lijst op "Ongedaan maken". Oudere terugdraaiingen maak je ongedaan vanuit het [Logboek](logboek.md). Dat lukt alleen als latere bewerkingen niet in de weg zitten.

## Tips

- Draaide je dezelfde pagina de voorbije 24 uur al terug, dan waarschuwt de app. Overleg dan eerst, om een bewerkingsoorlog te vermijden.
- Ga bij twijfel uit van goede wil. "Bewerken" of een bericht helpt vaak meer dan terugdraaien.

## Wat kan er misgaan?

- **Er staat geen score bij de wijzigingen.** De dienst van Wikimedia antwoordt niet. Wikimedia bouwt adressen op api.wikimedia.org geleidelijk af. Blijft het zo, pas dan "Adres van de risicodienst (Lift Wing)" aan bij "Instellingen", onder "Geavanceerd".
- **"Je botwachtwoord mag je volglijst niet lezen."** Geef het dat recht bij Speciaal:BotWachtwoorden.
- **De gebruikersnaam is verborgen.** De app ziet dan niet welke wijzigingen bij elkaar horen. Bekijk ze op Wikipedia.
