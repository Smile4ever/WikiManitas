<script>
  import Zelf from './RegelRij.svelte';
  // Eén zoek-en-vervangregel, met optionele voorwaarden en subregels.
  let { r = $bindable(), nr, diep = 0, eerste, omhoog, weg, vies } = $props();
  const nieuw = () => ({ zoek: '', door: '', regex: r.regex, hoofdletters: true, aan: true, klein: false, notitie: '', als_bevat: '', als_niet_bevat: '', in_sjabloon: '', herhaal: 1, sub: [] });
  const bijzonder = $derived(!!(r.als_bevat || r.als_niet_bevat || r.in_sjabloon || r.herhaal > 1 || r.sub.length));
  let open = $state(false);
  const schuif = (i) => { const [x] = r.sub.splice(i, 1); r.sub.splice(i - 1, 0, x); vies(); };
</script>

<div class="regel" class:binnen={diep > 0}>
  <div class="hoofd-rij">
    <input type="checkbox" bind:checked={r.aan} aria-label="Regel {nr} aan" />
    <label>Zoek<input class="mono" bind:value={r.zoek} aria-label="Zoek, regel {nr}" /></label>
    <label>Vervang door<input class="mono" bind:value={r.door} aria-label="Vervang door, regel {nr}" /></label>
    <span class="knoppen">
      <button type="button" aria-expanded={open} onclick={() => (open = !open)} aria-label="Meer opties, regel {nr}">Meer{bijzonder ? ' (in gebruik)' : ''}</button>
      <button type="button" disabled={eerste} onclick={omhoog} aria-label="Regel {nr} omhoog">↑</button>
      <button type="button" onclick={weg} aria-label="Regel {nr} verwijderen">×</button>
    </span>
  </div>
  <div class="opties">
    <label class="vink"><input type="checkbox" bind:checked={r.regex} aria-label="Regex, regel {nr}" /> Regex</label>
    <label class="vink"><input type="checkbox" bind:checked={r.hoofdletters} aria-label="Hoofdlettergevoelig, regel {nr}" /> Hoofdlettergevoelig</label>
    {#if diep === 0}<label class="vink"><input type="checkbox" bind:checked={r.klein} aria-label="Kleine regel {nr}" /> Klein</label>{/if}
  </div>
  {#if open}
    <div class="meer">
      <label>Alleen binnen sjabloon<input bind:value={r.in_sjabloon} aria-label="Alleen binnen sjabloon, regel {nr}" /></label>
      <label>Hoogstens zo vaak herhalen<input type="number" min="1" max="50" bind:value={r.herhaal} aria-label="Herhalen, regel {nr}" /></label>
      <label>Alleen als de tekst dit bevat<input class="mono" bind:value={r.als_bevat} aria-label="Als bevat, regel {nr}" /></label>
      <label>Niet als de tekst dit bevat<input class="mono" bind:value={r.als_niet_bevat} aria-label="Als niet bevat, regel {nr}" /></label>
      {#if diep === 0}<label class="breed">Omschrijving voor de samenvatting<input bind:value={r.notitie} aria-label="Omschrijving, regel {nr}" /></label>{/if}
    </div>
    {#each r.sub as _, i}
      <Zelf bind:r={r.sub[i]} nr="{nr}.{i + 1}" diep={diep + 1} eerste={i === 0} omhoog={() => schuif(i)} weg={() => { r.sub.splice(i, 1); vies(); }} {vies} />
    {/each}
    {#if diep < 4}<p><button type="button" onclick={() => { r.sub.push(nieuw()); vies(); }}>Subregel bij {nr}</button> <span class="zacht">Werkt alleen op wat deze regel vindt. Laat Vervang door leeg om die tekst te behouden.</span></p>{/if}
  {/if}
</div>

<style>
  .regel { padding: 8px 0; border-bottom: 1px solid var(--rand); }
  .binnen { margin-inline-start: 26px; border-bottom: 0; }
  .hoofd-rij { display: flex; gap: 10px; align-items: end; }
  .hoofd-rij > input { margin-bottom: 11px; }
  .hoofd-rij label { flex: 1; min-width: 0; }
  label { font-size: 14px; }
  .knoppen { display: flex; gap: 4px; }
  .opties { display: flex; gap: 18px; margin: 4px 0 0 24px; }
  .meer { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 14px; margin: 8px 0 0 24px; }
  .breed { grid-column: 1 / -1; }
  p { margin: 8px 0 0 24px; font-size: 14px; }
</style>
