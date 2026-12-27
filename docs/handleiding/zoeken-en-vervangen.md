# Zoeken en vervangen

**Waarvoor?** Een regel zoekt een stuk tekst en zet er iets anders voor in de plaats, op elke pagina van je taak. Dit hoofdstuk begint eenvoudig en eindigt met 22 geteste voorbeelden.

- [Een eerste regel](#een-eerste-regel)
- [De opties van een regel](#de-opties-van-een-regel)
- [Beschermde tekst](#beschermde-tekst)
- [Reguliere expressies, stap voor stap](#reguliere-expressies-stap-voor-stap)
- [Spiekbriefje](#spiekbriefje)
- [Tweeëntwintig recepten](#tweeëntwintig-recepten)
- [Subregels](#subregels)
- [Risico's inschatten met AI](#risicos-inschatten-met-ai)
- [Zoeken en vervangen in de editor](#zoeken-en-vervangen-in-de-editor)
- [Wat kan er misgaan?](#wat-kan-er-misgaan)

## Een eerste regel

![Een regel in stap 2 van een taak (Engelse schermtekst)](../screenshots/rules.png)

1. Open een taak en ga naar "2. Bewerkingen".
2. Klik onder "Zoeken en vervangen" op "Regel toevoegen".
3. Vul bij "Zoeken" in wat er fout staat, en bij "Vervangen door" wat het moet worden. Laat je dat leeg, dan verdwijnt de gevonden tekst.
4. Probeer de regel onderaan, bij "Regels uitproberen".
5. Klik op "Opslaan".

Je kunt zoveel regels toevoegen als je wilt. Ze werken van boven naar onder, elk op het resultaat van de vorige. Met ↑ zet je een regel hoger, met × verwijder je ze. Met het vinkje vooraan zet je een regel tijdelijk uit. Heb je meer dan vijftig regels, dan verschijnt "Zoek een regel".

## De opties van een regel

| Optie | Betekenis |
|---|---|
| "Regex" | wat je zoekt is een reguliere expressie, geen gewone tekst |
| "Hoofdlettergevoelig" | standaard aan: "london" vindt "London" dan niet |
| "Alleen de eerste treffer" | stop na de eerste vervanging op de pagina |
| "Klein" | deze regel is op zichzelf geen reden om een pagina te bewerken |

Onder "Meer" staat de rest:

| Optie | Betekenis |
|---|---|
| "Alleen in sjabloon (* is elk)" | de regel werkt alleen binnen dit sjabloon, bijvoorbeeld `Infobox bridge`. Met `*` in elk sjabloon |
| "Hoogstens zo vaak herhalen" | de regel nog eens uitvoeren op het resultaat, 1 tot 50 keer. Ze stopt vanzelf als er niets meer verandert |
| "Alleen als de tekst dit bevat" | anders doet de regel niets |
| "Niet als de tekst dit bevat" | staat dit er, dan doet de regel niets |
| "Pas na alle andere stappen van de taak" | bijvoorbeeld om op te ruimen wat een andere stap achterlaat |
| "Omschrijving voor de samenvatting" | komt in de samenvatting in plaats van "oud → nieuw" |

De twee voorwaarden gebruiken dezelfde instellingen voor "Regex" en "Hoofdlettergevoelig" als de regel zelf. Bij een regel met een sjabloon kijken ze alleen in dat sjabloon.

## Beschermde tekst

Onder de regels staat "Sjablonen, voetnoten, linkdoelen, bestanden, citaten en URL's niet aanraken". Dat staat standaard aan, en dat is meestal wat je wilt. Een spelfout in een citaat of een bestandsnaam moet immers blijven staan.

Een vondst die een beschermd stuk ook maar raakt, slaat de app over. Ook tabellen, categorieën en commentaar zijn dan beschermd.

Moet je regel juist daar werken?

- **In een sjabloon:** vul bij "Meer" het sjabloon in. De bescherming geldt binnen dat sjabloon dan niet, en de rest van de pagina blijft veilig.
- **In links, webadressen of voetnoten:** haal het vinkje weg. Dat geldt voor alle regels van de taak, dus kijk elk voorstel goed na.

Commentaar, `<nowiki>`, broncode en formules blijven altijd ongemoeid, ook zonder het vinkje.

## Reguliere expressies, stap voor stap

Een reguliere expressie, of regex, is een patroon. Je zoekt niet één vaste tekst, maar alles wat erop lijkt. Vink "Regex" aan en probeer mee.

### 1. Gewone letters zijn gewoon letters

`bridge` vindt "bridge", ook in "bridges" en "Cambridge".

### 2. Hele woorden

`\b` is een woordgrens. `\bbridge\b` vindt alleen het losse woord "bridge".

### 3. Een van deze tekens

Tussen vierkante haken staat een keuze voor één teken. `[Bb]ridge` vindt "Bridge" en "bridge". `[0-9]` is een cijfer; `\d` is korter en betekent hetzelfde. `[^0-9]` is alles behalve een cijfer.

### 4. Hoe vaak?

Een teken achter iets zegt hoe vaak het mag voorkomen:

- `?` nul of één keer: `bridges?` vindt "bridge" en "bridges"
- `+` een of meer keer: `\d+` vindt "7" en "1884"
- `*` nul of meer keer
- `{4}` precies vier keer: `\d{4}` vindt een jaartal
- `{1,3}` een tot drie keer

### 5. Of

`(?:church|chapel)` vindt "church" of "chapel".

### 6. Onthouden en terugzetten

Wat tussen gewone haakjes staat, onthoudt de app. In "Vervangen door" is `$1` het eerste stuk, `$2` het tweede.

`(\d+) ?km2` vervangen door `$1 km²` maakt van "12km2" "12 km²".

Volgt er meteen een cijfer op, schrijf dan `${1}`: `${1}0` is groep 1 en daarna een nul. Een letter mag gewoon: `$1e` is groep 1 en daarna een e. Wil je een echt dollarteken, schrijf dan `$$`.

### 7. Zo weinig mogelijk

`.` is om het even welk teken, behalve een nieuwe regel. `.*` neemt zoveel mogelijk. In `<b>one</b> and <b>two</b>` vindt `<b>.*</b>` alles in één keer. Met een `?` erachter neemt het zo weinig mogelijk: `<b>.*?</b>` vindt eerst alleen `<b>one</b>`.

Nog veiliger is zeggen wat er níét in mag: `[^<]*` stopt vanzelf bij `<`.

### 8. Tekens met een eigen betekenis

Deze tekens betekenen iets in een regex: `. * + ? ( ) [ ] { } | ^ $ \`. Zoek je het teken zelf, zet er dan `\` voor. Een link zoek je dus met `\[\[London\]\]`, een sjabloon met `\{\{`.

Twijfel je, laat "Regex" dan uit. Dan is alles gewone tekst.

### 9. Begin en einde van een regel

`^` is het begin en `$` het einde, maar van de **hele pagina**. Zet `(?m)` vooraan om ze op elke regel te laten passen: `(?m)^\* ` vindt een sterretje aan het begin van elke regel.

### 10. Kijken zonder mee te nemen

`(?=...)` kijkt wat erna komt, `(?<=...)` wat ervoor staat. `(?!...)` en `(?<!...)` zeggen wat er juist niet mag staan. Die tekst wordt niet vervangen. `(?<!\[)London` vindt "London" alleen als er geen `[` voor staat.

## Spiekbriefje

| Teken | Betekenis |
|---|---|
| `.` | om het even welk teken, behalve een nieuwe regel |
| `\d` `\w` `\s` | een cijfer; een letter, cijfer of `_`; een spatie, tab of nieuwe regel |
| `\D` `\W` `\S` | het omgekeerde |
| `\b` | woordgrens |
| `[abc]` `[^abc]` `[a-z]` | een van deze; geen van deze; een reeks |
| `?` `+` `*` `{2,5}` | 0 of 1; 1 of meer; 0 of meer; 2 tot 5 keer |
| `+?` `*?` | zo weinig mogelijk |
| `(...)` `(?:...)` | groep die onthouden wordt; groep die niet onthouden wordt |
| `(?<naam>...)` | groep met een naam, terug te zetten met `${naam}` |
| `a\|b` | a of b (in de regel zelf zonder `\`) |
| `^` `$` | begin en einde van de pagina; met `(?m)` van elke regel |
| `\n` `\t` | nieuwe regel, tab. Werkt ook in "Vervangen door" en in gewone zoektekst |
| `(?i)` `(?m)` `(?s)` | hoofdletters tellen niet; `^` en `$` per regel; `.` ook voor een nieuwe regel |
| `$1` `${1}` `$&` `$$` | groep 1; hetzelfde; alles wat gevonden is; een dollarteken |

Codewoorden zoals `%%title%%` werken in "Zoeken" en in "Vervangen door". Zie [Codewoorden](bewerkingen-kiezen.md#codewoorden).

## Tweeëntwintig recepten

Deze regels zijn gemaakt en getest voor Engelse tekst. De techniek werkt in elke taal: vul je eigen woorden in.

Bij elk recept staat of "Regex" aan moet. "Bescherming uit" betekent: haal het vinkje weg bij "Sjablonen, voetnoten, linkdoelen, bestanden, citaten en URL's niet aanraken". "Hoofdlettergevoelig" blijft altijd aan. Neem de tekst na "Zoeken:" en "Vervangen door:" over, zonder de spaties ervoor.

### 1. Een spelfout

Gewone tekst, zonder "Regex". Let op: dit vindt de tekst ook binnen langere woorden.

```text
Zoeken:          definately
Vervangen door:  definitely
```

Instellingen: Regex uit.

Voor:

```wikitext
It is definately a bridge.
```

Na:

```wikitext
It is definitely a bridge.
```

### 2. Alleen het hele woord

`\b` is een woordgrens. Zonder `\b` zou de regel ook "tehran" veranderen.

```text
Zoeken:          \bteh\b
Vervangen door:  the
```

Instellingen: Regex aan.

Voor:

```wikitext
He crossed teh bridge in tehran.
```

Na:

```wikitext
He crossed the bridge in tehran.
```

### 3. Een woord met of zonder hoofdletter en uitgang

`[Ss]` past op S en s. De haakjes onthouden wat er stond, `$1` en `$2` zetten het terug.

```text
Zoeken:          \b([Ss])eperate(ly|d)?\b
Vervangen door:  $1eparate$2
```

Instellingen: Regex aan.

Voor:

```wikitext
Seperate towers were built seperately.
```

Na:

```wikitext
Separate towers were built separately.
```

### 4. Een vaste uitdrukking in meerdere foute vormen

`(?:a|b)` betekent: a of b. Het `?:` zorgt dat de app dat stuk niet onthoudt.

```text
Zoeken:          \b(?:for all intensive|for all intents and) purposes\b
Vervangen door:  in effect
```

Instellingen: Regex aan.

Voor:

```wikitext
It was for all intensive purposes a toll bridge.
```

Na:

```wikitext
It was in effect a toll bridge.
```

### 5. Een zinsdeel met iets onbekends ertussen

`[^.,;\n]{1,60}?` is een kort stuk zonder leesteken. Het `?` achteraan houdt het zo kort mogelijk.

```text
Zoeken:          \bboth ([^.,;\n]{1,60}?) as well as\b
Vervangen door:  both $1 and
```

Instellingen: Regex aan.

Voor:

```wikitext
She speaks both French as well as German.
```

Na:

```wikitext
She speaks both French and German.
```

### 6. Dubbele spaties na een leesteken

`(?<=...)` kijkt wat ervoor staat zonder het mee te nemen, `(?=...)` kijkt wat erna komt.

```text
Zoeken:          (?<=[.,;:]) {2,}(?=\S)
Vervangen door:  (één spatie)
```

Instellingen: Regex aan.

Voor:

```wikitext
The village is old.  The church, too.
```

Na:

```wikitext
The village is old. The church, too.
```

### 7. Spatie voor een voetnoot weghalen

De voetnoot zelf is beschermd. Door hem alleen te bekijken met `(?=...)` werkt de regel toch.

```text
Zoeken:          (?<=[^\s|=]) +(?=<ref[ >/])
Vervangen door:  (leeg)
```

Instellingen: Regex aan.

Voor:

```wikitext
Built in 1884. <ref>Smith 1990</ref>
```

Na:

```wikitext
Built in 1884.<ref>Smith 1990</ref>
```

### 8. Vierkante kilometer

`\d+` is een of meer cijfers, ` ?` een spatie die mag ontbreken.

```text
Zoeken:          (\d+) ?km2\b
Vervangen door:  $1 km²
```

Instellingen: Regex aan.

Voor:

```wikitext
The lake covers 12km2 and the park 3 km2.
```

Na:

```wikitext
The lake covers 12 km² and the park 3 km².
```

### 9. Duizendtallen met een komma

Het woord "inhabitants" erbij maakt de regel veilig: anders zou hij ook jaartallen wijzigen.

```text
Zoeken:          \b(\d{1,3})(\d{3}) inhabitants\b
Vervangen door:  $1,$2 inhabitants
```

Instellingen: Regex aan.

Voor:

```wikitext
The village has 1250 inhabitants.
```

Na:

```wikitext
The village has 1,250 inhabitants.
```

### 10. Geen spatie na een muntteken

In het Engels staat het bedrag meteen na het teken. In veel andere talen, ook in het Nederlands, hoort er een spatie tussen.

```text
Zoeken:          ([£€]) (\d)
Vervangen door:  $1$2
```

Instellingen: Regex aan.

Voor:

```wikitext
The bridge cost £ 500.
```

Na:

```wikitext
The bridge cost £500.
```

### 11. Periode met een liggend streepje

Alleen jaartallen van vier cijfers die met 1 of 2 beginnen. Er bestaat ook een vaste correctie voor.

```text
Zoeken:          \b([12]\d{3}) ?- ?([12]\d{3})\b
Vervangen door:  $1–$2
```

Instellingen: Regex aan.

Voor:

```wikitext
Mayor (1990 - 1995)
```

Na:

```wikitext
Mayor (1990–1995)
```

### 12. De naam van een kopje aanpassen

Met `(?m)` vooraan passen `^` en `$` op elke regel. Zonder `(?m)` zijn ze het begin en het einde van de hele tekst.

```text
Zoeken:          (?m)^(={2,6}) *External link *(={2,6}) *$
Vervangen door:  $1 External links $2
```

Instellingen: Regex aan.

Voor:

```wikitext
Text.
==External link==
* A
```

Na:

```wikitext
Text.
== External links ==
* A
```

### 13. Een kopje een niveau lager

Een kopje met één `=` is alleen voor de paginatitel.

```text
Zoeken:          (?m)^= *([^=\n]+?) *= *$
Vervangen door:  == $1 ==
```

Instellingen: Regex aan.

Voor:

```wikitext
= History =
Text.
```

Na:

```wikitext
== History ==
Text.
```

### 14. Te veel witregels

`\n` is een regeleinde, ook in "Vervangen door".

```text
Zoeken:          \n{3,}
Vervangen door:  \n\n
```

Instellingen: Regex aan.

Voor:

```wikitext
Paragraph one.



Paragraph two.
```

Na:

```wikitext
Paragraph one.

Paragraph two.
```

### 15. Regeleinden voor een kopje weghalen

```text
Zoeken:          (?i)(?:<br ?/?>\s*)+(?=\n==)
Vervangen door:  (leeg)
```

Instellingen: Regex aan.

Voor:

```wikitext
Last sentence.<br/><br />
== Sources ==
```

Na:

```wikitext
Last sentence.
== Sources ==
```

### 16. Aanspreektitel weghalen

```text
Zoeken:          \b(?:Mr|Mrs|Ms)\. (?=[A-Z])
Vervangen door:  (leeg)
```

Instellingen: Regex aan.

Voor:

```wikitext
The design is by Mr. Jones.
```

Na:

```wikitext
The design is by Jones.
```

### 17. Een woord linken bij de eerste vermelding

Vink ook "Alleen de eerste treffer" aan. De stukken met `!` sluiten een bestaande link uit.

```text
Zoeken:          (?<![\[|\w])UNESCO(?![\]|\w])
Vervangen door:  [[UNESCO]]
```

Instellingen: Regex aan, "Alleen de eerste treffer" aan.

Voor:

```wikitext
UNESCO chose the tower. UNESCO approved it.
```

Na:

```wikitext
[[UNESCO]] chose the tower. UNESCO approved it.
```

### 18. Een linkdoel vervangen, met behoud van de tekst

```text
Zoeken:          \[\[Bombay\|([^\[\]|\n]+)\]\]
Vervangen door:  [[Mumbai|$1]]
```

Instellingen: Regex aan, bescherming uit.

Voor:

```wikitext
He lived in [[Bombay|the city]].
```

Na:

```wikitext
He lived in [[Mumbai|the city]].
```

### 19. Links naar jaartallen weghalen

`\[` is een gewone vierkante haak. Zonder `\` heeft die een eigen betekenis.

```text
Zoeken:          \[\[(\d{4})\]\]
Vervangen door:  $1
```

Instellingen: Regex aan, bescherming uit.

Voor:

```wikitext
Born in [[1950]] in [[London]].
```

Na:

```wikitext
Born in 1950 in [[London]].
```

### 20. Van http naar https voor één site

`(www\.)?` mag ontbreken; `$1` zet het alleen terug als het er stond.

```text
Zoeken:          http://(www\.)?example\.com\b
Vervangen door:  https://$1example.com
```

Instellingen: Regex aan, bescherming uit.

Voor:

```wikitext
See [http://www.example.com/a the site].
```

Na:

```wikitext
See [https://www.example.com/a the site].
```

### 21. Volgcodes uit een webadres halen

Dit haalt alles weg vanaf `?utm_`. Staat er nog iets anders na, kijk het dan na.

```text
Zoeken:          (https?://[^\s|\]<?]+)\?utm_[^\s|\]<]*
Vervangen door:  $1
```

Instellingen: Regex aan, bescherming uit.

Voor:

```wikitext
|url=https://example.com/x?utm_source=news&utm_medium=mail |title=X
```

Na:

```wikitext
|url=https://example.com/x |title=X
```

### 22. Een sjabloon zonder geneste sjablonen weghalen

`[^{}]*` stopt bij de eerste accolade. Voor een heel sjabloon is "Sjabloon verwijderen" onder "Sjablonen en bestanden" veiliger.

```text
Zoeken:          \{\{[Tt]rivia\|[^{}]*\}\}\n?
Vervangen door:  (leeg)
```

Instellingen: Regex aan, bescherming uit.

Voor:

```wikitext
Text.
{{Trivia|Something nice}}
More text.
```

Na:

```wikitext
Text.
More text.
```

## Subregels

Een subregel werkt alleen op wat de regel erboven vond. Zo beperk je een vervanging tot één stuk van de pagina.

**Voorbeeld:** alleen onder het kopje "Sources" elk liggend streepje aan het begin van een regel in een sterretje veranderen.

1. Regel 1, met "Regex": zoek `(?s)== Sources ==.*?(?=\n==|\z)`. Laat "Vervangen door" leeg.
2. Klik op "Meer" en dan op "Subregel bij 1".
3. Subregel 1.1, met "Regex": zoek `(?m)^- ` en vervang door `* `.
4. Haal het vinkje bij "Sjablonen, voetnoten, linkdoelen, bestanden, citaten en URL's niet aanraken" weg. Onder "Sources" staan bijna altijd links of sjablonen, en een vondst die iets beschermds raakt, wordt anders in haar geheel overgeslagen.

Binnen de gevonden tekst werken subregels zonder bescherming. Kijk zulke voorstellen dus extra goed na.

Heeft een regel subregels en is "Vervangen door" leeg, dan blijft de gevonden tekst zelf staan. Alleen de subregels wijzigen er iets aan.

Laat je ook "Zoeken" leeg, dan is de regel een **groep**: de subregels werken op de hele pagina, maar alleen als aan de voorwaarden van de groep voldaan is. Zo hoef je een voorwaarde maar één keer te schrijven.

## Risico's inschatten met AI

Een regel die op tien pagina's klopt, kan op de elfde iets stukmaken. Klik op "Risico's inschatten met AI" om ze te laten nakijken. Dat gebeurt alleen als je erop klikt.

De app probeert je regels op hoogstens twintig pagina's uit je lijst en toont de wijzigingen aan de AI. Per regel zie je:

- "Laag risico", "Matig risico" of "Hoog risico", met uitleg
- op hoeveel van die pagina's de regel iets wijzigt, en welke bekeken wijzigingen de AI fout vindt
- een voorbeeld van wat fout kan gaan
- soms een veiligere regel, die je met "Deze regel gebruiken" overneemt

De app voert het voorbeeld en de veiligere regel eerst zelf uit, en laat weg wat niet klopt. Toch blijft het een inschatting van een AI, die fout kan zijn. Er wordt niets gewijzigd of opgeslagen. Hoogstens dertig regels tellen mee.

## Zoeken en vervangen in de editor

Ook in de [editor](een-pagina-bewerken.md#zoeken-en-vervangen) kun je zoeken en vervangen (Ctrl+F). Dat werkt een beetje anders dan een regel in een taak:

| | Regel in een taak | Editor |
|---|---|---|
| Hoofdletters | tellen standaard mee | tellen standaard niet mee |
| `^` en `$` | hele pagina, tenzij `(?m)` | elke regel |
| Sjablonen, links, voetnoten | standaard beschermd | niet beschermd |
| Hele gevonden tekst terugzetten | `$&` | `$0` |

## Wat kan er misgaan?

- **"Regel '...' is geen geldige reguliere expressie".** De melding verschijnt terwijl je typt. Meestal ontbreekt een haakje, of moet er `\` voor een teken.
- **"Regel '...' is te zwaar voor deze pagina".** Het patroon probeert te veel mogelijkheden. Vervang `.*` door iets preciezers, zoals `[^\n]*` of `[^{}]*`.
- **De regel doet niets.** Staat de tekst in een sjabloon, link of voetnoot? Zie [Beschermde tekst](#beschermde-tekst). Kijk ook naar "Hoofdlettergevoelig", en naar `^` en `$` zonder `(?m)`.
- **De regel doet te veel.** Voeg `\b` toe, of een voorwaarde bij "Meer".
- **De regel blijft op elke pagina iets doen.** Als het resultaat zelf weer past, bijvoorbeeld `a` → `aa`, dan verandert elke ronde opnieuw iets. Zet "Hoogstens zo vaak herhalen" op 1.
- **Een patroon van AWB werkt niet.** Enkele mogelijkheden van .NET bestaan hier niet. Zie [Overstappen van AutoWikiBrowser](overstappen-van-autowikibrowser.md).
