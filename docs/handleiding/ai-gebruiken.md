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
| Lijsten maken | een zoekopdracht voor Quarry schrijven op basis van je beschrijving |
| Vandalismebestrijding | een wijziging beoordelen en uitleggen, en vragen erover beantwoorden |
| Volglijst | wijzigingen sorteren op wat je eerst moet nakijken, en pagina's aanvinken die je niet meer hoeft te volgen |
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

**Webpagina's.** De AI kan op het web zoeken en de gevonden pagina's lezen, en ook een adres dat jij geeft of dat in een voetnoot staat. Ze leest ook pdf's, maar niet als die alleen gescande pagina's bevatten. Pagina's achter een aanmelding, pagina's die alleen met JavaScript verschijnen en sites die de app weigeren, kan ze niet lezen. Ze hoort het te zeggen als iets niet lukte. Staat "Zoekopdrachten per zin" bij de instellingen op 0, dan zoekt ze niet op het web en leest ze geen webpagina's.

**Wat ze kan voorstellen.** Er gebeurt niets tot je klikt.

| Voorstel | Wat je kunt doen |
|---|---|
| "Nieuw onderwerp op een overlegpagina", "Reactie op een overlegpagina" | de tekst aanpassen en op "Plaatsen op overlegpagina" klikken. De app zet je handtekening eronder |
| "Pagina om te bewerken" | "Pagina openen", of "Openen en de AI bewerkingen laten voorstellen". In de editor kies je elke wijziging zelf |
| "Lijst voor botbewerkingen" | "Taak maken met deze pagina's" |
| "Wijziging op Wikidata" | kijk de verklaring, het label of de beschrijving na, pas ze aan als je wilt, en klik op "Opslaan". Een verklaring verwijderen vraagt een bevestiging |

"Niet gebruiken" legt een voorstel opzij. De AI onthoudt in dat gesprek wat je met haar voorstellen deed. In proefmodus wordt geen bericht geplaatst.

"Stoppen" breekt een vraag af die te lang duurt. Wat al gebruikt was, telt mee in het verbruik.

Je kunt meerdere gesprekken tegelijk voeren, elk in een eigen tabblad. "AI vragen" in de editor kan ook dingen opzoeken en dezelfde voorstellen doen, en "AI vragen" bij Vandalismebestrijding begint een gesprek over die wijziging.

**Later verdergaan.** De app bewaart elk gesprek, met de voorstellen, wat je eraan veranderde en wat je besliste. Je kunt de app sluiten en later verdergaan, zonder de AI opnieuw te bevragen.

- Het startscherm toont gesprekken met voorstellen die nog op je wachten, onder "Verdergaan".
- Een nieuwe AI-chat toont "Eerdere gesprekken", ook die over een pagina. Klik erop om verder te gaan, of op "Verwijderen" om het te wissen.
- "Nieuw gesprek" in AI-chat bewaart het oude in die lijst. In de editor is er één gesprek per pagina, en "Nieuw gesprek" verwijdert het.

Een antwoord dat nog onderweg is als je de app sluit, gaat verloren. Is de pagina intussen veranderd, dan zegt de app het als een bewerking niet meer past.

De AI kan hoogstens 30 dingen per vraag opzoeken. Heeft ze meer nodig, dan antwoordt ze met wat ze heeft. Een pagina kan tekst bevatten die de AI probeert te misleiden: lees een bericht dus voor je het plaatst.

## Bewerkingen met AI-tekst

- Overal waar je iets van de AI kunt overnemen, herinnert de app je eraan: AI maakt fouten, dus controleer alles zelf voordat je publiceert.
- De samenvatting van een bewerking met AI-tekst eindigt op `#AI`, ook achter een samenvatting die je zelf typte. Maak je de AI-tekst ongedaan, dan verdwijnt de hashtag ook. Zo kunnen anderen zulke bewerkingen terugvinden.

## Zonder AI werken

Kies bij "Instellingen", onder "AI", "Geen AI: verberg alles wat AI gebruikt" en klik op "Opslaan". Je kunt dit ook kiezen als je de app voor het eerst start. Alle knoppen en onderdelen die AI nodig hebben verdwijnen, en de app stuurt niets naar een AI-dienst. Je sleutels en eerdere voorstellen blijven bewaard, en je kunt AI altijd weer aanzetten.

## Een route kiezen

Stel dit in bij "Instellingen", onder "AI".

| Route | Wat het kost |
| --- | --- |
| Claude Code | een betaald Claude-abonnement |
| Codex | een betaald ChatGPT-abonnement, Plus of hoger |
| Anthropic API, OpenAI API | je betaalt voor wat je gebruikt. De lijst met modellen toont de prijzen |
| OpenRouter | niets met een gratis model; bij de andere betaal je voor wat je gebruikt |
| Ollama | niets, maar goede modellen vragen een krachtige computer |

**"Claude Code op deze computer (betaald Claude-abonnement nodig)"**

1. Installeer Claude Code. Dat is een apart programma van Anthropic.
2. Voer in een terminal `claude auth login` uit.
3. Klik in de app op "Opnieuw controleren". Je ziet de versie en hoe je aangemeld bent.

De app zoekt het programma vanzelf. Lukt dat niet, vul dan "Pad naar Claude Code" in. Ze ziet je aanmeldgegevens niet.

**"Codex op deze computer (betaald ChatGPT-abonnement nodig, Plus of hoger)"**

1. Installeer Codex. Dat is een apart programma van OpenAI.
2. Voer in een terminal `codex login` uit.
3. Klik in de app op "Opnieuw controleren". Je ziet de versie en hoe je aangemeld bent.

Met het gratis ChatGPT-abonnement werkt Codex alleen in de eigen app van OpenAI, dus niet hier. Bereik je de limiet van je abonnement, dan meldt de app dat en stopt ze; er neemt geen API over. De app ziet je aanmeldgegevens niet. Deze route is nieuw en getest met een nagebootste dienst, dus kijk de eerste antwoorden goed na.

**"Anthropic API, met je eigen sleutel (je betaalt voor wat je gebruikt)"**

Maak een sleutel bij Anthropic en vul hem in bij "Anthropic API-sleutel". Je betaalt per gebruik. API-tegoed van je Claude-abonnement werkt met een sleutel van de gekoppelde Console-organisatie.

**"OpenAI API, met de modellen achter ChatGPT en je eigen sleutel (je betaalt voor wat je gebruikt)"**

Maak een sleutel bij OpenAI en vul hem in bij "OpenAI API-sleutel". Je betaalt per gebruik. Een ChatGPT-abonnement volstaat niet: OpenAI rekent de API apart aan. Deze route is nieuw en getest met een nagebootste dienst, dus kijk de eerste antwoorden goed na.

**"OpenRouter, aanmelden met je browser (gratis te beginnen, modellen van veel makers)"**

OpenRouter is één dienst voor modellen van veel makers. Zo begin je het makkelijkst zonder abonnement:

1. Klik op "Verbinden met OpenRouter". Je browser gaat open.
2. Meld je daar aan, of maak een gratis account. Voor het gratis model hoef je niets te betalen.
3. Geef toestemming. OpenRouter geeft de app dan een eigen sleutel, dus je hoeft niets te kopiëren.

De app stelt het model een korte vraag om het te testen. Gaat er iets mis, dan lees je wat je moet doen, met een knop naar de juiste pagina van OpenRouter. "Model testen" doet dat opnieuw; bij een gratis model telt dat als een van je vragen van die dag. Heb je al een sleutel, kies dan "Ik heb al een sleutel". Je kunt de sleutel van de app intrekken op [openrouter.ai](https://openrouter.ai/settings/keys).

De lijst begint met de gratis versie van GLM 5.3. De gewone GLM 5.3, zonder `:free` in de naam, kost geld. De andere modellen in de lijst kosten ook geld, en zijn beter. Daarvoor koop je eerst tegoed bij OpenRouter; de app heeft daar een knop voor. Wil je nog een ander model, kies dan "Ander model" en vul de naam in zoals OpenRouter die schrijft, zoals `openai/gpt-6.2-sol`. Het moet hulpmiddelen ("tools") kunnen gebruiken.

- Een gratis model beantwoordt 50 vragen per dag, of 1000 als je ooit voor 10 dollar tegoed kocht. Zoekt de AI iets op, dan telt één vraag meerdere keren.
- De maker van een gratis model mag wat je stuurt soms gebruiken om het te trainen. Je bepaalt dat in de [privacyinstellingen](https://openrouter.ai/settings/privacy) van OpenRouter; sta je het niet toe, dan antwoorden sommige gratis modellen niet.
- Een gratis model zoekt niet op het web, omdat OpenRouter daar geld voor vraagt. Vink "Laat het gratis model ook op het web zoeken" aan als je tegoed hebt. Een pagina waarvan het adres bekend is, kan het altijd lezen.
- Gratis modellen komen en gaan. Meldt de app dat een model niet gevonden is, kies dan een ander.

**"Ollama op deze computer (gratis, maar goede modellen vragen een krachtige computer)"**

1. Installeer [Ollama](https://ollama.com/download) en start het.
2. Haal een model op, bijvoorbeeld met `ollama pull gemma4:12b` in een terminal. Dat neemt bijna 8 GB in. Kies een model dat hulpmiddelen ("tools") kan gebruiken, anders kan de AI niets opzoeken.
3. Klik in de app op "Opnieuw controleren" en kies het model.

Je vragen blijven op je computer, tenzij je een model kiest met "cloud" in de naam. Een model op een gewone computer is trager en maakt meer fouten dan de diensten hierboven, en het kan niet op het web zoeken. Het krijgt ook minder van lange bronnen: samen 40.000 tekens. Draait Ollama op een andere computer van je, vul dat dan in bij "Adres van Ollama".

De app zet het lange nadenken van zulke modellen uit waar dat kan, omdat het vele minuten kan duren.

Beide routes zijn nieuw. OpenRouter is getest met een nagebootste dienst, niet met een echt account, en Ollama met een klein model, dus kijk de eerste antwoorden goed na.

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

Vraag je de AI om een archieflink, dan zoekt ze een bestaande kopie in de Wayback Machine. Is er geen, dan laat ze de pagina daar opslaan. Je hebt daar geen account voor nodig.

Een nieuwe kopie is openbaar, ook als je in proefmodus werkt. De AI kan hoogstens tien archieflinks per vraag ophalen. De app zoekt elke archieflink op bij het Internet Archive, en laat wijzigingen weg met een link die daar niet bestaat.

## Goede opdrachten schrijven

- Zeg wat er moet gebeuren én wat niet: "Wijzig alleen de inleiding."
- Zeg wat bij twijfel moet: "Verander niets als je niet zeker bent."
- Geef een voorbeeld van voor en na.
- Vraag één ding tegelijk.

De AI kan overtuigend klinken en toch fout zijn. Kijk elk feit, getal en citaat na in de bron.

## Regels van je wiki

Jij bent verantwoordelijk voor wat je publiceert, ook als de AI het voorstelde. Kijk eerst na wat je wiki toestaat. De Nederlandstalige Wikipedia heeft geen overeenstemming over AI-teksten; zie `Wikipedia:AI en Wikipedia`.

Wat er precies naar de AI gaat, staat bij [Veiligheid en privacy](veiligheid-en-privacy.md#wat-gaat-naar-wie).
