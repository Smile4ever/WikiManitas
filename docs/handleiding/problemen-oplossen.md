# Problemen oplossen

Zoek hier de melding die je ziet. Op de puntjes staat in de app een naam, getal of uitleg.

- [Verbinding en aanmelden](#verbinding-en-aanmelden)
- [Opslaan lukt niet](#opslaan-lukt-niet)
- [Waarom is een pagina overgeslagen?](#waarom-is-een-pagina-overgeslagen)
- [Waarschuwingen bij een voorstel](#waarschuwingen-bij-een-voorstel)
- [Regels en programma's](#regels-en-programmas)
- [Links en archief](#links-en-archief)
- [AI](#ai)
- [Terugdraaien](#terugdraaien)
- [Wikidata, Quarry en dumps](#wikidata-quarry-en-dumps)
- [De app zelf](#de-app-zelf)

## Verbinding en aanmelden

| Melding | Wat betekent het? | Wat doe je? |
|---|---|---|
| "Geen verbinding met Wikipedia. Controleer je internetverbinding." | je computer bereikt Wikipedia niet | kijk of Wikipedia in je browser werkt |
| "Wikipedia is overbelast; probeer het later opnieuw" | de servers hebben het druk | wacht enkele minuten |
| "Meld je eerst aan met je Wikipedia-account bij Instellingen, onder Accounts." | er is nog geen account | voeg er een toe |
| "Gebruik een botwachtwoord: de gebruikersnaam ziet er dan uit als Naam@app." | je vulde je gewone gebruikersnaam in | [maak een botwachtwoord](aan-de-slag.md#aanmelden-met-een-botwachtwoord) |
| "Aanmelden mislukt: ..." | Wikipedia weigerde; de reden staat erachter | kijk naam en wachtwoord na, of maak een nieuw botwachtwoord |
| "Je bent niet meer aangemeld bij Wikipedia." | de aanmelding is verlopen | klik bij je account op "Opnieuw controleren" |
| "Je toestemming is verlopen of ingetrokken. Meld je opnieuw aan." | je trok de toestemming in, of ze is te oud | klik op "Opnieuw aanmelden" |
| "Je hebt in de browser niet op tijd toestemming gegeven. Probeer het opnieuw." | er gingen tien minuten voorbij | begin opnieuw |
| "Aanmelden via de browser kan nog niet. Gebruik een botwachtwoord." | er is geen client-ID | gebruik een botwachtwoord |
| "Dit account hoort bij een andere wiki. Meld je opnieuw aan voor deze." | je veranderde het API-adres | meld je opnieuw aan |
| "Sleutelbos: ..." | je systeem kan geen wachtwoord bewaren | start op Linux een sleutelbosdienst; ontgrendel ze |

## Opslaan lukt niet

| Melding | Wat betekent het? | Wat doe je? |
|---|---|---|
| "Niet opgeslagen: ..." | Wikipedia weigerde de bewerking. De uitleg erachter komt van Wikipedia, vaak in het Engels | gaat het over een beveiliging of blokkade, dan mag je account dit niet. Gaat het over een filter, lees dan welke tekst het tegenhoudt |
| "Iemand anders bewerkte het artikel net. Probeer opnieuw." | een bewerkingsconflict | bereken het voorstel opnieuw |
| "Gestopt: ... schreef op je overlegpagina ..." | de [noodrem](veiligheid-en-privacy.md#de-noodrem) | lees het bericht, los het probleem op en klik op "Gelezen, verdergaan" |
| "Je bot heeft nog geen toestemming op ... Bevestig dat bij Instellingen zodra je die hebt." | botwijzigingen op een andere wiki | vraag daar toestemming en vink ze aan onder "Publiceren" |
| "Vul eerst een bewerkingssamenvatting in." | het veld is leeg | vul het in |
| "Er loopt al een taak." | er kan maar één lange klus tegelijk | wacht, of klik op "Stoppen" |
| "Wikipedia is niet bereikbaar. Over een minuut opnieuw." | tijdens automatisch opslaan | niets: de app probeert het een half uur lang |
| "De proefmodus is tijdens het werk aan- of uitgezet." | automatisch opslaan stopte daarom | start opnieuw |

## Waarom is een pagina overgeslagen?

Kies bij "Tonen" "Overgeslagen". Bij elke pagina staat een reden.

| Reden | Wat doe je? |
|---|---|
| "Geen wijziging nodig" | niets. Verwachtte je er wel een, kijk dan naar [beschermde tekst](zoeken-en-vervangen.md#beschermde-tekst) |
| "Alleen kleine of cosmetische wijzigingen" | niets, of haal het vinkje weg onder "Pagina's overslaan" |
| "Zoeken en vervangen wijzigde niets", "De spellinglijst wijzigde niets", "Alleen vaste correcties" | je koos zelf om die over te slaan |
| "Alleen spaties en regeleinden zouden veranderen", "Alleen hoofdletters zouden veranderen" | je koos zelf om die over te slaan |
| "Pagina bestaat niet" | kijk de titel na, of kies "Ook aanmaken" |
| "Deze pagina bestaat al" | je koos om alleen pagina's aan te maken |
| "Doorverwijzing", "Doorverwijspagina" | gebruik "Doorverwijzingen vervangen door hun doel", of haal het vinkje weg |
| "Bevat {{nobots}} of {{meebezig}}" | op de pagina staat een van die sjablonen. Laat ze met rust |
| "Bevat het sjabloon ..." | het staat in je lijst van sjablonen om over te slaan |
| "Pas nog bewerkt door ..." | probeer het later opnieuw |
| "Bevat de vereiste tekst niet", "Bevat uitgesloten tekst" | je voorwaarden onder "Pagina's overslaan" |
| "Korter dan het minimum", "Langer dan het maximum" | idem |
| "Bevat geen links", "Tekst nakijken vindt geen fouten" | idem |

## Waarschuwingen bij een voorstel

Een pagina met een waarschuwing wordt nooit automatisch opgeslagen.

| Waarschuwing | Wat doe je? |
|---|---|
| "Openende en sluitende haken van ... zijn niet meer in evenwicht." | er mist een `{{`, `}}`, `[[` of `]]`. Klik op "Tekst nakijken" en verbeter het, of keur af |
| "Er is een voetnoot verdwenen." | was dat de bedoeling? Zo niet, keur af en pas je regel aan |
| "Er zijn interne links verdwenen." | idem |
| "Een bestaande voetnoot is verdwenen of gewijzigd." | een wijziging van de AI raakte een bron. Vergelijk goed |
| "De pagina wordt meer dan 20% korter." | je regel haalt waarschijnlijk te veel weg |
| "De pagina zou leeg worden." | keur af en kijk je regels na |
| "Een AI-wijziging paste niet precies en is weggelaten: ..." | de rest van het voorstel klopt mogelijk wel |

## Regels en programma's

| Melding | Wat doe je? |
|---|---|
| "Regel '...' is geen geldige reguliere expressie: ..." | kijk haakjes en `\` na: [uitleg](zoeken-en-vervangen.md#8-tekens-met-een-eigen-betekenis) |
| "Regel '...' is te zwaar voor deze pagina" | maak het patroon preciezer, met `[^\n]*` in plaats van `.*` |
| "Subregels kunnen hoogstens tien niveaus diep gaan." | splits de regel op |
| "Het programma kan niet starten: ..." | kijk het pad na. Staat het programma niet in je PATH, geef dan het volledige pad |
| "Het programma was niet klaar binnen 60 seconden." | het programma hangt of is te traag |
| "Het programma gaf een fout: ..." | de laatste regel van zijn foutuitvoer staat erachter |
| "Het programma gaf geen tekst terug." | laat het script altijd de tekst teruggeven, ook als er niets verandert |
| "De titel bevat een teken dat dit programma als opdracht kan uitvoeren: ..." | start het script rechtstreeks, zonder `cmd` of `powershell -Command` |
| "De module gaf een fout: ..." | probeer ze bij "Regels uitproberen"; je ziet het regelnummer |

## Links en archief

| Melding | Wat betekent het? |
|---|---|
| "Dood, zonder archiefversie: ..." | zoek zelf een andere bron |
| "Stuurt door naar een algemene pagina of foutpagina; kijk na of de bron echt weg is: ..." | open de link en de archiefversie |
| "Het domein staat te koop. Zoek zelf een archiefversie van daarvoor: ..." | neem een versie van rond de bezochtdatum |
| "Reageert niet, niet aangepast: ..." | misschien tijdelijk |
| "Het Internet Archive reageerde niet. Probeer deze link later opnieuw: ..." | tijdelijk |
| "Alleen de eerste 60 van ... links zijn gecontroleerd." | publiceer eerst, en doe de pagina dan nog eens |

## AI

| Melding | Wat doe je? |
|---|---|
| "Claude Code is niet gevonden..." of "Codex is niet gevonden. Installeer het, of vul het pad in bij Instellingen." | zie [AI gebruiken](ai-gebruiken.md#een-route-kiezen) |
| "Claude Code is niet aangemeld. Voer in een terminal 'claude auth login' uit.", of hetzelfde voor Codex met 'codex login' | doe dat, en klik op "Opnieuw controleren" |
| "ANTHROPIC_API_KEY staat in je omgeving. Claude Code gebruikt dan die sleutel in plaats van je abonnement." | verwijder die omgevingsvariabele als je dat niet wilt |
| "De limiet van Claude Code is bereikt. ..." | wacht, of laat de API overnemen |
| "De limiet van Codex is bereikt. ..." | wacht, of kies een andere route |
| "Vul eerst je Anthropic API-sleutel in bij Instellingen.", of hetzelfde voor OpenAI | vul hem in, of kies de andere route |
| "Vul bij Instellingen de prijs per miljoen tokens in; zonder prijs kan de kostengrens niet werken." | vul beide prijzen in, of zet de grens op 0 |
| "Je grens per ronde is bereikt (...)." | start een nieuwe ronde, of verhoog de grens |
| "De AI-dienst is overbelast; probeer het later opnieuw" | wacht even |
| "De pagina is te lang voor de AI-opdracht." | bewerk ze met de hand of met regels |
| "De AI weigerde deze opdracht" | formuleer ze anders |

## Terugdraaien

| Melding | Wat betekent het? |
|---|---|
| "Zet eerst de proefmodus uit om een bewerking terug te draaien." | terugdraaien is ook een bewerking |
| "Latere bewerkingen maken automatisch terugdraaien onmogelijk. Doe het op Wikipedia zelf." | open de pagina en gebruik "Geschiedenis", met "Deze bewerking ongedaan maken" |
| "Deze bewerking was al teruggedraaid." | er is niets te doen |

## Wikidata, Quarry en dumps

| Melding | Wat doe je? |
|---|---|
| "De zoekdienst van Wikidata is niet bereikbaar." | wacht. Blijft het zo, kijk dan het adres na bij "Geavanceerd" |
| "Wikidata begrijpt deze zoekvraag niet. Kijk de SPARQL na." | verbeter je voorwaarden |
| "Quarry heeft geen resultaat voor deze zoekopdracht. Voer ze daar eerst uit." | klik op Quarry op "Submit Query" |
| "Dit resultaat heeft meer dan 200000 rijen. Voeg een LIMIT toe aan de zoekopdracht." | beperk de zoekopdracht |
| "Geen pagina's gevonden. Gebruik een bestand 'pages-articles' (.xml of .xml.bz2)." | je koos een ander soort dump |
| "De dump is beschadigd of onvolledig: ..." | download het bestand opnieuw |

## De app zelf

**De app start niet of toont een leeg venster.** Op Windows ontbreekt misschien WebView2, op Linux WebKitGTK 4.1.

**"Deze database komt van een nieuwere versie van WikiManitas. Installeer die versie opnieuw."** Je installeerde een oudere versie over een nieuwere. Neem de nieuwste.

**"Het bestand met je taken en concepten was beschadigd."** De app zette zelf de laatste goede reservekopie terug. Het beschadigde bestand is bewaard; de plaats staat in de melding. Kijk na of je laatste werk er nog is.

**"De dagelijkse reservekopie is mislukt: ..."** Vaak is de schijf vol. Maak plaats, of bewaar zelf een kopie elders.

**"Een ander programma gebruikt de database, bijvoorbeeld een tweede venster van WikiManitas. Sluit het en probeer opnieuw."** Dat kan ook een virusscanner of synchronisatieprogramma zijn.

**Een melding staat in het Engels.** De vertaling ontbreekt dan nog. Vergelijk ze met de lijsten hierboven, of meld het op GitHub.

**Staat je probleem er niet bij?** Klik op "Probleem melden" naast de melding, of in "Instellingen" bij "Over WikiManitas". GitHub opent in je browser, met de melding en de versie al ingevuld. Schrijf erbij wat je deed en wat er misging, en verstuur het; je hebt een account op GitHub nodig. De melding is openbaar: kijk na of je de paginatitels erin wilt delen, en zet er geen wachtwoorden of sleutels in. Een veiligheidsprobleem meld je niet openbaar, maar via het tabblad Security.
