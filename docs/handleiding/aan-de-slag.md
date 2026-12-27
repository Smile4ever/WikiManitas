# Aan de slag

In dit hoofdstuk installeer je WikiManitas, meld je je aan en doe je je eerste bewerking.

- [Installeren](#installeren)
- [De eerste start](#de-eerste-start)
- [Aanmelden met een botwachtwoord](#aanmelden-met-een-botwachtwoord)
- [Aanmelden met de browser](#aanmelden-met-de-browser)
- [Proefmodus of publiceren](#proefmodus-of-publiceren)
- [Je eerste bewerking](#je-eerste-bewerking)
- [Je eerste botwijziging](#je-eerste-botwijziging)
- [Nieuwe versies](#nieuwe-versies)
- [Wat kan er misgaan?](#wat-kan-er-misgaan)

## Installeren

Haal de nieuwste versie op bij <https://github.com/Smile4ever/WikiManitas/releases>.

| Systeem | Bestand | Let op |
|---|---|---|
| Windows 10 en 11 | `.exe` | De app gebruikt WebView2 voor haar venster. Dat staat normaal al op je computer. |
| macOS | `.dmg` | |
| Linux | `.deb`, `.rpm` of `.AppImage` | Je hebt WebKitGTK 4.1 nodig. Op Debian en Ubuntu komt dat met de `.deb` mee. |
| Android 7 of nieuwer | `.apk` | Sta je browser of bestandsbeheer toe om apps te installeren. [Wat er anders is op Android](android.md). |

De bestanden zijn niet ondertekend. Daarom vraagt je systeem de eerste keer om bevestiging:

- **Windows** toont een venster van SmartScreen. Kies "Meer informatie" en daarna "Toch uitvoeren".
- **macOS** houdt de app eerst tegen. Sta ze toe bij de systeeminstellingen, onder Privacy en beveiliging.

Wil je zeker zijn dat je download heel is, vergelijk hem dan met het bestand `SHA256SUMS` op dezelfde pagina.

## De eerste start

De eerste keer loopt de app vier stappen met je door.

1. **"Kies je taal".** De app stelt de taal van je systeem voor. Klik op een taal en dan op "Volgende".
2. **"Meld je aan bij Wikipedia".** Hieronder lees je hoe dat gaat. Wil je eerst rondkijken, kies dan "Doorgaan zonder account". Je kunt dan alles uitproberen, maar niets publiceren.
3. **"Wil je AI gebruiken?"** Dat hoeft niet: al de rest werkt zonder AI. Wil je het wel, lees dan [AI gebruiken](ai-gebruiken.md).
4. **"Eerst proberen of meteen publiceren?"** Kies "Proefmodus" en klik op "Aan de slag".

Je kunt de stappen later opnieuw bekijken: ga naar "Instellingen", dan "Over WikiManitas", en klik op "Welkomstschermen opnieuw tonen".

## Aanmelden met een botwachtwoord

Een botwachtwoord is een apart wachtwoord dat Wikipedia voor één programma maakt. Je hoeft er geen bot voor te hebben. Je gewone wachtwoord geef je nooit aan de app, en een botwachtwoord kun je intrekken zonder je gewone wachtwoord te wijzigen.

1. Klik op "Botwachtwoord maken op Wikipedia". In je browser opent Speciaal:BotWachtwoorden.
2. Meld je daar aan en geef het botwachtwoord een naam, bijvoorbeeld `wikimanitas`.
3. Vink de rechten aan. Je hebt minstens het recht nodig om pagina's te bewerken en om pagina's aan te maken. Wil je je volglijst en meldingen in de app gebruiken, laat haar dan ook je volglijst bekijken en bewerken, wijzigingen controleren en je meldingen bekijken.
4. Wikipedia toont één keer een gebruikersnaam zoals `Naam@wikimanitas` en een lang wachtwoord. Neem ze over in "Gebruikersnaam" en "Wachtwoord voor de app (botwachtwoord)".
5. Klik op "Aanmelden". Lukt het, dan staat er "Aangemeld" bij je account.

Gebruik de volledige gebruikersnaam, met `@` en wat erachter staat. Zonder dat stuk weigert de app met "Gebruik een botwachtwoord: de gebruikersnaam ziet er dan uit als Naam@app."

Je wachtwoord komt in de sleutelbos van je systeem, niet in een bestand van de app.

## Aanmelden met de browser

Zie je de knop "Aanmelden met de browser", dan heb je geen botwachtwoord nodig.

1. Klik op de knop. Je browser opent Wikipedia.
2. Meld je daar aan als dat nog niet zo is, en geef toestemming.
3. Keer terug naar de app. Je krijgt tien minuten de tijd.

De app ziet je wachtwoord nooit. Voor een ander account meld je je eerst in je browser met dat account aan. Kies "Botwachtwoord gebruiken" als je toch een botwachtwoord wilt.

De knop komt er voor Wikipedia en de zusterprojecten zodra Wikimedia WikiManitas heeft goedgekeurd. Gebruik tot dan een botwachtwoord. Voor een andere wiki heb je een client-ID van die wiki nodig. Zie [Instellingen, Geavanceerd](instellingen.md#geavanceerd). Je toestemming intrekken kan op Wikipedia, bij Speciaal:OAuthManageMyGrants.

## Proefmodus of publiceren

In **proefmodus** werkt alles, maar er wordt niets gepubliceerd. Knoppen krijgen dan een andere naam, zoals "Goedkeuren (proef)" of "Opslaan (proef)". Zo kun je zonder risico leren wat de app doet.

Rechtsboven zie je altijd waar je staat: "Proefmodus" of "Publiceren staat aan". Klik op die knop om te wisselen, en bevestig met "Beginnen met publiceren" of "Overschakelen naar proefmodus".

Goed om te weten:

- Wat je in proefmodus goedkeurde, wordt later niet vanzelf gepubliceerd. Je keurt het opnieuw goed.
- Terugdraaien kan niet in proefmodus.
- IABot werkt niet in proefmodus, omdat die geen rekening met de proefmodus houdt.
- Eén ding is ook in proefmodus openbaar: vraag je de AI een archieflink en is er nog geen kopie, dan kan ze die pagina laten opslaan bij het Internet Archive.

## Je eerste bewerking

Neem een kleine verbetering, zoals een tikfout. Doe het eerst in proefmodus.

1. Typ op het startscherm bij "Een pagina openen om te bewerken" het begin van een titel. De app stelt titels voor. Kies er een en klik op "Openen".
2. De wikitekst verschijnt. Verbeter de fout.
3. Klik op "Verschil". Links zie je wat er stond, rechts wat het wordt.
4. Kijk onderaan naar de "Bewerkingssamenvatting". De app stelt er een voor. Pas ze aan als je wilt.
5. Klik op "Opslaan (proef)". Er gebeurt niets op Wikipedia.

Klaar voor het echte werk?

1. Klik rechtsboven op "Proefmodus" en dan op "Beginnen met publiceren".
2. Open de pagina, kijk het verschil nog eens na en klik op "Publiceren".
3. Klik op "Wijziging bekijken" om de bewerking op Wikipedia te zien.

Toch een vergissing? Klik op "Terugdraaien" en dan op "Ja, terugdraaien op Wikipedia". Later kan dat ook vanuit het [Logboek](logboek.md).

## Je eerste botwijziging

"Bot" klinkt groot, maar het is gewoon dezelfde bewerking op meerdere pagina's, die jij een voor een goedkeurt. Doe ook dit eerst in proefmodus.

1. Kies op het startscherm "Botbewerkingen" en klik op "Nieuwe taak".
2. Bij "1. Lijst": kies als "Bron" "Zoekopdracht" en typ een fout tussen aanhalingstekens, bijvoorbeeld `insource:"definately"`. Zet "Hoogstens" op 10 en klik op "Ophalen".
3. Klik op "Bewerkingen kiezen". Klik onder "Zoeken en vervangen" op "Regel toevoegen". Vul bij "Zoeken" `definately` in en bij "Vervangen door" `definitely`. Klik op "Opslaan".
4. Ga naar "3. Beoordelen" en klik op "Voorstellen berekenen".
5. Bekijk elk verschil. Klik op "Goedkeuren (proef)" of op "Afkeuren".

Meer daarover in [Botwijzigingen](botwijzigingen.md).

## Nieuwe versies

De app kijkt één keer per dag op GitHub of er een nieuwere versie is, en downloadt die op de achtergrond. Staat ze klaar, dan lees je dat op het startscherm. Ze wordt geïnstalleerd als je de app sluit; met "Nu herstarten" gebeurt dat meteen. Je taken en concepten blijven staan.

- De app installeert alleen een versie die met de sleutel van het project is ondertekend. Zo kan niemand er een ander programma tussen schuiven.
- Ze installeert niet zolang er nog een venster van WikiManitas open is, of terwijl de computer afsluit. De volgende keer probeert ze het opnieuw.
- Dit werkt op Windows, op macOS en met de AppImage voor Linux. Met een `.deb`- of `.rpm`-pakket en op Android meldt de app de nieuwe versie alleen: kies "Bekijken op GitHub" en installeer ze zoals de eerste keer.

Je kunt allebei uitzetten bij "Instellingen", onder "Over WikiManitas". Zet je alleen het installeren uit, dan krijg je de knop "Nu installeren". Daar kijk je met "Nu kijken" ook meteen.

## Wat kan er misgaan?

- **"Aanmelden mislukt".** Kijk de gebruikersnaam na, met het stuk na `@`. Maak bij twijfel een nieuw botwachtwoord.
- **De app zegt dat ze een sleutelbos niet kan gebruiken.** De melding begint met "Sleutelbos:". Op Linux moet er een sleutelbosdienst draaien, zoals GNOME Keyring of KWallet.
- Andere meldingen staan in [Problemen oplossen](problemen-oplossen.md).
