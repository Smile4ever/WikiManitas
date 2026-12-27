# Instellingen

Open ze met de knop rechtsboven, of zoek er een met Ctrl+P. Links kies je een groep. "Opslaan" bewaart alle groepen tegelijk. Zolang er "Nog niet opgeslagen." staat, kun je met "Weggooien" terug. De proefmodus, je accounts en de plaats van de tabbladen gelden meteen.

- [Algemeen](#algemeen)
- [Accounts](#accounts)
- [Publiceren](#publiceren)
- [Verouderde zinnen](#verouderde-zinnen)
- [AI](#ai)
- [Opslag](#opslag)
- [Geavanceerd](#geavanceerd)
- [Over WikiManitas](#over-wikimanitas)

## Algemeen

| Instelling | Uitleg | Standaard |
|---|---|---|
| "Standaardwiki" | de wiki waarop elk nieuw tabblad begint | en.wikipedia.org |
| "Taal van de app" | twintig talen, of "Taal van het systeem" | systeem |
| "Losse letters als sneltoets (G keurt goed, A keurt af)" | zet dit uit als je per ongeluk toetsen raakt | aan |
| "Kleuren in wikitekst" | kleur voor sjablonen, links en voetnoten | aan |
| "De tabbladen onder elkaar aan de zijkant tonen" | | uit |
| "Een geluid afspelen als een taak klaar is" | alleen bij klussen van meer dan vijf seconden die je niet zelf stopte | uit |

## Accounts

Zie [Accounts](startscherm-en-tabbladen.md#accounts).

## Publiceren

| Instelling | Uitleg | Standaard |
|---|---|---|
| "Proefmodus: goedgekeurde voorstellen niet publiceren" | hetzelfde als de knop rechtsboven | aan |
| "Bewerkingen als botbewerking markeren" | alleen als je bottoestemming dit soort bewerkingen dekt | uit |
| "Minste aantal seconden tussen twee bewerkingen" | 0 tot 300 | 5 |
| "Volglijst" | of pagina's die je bewerkt op je volglijst komen | "Zoals in mijn voorkeuren op Wikipedia" |
| "Stoppen met opslaan bij een nieuw bericht op mijn overlegpagina" | de [noodrem](veiligheid-en-privacy.md#de-noodrem) | aan |

Voegde je andere wiki's toe, dan staan ze hier ook. Per wiki vink je "Mijn bot heeft hier toestemming" aan als dat zo is. "Verwijderen" haalt de wiki uit je lijst.

### Samenvattingen in je eigen taal

De app schrijft zelf korte samenvattingen, zoals "dubbele categorie weg". Ze heeft die in 50 talen. Voor een andere taal, of om ze te verbeteren:

1. Kies bij "Bewerkingssamenvattingen" de wiki en open "Samenvattingen aanpassen".
2. Schrijf je eigen tekst naast de Engelse, of klik op "Laat de AI ze vertalen". Wat je zelf schreef, blijft staan.
3. Lees de vertalingen na. De AI laat weg wat ze niet kent, maar kan zich in een kleine taal vergissen.
4. Klik op "Samenvattingen opslaan". Ze gelden voor elke wiki in die taal.

Laat de tekens tussen accolades staan, zoals `{0}`: daar zet de app een titel, een getal of een naam. Een leeg veld gebruikt de grijze tekst.

## Verouderde zinnen

| Instelling | Uitleg | Standaard |
|---|---|---|
| "Categorieën, één per regel" | waar de app zoekt | Computing, Transport |
| "Aantal niveaus ondercategorieën" | 0 tot 5 | 2 |
| "Maximaal aantal artikelen" | 1 tot 50.000, verdeeld over de categorieën | 1000 |
| "Signaalwoorden, één per regel" | woorden die op een verouderde zin wijzen | tien Engelse woorden, of elf Nederlandse als de Nederlandstalige Wikipedia je standaardwiki is |

Deze zijn voor je standaardwiki. Elke andere wiki heeft eigen categorieën, niveaus en signaalwoorden: open daar *Verouderde zinnen* en klik op "Wijzigen". Het maximale aantal artikelen is voor alle wiki's hetzelfde.

## AI

Zie [AI gebruiken](ai-gebruiken.md) voor de route, het model en de grenzen. "Geen AI: verberg alles wat AI gebruikt" [zet AI helemaal uit](ai-gebruiken.md#zonder-ai-werken). Verder staan hier:

| Instelling | Uitleg | Standaard |
|---|---|---|
| "Zinnen per ronde" | bij verouderde zinnen, 1 tot 100 | 10 |
| "Zoekopdrachten per zin" | hoe vaak de AI op het web mag zoeken, 0 tot 10. Bij 0 leest de AI in een gesprek ook geen webpagina's | 3 |
| "Bij verouderde zinnen leren uit wat ik afkeurde of aanpaste" | | aan |

## Opslag

Hier zie je hoe groot de database is.

- **"Oude teksten wissen"** haalt de volledige tekst weg van pagina's die je meer dan 30 dagen geleden afhandelde. Het logboek en terugdraaien blijven werken; alleen het verschil zie je niet meer in de app.
- **Reservekopieën:** zie [Reservekopieën](veiligheid-en-privacy.md#reservekopieën).

## Extensies

Een extensie is een klein programma van iemand anders dat knoppen en controles toevoegt aan de editor, of in voorbeelden werkt. Niet op Android.

1. Klik op "Installeren uit een bestand" en kies een `.zip` of `.xpi`, gemaakt voor WikiManitas of een van de [extensies voor Firefox](#extensies-voor-firefox) die hier werken, of een [gebruikersscript](#gebruikersscripts) (`.user.js`).
2. Lees wat ze mag doen en klik op "Installeren en toestaan". WikiManitas controleert niet wie ze gemaakt heeft: doe dit alleen als je die persoon vertrouwt.
3. In de editor staat nu een knop "Extensies". Wat een extensie voorstelt, komt in je tekst; bekijk het verschil voor je publiceert. Haar controles staan bij "Tekst controleren".

Een extensie kan niet publiceren, niet aanmelden en je bestanden niet openen. Een extensie gemaakt voor WikiManitas kan ook niet op internet; een [extensie voor Firefox](#extensies-voor-firefox) of gebruikersscript bereikt alleen de websites die je ziet voor je ze installeert. Ze kan wel iets voorstellen dat juist lijkt en toch fout is.

Bij *Extensies* zet je er ook een uit, zie je wat ze de laatste keer schreef, of verwijder je ze. Mislukt ze drie keer na elkaar, dan zet de app ze uit. Om er een bij te werken, installeer je het nieuwere bestand; wat ze onthouden heeft, blijft.

### Extensies voor Firefox

Deze werken in elk voorbeeld in WikiManitas:

| Extensie | Wat ze hier doet |
|---|---|
| [Middle Click On Page Closes Tab](https://addons.mozilla.org/firefox/addon/middle-click-on-page-close-tab/) | een klik met de middelste knop naast een link sluit het tabblad |
| [Double Click On Page Closes Tab](https://addons.mozilla.org/firefox/addon/double-click-on-page-close-tab/) | een dubbelklik sluit het tabblad |
| [Delete Tab](https://addons.mozilla.org/firefox/addon/delete-tab/) | Delete sluit het tabblad, nadat je in het voorbeeld hebt geklikt |
| [Multi Links Plus](https://addons.mozilla.org/firefox/addon/multi-links-plus/) | sleep met de rechterknop een kader rond links om ze allemaal te openen of te kopiëren |
| [ScrollKey](https://addons.mozilla.org/firefox/addon/scrollkey/) | J en K schuiven de pagina, G gaat naar het einde en GG naar het begin, nadat je in het voorbeeld hebt geklikt |
| [Translate Now](https://addons.mozilla.org/firefox/addon/translate-now/) | opent een vertaling van de pagina of van de geselecteerde tekst in je browser |
| [Swift Bookmarks for Diigo](https://addons.mozilla.org/firefox/addon/swift-bookmarks-for-diigo/) | bewaart de pagina in Diigo en toont je Diigo-bibliotheek in een tabblad |
| [Tab Center Reborn](https://addons.mozilla.org/firefox/addon/tabcenter-reborn/) | toont de tabbladen van WikiManitas onder elkaar in een paneel naast de pagina |
| [Who Wrote That?](https://addons.mozilla.org/firefox/addon/whowrotethat/) | toont wie welk deel van een artikel schreef: klik op "Who Wrote That?" boven de tekst en daarna op een stuk tekst |
| [Wikipedia Peek](https://addons.mozilla.org/firefox/addon/wikipedia-peek/) | toont het begin van een artikel, met een afbeelding, als je een link aanwijst |
| [Entity Explosion](https://addons.mozilla.org/firefox/addon/entity-explosion/) | toont wat Wikidata over de pagina weet, met links naar andere websites erover |
| [Wikimedia Commons Search](https://addons.mozilla.org/firefox/addon/wikimedia-commons-search/) | zoekt afbeeldingen over de geselecteerde tekst |
| [Resurrect Pages](https://addons.mozilla.org/firefox/addon/resurrect-pages/) | opent een gearchiveerde versie van een pagina of een dode link |
| [Reverse Image Search](https://addons.mozilla.org/firefox/addon/image-reverse-search/) | zoekt andere plaatsen met dezelfde afbeelding: klik er met rechts op |

Ze staan bij *Catalogus*, de pagina na *Extensies*. Klik op "Installeren", lees wat de extensie mag doen en klik op "Installeren en toestaan". De app haalt de namen, afbeeldingen en bestanden van addons.mozilla.org en greasyfork.org als je dit deel van de instellingen opent. Is er een nieuwere versie, dan staat er "Bijwerken" op de knop; er wordt niets vanzelf bijgewerkt.

Veel andere extensies kunnen ook werken, als ze niets nodig hebben dat alleen een browser heeft, zoals geschiedenis: bewaar het `.xpi`-bestand en gebruik "Installeren uit een bestand". Vraagt ze meer, dan zegt de app dat.

- Een "tabblad" is een tabblad van WikiManitas. Pagina's van de wiki openen hier in een tabblad, en andere links in je browser. Een "nieuw venster" is altijd je browser.
- Een tabblad dat je per ongeluk sloot, komt terug met Ctrl+Shift+T.
- Een extensie met een knop heeft die bovenaan in de app, naast "Sneltoetsen". Een klik opent haar popup of doet iets met de pagina.
- Wat een extensie aan het menu toevoegt, vind je met een rechtermuisklik in het voorbeeld, op een tabblad of op haar knop. Shift + rechtermuisklik geeft het gewone menu, bijvoorbeeld om tekst te kopiëren.
- De eigen opties van een extensie staan onder de knop "Instellingen" ernaast.
- Een paneel naast de pagina open en sluit je met de knop van de extensie. Sleep de rand om de breedte te veranderen. In een smal venster is er geen paneel.
- Is het paneel een lijst van je tabbladen, dan verbergt WikiManitas zijn eigen tabbladen, bovenaan of aan de zijkant. Ze komen terug als je het paneel sluit, de extensie uitschakelt of het venster smal maakt. Met "Ga naar" (Ctrl+P) vind je ze altijd.
- Sneltoetsen van een extensie werken als WikiManitas dezelfde toetsen niet zelf gebruikt.
- Bij sommige extensies kun je je aanmelden bij een website. Dat gebeurt in een apart venster van WikiManitas, op de website zelf, want de extensie kan de aanmelding in je browser niet gebruiken. Verwijder je de extensie, dan is die aanmelding ook weg.
- Er zijn geen bladwijzers van een browser en geen downloads.
- Een extensie voor Wikipedia vindt hier wat ze rond de tekst van een artikel verwacht, zoals de titel en de hulpmiddelen. Je ziet die alleen als ze er iets aan toevoegt. Wat de menu's of de vormgeving van Wikipedia zelf verandert, doet hier niets, en wat een aanmelding nodig heeft ook niet.
- *Who Wrote That?*: de gegevens komen van WikiWho, een dienst op servers van Wikimedia. De eerste keer kan dat voor een artikel een minuut duren. Het werkt voor sommige taalversies van Wikipedia.
- *Swift Bookmarks for Diigo*: klik op de knop om je de eerste keer aan te melden bij Diigo. De extensie verandert niets aan de website van Diigo zelf, en kan geen bladwijzers uit je browser overzetten. Een schermafbeelding werkt alleen op Windows. Sommige kleine afbeeldingen in de bibliotheek kunnen ontbreken.
- *Tab Center Reborn*: het bolletje voor wijzigingen die nog niet gepubliceerd zijn, staat niet in de lijst; tabbladen vastzetten of dempen, containers en privévensters bestaan hier niet.
- Zo'n extensie ziet de pagina in het voorbeeld. Ze kan niet aan de rest van de app. Mag ze een website gebruiken, dan kan ze de tekst van de pagina daarheen sturen; bekijk de lijst dus voor je op "Installeren en toestaan" klikt. Ze krijgt nooit je aanmelding bij Wikipedia of de cookies van je browser, en kan van een wiki alleen lezen. De websites van Wikimedia waarvan ze leest, staan ook in die lijst.

### Gebruikersscripts

Een gebruikersscript is één bestand dat eindigt op `.user.js`, zoals voor Greasemonkey, Tampermonkey of Violentmonkey. Het werkt in voorbeelden en op de wijzigingen van je [volglijst](volglijst.md).

| Gebruikersscript | Wat het hier doet |
|---|---|
| [Firepatrol](https://greasyfork.org/scripts/8135) | op je volglijst: M of F9 markeert de wijziging als gecontroleerd en gaat naar de volgende, T bedankt de auteur |

Firepatrol staat ook bij *Catalogus*. Een ander script bewaar je als bestand en installeer je met "Installeren uit een bestand". Alleen eenvoudige scripts werken: vraagt er een iets wat de app niet heeft, zoals cookies, dan zegt de app dat.

- Op je volglijst kan een script alleen controleren of bedanken net nadat je een toets indrukt, en één keer per toets. Beide zijn openbaar. T vraagt geen bevestiging.
- Sommige scripts hebben andere bestanden nodig, zoals jQuery. De app haalt die één keer op, als je het script installeert, en toont waar ze vandaan komen.
- Is er geen volgende wijziging, dan blijft de volglijst open.
- In proefmodus verandert er niets op de wiki.
- Zet je de sneltoetsen met losse letters uit, dan krijgen scripts die letters ook niet.

Wil je er zelf een maken? Zie [Writing an extension](../writing-extensions.md) (Engels).

## Geavanceerd

Laat dit met rust, tenzij je weet waarom je het verandert.

| Instelling | Uitleg |
|---|---|
| "API-adres" | het adres van je standaardwiki. Kies je er een onder "Algemeen", dan wordt dit ingevuld. Moet met `https` beginnen |
| "Client-ID om je aan te melden via de browser (OAuth)" | voor je eigen OAuth-app |
| "Adres van de risicodienst (Lift Wing)" | waar de score bij vandalisme vandaan komt |
| "Adres van de zoekdienst van Wikidata" | voor zoekvragen op Wikidata |

### Je eigen OAuth-app registreren

Met een eigen client-ID kun je je [via de browser aanmelden](aan-de-slag.md#aanmelden-met-de-browser).

1. Meld je in je browser aan op Meta-Wiki, met een bevestigd e-mailadres.
2. Open "Je eigen OAuth-app registreren" en klik op "Registratieformulier openen". De naam, de beschrijving en het callback-adres zijn al ingevuld.
3. Laat het project op alle projecten staan, en "confidential" uit.
4. Vink de rechten aan die de app opsomt.
5. Verstuur het formulier en kopieer de "client application key" naar het veld. Het geheim heb je niet nodig.
6. Klik op "Opslaan" en meld je aan bij Accounts. Tot Wikimedia de app goedkeurt, kan alleen jij ze gebruiken.

## Over WikiManitas

- het versienummer
- "Welkomstschermen opnieuw tonen"
- "Eén keer per dag op GitHub kijken of er een nieuwere versie is" (standaard aan)
- "Nu kijken"
- "Probleem melden": zie [Problemen oplossen](problemen-oplossen.md#de-app-zelf)
