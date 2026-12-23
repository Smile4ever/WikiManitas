<script>
  import { untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { doe, stand, zeg } from './stand.svelte.js';
  import { vb } from './i18n.js';
  import ItemKiezer from './ItemKiezer.svelte';
  // `begin` komt uit de vergelijking: { p, artikel, q, bronnen }. `bronnen` zijn alle webbronnen in de voetnoten.
  let { id, begin = {}, bronnen = [], klaar, dicht } = $props();
  let kop = $state(null);
  let e = $state(null);
  let item = $state(null);
  let waarde = $state(untrack(() => begin.artikel ?? ''));
  let wanneer = $state('');
  let keuze = $state(untrack(() => begin.bronnen?.[0]?.url ?? ''));
  let eigen = $state({ url: '', titel: '' });
  let bezig = $state(false);
  let botst = $state('');
  let voorrang = $state(false);
  const lijst = $derived([...(begin.bronnen ?? []), ...bronnen.filter((b) => !(begin.bronnen ?? []).some((x) => x.url === b.url))]);
  async function laad(p) { e = (await doe('wd_eigenschap', { p })) ?? null; }
  $effect(() => { if (begin.p) laad(begin.p); });
  // Het item van de link in de infobox is al bekend; toon het als voorstel.
  $effect(() => { if (begin.q) untrack(() => { item = { id: begin.q, label: begin.artikel, beschrijving: begin.q }; }); });
  const VOORBEELD = { time: '3 mei 1950', quantity: '265.086', url: 'https://', commonsMedia: 'Voorbeeld.jpg' };
  async function voegToe(ook = false) {
    const bron = keuze === '+' ? eigen : lijst.find((b) => b.url === keuze) ?? { url: '', titel: '' };
    bezig = true; botst = '';
    try {
      const m = await invoke('wd_toevoegen', { id, p: e.p, waarde: e.datatype === 'wikibase-item' ? (item?.id ?? '') : waarde, wanneer, bronUrl: bron.url, bronTitel: bron.titel, ook, voorrang: ook && voorrang });
      zeg(m); klaar();
    } catch (x) { if (String(x).startsWith('Er staat al een andere waarde')) botst = String(x); else zeg(x, true); }
    bezig = false;
  }
</script>

<form class="uitspraak" onsubmit={(x) => { x.preventDefault(); voegToe(); }}>
  <h3>Uitspraak toevoegen aan {id}</h3>
  {#if !begin.p && !e}<ItemKiezer label="Eigenschap" soort="property" placeholder="Bijvoorbeeld inwonertal" bind:gekozen={kop} anders={(x) => laad(x.id)} />
  {:else if e}
    <p><strong>{e.naam}</strong> <span class="zacht">{e.p}</span></p>
    {#if e.datatype === 'wikibase-item'}<ItemKiezer label="Waarde" bind:gekozen={item} begin={begin.q ? '' : begin.artikel ?? ''} />
    {:else}<label>{e.eenheid ? `Waarde in ${e.eenheid}` : 'Waarde'}<input bind:value={waarde} placeholder={VOORBEELD[e.datatype] ?? ''} required /></label>{/if}
    {#if e.datatype === 'quantity'}<label>Geldt op (optioneel)<input bind:value={wanneer} placeholder="1 januari 2024" /></label>{/if}
    <label>Bron<select bind:value={keuze}><option value="">{e.bron_nodig ? 'Kies een bron' : 'Zonder bron'}</option>{#each lijst as b}<option value={b.url}>{b.titel || b.url}</option>{/each}<option value="+">Ander adres</option></select></label>
    {#if keuze === '+'}<label>Adres van een bron<input type="url" bind:value={eigen.url} required /></label><label>Titel<input bind:value={eigen.titel} /></label>
    {:else if keuze}<p class="zacht adres">{keuze}</p>{/if}
    <p class="zacht">Kijk zelf na of de bron deze waarde vermeldt. Wikidata toont ze daarna in alle talen.</p>
    {#if botst}<p class="blok letop" role="alert" {@attach (n) => n.closest('form').scrollIntoView({ block: 'end' })}>{vb(botst)}</p>{#if e.datatype === 'quantity' && wanneer.trim()}<label class="vink"><input type="checkbox" bind:checked={voorrang} /> Dit is de geldende waarde: geef ze voorrang</label>{/if}{/if}
    <p class="rij">
      {#if botst}<button type="button" class="hoofd" disabled={bezig} onclick={() => voegToe(true)}>Toch toevoegen</button>
      {:else}<button class="hoofd" disabled={bezig || (e.bron_nodig && !keuze) || (e.datatype === 'wikibase-item' ? !item : !waarde.trim())}>{stand.inst?.proefmodus ? 'Toevoegen (proef)' : 'Toevoegen op Wikidata'}</button>{/if}
      <button type="button" onclick={dicht}>Annuleren</button></p>
  {/if}
</form>

<style>
  .uitspraak { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 9px 16px; align-items: start; max-width: 760px; margin-top: 10px; padding: 11px 13px; border: 1px solid var(--rand); border-radius: 7px; background: var(--vlak); }
  h3 { font-size: 15px; }
  h3, p, .vink { grid-column: 1 / -1; }
  p { margin: 0; }
  .rij { display: flex; flex-wrap: wrap; gap: 8px; }
  .adres { overflow-wrap: anywhere; font-size: 13px; }
</style>
