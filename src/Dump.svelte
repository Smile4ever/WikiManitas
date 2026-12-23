<script>
  import { nuWiki } from './tabs.svelte.js';
  import { invoke } from '@tauri-apps/api/core';
  import { stand, voerUit, doe, laadInst, zeg } from './stand.svelte.js';
  // Met een taak-id zoekt dit pagina's voor de lijst; zonder zoekt het verouderde zinnen.
  let { taak = null, ruimten = [0], klaar } = $props();
  let pad = $state(stand.inst?.dump_pad ?? '');
  let v = $state({ bevat: '', niet: '', titel: '', regex: false, hoofdletters: false, doorverwijzingen: false, max: 1000 });
  async function kies() {
    try { const p = await invoke('kies_dump'); if (p) { pad = p; await laadInst(); } } catch (e) { zeg(e, true); }
  }
  async function zoek(e) {
    e.preventDefault();
    await voerUit('dump_zoeken', { taak, vraag: { ...$state.snapshot(v), pad, ruimten: taak === null ? [0] : $state.snapshot(ruimten) } });
    await laadInst(); klaar();
  }
</script>

<form onsubmit={zoek}>
  <label>Dumpbestand<input bind:value={pad} placeholder="nlwiki-…-pages-articles.xml.bz2" required /></label>
  <p class="rij"><button type="button" onclick={kies}>Bestand kiezen</button> <button type="button" class="link" onclick={() => doe('open_adres', { wat: 'dumps', wiki: nuWiki() })}>Dumps van nlwiki bekijken</button></p>
  {#if taak !== null}
    <label>Tekst bevat<input class="mono" bind:value={v.bevat} /></label>
    <label>Tekst bevat niet<input class="mono" bind:value={v.niet} /></label>
  {/if}
  <label>{taak === null ? 'Alleen titels met' : 'Titel bevat'}<input class="mono" bind:value={v.titel} /></label>
  <label class="vink"><input type="checkbox" bind:checked={v.regex} /> Reguliere expressies</label>
  <label class="vink"><input type="checkbox" bind:checked={v.hoofdletters} /> Hoofdlettergevoelig</label>
  {#if taak !== null}<label class="vink"><input type="checkbox" bind:checked={v.doorverwijzingen} /> Ook doorverwijzingen</label>{/if}
  <label>Hoogstens zoveel pagina's vinden<input type="number" min="1" max="100000" bind:value={v.max} required /></label>
  <p><button class="hoofd" disabled={stand.bezig}>Dump doorzoeken</button></p>
  <p class="zacht">Kies een bestand met "pages-articles" in de naam. Uitpakken is niet nodig.</p>
</form>

<style>
  label { display: block; margin-top: 9px; }
  .vink { display: flex; margin-top: 5px; }
  p { margin-top: 9px; font-size: 14px; }
  .rij { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; }
</style>
