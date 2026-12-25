# Recepten: hoe doe ik...?

Veelvoorkomende taken van begin tot einde. Werk de eerste keer in proefmodus.

1. [Een spelfout op alle pagina's verbeteren](#1-een-spelfout-op-alle-paginas-verbeteren)
2. [Een categorie hernoemen](#2-een-categorie-hernoemen)
3. [Een categorie toevoegen met een sorteersleutel](#3-een-categorie-toevoegen-met-een-sorteersleutel)
4. [Een parameter in een sjabloon hernoemen](#4-een-parameter-in-een-sjabloon-hernoemen)
5. [Een afbeelding overal vervangen](#5-een-afbeelding-overal-vervangen)
6. [Artikelen in een categorie vinden zonder een bepaald sjabloon](#6-artikelen-in-een-categorie-vinden-zonder-een-bepaald-sjabloon)
7. [Links naar een doorverwijspagina oplossen](#7-links-naar-een-doorverwijspagina-oplossen)
8. [Dode links in een categorie herstellen](#8-dode-links-in-een-categorie-herstellen)
9. [Een werklijst op een wikipagina afwerken](#9-een-werklijst-op-een-wikipagina-afwerken)
10. [Een infobox aanvullen vanuit Wikidata](#10-een-infobox-aanvullen-vanuit-wikidata)
11. [Een nieuw artikel zichtbaar maken](#11-een-nieuw-artikel-zichtbaar-maken)
12. [Kale voetnoten volledig maken](#12-kale-voetnoten-volledig-maken)
13. [Een kwartier vandalisme bestrijden](#13-een-kwartier-vandalisme-bestrijden)
14. [Een hele taak ongedaan maken](#14-een-hele-taak-ongedaan-maken)
15. [Een reeks pagina's aanmaken](#15-een-reeks-paginas-aanmaken)
16. [Een lange klus 's nachts laten lopen](#16-een-lange-klus-s-nachts-laten-lopen)
17. [Verhuizen naar een andere computer](#17-verhuizen-naar-een-andere-computer)

## 1. Een spelfout op alle pagina's verbeteren

1. Kies "Botbewerkingen" en "Nieuwe taak".
2. Bron: "Zoekopdracht", met `insource:"definitif"`. Klik op "Ophalen".
3. Klik op "Bewerkingen kiezen" en voeg een regel toe: zoek `\bdefinitif\b`, vervang door `definitief`, met "Regex" aan.
4. Vink onder "Pagina's overslaan" "Overslaan als zoeken en vervangen niets wijzigde" aan. Klik op "Opslaan".
5. Ga naar "3. Beoordelen", klik op "Voorstellen berekenen" en keur elk voorstel goed of af.

Citaten en sjablonen blijven vanzelf ongemoeid. Let op eigennamen en titels.

Zit je al in de editor en vond je daar de fout? Klik in de zoekbalk op "Ook op andere pagina's". Dan staan regel en zoekopdracht al klaar.

## 2. Een categorie hernoemen

1. Bron: "Categorie", met de oude naam. Wil je ook ondercategorieën zelf aanpassen, vink dan de naamruimte "Categorieën" aan.
2. Vul onder "Categorieën en vaste tekst" bij het vervangen in: `Bridges at London > Bridges in London`.
3. Sla op, bereken en beoordeel. Sorteersleutels blijven staan.
4. De categoriepagina zelf hernoem je apart: open ze met "Eén pagina bewerken" en gebruik "Hernoemen, verwijderen of beveiligen".

## 3. Een categorie toevoegen met een sorteersleutel

1. Maak de lijst, bijvoorbeeld door titels te plakken.
2. Vul bij "Toevoegen, één per regel" in: `Belgisch schrijver|%%key%%`.
3. Bij "Albert Einstein" wordt `%%key%%` "Einstein, Albert". Controleer namen met een tussenvoegsel.

## 4. Een parameter in een sjabloon hernoemen

1. Bron: "Pagina's met een sjabloon", met de naam van het sjabloon.
2. Klik onder "Sjablonen en bestanden" op "Sjabloonactie toevoegen" en kies "Parameter hernoemen".
3. Vul het sjabloon, de oude parameter en de nieuwe naam in.
4. Is de wijziging voor de lezer onzichtbaar, overleg dan eerst of zulke bewerkingen gewenst zijn.

Bestaat de nieuwe naam al in het sjabloon, dan laat de app die pagina met rust, zodat er geen gegevens verdwijnen.

## 5. Een afbeelding overal vervangen

1. Bron: "Pagina's met een bestand", met de naam van het oude bestand.
2. Schrijf onder "Sjablonen en bestanden" bij de bestanden: `Oud.jpg > Nieuw.jpg`.
3. Bekijk bij het beoordelen ook het "Voorbeeld". Klopt het bijschrift nog?

## 6. Artikelen in een categorie vinden zonder een bepaald sjabloon

1. Bron: "Categorie", bijvoorbeeld `Bridges in London`. Klik op "Ophalen".
2. Kies daarna de bron "Pagina's met een sjabloon", met `Infobox brug`.
3. Zet "Wat met de resultaten?" op "Van de lijst halen", en "Hoogstens" hoog genoeg voor alle pagina's met dat sjabloon.
4. Klik op "Ophalen". Wat overblijft, heeft het sjabloon niet.

Met "Lijst exporteren" zet je het resultaat als wikilinks in een bestand.

## 7. Links naar een doorverwijspagina oplossen

1. Bron: "Links naar een pagina", met de titel van de doorverwijspagina.
2. Vink onder "Doorverwijspagina's" "Links naar doorverwijspagina's laten oplossen" aan.
3. Zet de titel ook bij "Alleen deze doorverwijspagina's, één per regel".
4. Bij het beoordelen kies je per link de juiste pagina. Een link die je laat staan, verandert niet.

## 8. Dode links in een categorie herstellen

1. Kies "Linkonderhoud".
2. Kies bij "Hoe wil je kiezen?" "Uit een categorie en haar ondercategorieën", vul de naam in en klik op "Pagina's voorstellen".
3. Klik op "Dode links zoeken".
4. Open bij het beoordelen de archieflink. Staat de juiste pagina erop? Keur dan goed.

## 9. Een werklijst op een wikipagina afwerken

1. Bron: "Probleemlijst (wikipagina)", met de titel van de pagina. Klik op "Lijst ophalen".
2. Kies bij stap 2 regels, of geef een AI-opdracht, zoals "Los het vermelde probleem op als dat zeker kan".
3. Bij het beoordelen staat het probleem bovenaan.
4. Ben je klaar, ga dan terug naar stap 1 en klik op "Doorstrepen" of "Van de lijst halen". Ook dat voorstel keur je zelf goed.

## 10. Een infobox aanvullen vanuit Wikidata

1. Maak een lijst van artikelen met de infobox.
2. Voeg een sjabloonactie toe: "Parameter invullen als die leeg is". Sjabloon `Infobox persoon`, parameter `geboren`, waarde `%%wikidata:P569%%`.
3. Kijk de parameternaam na in de documentatie van het sjabloon.
4. Controleer elk voorstel, en liefst ook de bron op Wikidata. Weet Wikidata niets, dan vervalt de actie voor die pagina.

## 11. Een nieuw artikel zichtbaar maken

1. Open het artikel met "Eén pagina bewerken" en klik op "Linken vanuit andere artikelen". Klik in de taak op "Ophalen", bereken en beoordeel.
2. Kies "Wikidata", plak de titel, klik op "Nakijken op Wikidata" en koppel het artikel.
3. Kijk met "Tekst nakijken" of er een categorie in staat.

## 12. Kale voetnoten volledig maken

1. Open het artikel met "Eén pagina bewerken".
2. Klik op "Voetnoot". Staat er hoeveel voetnoten alleen een adres hebben, klik dan op "Deze aanvullen".
3. Bekijk het "Verschil" en kijk titel, datum en auteur na.
4. Dode adressen blijven staan. Probeer daarna "Dode links herstellen".

## 13. Een kwartier vandalisme bestrijden

1. Kies "Vandalismebestrijding" en vink "Live volgen" aan.
2. Loop met J door de lijst. Druk op T om terug te draaien, op O als het in orde is.
3. Twijfel je, kijk dan naar de overlegpagina en de andere wijzigingen van die gebruiker.
4. Was het goedbedoeld, stuur dan na het terugdraaien een kort bericht.

## 14. Een hele taak ongedaan maken

1. Open de taak en ga naar "3. Beoordelen".
2. Kies bij "Tonen" "Gepubliceerd".
3. Klik op "Alles terugdraaien" en bevestig.
4. Pagina's die intussen door iemand anders bewerkt zijn, lukken misschien niet. Die blijven bij "Gepubliceerd" staan; doe ze met de hand.

## 15. Een reeks pagina's aanmaken

1. Plak de titels, of gebruik de bron "Rode links op een pagina".
2. Kies onder "Pagina's overslaan" bij "Pagina's die niet bestaan" "Alleen pagina's aanmaken, bestaande overslaan".
3. Schrijf de inhoud bij "Tekst vooraan". Codewoorden zoals `%%title%%` en `%%quarry:kolom%%` vullen per pagina iets anders in.
4. Beoordeel elke pagina. Vraag vooraf toestemming als je er veel wilt aanmaken.

## 16. Een lange klus 's nachts laten lopen

1. Beoordeel eerst zelf enkele tientallen voorstellen. Kijk bij "Inzicht" of alles "Meteen goed" was.
2. Zet het aantal op wat je wilt opslaan, hoogstens 1000.
3. Klik op "Automatisch opslaan" en bevestig.
4. Kies bij "Als dit klaar is" "De computer afsluiten" en houd het tabblad open.
5. Bekijk 's ochtends "Te beoordelen" (pagina's met een waarschuwing) en het logboek.

Op de meeste wiki's mag dit alleen met een goedgekeurd botaccount.

## 17. Verhuizen naar een andere computer

1. Klik op de oude computer bij "Instellingen", onder "Opslag", op "Reservekopie elders opslaan".
2. Installeer WikiManitas op de nieuwe computer en doorloop de welkomstschermen.
3. Klik daar op "Reservekopie uit een bestand gebruiken", kies het bestand en klik op "Deze reservekopie terugzetten".
4. Meld je opnieuw aan en stel je instellingen in. Die komen niet mee, net zomin als wachtwoorden en sleutels.
5. Zet programma's en modules in je taken zelf weer aan. Ze worden uit voorzorg uitgezet.
