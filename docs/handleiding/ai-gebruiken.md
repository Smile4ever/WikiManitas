# AI gebruiken

AI is nooit verplicht. Bijna alles in WikiManitas werkt zonder. De AI doet voorstellen; ze kan niet publiceren, je bestanden niet lezen en geen programma's starten.

- [Waar kan het?](#waar-kan-het)
- [AI-chat](#ai-chat)
- [Zonder AI werken](#zonder-ai-werken)
- [Een route kiezen](#een-route-kiezen)
- [Een model kiezen](#een-model-kiezen)
- [Verbruik en kosten](#verbruik-en-kosten)
- [Archieflinks](#archieflinks)
- [Goede opdrachten schrijven](#goede-opdrachten-schrijven)
- [Regels van je wiki](#regels-van-je-wiki)

## Waar kan het?

| Onderdeel | Wat de AI doet |
|---|---|
| AI-chat | vragen beantwoorden over pagina's, overlegpagina's en gebruikers, en berichten, bewerkingen en lijsten voorstellen |
| Botwijzigingen | een opdracht per pagina uitvoeren, een keuze bij doorverwijspagina's, risico's van regels inschatten |
| Vandalismebestrijding | een wijziging beoordelen en uitleggen, en vragen erover beantwoorden |
| Eén pagina bewerken | vragen beantwoorden en wijzigingen voorstellen |
| Artikelen beoordelen | extra werkpunten zoeken |
| Nieuw artikel, vertalen | bronnen zoeken, een ontwerp schrijven of vertalen |
| Wikidata | beschrijvingen voorstellen |
| Verouderde zinnen | een bijgewerkte of tijdvaste zin voorstellen |

De AI start alleen als jij klikt.

## AI-chat

Kies "AI-chat" op het startscherm en stel je vraag. De AI zoekt zelf op de wiki op wat ze nodig heeft. Bijvoorbeeld:

- "Staan er nieuwe vragen op mijn overlegpagina? Stel antwoorden voor."
- "Wat is er besproken op de overlegpagina van Coffee, en staat er nog iets open?"
- "Wat bewerkt deze gebruiker meestal, en is die al eens gewaarschuwd?"
- "Welke artikelen linken naar Coffee en gebruiken nog de oude naam?"

**Wat ze kan lezen.** Pagina's, overlegpagina's en richtlijnen, de geschiedenis van een pagina, de wijzigingen in een bewerking, gebruikers en hun bijdragen, zoekresultaten, links naar een pagina, categorieën, logboeken en Wikidata. Dat werkt op elke Wikimedia-wiki. Terwijl ze bezig is, zie je wat ze bekijkt. Achteraf staat de lijst bij "Wat de AI bekeek", met links, zodat je het kunt nakijken.

**Wat ze kan voorstellen.** Er gebeurt niets tot je klikt.

| Voorstel | Wat je kunt doen |
|---|---|
| "Nieuw onderwerp op een overlegpagina", "Reactie op een overlegpagina" | de tekst aanpassen en op "Plaatsen op overlegpagina" klikken. De app zet je handtekening eronder |
| "Pagina om te bewerken" | "Pagina openen", of "Openen en de AI bewerkingen laten voorstellen". In de editor kies je elke wijziging zelf |
| "Lijst voor botbewerkingen" | "Taak maken met deze pagina's" |

"Niet gebruiken" legt een voorstel opzij. De AI onthoudt in dat gesprek wat je met haar voorstellen deed. In proefmodus wordt geen bericht geplaatst.

"Stoppen" breekt een vraag af die te lang duurt. Wat al gebruikt was, telt mee in het verbruik.

Je kunt meerdere gesprekken tegelijk voeren, elk in een eigen tabblad. Een gesprek verdwijnt als je de app sluit of op "Nieuw gesprek" klikt. "AI vragen" in de editor kan ook dingen opzoeken en dezelfde voorstellen doen, en "AI vragen" bij Vandalismebestrijding begint een gesprek over die wijziging.

De AI kan hoogstens 30 dingen per vraag opzoeken. Heeft ze meer nodig, dan antwoordt ze met wat ze heeft. Een pagina kan tekst bevatten die de AI probeert te misleiden: lees een bericht dus voor je het plaatst.

## Zonder AI werken

Kies bij "Instellingen", onder "AI", "Geen AI: verberg alles wat AI gebruikt" en klik op "Opslaan". Je kunt dit ook kiezen als je de app voor het eerst start. Alle knoppen en onderdelen die AI nodig hebben verdwijnen, en de app stuurt niets naar een AI-dienst. Je sleutels en eerdere voorstellen blijven bewaard, en je kunt AI altijd weer aanzetten.

## Een route kiezen

Stel dit in bij "Instellingen", onder "AI".

**"Claude Code op deze computer, met je eigen aanmelding"**

1. Installeer Claude Code. Dat is een apart programma van Anthropic.
2. Voer in een terminal `claude auth login` uit.
3. Klik in de app op "Opnieuw controleren". Je ziet de versie en hoe je aangemeld bent.

De app zoekt het programma vanzelf. Lukt dat niet, vul dan "Pad naar Claude Code" in. Ze ziet je aanmeldgegevens niet.

**"Anthropic API, met je eigen sleutel of API-tegoed"**

Maak een sleutel bij Anthropic en vul hem in bij "Anthropic API-sleutel". Je betaalt per gebruik. API-tegoed van je Claude-abonnement werkt met een sleutel van de gekoppelde Console-organisatie.

**"OpenAI API, met de modellen achter ChatGPT en je eigen sleutel"**

Maak een sleutel bij OpenAI en vul hem in bij "OpenAI API-sleutel". Je betaalt per gebruik. Een ChatGPT-abonnement volstaat niet: OpenAI rekent de API apart aan. Deze route is nieuw en getest met een nagebootste dienst, dus kijk de eerste antwoorden goed na.

**Claude Code en de Anthropic API samen:** met "Bij een bereikte limiet verdergaan via de API (betaald of uit je tegoed)" neemt de API over als Claude Code zijn limiet bereikt. Dat staat standaard uit.

## Een model kiezen

| Model | Omschrijving in de app |
|---|---|
| Claude Sonnet 5.6 | goede middenweg, aanbevolen |
| Claude Opus 5.6 | grondiger, verbruikt meer |
| Claude Haiku 5.5 | snelst en goedkoopst |
| Claude Fable 5.2 | krachtigst, verbruikt het meest |
| GPT-6.2 Sol | goede middenweg, aanbevolen |
| GPT-6.3 Astra | krachtigst, verbruikt het meest |
| GPT-6.1 Terra | goedkoper |
| GPT-6 Luna | snelst en goedkoopst |

De GPT-modellen zie je als je OpenAI kiest, anders de Claude-modellen.

Met "Ander model" vul je zelf een naam in.

## Verbruik en kosten

Bij "AI-verbruik" zie je per route het verbruik van deze maand. Een token is een stukje tekst, meestal korter dan een woord.

Stel een grens in:

- "Hoogstens zoveel tokens per ronde"
- "Hoogstens zoveel dollar per ronde"

Nul betekent geen grens. De app controleert na elke pagina of zin, dus de laatste kan er net over gaan. Is de grens bereikt, dan stopt de ronde. Wat klaar is, blijft staan.

Kies je een model uit de lijst, dan vult de app de prijs per miljoen tokens in. Bij een ander model doe je dat zelf; zonder prijs kan de grens in dollar niet werken. Prijzen kunnen veranderen, dus vergelijk ze af en toe met de prijspagina van Anthropic of OpenAI. Claude Code geeft zelf een bedrag door. Met een abonnement is dat een omgerekende waarde, geen factuur.

Zo houd je het verbruik laag:

- Laat gewone regels het werk doen, en gebruik de AI alleen voor wat overblijft.
- Verlaag "Zoekopdrachten per zin" (0 tot 10).
- Begin met een kleine ronde.

## Archieflinks

Vraag je de AI om een archieflink, dan zoekt ze een bestaande kopie in de Wayback Machine. Om een pagina te laten opslaan die er nog geen heeft, zijn sleutels nodig:

1. Klik bij "Instellingen", onder "AI", op "Haal je sleutels op bij archive.org".
2. Neem ze over in "Toegangssleutel" en "Geheime sleutel" en klik op "Opslaan".

Een nieuwe kopie is openbaar, ook als je in proefmodus werkt. De AI kan hoogstens tien archieflinks per vraag ophalen. Een archieflink die niet van het Internet Archive komt, laat de app weg.

## Goede opdrachten schrijven

- Zeg wat er moet gebeuren én wat niet: "Wijzig alleen de inleiding."
- Zeg wat bij twijfel moet: "Verander niets als je niet zeker bent."
- Geef een voorbeeld van voor en na.
- Vraag één ding tegelijk.

De AI kan overtuigend klinken en toch fout zijn. Kijk elk feit, getal en citaat na in de bron.

## Regels van je wiki

Jij bent verantwoordelijk voor wat je publiceert, ook als de AI het voorstelde. Kijk eerst na wat je wiki toestaat. De Nederlandstalige Wikipedia heeft geen overeenstemming over AI-teksten; zie `Wikipedia:AI en Wikipedia`.

Wat er precies naar de AI gaat, staat bij [Veiligheid en privacy](veiligheid-en-privacy.md#wat-gaat-naar-wie).
