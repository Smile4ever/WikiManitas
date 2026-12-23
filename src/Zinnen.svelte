<script>
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import Detail from './Detail.svelte';
  import Dump from './Dump.svelte';
  import Inzicht from './Inzicht.svelte';
  import { stand, zeg, voerUit, laadInst, inVeld, letter, isGoedkeuren } from './stand.svelte.js';

  let { tab } = $props();
  const LIJSTEN = [
    ['voorstel', 'Te beoordelen'], ['twijfel', 'Twijfel'], ['kandidaat', 'Kandidaten'], ['conflict', 'Conflict'],
    ['proef', 'Goedgekeurd (proef)'], ['gepubliceerd', 'Gepubliceerd'], ['teruggedraaid', 'Teruggedraaid'], ['afgekeurd', 'Afgekeurd'], ['tijdloos', 'Niet verouderd'],
  ];
  let filter = $state(untrack(() => tab.s.filter ?? 'voorstel'));
  let items = $state([]);
  let tel = $state({});
  let gekozen = $state(untrack(() => tab.s.gekozen ?? null));
  $effect(() => { tab.s = { filter, gekozen }; });
  let detail = $state();
  let dump = $state(false);
  let inzicht = $state(null);
  async function toonInzicht() { if (inzicht) { inzicht = null; return; } try { inzicht = await invoke('zinnen_inzicht'); } catch (e) { zeg(e, true); } }
  const item = $derived(items.find((i) => i.id === gekozen));
  const inst = $derived(stand.inst);
  const bezig = $derived(stand.bezig);

  async function laad() {
    const f = filter;
    const [l, t] = await Promise.all([invoke('lijst', { status: f }), invoke('tellingen'), laadInst()]);
    if (f !== filter) return;
    items = l; tel = t;
    if (!l.some((x) => x.id === gekozen)) gekozen = l[0]?.id ?? null;
  }
  async function taak(cmd, naar) {
    if (await voerUit(cmd)) { filter = naar; gekozen = null; }
    await laad();
  }
  // Na een beslissing door naar het volgende item.
  async function klaar(tekst) {
    const n = items.findIndex((i) => i.id === gekozen);
    const volgende = items[n + 1]?.id ?? items[n - 1]?.id ?? null;
    gekozen = volgende;
    zeg(tekst);
    await laad();
    await tick();
    document.querySelector('.rij[aria-current=true]')?.focus();
  }
  function schuif(d) {
    const n = items.findIndex((i) => i.id === gekozen);
    const v = items[Math.min(items.length - 1, Math.max(0, n + d))];
    if (v) { gekozen = v.id; tick().then(() => document.querySelector('.rij[aria-current=true]')?.focus()); }
  }
  function toets(e) {
    if (isGoedkeuren(e)) { e.preventDefault(); detail?.toets('g'); return; }
    if (e.key === 'F5') { e.preventDefault(); return; }
    if (inVeld(e)) return;
    const k = e.key.toLowerCase();
    if (k === 'arrowdown' || (letter(e, 'j'))) schuif(1);
    else if (k === 'arrowup' || letter(e, 'k')) schuif(-1);
    else if (letter(e, 'gab')) detail?.toets(k);
    else return;
    e.preventDefault();
  }
  onMount(() => {
    laad().catch((e) => zeg(e, true));
    const u = listen('bijgewerkt', () => laad());
    return () => u.then((f) => f());
  });
</script>

<svelte:window onkeydown={toets} />

<div class="balk">
  <button disabled={bezig} onclick={() => taak('zoek', 'kandidaat')}>Artikelen doorzoeken</button>
  <button disabled={bezig || !tel.kandidaat} onclick={() => taak('maak_voorstellen', 'voorstel')}>
    Voorstellen maken{tel.kandidaat ? ` (${Math.min(tel.kandidaat, inst?.per_ronde ?? 10)})` : ''}
  </button>
  <button aria-expanded={dump} onclick={() => (dump = !dump)}>Databasedump</button>
  <button aria-expanded={!!inzicht} onclick={toonInzicht}>Inzicht</button>
  <span class="zacht">Zoekt in {inst?.categorieen.join(', ')} naar zinnen die verouderd lijken.</span>
</div>
{#if inzicht}<div class="inzicht"><Inzicht data={inzicht} kop="Signaal" /></div>{/if}
{#if dump}<div class="dump"><Dump klaar={async () => { dump = false; filter = 'kandidaat'; gekozen = null; await laad(); }} /></div>{/if}
  <main>
    <nav aria-label="Zinnen">
      <label><span class="zacht">Toon</span>
        <select bind:value={filter} onchange={() => { gekozen = null; laad(); }}>
          {#each LIJSTEN as [k, n]}<option value={k}>{n} ({tel[k] ?? 0})</option>{/each}
        </select>
      </label>
      <ul>
        {#each items as i (i.id)}
          <li><button class="rij" aria-current={i.id === gekozen} onclick={() => (gekozen = i.id)}>
            <strong>{i.titel}</strong><span class="zacht">{i.signaal}</span>
          </button></li>
        {/each}
      </ul>
    </nav>
    {#if item}
      {#key item.id + item.status}<Detail bind:this={detail} {item} proef={inst?.proefmodus} {klaar} {zeg} herlaad={laad} />{/key}
    {:else}
      <section class="leeg">
        {#if filter === 'voorstel'}
          <h2>Niets te beoordelen</h2>
          <p class="zacht">{tel.kandidaat ? 'Er staan kandidaten klaar. Laat de AI er voorstellen voor maken.' : 'Doorzoek eerst de artikelen in je categorieën. Daarna maakt de AI voorstellen.'}</p>
        {:else}<p class="zacht">Deze lijst is leeg.</p>{/if}
      </section>
    {/if}
  </main>

<style>
  .inzicht { padding: 6px 20px 16px; max-height: 45vh; overflow-y: auto; }
  .dump { padding: 4px 20px 16px; max-width: 560px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(220px, 300px) 1fr; border-top: 1px solid var(--rand); }
  nav { display: flex; flex-direction: column; min-height: 0; border-inline-end: 1px solid var(--rand); }
  nav label { padding: 10px 12px; font-size: 13px; }
  ul { list-style: none; margin: 0; padding: 0 6px 12px; overflow-y: auto; flex: 1; }
  .rij { width: 100%; text-align: start; border-color: transparent; background: none; display: flex; flex-direction: column; padding: 7px 10px; }
  .rij span { font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .rij[aria-current='true'] { background: var(--kies); border-color: var(--accent); }
  .leeg { padding: 48px; max-width: 520px; }
  .leeg h2 { font-size: 20px; margin-bottom: 6px; }
</style>
