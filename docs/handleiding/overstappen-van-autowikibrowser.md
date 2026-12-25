# Overstappen van AutoWikiBrowser

Ken je AutoWikiBrowser (AWB), dan ben je hier snel thuis. Je neemt je instellingen mee.

- [Je instellingen importeren](#je-instellingen-importeren)
- [Wat komt mee?](#wat-komt-mee)
- [Waar vind ik...?](#waar-vind-ik)
- [Wat werkt anders?](#wat-werkt-anders)
- [Modules](#modules)
- [Plug-ins](#plug-ins)
- [Wat is er niet?](#wat-is-er-niet)

## Je instellingen importeren

1. Bewaar in AWB je instellingen als bestand (`.xml`).
2. Open "Botbewerkingen" en klik op "Importeren". De app maakt een nieuwe taak. In een bestaande taak kan het ook: klik bij stap 2 op "Regels of taak importeren".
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
| instellingen van de plug-in Delinker | "Links naar een site". Andere plug-ins waarvan de instellingen niet meekomen, noemt de app |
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
| Google search | de bron "Google, Bing of DuckDuckGo" |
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

## Modules

De meeste modules werken zoals ze zijn. We lazen 49 modules die mensen voor AWB publiceerden, en vergeleken wat ze gebruiken met wat de app biedt. We hebben ze niet uitgevoerd: een module kan alles op je computer, en deze zijn door anderen geschreven.

| Wat de module gebruikt | Voorbeeld | Werkt het hier? |
|---|---|---|
| alleen de tekst, met gewone functies van .NET | bijna de helft van wat we lazen | ja |
| veelgebruikte functies van AWB (hieronder) | scripts die sjabloonparameters hernoemen of invullen | ja, in C# |
| andere functies van AWB, zoals de algemene correcties | "Customised General Fixes" | met bovenaan de regel `// reference: C:\AWB\WikiFunctions.dll`, en AWB op je computer |
| bestanden, programma's of internet | modules die een lijst uit een bestand lezen | ja, maar lees goed na wat ze doen |
| een eigen venster of melding | `MessageBox.Show` | met een regel `// reference: System.Windows.Forms.dll`; het venster kan het werk ophouden |
| het venster van AWB (`awb`) | geen enkele die we lazen | nee |

Deze functies van AWB zijn ingebouwd, voor C#:

- `Tools`: `GetTemplateParameterValue`, `GetTemplateParametersValues`, `SetTemplateParameterValue`, `UpdateTemplateParameterValue`, `AppendParameterToTemplate`, `RemoveTemplateParameter`, `RemoveTemplateParameters`, `RemoveDuplicateTemplateParameters`, `RenameTemplateParameter`, `GetTemplateArgumentCount`, `GetTemplateName`, `NestedTemplateRegex`, `FirstLetterCaseInsensitive`, `TurnFirstToUpper`, `TurnFirstToLower`, `IsRedirect`, `SplitToSections`
- `Namespace`: `Determine`, `IsMainSpace`, `IsTalk`, `IsUserSpace`. Ze kennen de Engelse en Nederlandse namen.
- `Parsers`: `GetTemplate`

Ze zijn voor deze app opnieuw geschreven, dus heel soms kan de uitkomst van AWB verschillen. Probeer een module altijd eerst met "Uitproberen". Heb je AWB wel, dan gebruikt de module met de regel `// reference:` de echte functies. De app vertelt die voor welke wiki de taak is, zodat ze ook namen zoals `[[Categorie:…]]` herkennen.

## Plug-ins

De app laadt geen plug-ins van AWB: die zijn gemaakt voor het venster van AWB. Wat ze doen is ingebouwd, ook van plug-ins die in AWB zelf niet meer werken.

| Plug-in | Hier |
|---|---|
| CFD, IFD | categorieën en bestanden bij "2. Bewerkingen". Je kunt regels plakken van een overlegpagina, zoals `* [[:Categorie:Oud]] naar [[:Categorie:Nieuw]]` |
| Delinker | ["Links naar een site"](bewerkingen-kiezen.md#links-naar-een-site). Een kopje dat leeg wordt, verdwijnt ook |
| TheTemplator | [sjabloonacties](bewerkingen-kiezen.md#sjablonen-en-bestanden), met `%%param:naam%%` voor de waarde van een andere parameter |
| CSVLoader | de bron ["Eigen tabel (CSV)"](lijsten-maken.md#een-eigen-tabel) |
| NoLimits | niet nodig: een lijst kan een miljoen pagina's hebben |
| Bing, Yahoo | de bron "Google, Bing of DuckDuckGo" |
| Fronds | bewaar de lijst met regels als bestand en importeer die, of zet de regels op een wikipagina en gebruik die als "Spellinglijst" |
| TypoScan | de bron ["Pagina's met waarschijnlijk spelfouten"](lijsten-maken.md#lijsten-en-bewerkingen). Die zoekt op de wiki zelf, zonder de server die TypoScan nodig had |
| Kingbotk | de sjabloonactie "Sjabloon toevoegen als het ontbreekt", die ook het verzamelsjabloon van WikiProjecten kent, met `%%class%%` voor [de klasse van het artikel](bewerkingen-kiezen.md#de-klasse-van-een-artikel) |

## Wat is er niet?

- De plug-ins van AWB zelf: de app heeft een eigen versie van wat ze doen.
- Correcties voor sjablonen die alleen de Engelstalige Wikipedia heeft, en automatische onderhoudssjablonen.
- Wiki's buiten Wikimedia.

De volledige vergelijking: [WikiManitas en AutoWikiBrowser vergeleken](vergelijking-met-autowikibrowser.md).
