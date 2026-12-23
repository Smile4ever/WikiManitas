<script>
  import { onMount } from 'svelte';
  import { doe } from './stand.svelte.js';
  import { nuWiki } from './tabs.svelte.js';
  import Uitspraak from './Uitspraak.svelte';
  const wiki = nuWiki();
  // `zet(begin, eind, nieuw)` vervangt een stuk van de tekst.
  let { vergelijken = false, titel, tekst, kies, zet, dicht } = $props();
  let item = $state(null);
  let laden = $state(true);
  let zoek = $state('');
  let gevonden = $state(null);
  let filter = $state('');
  let deel = $state('gegevens');
  let v = $state(null);
  let alles = $state(false);
  let nieuw = $state(null);
  async function haal(id = '') { laden = true; gevonden = null; item = (await doe('wd_item', { wiki, titel, id })) ?? null; laden = false; if (!item) { zoek = titel; await vind(); } }
  async function vind() { gevonden = zoek.trim() ? ((await doe('wd_zoek', { wiki, tekst: zoek })) ?? []) : null; }
  let basis = '';
  async function vergelijk() { deel = 'vergelijk'; laden = true; basis = tekst; v = (await doe('wd_vergelijk', { titel, id: item.id, tekst })) ?? null; laden = false; }
  async function toevoegen(begin = {}) { if (!v) v = (await doe('wd_vergelijk', { titel, id: item.id, tekst })) ?? null; nieuw = begin; }
  async function klaar() { nieuw = null; v = null; await haal(item.id); if (deel === 'vergelijk') await vergelijk(); }
  onMount(async () => { await haal(); if (vergelijken && item) await vergelijk(); });
  const rijen = $derived(item?.uitspraken.filter((u) => !filter || `${u.naam} ${u.p} ${u.waarden.map((w) => w.tekst).join(' ')}`.toLowerCase().includes(filter.toLowerCase())) ?? []);
  const STAND = { gelijk: 'Gelijk', anders: 'Verschilt', alleen_artikel: 'Alleen in het artikel', alleen_wikidata: 'Alleen op Wikidata', onleesbaar: 'Kijk zelf na' };
  const ORDE = ['anders', 'alleen_wikidata', 'alleen_artikel', 'onleesbaar', 'gelijk'];
  const verschillen = $derived((v?.rijen ?? []).filter((r) => alles || r.stand !== 'gelijk').toSorted((a, b) => ORDE.indexOf(a.stand) - ORDE.indexOf(b.stand)));
  const gelijk = $derived((v?.rijen ?? []).filter((r) => r.stand === 'gelijk').length);
  const nu = (r) => (r.keuze.length ? r.keuze.map((k) => r.waarden[k]) : r.waarden);
  /** Neemt een of meer waarden van Wikidata over in de infobox, met hun voetnoot. */
  async function over(r, ws) {
    // De plaats van de infobox klopt alleen voor de tekst die vergeleken is.
    if (tekst !== basis) return vergelijk();
    laden = true;
    const kaal = ['commonsMedia', 'url', 'string'].includes(r.datatype);
    const w = ws.map((x) => (kaal ? x.tekst : x.wiki)).join(', ') + (r.datatype === 'commonsMedia' ? '' : ws.map((x) => x.voetnoot).find(Boolean) ?? '');
    const oud = tekst.slice(v.begin, v.eind);
    const n = await doe('sjabloon_bouw', { oud, naam: v.sjabloon, waarden: [[r.param, w]], blok: true });
    if (n === undefined || tekst !== basis) { laden = false; return; }
    zet(v.begin, v.eind, n);
    setTimeout(vergelijk, 50);
  }
</script>

{#snippet herkomst(w)}<span class="zacht klein">{w.wanneer ? `${w.wanneer}. ` : ''}{w.bronnen ? `Bron: ${w.bron}` : 'Zonder bron'}</span>{#if w.voorbij} <span class="zacht klein">Geldt niet meer</span>{/if}{/snippet}

<section aria-label="Gegevens van Wikidata">
  <form onsubmit={(e) => { e.preventDefault(); vind(); }}>
    {#if item}<strong><button type="button" class="link" onclick={() => doe('open_bron', { taal: '', rev: 0, wikidata: item.id })}>{item.label || item.label_en || item.id}</button></strong><span class="zacht">{item.beschrijving || item.beschrijving_en}</span>
    {:else if !laden}<label>Item zoeken<input bind:value={zoek} /></label><button>Zoeken</button>{/if}
    <span class="ruimte"></span>
    {#if item}<button type="button" onclick={() => { item = null; v = null; nieuw = null; deel = 'gegevens'; zoek = titel; vind(); }}>Ander item</button>{/if}
    <button type="button" onclick={dicht}>Sluiten</button>
  </form>
  {#if gevonden}<ul>{#each gevonden as g}<li><button class="link" onclick={() => haal(g.id)}>{g.label || g.id}</button> <span class="zacht">{g.beschrijving}</span></li>{:else}<li>Niets gevonden.</li>{/each}</ul>{/if}
  {#if item}
    {#if !wiki}<div class="delen" role="group" aria-label="Onderdeel">
      <button aria-pressed={deel === 'gegevens'} onclick={() => (deel = 'gegevens')}>Gegevens</button>
      <button aria-pressed={deel === 'vergelijk'} onclick={vergelijk}>Vergelijken met de infobox</button>
      <button aria-expanded={!!nieuw} onclick={() => (nieuw ? (nieuw = null) : toevoegen())}>Uitspraak toevoegen</button>
    </div>{/if}
    {#if nieuw}{#key nieuw}<Uitspraak id={item.id} begin={nieuw} bronnen={v?.bronnen ?? []} {klaar} dicht={() => (nieuw = null)} />{/key}{/if}
    {#if deel === 'gegevens'}
      <label class="filter">Filteren<input bind:value={filter} /></label>
      <dl>{#each rijen as u (u.p)}<dt title={u.p}>{u.naam}</dt><dd>
        {#if u.waarden.length > 1 && !u.keuze.length}<span class="letop let">Meerdere waarden: kies zelf.</span>{/if}
        {#each u.waarden as w, n}<span class="w" class:oud={u.keuze.length && !u.keuze.includes(n)}><button class="waarde" title="Invoegen op de cursor" onclick={() => kies(w.wiki)}>{w.tekst}</button>{#if w.voetnoot}<button class="waarde" title="Invoegen met de bron als voetnoot" onclick={() => kies(w.wiki + w.voetnoot)}>Met voetnoot</button>{/if} {@render herkomst(w)}</span>{/each}</dd>{/each}</dl>
    {:else if v}
      {#if !v.sjabloon}<p>In dit artikel staat geen infobox met velden die de app herkent.</p>
      {:else}
        <p class="zacht">{v.sjabloon}. Gelijk: {gelijk}. Verschil betekent niet dat Wikidata gelijk heeft: kijk de bron na. {#if gelijk}<button class="link" onclick={() => (alles = !alles)}>{alles ? 'Alleen verschillen' : 'Alles tonen'}</button>{/if}</p>
        {#if verschillen.length}<table><thead><tr><th scope="col">Veld</th><th scope="col">Artikel</th><th scope="col">Wikidata</th></tr></thead><tbody>
          {#each verschillen as r (r.param)}<tr data-stand={r.stand}>
            <th scope="row">{r.label}<br /><span class="zacht klein">{STAND[r.stand]}</span></th>
            <td>{r.artikel}{#if r.artikel}<br /><span class="zacht klein">{r.bronnen.length ? `Bron: ${r.bronnen[0].titel || r.bronnen[0].url}` : 'Zonder bron'}</span>{#if ['anders', 'alleen_artikel', 'onleesbaar'].includes(r.stand)}<br /><button class="klein" disabled={laden} onclick={() => toevoegen(r)}>Toevoegen op Wikidata</button>{/if}{/if}</td>
            <td>{#each nu(r) as w}<div>{w.tekst} {@render herkomst(w)}{#if !r.keuze.length && r.stand !== 'gelijk'} <button class="klein" disabled={laden} onclick={() => over(r, [w])}>In het artikel zetten</button>{/if}</div>{/each}
              {#if r.keuze.length && r.stand !== 'gelijk'}<button class="klein" disabled={laden} onclick={() => over(r, nu(r))}>In het artikel zetten</button>{/if}</td>
          </tr>{/each}
        </tbody></table>{:else}<p>Geen verschillen gevonden.</p>{/if}
      {/if}
    {/if}
  {/if}
  {#if laden}<p class="zacht">Wikidata laden</p>{/if}
</section>

<style>
  section { margin-top: 10px; padding: 10px 13px 12px; border: 1px solid var(--rand); border-radius: 7px; background: var(--rustig); font-size: 14px; max-height: 56vh; overflow-y: auto; flex: none; }
  form { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  .ruimte { flex: 1; }
  .delen { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 9px; } .delen button { padding: 3px 10px; }
  .delen [aria-pressed='true'] { border-color: var(--accent); font-weight: 600; }
  ul { margin: 8px 0 0; padding-inline-start: 20px; } p { margin-top: 7px; }
  .filter { display: block; max-width: 260px; margin-top: 8px; }
  dl { display: grid; grid-template-columns: minmax(110px, 190px) 1fr; gap: 6px 14px; margin: 10px 0 0; }
  dt { color: var(--zacht); } dd { margin: 0; display: grid; gap: 4px; justify-items: start; }
  .w { display: flex; flex-wrap: wrap; gap: 6px; align-items: baseline; } .oud { opacity: .65; }
  .let { padding: 0 7px; border-radius: 4px; }
  .waarde { padding: 0 8px; font-size: 14px; text-align: start; overflow-wrap: anywhere; }
  .klein { font-size: 13px; } button.klein { padding: 1px 8px; margin-top: 3px; }
  table { border-collapse: collapse; width: 100%; margin-top: 8px; }
  th, td { text-align: start; vertical-align: top; padding: 6px 12px 6px 0; border-top: 1px solid var(--rand); overflow-wrap: anywhere; }
  thead th { border: 0; } th:first-child { width: 24%; } td { width: 38%; }
  tr[data-stand='anders'] th { border-inline-start: 3px solid var(--fout); padding-inline-start: 8px; }
</style>
