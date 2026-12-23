<script>
  import { vb } from './i18n.js';
  import { doe, voerUit, stand, zeg } from './stand.svelte.js';
  import Dump from './Dump.svelte';
  let { taak, taken, herlaad } = $props();
  const BRONNEN = [
    ['categorie', 'Categorie', 'Naam van de categorie'], ['probleemlijst', 'Probleemlijst (wikipagina of Quarry)', ''], ['wikidata', 'Zoekvraag op Wikidata', ''], ['zoeken', 'Zoekopdracht', 'Bijvoorbeeld insource:"momenteel"'],
    ['sjabloon', "Pagina's met een sjabloon", 'Naam van het sjabloon'], ['verwijzingen', 'Links naar een pagina', 'Paginatitel'],
    ['links', 'Links op een pagina', 'Paginatitel'], ['externe_links', 'Externe link', 'Bijvoorbeeld *.voorbeeld.be'],
    ['bijdragen', 'Bijdragen van een gebruiker', 'Gebruikersnaam'], ['voorvoegsel', 'Titels die beginnen met', 'Begin van de titel'],
    ['speciaal', 'Onderhoudslijst van Wikipedia', ''], ['volglijst', 'Mijn volglijst', ''], ['nieuw', "Nieuwe pagina's", ''], ['recent', 'Recente wijzigingen', ''], ['dump', 'Databasedump', ''],
  ];
  const RUIMTEN = [[0, 'Artikelen'], [1, 'Overleg'], [4, 'Wikipedia'], [6, 'Bestanden'], [10, 'Sjablonen'], [14, 'Categorieën'], [100, 'Portalen']];
  const SPECIAAL = [['Lonelypages', "Weespagina's"], ['Uncategorizedpages', "Pagina's zonder categorie"], ['Deadendpages', "Pagina's zonder links"], ['DoubleRedirects', 'Dubbele doorverwijzingen'], ['BrokenRedirects', 'Kapotte doorverwijzingen'], ['Shortpages', "Korte pagina's"], ['Ancientpages', "Lang niet bewerkte pagina's"]];
  const STATUS = { wacht: 'Wacht', klaar: 'Te beoordelen', proef: 'Goedgekeurd (proef)', gepubliceerd: 'Gepubliceerd', teruggedraaid: 'Teruggedraaid', afgekeurd: 'Afgekeurd', overgeslagen: 'Overgeslagen', fout: 'Fout' };
  let v = $state({ soort: 'categorie', waarde: '', ruimten: [0], max: 1000, diepte: 0, modus: 'toevoegen' });
  let combi = $state({ andere: null, modus: 'houden' });
  let per = $state(500);
  const anderen = $derived(taken.filter((t) => t.id !== taak.id));
  let special = $state('Lonelypages');
  let plak = $state('');
  let filter = $state('');
  let titels = $state([]);
  const bron = $derived(BRONNEN.find((b) => b[0] === v.soort));
  const totaal = $derived(Object.values(taak.tellingen).reduce((a, b) => a + b, 0));

  $effect(() => { taak.tellingen; doe('paginas', { id: taak.id, status: 'wacht' }).then((r) => (titels = r ?? [])); });
  async function maak(e) {
    e.preventDefault();
    await voerUit('lijst_maken', { id: taak.id, soort: v.soort, waarde: v.soort === 'speciaal' ? special : v.waarde, ruimten: (v.ruimten.length ? v.ruimten : [0]).join('|'), max: v.max, diepte: v.diepte, modus: v.modus });
    herlaad();
  }
  async function plakken() { const r = await doe('lijst_plakken', { id: taak.id, tekst: plak }); if (r) { zeg(r); plak = ''; herlaad(); } }
  async function opdracht(cmd, args = {}) { const r = await doe(cmd, { id: taak.id, ...args }); if (r) { zeg(r); herlaad(); } }
  let pl = $state({ titel: '', kop: '' });
  const quarry = $derived(/^quarry:|quarry\.[^/]+\/query\//.test(pl.titel.trim()));
  let vorigeTaak = null;
  $effect(() => { if (taak.id !== vorigeTaak) { vorigeTaak = taak.id; pl = { titel: taak.probleemlijst, kop: taak.probleemkop }; if (taak.probleemlijst) v.soort = 'probleemlijst'; } });
  async function laadProbleemlijst(e) { e?.preventDefault(); await voerUit('probleemlijst_laden', { id: taak.id, titel: pl.titel, kop: pl.kop }); herlaad(); }
  async function filteren(behoud, patroon = filter) { const r = await doe('lijst_filteren', { id: taak.id, patroon, behoud }); if (r) { zeg(r); herlaad(); } }
</script>

<div class="kolommen">
  <div>
    <h2>Pagina's ophalen</h2>
      <label>Bron<select bind:value={v.soort}>{#each BRONNEN as [k, n]}<option value={k}>{n}</option>{/each}</select></label>
      {#if !['probleemlijst', 'wikidata'].includes(v.soort)}<fieldset><legend>Naamruimten</legend>
        {#each RUIMTEN as [n, naam]}<label class="vink"><input type="checkbox" value={n} bind:group={v.ruimten} /> {naam}</label>{/each}
      </fieldset>{/if}
    {#if v.soort === 'probleemlijst'}
      <form onsubmit={laadProbleemlijst}>
        <label>Wikipagina met de lijst, of adres op Quarry<input bind:value={pl.titel} placeholder="Titel, of https://quarry.wmcloud.org/query/..." required /></label>
        {#if !quarry}<label>Alleen onder dit kopje (optioneel)<input bind:value={pl.kop} /></label>{/if}
        <p><button class="hoofd" disabled={stand.bezig}>{taak.probleemlijst ? 'Lijst bijwerken' : 'Lijst ophalen'}</button></p>
        <p class="zacht">{#if quarry}De kolom page_title wordt de pagina, page_namespace de naamruimte. De andere kolommen zie je als omschrijving bij het beoordelen.{:else}De app neemt de eerste link van elke lijstregel of tabelrij. De rest van de regel zie je als omschrijving bij het beoordelen.{/if}</p>
      </form>
      {#if taak.probleemlijst && !taak.probleemlijst.startsWith('quarry:')}
        <h2>Afgehandeld op {taak.probleemlijst}</h2>
        <p class="rij"><button disabled={stand.bezig || !taak.tellingen.gepubliceerd} onclick={() => opdracht('probleemlijst_afwerken', { doorstrepen: false })}>Van de lijst halen</button><button disabled={stand.bezig || !taak.tellingen.gepubliceerd} onclick={() => opdracht('probleemlijst_afwerken', { doorstrepen: true })}>Doorstrepen</button></p>
        <p class="zacht">Geldt voor pagina's die je in deze taak publiceerde. Je krijgt een voorstel dat je zelf nog goedkeurt.</p>
      {/if}
    {:else if v.soort === 'dump'}<Dump taak={taak.id} ruimten={v.ruimten} klaar={herlaad} />{:else}
    <form onsubmit={maak}>
      {#if v.soort === 'speciaal'}<label>Lijst<select bind:value={special}>{#each SPECIAAL as [k, n]}<option value={k}>{n}</option>{/each}</select></label>{/if}
      {#if v.soort === 'wikidata'}<label>Voorwaarden of SPARQL<textarea rows="3" class="mono" bind:value={v.waarde} placeholder="P31=Q5; P27=Q31; P18=" required></textarea></label>
        <p class="zacht">P27=Q31 zoekt die waarde, P31*=Q5 ook onderklassen, P18= zoekt artikelen zonder die eigenschap. Dit voorbeeld geeft Belgen zonder afbeelding.</p>{/if}
      {#if bron[2]}<label>{bron[1]}<input bind:value={v.waarde} placeholder={bron[2]} required /></label>{/if}
      <div class="twee">
        <label>Hoogstens<input type="number" min="1" max="100000" bind:value={v.max} required /></label>
        {#if v.soort === 'categorie'}<label>Niveaus subcategorieën<input type="number" min="0" max="10" bind:value={v.diepte} required /></label>{/if}
      </div>
      <label>Wat met de resultaten?<select bind:value={v.modus}><option value="toevoegen">Toevoegen aan de lijst</option><option value="houden">Alleen deze in de lijst houden</option><option value="weghalen">Uit de lijst halen</option></select></label>
      <p><button class="hoofd" disabled={stand.bezig}>Ophalen</button></p>
    </form>{/if}
    <h2>Titels plakken</h2>
    <label>Eén per regel, ook als [[link]] of URL<textarea rows="4" bind:value={plak}></textarea></label>
    <p><button disabled={!plak.trim()} onclick={plakken}>Toevoegen</button></p>
    <h2>Lijst filteren</h2>
    <label>Titel bevat (regex)<input bind:value={filter} /></label>
    <p class="rij"><button disabled={!filter || stand.bezig} onclick={() => filteren(true)}>Alleen deze houden</button><button disabled={!filter || stand.bezig} onclick={() => filteren(false)}>Deze weghalen</button><button disabled={!totaal || stand.bezig} onclick={() => filteren(false, '')}>Lijst leegmaken</button></p>
    <p class="zacht">Al beoordeelde pagina's blijven in het logboek.</p>
    <h2>Lijst ordenen</h2>
    <p class="rij"><button disabled={!totaal || stand.bezig} onclick={() => opdracht('lijst_sorteren')}>Alfabetisch sorteren</button><button disabled={!totaal} onclick={() => opdracht('exporteer', { wat: 'lijst' })}>Lijst exporteren</button></p>
    <p class="rij onder"><label>Pagina's per deel<input type="number" min="1" bind:value={per} /></label><button disabled={(taak.tellingen.wacht ?? 0) <= per || stand.bezig} onclick={() => opdracht('lijst_splitsen', { per })}>Splitsen in taken</button></p>
    {#if anderen.length}
      <h2>Vergelijken met een andere taak</h2>
      <label>Andere taak<select bind:value={combi.andere}>{#each anderen as t}<option value={t.id}>{t.naam}</option>{/each}</select></label>
      <label>Wat doen?<select bind:value={combi.modus}><option value="houden">Alleen pagina's houden die daar ook in staan</option><option value="weghalen">Pagina's weghalen die daar in staan</option><option value="toevoegen">Alle pagina's daarvan toevoegen</option></select></label>
      <p><button disabled={!combi.andere || stand.bezig} onclick={() => opdracht('lijst_combineren', { andere: combi.andere, modus: combi.modus })}>Vergelijken</button></p>
    {/if}
  </div>
  <div>
    <h2>{totaal} pagina's in deze taak</h2>
    <dl>{#each Object.entries(STATUS) as [k, n]}{#if taak.tellingen[k]}<dt>{n}</dt><dd>{taak.tellingen[k]}</dd>{/if}{/each}</dl>
    {#if titels.length}
      <h2>Volgende in de lijst</h2>
      <ul>{#each titels as t (t.id)}<li>{t.titel}{t.notitie ? `: ${t.notitie}` : ''}{t.reden ? ` (${vb(t.reden)})` : ''}</li>{/each}</ul>
      {#if (taak.tellingen.wacht ?? 0) > titels.length}<p class="zacht">En nog {taak.tellingen.wacht - titels.length} andere.</p>{/if}
    {/if}
  </div>
</div>

<style>
  .kolommen { display: grid; grid-template-columns: minmax(300px, 460px) 1fr; gap: 36px; padding: 6px 20px 24px; }
  h2 { font-size: 16px; margin: 16px 0 2px; }
  label { display: block; margin-top: 9px; }
  fieldset { border: 0; padding: 0; margin: 10px 0 0; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 4px 12px; }
  legend { padding: 0; }
  .vink { display: flex; margin-top: 3px; }
  .twee { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  .rij { display: flex; flex-wrap: wrap; gap: 8px; }
  p { margin-top: 9px; font-size: 14px; }
  .onder { align-items: end; }
  dl { display: grid; grid-template-columns: max-content auto; gap: 2px 18px; margin: 6px 0; }
  dd { margin: 0; font-variant-numeric: tabular-nums; }
  ul { margin: 6px 0; padding-inline-start: 20px; }
  @media (max-width: 860px) { .kolommen { grid-template-columns: 1fr; } }
</style>
