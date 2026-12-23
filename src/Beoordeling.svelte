<script>
  import { vb } from './i18n.js';
  import { onMount, untrack } from 'svelte';
  import { stand, zeg, doe } from './stand.svelte.js';
  import { open } from './tabs.svelte.js';
  import { invoke } from '@tauri-apps/api/core';
  import Punten from './Punten.svelte';
  let { tab } = $props();
  untrack(() => { if (!tab.s.rijen) tab.s = { tekst: '', bron: '', links: false, rijen: [], gekozen: '' }; });
  const s = $derived(tab.s);
  let taken = $state([]);
  let taak = $state(null);
  const rij = $derived(s.rijen.find((r) => r.titel === s.gekozen));
  onMount(async () => (taken = (await doe('taken', { wiki: '' })) ?? []));
  const erbij = (t) => { tab.s.tekst = [...new Set([...s.tekst.split('\n').map((x) => x.trim()).filter(Boolean), ...t])].join('\n'); };
  async function neemOver() { erbij(((await doe('paginas', { id: taak, status: 'wacht' })) ?? []).map((x) => x.titel)); }
  async function lang(cmd, args) {
    if (stand.bezig) return;
    stand.bezig = true; stand.voortgang = null; zeg('');
    try { return await invoke(cmd, args); } catch (e) { zeg(e, true); } finally { stand.bezig = false; stand.voortgang = null; }
  }
  async function vanBron() { const r = await lang('beoordeel_bron', { bron: s.bron }); if (r) { erbij(r); zeg(`${r.length} titels toegevoegd.`); } }
  async function nakijken() {
    const r = await lang('beoordeel', { titels: s.tekst, dodeLinks: s.links });
    if (!r) return;
    tab.s.rijen = r; tab.s.gekozen = r[0]?.titel ?? '';
    zeg(`${r.length} artikelen nagekeken.`);
  }
  /** Kijkt één artikel opnieuw na en behoudt de punten van de AI. */
  async function opnieuw() {
    const t = rij.titel;
    const r = await lang('beoordeel', { titels: t, dodeLinks: s.links });
    const n = tab.s.rijen.findIndex((x) => x.titel === t);
    if (r?.[0] && n >= 0) tab.s.rijen[n] = r[0];
  }
  async function vraagAi() {
    const t = rij.titel;
    const r = await lang('beoordeel_ai', { titel: t });
    const x = tab.s.rijen.find((y) => y.titel === t);
    if (!r || !x) return;
    x.punten = [...r.punten, ...x.punten.filter((p) => !p.ai)];
    zeg(r.melding);
  }
  let opent = $state(false);
  async function verbeter() {
    opent = true;
    const id = await doe('los_openen', { wiki: '', titel: rij.titel, vers: false, aanmaken: false });
    opent = false;
    if (id) open('pagina', { id, punten: $state.snapshot(rij.punten) }, rij.titel, '');
  }
</script>

<div class="kop">
  <label>Artikelen, één titel per regel<textarea rows="4" bind:value={tab.s.tekst}></textarea></label>
  <div>
    <form class="rij" onsubmit={(e) => { e.preventDefault(); vanBron(); }}><label>Toevoegen uit een categorie, of adres op Quarry<input bind:value={tab.s.bron} /></label><button disabled={stand.bezig || !s.bron.trim()}>Toevoegen</button></form>
    {#if taken.length}<p class="rij"><label>Of de wachtende pagina's van een taak<select bind:value={taak}>{#each taken as t}<option value={t.id}>{t.naam}</option>{/each}</select></label><button disabled={!taak} onclick={neemOver}>Overnemen</button></p>{/if}
    <p class="rij midden"><button class="hoofd" disabled={stand.bezig || !s.tekst.trim()} onclick={nakijken}>Nakijken</button>
      <label class="vink"><input type="checkbox" bind:checked={tab.s.links} /> Ook dode links zoeken (trager)</label></p>
  </div>
</div>
{#if s.rijen.length}
  <main>
    <nav aria-label="Artikelen">
      <p class="zacht">De meeste werkpunten eerst.</p>
      <ul>{#each s.rijen as r (r.titel)}<li><button class="rijknop" aria-current={r.titel === s.gekozen} onclick={() => (tab.s.gekozen = r.titel)}><strong>{r.titel}</strong><span class="zacht">{r.reden ? vb(r.reden) : `Punten: ${r.punten.length}`}</span></button></li>{/each}</ul>
    </nav>
    {#if rij}
      <section aria-label={rij.titel}>
        <h2>{rij.titel}</h2>
        <p class="zacht"><button class="link" onclick={() => doe('open_wiki', { titel: rij.titel })}>Geschiedenis</button></p>
        {#if rij.reden}<p>{vb(rij.reden)}</p>
        {:else}
          <p class="rij midden"><button class="hoofd" disabled={opent || stand.bezig} onclick={verbeter}>Verbeteren</button>
            <button disabled={stand.bezig} onclick={vraagAi}>Ook door de AI laten nakijken</button>
            <button disabled={stand.bezig} onclick={opnieuw}>Opnieuw nakijken</button></p>
          <Punten punten={rij.punten} />
          {#if !rij.punten.length}<p class="blok">Geen meetbare werkpunten gevonden. Dat betekent niet dat het artikel in orde is: de app controleert geen feiten.</p>{/if}
        {/if}
      </section>
    {/if}
  </main>
{:else}
  <p class="uitleg zacht">De app zoekt alinea's zonder voetnoot, verouderde zinnen, een korte inleiding, lange alinea's, onderhoudssjablonen en wat ontbreekt, zoals een categorie of afbeelding. Op vraag kijkt de AI naar neutraliteit, structuur en leesbaarheid. Hoogstens 200 artikelen per keer.</p>
{/if}

<style>
  .kop { display: grid; grid-template-columns: minmax(260px, 420px) minmax(0, 520px); gap: 8px 32px; padding: 14px 20px; border-top: 1px solid var(--rand); }
  .kop > div { display: grid; gap: 8px; align-content: start; }
  .rij { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  .rij > label:not(.vink) { flex: 1 1 200px; }
  .midden { align-items: center; }
  .uitleg { max-width: 760px; padding: 6px 20px; font-size: 14px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: 250px 1fr; border-top: 1px solid var(--rand); }
  nav { overflow-y: auto; padding: 10px; border-inline-end: 1px solid var(--rand); }
  nav p { font-size: 13px; padding: 0 6px 6px; }
  ul { list-style: none; margin: 0; padding: 0; }
  .rijknop { width: 100%; text-align: start; border-color: transparent; }
  .rijknop[aria-current='true'] { background: var(--kies); border-color: var(--accent); }
  .rijknop strong, .rijknop span { display: block; overflow-wrap: anywhere; }
  .rijknop span { font-size: 13px; }
  section { overflow-y: auto; padding: 14px 20px 24px; min-width: 0; }
  h2 { font-size: 21px; }
  section > p { margin-top: 10px; font-size: 14px; max-width: 760px; }
  @media (max-width: 760px) { .kop, main { grid-template-columns: 1fr; } nav { max-height: 180px; } }
</style>
