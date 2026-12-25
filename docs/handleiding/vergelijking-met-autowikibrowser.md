# WikiManitas en AutoWikiBrowser vergeleken

**Waarvoor dient het?** Zien wat gelijk is, wat verschilt en wat maar een van de twee kan. Wil je overstappen, lees dan [Overstappen van AutoWikiBrowser](overstappen-van-autowikibrowser.md).

> Opgesteld in december 2026, met de handleiding van AutoWikiBrowser (AWB) op de Engelse Wikipedia en de broncode van de plug-ins. We hebben de twee niet op elk punt naast elkaar uitgevoerd.

- [In het kort](#in-het-kort)
- [Het programma](#het-programma)
- [Een lijst maken](#een-lijst-maken)
- [Bewerkingen](#bewerkingen)
- [Beoordelen en opslaan](#beoordelen-en-opslaan)
- [Plug-ins](#plug-ins)
- [Alleen in AutoWikiBrowser](#alleen-in-autowikibrowser)
- [Alleen in WikiManitas](#alleen-in-wikimanitas)

## In het kort

| Je wilt | Meest geschikt |
|---|---|
| een programma dat veel bewerkers al jaren gebruiken | AWB. WikiManitas is jong en vooral getest met een nagebootste Wikipedia |
| alle algemene correcties voor de Engelse Wikipedia, met automatische onderhoudssjablonen | AWB |
| een wiki die niet van Wikimedia is | AWB |
| macOS, Linux of Android | WikiManitas |
| halverwege stoppen, concepten bewaren en een hele taak terugdraaien | WikiManitas |
| Wikidata, archieflinks of AI in je bewerkingen | WikiManitas |

## Het programma

| Onderwerp | AutoWikiBrowser | WikiManitas |
|---|---|---|
| Systeem | Windows. Werkt deels op Linux met Wine | Windows, macOS, Linux en Android |
| Wiki's | Wikimediawiki's en andere sites met MediaWiki | alleen Wikimediawiki's, per tabblad een andere als je wilt |
| Toestemming | op de Engelse Wikipedia vraag je eerst toegang; het programma controleert dat | de app controleert niets. De regels van je wiki, zoals die over bots, gelden wel |
| Werkwijze | pagina per pagina; met "pre-parse mode" slaat het eerst de pagina's zonder wijziging over | een reeks voorstellen wordt vooraf berekend |
| Instellingen | één bestand met instellingen (`.xml`) | taken die in de app bewaard blijven, met export (`.json`). Leest de bestanden van AWB |
| Halverwege stoppen | je bewaart de lijst en de instellingen zelf | lijst, voorstellen en concepten blijven bewaard |
| Veilig proberen | zelf niet opslaan | proefmodus voor de hele app |
| Starten met een snelkoppeling | met een instellingenbestand en een profiel | met een taak, die meteen kan beginnen rekenen |
| Taal van het scherm | Engels | 15 talen |

## Een lijst maken

| Onderwerp | AutoWikiBrowser | WikiManitas |
|---|---|---|
| Categorieën, links, sjablonen, bestanden, zoeken, volglijst, bijdragen, speciale pagina's | ja | ja |
| Google | hoogstens 100 resultaten | Google, Bing of DuckDuckGo, in een venster waarin je zelf zoekt |
| Databasedump | ja, uit een uitgepakt bestand | ja, zonder uitpakken |
| Webpagina als bron | ja, ook met een reguliere expressie | ja, alle links naar pagina's van de wiki |
| Check Wikipedia | ja | ja |
| Wikidata, Quarry, probleemlijst op een wikipagina | nee | ja |
| Tabel (CSV) met waarden per pagina | met de plug-in CSVLoader | ja |
| Filteren, vergelijken, splitsen, overlegpagina's, doelen van doorverwijzingen | ja | ja |

## Bewerkingen

| Onderwerp | AutoWikiBrowser | WikiManitas |
|---|---|---|
| Zoeken en vervangen, met reguliere expressies | ja (.NET) | ja; de patronen verschillen een beetje |
| Tekst in sjablonen, voetnoten en links | verandert mee, tenzij je anders kiest | beschermd, tenzij je anders kiest |
| Voorwaarden en regels onder regels | ja | ja |
| Spellinglijst (RegExTypoFix) | ja | ja, dezelfde lijsten |
| Algemene correcties | veel, in één keer aan | minder, [een voor een](bewerkingen-kiezen.md#vaste-correcties) te kiezen |
| Automatische onderhoudssjablonen, zoals "wees" en "beginnetje" | ja | nee |
| Categorieën, bestanden, tekst vooraan of achteraan | ja | ja |
| Sjabloonparameters wijzigen | met regels, een module of een plug-in | [sjabloonacties](bewerkingen-kiezen.md#sjablonen-en-bestanden) |
| Links naar doorverwijspagina's | ja | ja, als je wilt met een voorstel van de AI |
| Dode links | meldt `{{Dead link}}` | controleert links en voegt een archiefversie toe, op de standaardwiki |
| Module in C# of Visual Basic | ja | ja; op macOS en Linux als PowerShell geïnstalleerd is. [Welke werken](overstappen-van-autowikibrowser.md#modules) |
| Extern programma | ja | ja |
| Pagina's overslaan | veel voorwaarden, ook "het resultaat ziet er gelijk uit" door de HTML te vergelijken | bijna dezelfde voorwaarden. Cosmetische wijzigingen herkent de app aan hun soort, niet door de HTML te vergelijken |
| AI-opdracht | nee | ja, naar keuze |

## Beoordelen en opslaan

| Onderwerp | AutoWikiBrowser | WikiManitas |
|---|---|---|
| Verschil, voorbeeld, tekst bewerken | ja | ja |
| Eén regel ongedaan maken | ja | ja, ook één wijziging binnen een regel |
| Meldingen | ja. Alleen daar: "sic", een beginnetje-sjabloon in een lang artikel, onbekende parameters in bronvermeldingen | "Tekst nakijken". Alleen hier: ontbrekende bestanden en sjablonen, en een fout ISBN |
| Automatisch opslaan | voor goedgekeurde botaccounts | met een maximum per keer. Pagina's met een waarschuwing wachten op jou |
| Noodstop bij een bericht op je overlegpagina | ja | ja |
| Uitschakelen als het klaar is | ja | ja |
| Hernoemen, verwijderen, beveiligen, volgen | ja | ja |
| "using AWB" in de samenvatting | ja; voor bots uit te zetten | de naam van de app staat niet in de samenvatting |
| Logboek | te bewaren als bestand | blijft in de app, met export |
| Terugdraaien | met de hand op de wiki | één pagina of een hele taak |

## Plug-ins

WikiManitas laadt de plug-ins van AWB niet. Het heeft een eigen versie van wat ze doen.

| Plug-in | Wat hij in AWB doet | In WikiManitas | Verschil |
|---|---|---|---|
| CFD, IFD | vervangt of verwijdert categorieën en bestanden na een bespreking | "Categorieën" en "Bestanden" | geen dat we kennen |
| CSVLoader | vult waarden uit een tabel in | "Eigen tabel (CSV)" | de waarden werken in elke soort bewerking |
| Delinker | verwijdert links naar een site | "Links naar een site" | de instellingen komen mee |
| Fronds | laadt gedeelde verzamelingen regels | importeer het bestand | je haalt het bestand zelf op |
| Kingbotk | zet sjablonen van WikiProjecten op overlegpagina's | "Sjabloon toevoegen als het ontbreekt" en `%%class%%` | zie hieronder |
| NoLimits | heft de grenzen voor lijsten op, voor bots en beheerders | een miljoen pagina's per lijst | de grenzen van de wiki zelf blijven |
| TheTemplator | voegt parameters toe en wijzigt ze | sjabloonacties met `%%param:naam%%` | de instellingen komen niet mee |
| TypoScan | haalt pagina's met tikfouten van een server die niet meer bestaat | "Pagina's met waarschijnlijk spelfouten" | zoekt op de wiki zelf |
| Bing, Yahoo | zoekresultaten als lijst | "Google, Bing of DuckDuckGo" | je zoekt zelf in een venster |

### De klasse van een artikel

| | Kingbotk | WikiManitas |
|---|---|---|
| Klasse "Stub" | op elke pagina van je lijst, als je dat aanzet; naar keuze met `auto=yes` | alleen als het artikel een beginnetje-sjabloon heeft en hoogstens 500 woorden |
| Lijsten en doorverwijspagina's | jij kiest de klasse | worden herkend |
| Klasse uit andere sjablonen op de overlegpagina | nee | wordt overgenomen, als ze het eens zijn |
| Klasse in het verzamelsjabloon | onbekend: dat kwam er later | het nieuwe sjabloon krijgt geen eigen klasse, want het neemt die over |
| Start, C en B | jij kiest per pagina, in een venster | een schatting door het model van Wikimedia die je nakijkt, met `%%class:estimate%%` |
| Belang, en parameters per project | aparte schermen voor sommige projecten | je schrijft de parameters zelf. Het belang wordt niet bepaald |

## Alleen in AutoWikiBrowser

- Wiki's buiten Wikimedia.
- Correcties voor sjablonen van de Engelse Wikipedia, zoals onderhoudssjablonen samenvoegen in `{{Multiple issues}}`, sjablonen en kopjes op hun gewone plaats zetten en het verzamelsjabloon opruimen.
- Automatische onderhoudssjablonen, en categorieën voor personen.
- Plug-ins van anderen voor het eigen venster.
- Alle algemene correcties in één keer aanzetten.

Heb je AWB op je computer, dan kan een [module](overstappen-van-autowikibrowser.md#modules) de algemene correcties ervan ook in WikiManitas gebruiken.

## Alleen in WikiManitas

- [Terugdraaien](botwijzigingen.md#terugdraaien) van alles wat een taak publiceerde, en een [logboek](logboek.md) van al je bewerkingen.
- [Inzicht](botwijzigingen.md#inzicht): welke regels vaak goed of fout waren.
- Gegevens van [Wikidata](wikidata.md) en Quarry in je bewerkingen.
- [Dode links](linkonderhoud.md) met een archiefversie.
- Een [editor voor losse pagina's](een-pagina-bewerken.md), [vandalismebestrijding](vandalismebestrijding.md), en artikelen schrijven, vertalen en beoordelen.
- [AI](ai-gebruiken.md), alleen als je dat wilt.
- Elke dag een reservekopie.
