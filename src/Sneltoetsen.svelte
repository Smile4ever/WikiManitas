<script>
  let { letters } = $props();
  const GROEPEN = [
    ['Overal', [['Ctrl+T', 'Nieuw tabblad'], ['Ctrl+W', 'Tabblad sluiten'], ['Ctrl+1–9', 'Naar dat tabblad'], ['Ctrl+Tab', 'Volgende tabblad'], ['Ctrl+Shift+T', 'Gesloten tabblad terug'], ['F1, ?', 'Dit overzicht'], ['Esc', 'Een invoerveld verlaten']]],
    ['Botwijzigingen', [['Alt+1–4', 'Lijst, Bewerkingen, Beoordelen, Inzicht'], ['Ctrl+S', 'Taak opslaan'], ['F5', 'Voorstellen berekenen']]],
    ['Beoordelen', [['Ctrl+Enter', 'Goedkeuren, ook tijdens het typen'], ['Pijl omhoog, omlaag', 'Vorige of volgende'], ['Ctrl+F', 'Zoeken in de tekst die je bewerkt']]],
  ];
  const LETTERS = [['G', 'Goedkeuren'], ['B', 'Bewerken'], ['A', 'Afkeuren'], ['V', 'Voorbeeld'], ['D', 'Verschil (één pagina)'], ['J, K', 'Volgende, vorige'], ['T', 'Terugdraaien (vandalisme)'], ['O', 'In orde (vandalisme)']];
</script>

<section aria-label="Sneltoetsen">
  {#each letters ? [...GROEPEN, ['Losse letters', LETTERS]] : GROEPEN as [naam, rijen]}
    <div><h2>{naam}</h2><dl class:breed={rijen === LETTERS}>{#each rijen as [k, w]}<dt><kbd>{k}</kbd></dt><dd>{w}</dd>{/each}</dl></div>
  {/each}
</section>

<style>
  section { display: flex; flex-wrap: wrap; gap: 14px 40px; padding: 12px 16px 16px; border-top: 1px solid var(--rand); font-size: 14px; }
  h2 { font-size: 14px; margin-bottom: 4px; }
  dl { display: grid; grid-template-columns: max-content auto; gap: 3px 12px; margin: 0; }
  .breed { grid-template-columns: repeat(2, max-content auto); }
  dd { margin: 0; }
  kbd { font: inherit; font-weight: 600; }
</style>
