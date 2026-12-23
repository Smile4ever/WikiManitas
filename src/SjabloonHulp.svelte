<script>
  import { onMount, untrack } from 'svelte';
  import { doe } from './stand.svelte.js';
  import { nuWiki } from './tabs.svelte.js';
  const wiki = nuWiki();
  let { plek, titel, tekst, klaar, dicht } = $props();
  let naam = $state(untrack(() => plek.naam));
  let gevonden = $state([]);
  let info = $state(null);
  let waarden = $state({});
  let laden = $state(false);
  let alles = $state(false);
  let item = $state(null);
  const oud = untrack(() => tekst.slice(plek.begin, plek.eind));
  let klok;
  function zoek() { clearTimeout(klok); klok = setTimeout(async () => (gevonden = (await doe('sjabloon_zoek', { wiki, tekst: naam })) ?? []), 250); }
  async function haal(n = naam) {
    naam = n; gevonden = []; laden = true;
    info = (await doe('sjabloon_info', { wiki, naam: n })) ?? null;
    laden = false;
    if (!info) return;
    const nu = Object.fromEntries(plek.waarden);
    // Een waarde onder een andere schrijfwijze van dezelfde parameter blijft daar staan.
    waarden = Object.fromEntries(info.velden.map((v) => { const k = [v.naam, ...v.aliassen].find((a) => a in nu) ?? v.naam; return [k, nu[k] ?? '']; }));
    for (const [k, w] of plek.waarden) if (!(k in waarden)) waarden[k] = w;
  }
  onMount(() => { if (plek.naam) haal(); });
  const sleutel = (v) => [v.naam, ...v.aliassen].find((a) => a in waarden) ?? v.naam;
  const zichtbaar = $derived(info?.velden.filter((v) => !v.verouderd || waarden[sleutel(v)]).filter((v) => alles || !info.gedocumenteerd || v.verplicht || v.aangeraden || waarden[sleutel(v)] || !info.velden.some((x) => x.verplicht || x.aangeraden)) ?? []);
  const vreemd = $derived(info ? Object.keys(waarden).filter((k) => !info.velden.some((v) => v.naam === k || v.aliassen.includes(k))) : []);
  const mist = $derived(info?.velden.filter((v) => v.verplicht && !waarden[sleutel(v)]?.trim()) ?? []);
  async function vanWikidata() { item = (await doe('wd_item', { wiki, titel, id: '' })) ?? { uitspraken: [], leeg: true }; }
  const tips = (v) => (item?.uitspraken ?? []).filter((u) => v.wikidata.includes(u.p) || u.naam.toLowerCase() === v.naam.toLowerCase());
  /** Eén voorstel met wat nu geldt, of elk apart als de app niet kan kiezen. */
  const groepen = (u) => (u.keuze.length ? [u.keuze.map((k) => u.waarden[k])] : u.waarden.map((w) => [w]));
  const waarde = (v, u, p) => (['wiki-page-name', 'wiki-file-name', 'url', 'date', 'number'].includes(v.soort) || ['P18', 'P154', 'P41', 'P94', 'P856'].includes(p) ? u[0].tekst : u.map((w) => w.wiki).join(', '));
  async function gebruik() {
    const r = await doe('sjabloon_bouw', { oud, naam: info.naam, waarden: Object.entries(waarden), blok: info.blok });
    if (r !== undefined) klaar(plek.begin, plek.eind, r);
  }
</script>

<section aria-label="Sjabloonhulp">
  <form onsubmit={(e) => { e.preventDefault(); haal(); }}>
    <label>Sjabloon<input bind:value={naam} oninput={zoek} disabled={!!plek.naam} placeholder="Bijvoorbeeld Infobox" /></label>
    {#if !plek.naam}<button disabled={!naam.trim() || laden}>Parameters tonen</button>{/if}
    <button type="button" disabled={!info || !!item} onclick={vanWikidata}>Voorstellen van Wikidata</button>
    <span class="ruimte"></span><button type="button" onclick={dicht}>Sluiten</button>
  </form>
  {#if gevonden.length}<p class="keuzes">{#each gevonden as g}<button onclick={() => haal(g)}>{g}</button>{/each}</p>{/if}
  {#if laden}<p class="zacht">Sjabloon laden</p>{/if}
  {#if info}
    {#if info.uitleg}<p>{info.uitleg}</p>{/if}
    {#if !info.gedocumenteerd}<p class="zacht">Dit sjabloon heeft geen documentatie voor parameters. De namen komen uit de code.</p>{/if}
    {#if item?.leeg}<p class="zacht">Dit artikel is nog niet gekoppeld aan Wikidata.</p>{/if}
    <div class="velden">
      {#each zichtbaar as v (v.naam)}
        <div>
          <label>{v.label || v.naam}{#if v.verplicht}<span class="merk"> verplicht</span>{:else if v.aangeraden}<span class="zacht"> aangeraden</span>{/if}
            {#if v.soort === 'content' || v.soort === 'unbalanced-wikitext'}<textarea rows="2" bind:value={waarden[sleutel(v)]}></textarea>
            {:else}<input bind:value={waarden[sleutel(v)]} list={v.opties.length ? `o-${v.naam}` : undefined} placeholder={v.voorbeeld || v.standaard} aria-label={v.naam} />{/if}</label>
          {#if v.opties.length}<datalist id="o-{v.naam}">{#each v.opties as o}<option value={o}></option>{/each}</datalist>{/if}
          {#if v.uitleg || v.label}<p class="zacht">{v.label ? v.naam : ''}{v.label && v.uitleg ? '. ' : ''}{v.uitleg}</p>{/if}
          {#each tips(v) as u}{#each groepen(u) as g}<p><button class="tip" title={g[0].bronnen ? `Bron: ${g[0].bron}` : 'Zonder bron'} onclick={() => (waarden[sleutel(v)] = waarde(v, g, u.p))}>{u.naam}: {g.map((w) => (w.wanneer ? `${w.tekst} (${w.wanneer})` : w.tekst)).join(', ')}</button></p>{/each}{/each}
        </div>
      {/each}
      {#each vreemd as k}<div><label>{k}<span class="merk"> onbekend</span><input bind:value={waarden[k]} aria-label={k} /></label></div>{/each}
    </div>
    <p class="rij">
      <button class="hoofd" onclick={gebruik}>{plek.naam ? 'Sjabloon bijwerken' : 'Sjabloon invoegen'}</button>
      {#if zichtbaar.length < info.velden.filter((v) => !v.verouderd).length || alles}<button aria-pressed={alles} onclick={() => (alles = !alles)}>{alles ? 'Alleen belangrijke parameters' : `Alle ${info.velden.length} parameters`}</button>{/if}
      {#if mist.length}<span class="merk">Nog in te vullen: {mist.map((v) => v.label || v.naam).join(', ')}</span>{/if}
    </p>
  {/if}
</section>

<style>
  section { margin-top: 10px; padding: 10px 13px 12px; border: 1px solid var(--rand); border-radius: 7px; background: var(--rustig); font-size: 14px; max-height: 52vh; overflow-y: auto; }
  form, .rij, .keuzes { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  form label { width: 260px; }
  .ruimte { flex: 1; }
  .keuzes button { padding: 2px 9px; }
  p { margin-top: 7px; }
  .velden { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 10px 18px; margin-top: 10px; }
  .velden p { margin-top: 2px; font-size: 13px; overflow-wrap: anywhere; }
  label > .merk, label > .zacht { margin-inline-start: 6px; }
  .merk { color: var(--fout); font-size: 13px; }
  .tip { padding: 1px 8px; font-size: 13px; text-align: start; background: var(--kies); }
  .rij { margin-top: 12px; align-items: center; }
</style>
