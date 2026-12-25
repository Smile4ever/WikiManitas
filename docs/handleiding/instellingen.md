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

Zie [AI gebruiken](ai-gebruiken.md) voor de route, het model, de grenzen en de sleutels van archive.org. "Geen AI: verberg alles wat AI gebruikt" [zet AI helemaal uit](ai-gebruiken.md#zonder-ai-werken). Verder staan hier:

| Instelling | Uitleg | Standaard |
|---|---|---|
| "Zinnen per ronde" | bij verouderde zinnen, 1 tot 100 | 10 |
| "Zoekopdrachten per zin" | hoe vaak de AI op het web mag zoeken, 0 tot 10 | 3 |
| "Bij verouderde zinnen leren uit wat ik afkeurde of aanpaste" | | aan |

## Opslag

Hier zie je hoe groot de database is.

- **"Oude teksten wissen"** haalt de volledige tekst weg van pagina's die je meer dan 30 dagen geleden afhandelde. Het logboek en terugdraaien blijven werken; alleen het verschil zie je niet meer in de app.
- **Reservekopieën:** zie [Reservekopieën](veiligheid-en-privacy.md#reservekopieën).

## Extensies

Een extensie is een klein programma van iemand anders dat knoppen en controles toevoegt aan de editor. Niet op Android.

1. Klik op "Installeren uit een bestand" en kies een `.zip` of `.xpi` die voor WikiManitas gemaakt is.
2. Lees wat ze mag doen en klik op "Installeren en toestaan". WikiManitas controleert niet wie ze gemaakt heeft: doe dit alleen als je die persoon vertrouwt.
3. In de editor staat nu een knop "Extensies". Wat een extensie voorstelt, komt in je tekst; bekijk het verschil voor je publiceert. Haar controles staan bij "Tekst controleren".

Een extensie kan niet publiceren, niet aanmelden, niet op internet en je bestanden niet openen. Ze kan wel iets voorstellen dat juist lijkt en toch fout is.

Bij *Extensies* zet je er ook een uit, zie je wat ze de laatste keer schreef, of verwijder je ze. Mislukt ze drie keer na elkaar, dan zet de app ze uit. Om er een bij te werken, installeer je het nieuwere bestand; wat ze onthouden heeft, blijft. Extensies voor een browser werken hier niet.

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
