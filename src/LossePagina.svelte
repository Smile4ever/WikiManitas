<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { stand, zeg, doe, inVeld, letter, isGoedkeuren } from './stand.svelte.js';
  import { staatOpen, open } from './tabs.svelte.js';
  import Punten from './Punten.svelte';
  import PaginaDetail from './PaginaDetail.svelte';
  let { tab } = $props();
  let p = $state.raw(null);
  let titel = $state('');
  let laden = $state(false);
  let detail = $state();
  let hulpBezig = $state(false);
  const open_ = $derived(p && ['klaar', 'proef'].includes(p.status));
  async function voer(punt, wat) { hulpBezig = true; await detail?.punt(punt, wat); hulpBezig = false; }
  // Een ander scherm kan vragen om meteen een hulpmiddel te openen.
  $effect(() => { if (detail && open_ && tab.s.hulp) { const h = tab.s.hulp; delete tab.s.hulp; detail.punt({}, h); } });
  let onaf = $state([]);
  async function laad() {
    if (!tab.s.id) { onaf = (await doe('overzicht', { wiki: tab.wiki }))?.los ?? []; return; }
    try { p = await invoke('pagina', { id: tab.s.id }); tab.naam = p.titel; }
    catch { tab.s = {}; await laad(); }
  }
  let ontbreekt = $state('');
  async function begin(t, vers = false, aanmaken = false) {
    laden = true; ontbreekt = '';
    let id;
    try { id = await invoke('los_openen', { wiki: tab.wiki, titel: t, vers, aanmaken }); zeg(''); }
    catch (e) { if (String(e).startsWith('Deze pagina bestaat niet: ')) { ontbreekt = String(e).slice(26); zeg(''); } else zeg(e, true); }
    laden = false;
    if (!id) return;
    if (tab.s.id !== id && staatOpen(id, tab.id)) return;
    tab.s = tab.s.id === id ? { ...tab.s, id } : { id };
    await laad();
  }
  async function goedkeuren(p, tekst, samenvatting, klein, berekend) {
    stand.opslaan++;
    try { zeg(await invoke('pagina_goedkeur', { id: p.id, tekst, samenvatting, klein, berekend })); } catch (e) { zeg(e, true); }
    stand.opslaan--;
    await laad();
  }
  async function terugdraaien(p) {
    const r = await doe('pagina_terugdraaien', { id: p.id });
    if (r) zeg(r);
    await laad();
  }
  function toets(e) {
    if (isGoedkeuren(e)) detail?.toets('g');
    else if (!inVeld(e) && letter(e, 'gbvd')) detail?.toets(e.key.toLowerCase());
    else return;
    e.preventDefault();
  }
  onMount(() => { laad(); });
</script>

<svelte:window onkeydown={toets} />

{#if p}
  <main class:met={tab.s.punten?.length}>{#key p}<PaginaDetail bind:this={detail} {p} los {goedkeuren} {terugdraaien} opnieuwOpenen={() => begin(p.titel, true)} />{/key}
    {#if tab.s.punten?.length}<aside aria-label="Werkpunten"><h2>Werkpunten</h2><p class="zacht">Nog open: {tab.s.punten.filter((x) => !x.klaar).length}</p><Punten bind:punten={tab.s.punten} bezig={hulpBezig} voer={open_ ? voer : undefined} /></aside>{/if}</main>
{:else if !tab.s.id}
  <section>
    <h2>Eén pagina bewerken</h2>
    <form onsubmit={(e) => { e.preventDefault(); begin(titel); }}>
      <!-- svelte-ignore a11y_autofocus -->
      <label>Titel of adres<input bind:value={titel} required autofocus /></label>
      <p><button class="hoofd" disabled={laden || !titel.trim()}>{laden ? 'Openen' : 'Pagina openen'}</button></p>
    </form>
    {#if ontbreekt}<p class="blok">{ontbreekt} bestaat nog niet. {#if tab.wiki || ontbreekt.includes(':')}<button onclick={() => begin(ontbreekt, false, true)}>Nieuwe pagina maken</button>{:else}<button onclick={() => open('artikel', { titel: ontbreekt })}>Nieuw artikel beginnen</button>{/if}</p>{/if}
    {#if onaf.length}
      <h3>Onafgewerkt</h3>
      <ul>{#each onaf as t}<li><button class="link" onclick={() => begin(t)}>{t}</button></li>{/each}</ul>
    {/if}
  </section>
{/if}

<style>
  main { flex: 1; min-height: 0; display: grid; border-top: 1px solid var(--rand); }
  .met { grid-template-columns: minmax(0, 1fr) 330px; }
  aside { overflow-y: auto; padding: 14px; border-inline-start: 1px solid var(--rand); }
  aside h2 { font-size: 16px; margin: 0; }
  aside p { margin: 0; font-size: 13px; }
  @media (max-width: 860px) { .met { grid-template-columns: 1fr; grid-template-rows: minmax(0, 1fr) 220px; } aside { border-inline-start: 0; border-top: 1px solid var(--rand); } }
  section { overflow-y: auto; flex: 1; padding: 26px; border-top: 1px solid var(--rand); }
  .blok { max-width: 620px; font-size: 14px; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  form { max-width: 520px; }
  h2 { font-size: 21px; margin-bottom: 12px; }
  h3 { font-size: 16px; margin-top: 24px; }
  p { margin-top: 12px; }
  ul { margin: 6px 0; padding-inline-start: 20px; }
</style>
