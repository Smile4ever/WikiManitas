# WikiManitas op Android

De app voor Android is dezelfde als die voor de computer, met dezelfde onderdelen. Ze is nieuw en minder getest: begin in proefmodus.

## Installeren

1. Download het `.apk`-bestand van <https://github.com/Smile4ever/WikiManitas/releases> op je telefoon of tablet.
2. Open het. Android vraagt of je browser of bestandsbeheer apps mag installeren. Sta dat toe.
3. Een nieuwe versie installeer je op dezelfde manier, over de oude heen. Je taken en concepten blijven staan.

## Wat werkt anders?

| Onderdeel | Op Android |
|---|---|
| AI | alleen via OpenRouter, of met een eigen API-sleutel van Anthropic of OpenAI. Claude Code, Codex en Ollama bestaan niet voor Android |
| Programma's en modules in een taak | werken niet |
| Databasedump | niet beschikbaar: die bestanden zijn te groot |
| IABot en Quarry | openen in je browser. Bij een nieuwe zoekopdracht staat de SQL op je klembord: plak ze in Quarry |
| Reservekopieën | elke dag, zoals op de computer. Een kopie elders bewaren of uit een bestand halen kan niet |
| Een taak, lijst of taaklogboek exporteren | kan niet: Android verbergt de map waarin een app bestanden mag zetten |
| Na automatisch opslaan de computer uitzetten | bestaat niet |

Laat de app op de voorgrond staan zolang een lange taak loopt. Android kan een app op de achtergrond stoppen. Wat al opgeslagen was, blijft in het [logboek](logboek.md) staan.

## Waar staan je gegevens?

Taken, concepten en wachtwoorden staan in de afgeschermde opslag van de app. Wachtwoorden zijn bovendien versleuteld met een sleutel die je toestel niet verlaat. Verwijder je de app, dan is alles weg. Er gaat geen kopie naar de cloud van Android.
