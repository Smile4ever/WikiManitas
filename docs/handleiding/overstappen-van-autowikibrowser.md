# Overstappen van AutoWikiBrowser

Ken je AutoWikiBrowser (AWB), dan ben je hier snel thuis. Je neemt je instellingen mee.

- [Je instellingen importeren](#je-instellingen-importeren)
- [Wat komt mee?](#wat-komt-mee)
- [Waar vind ik...?](#waar-vind-ik)
- [Wat werkt anders?](#wat-werkt-anders)
- [Wat is er niet?](#wat-is-er-niet)

## Je instellingen importeren

1. Bewaar in AWB je instellingen als bestand (`.xml`).
2. Open "Botwijzigingen" en klik op "Importeren". De app maakt een nieuwe taak. In een bestaande taak kan het ook: klik bij stap 2 op "Regels of taak importeren".
3. Lees de meldingen onder de regels. Daar staat wat er meekwam en waar je op moet letten.
4. Klik op "Opslaan".
5. Probeer de regels op een paar pagina's, bij "Regels uitproberen".
6. Werk eerst in proefmodus.

Wat je in een bestaande taak al had ingevuld, blijft staan.

Een tekstbestand met titels kun je op dezelfde manier importeren vanuit de lijst met taken.

## Wat komt mee?

| In AWB | Hier |
|---|---|
| gewone regels (Find and replace) | regels onder "Zoeken en vervangen" |
| geavanceerde regels, met voorwaarden en regels eronder | een groep: een regel zonder zoektekst, met de andere als subregels |
| regels voor sjablonen | "Alleen in sjabloon (* is elk)" |
| sjablonen substitueren | "Sjabloon substitueren" |
| General fixes | de [vaste correcties](bewerkingen-kiezen.md#vaste-correcties) die op elke wiki werken |
| categorie toevoegen, vervangen, verwijderen | "Categorieën en vaste tekst" |
| bestand vervangen, verwijderen, in commentaar | "Sjablonen en bestanden" |
| tekst vooraan of achteraan | "Tekst vooraan" en "Tekst achteraan" |
| voorwaarden om over te slaan | "Pagina's overslaan" |
| samenvatting | de samenvatting, met `%%actions%%` erachter |
| paginalijst | de lijst van stap 1 |
| module (C# of Visual Basic) | komt mee, maar staat **uit** tot je ze zelf aanzet |
| extern programma | komt **niet** mee. Vul het zelf in onder "Programma" |

De laatste twee zijn een keuze voor je veiligheid. Een bestand van iemand anders mag niet zomaar een programma op je computer starten. Lees een module eerst na.

## Waar vind ik...?

| AWB | WikiManitas |
|---|---|
| Make list | "1. Lijst" |
| List comparer | "Vergelijken met een andere taak", of "Wat met de resultaten?" |
| Start | "Voorstellen berekenen" (F5) |
| Save | "Goedkeuren en publiceren" (G of Ctrl+Enter) |
| Skip | "Afkeuren" (A) |
| Bot, auto save | "Automatisch opslaan" |
| RegExTypoFix | "Spellinglijst" |
| Alerts | "Tekst nakijken" |
| Regex tester | "Regels uitproberen" |
| Database scanner | de bron "Databasedump" |
| External processing | "Programma" |
| Custom module | "Module voor AutoWikiBrowser (C# of Visual Basic)" |
| Logs | "Logboek exporteren" en het onderdeel "Logboek" |
| Disambiguation | "Links naar doorverwijspagina's laten oplossen" |

## Wat werkt anders?

- **Tekst in sjablonen, voetnoten en linkdoelen is standaard beschermd.** AWB wijzigde die vaak wel. Wil je dat hier ook, haal dan het vinkje onder de regels weg.
- **Je beoordeelt vooruit.** De app rekent een reeks voorstellen uit terwijl jij de eerste al bekijkt. Je hoeft niet per pagina te wachten.
- **Alles blijft bewaard.** Je kunt halverwege stoppen en volgende week verdergaan.
- **`$1`, `${naam}` en de codewoorden** `%%title%%`, `%%pagename%%`, `%%fullpagename%%`, `%%namespace%%`, `%%key%%` en de meeste andere werken zoals je gewend bent. In categorieën ook: `Bruggen|%%key%%`.
- **Reguliere expressies** lijken sterk op die van .NET, maar zijn niet helemaal gelijk. Een patroon dat hier niet werkt, krijgt een foutmelding. In een spellinglijst worden zulke patronen overgeslagen en geteld.
- **Automatisch opslaan** kan niet samen met een AI-opdracht.
- **Pagina's met alleen kleine of cosmetische wijzigingen** worden standaard overgeslagen.

## Wat is er niet?

- Plug-ins van AWB.
- Correcties voor sjablonen die alleen de Engelstalige Wikipedia heeft.
- Zoeken via Google.

De volledige vergelijking staat in [features.md](../features.md#compared-with-autowikibrowser) (Engels).
