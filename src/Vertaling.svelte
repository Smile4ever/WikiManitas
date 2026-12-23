<script>
  import { nl } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import { stand, zeg, doe, voerUit } from './stand.svelte.js';
  import { staatOpen, open } from './tabs.svelte.js';
  import VertaalDeel from './VertaalDeel.svelte';
  let { tab } = $props();
  const TALEN = [['en', 'Engels'], ['de', 'Duits'], ['fr', 'Frans'], ['es', 'Spaans'], ['it', 'Italiaans']];
  let lijst = $state([]);
  let v = $state(null);
  let nieuw = $state({ invoer: '', taal: 'en' });
  let zekerWeg = $state(null);
  let kladblok = $state(true);
  let samenvatting = $state('');
  let eigenSam = false;
  let voorbeeld = $state('');
  let bezig = $state(false);

  async function laad() {
    if (!tab.s.id) { v = null; lijst = (await doe('vertalingen')) ?? []; return; }
    try {
      const r = await invoke('vertaling', { id: tab.s.id });
      v = r; tab.naam = r.artikel ? r.bron : r.titel;
    } catch { tab.s = {}; await laad(); }
  }
  onMount(() => {
    laad();
    // Eén sectie bijwerken, zodat tekst die je elders typt blijft staan.
    const u = listen('vertaald', async (e) => {
      if (!v?.delen.some((d) => d.id === e.payload)) return;
      const r = await invoke('vertaling', { id: v.id }).catch(() => null);
      const d = r?.delen.find((x) => x.id === e.payload);
      const n = v?.delen.findIndex((x) => x.id === e.payload) ?? -1;
      if (d && n >= 0 && !v.delen[n].tekst.trim()) v.delen[n] = d;
    });
    return () => u.then((f) => f());
  });
  function kies(id) { if (!staatOpen(id, tab.id)) { tab.s = { id }; laad(); } }
  async function begin(e) {
    e.preventDefault();
    if (stand.bezig) return;
    stand.bezig = true; stand.voortgang = null;
    let id;
    try { id = await invoke('vertaal_nieuw', { invoer: nieuw.invoer, taal: nieuw.taal, artikel: null }); zeg(''); } catch (x) { zeg(x, true); }
    stand.bezig = false; stand.voortgang = null;
    if (id) kies(id);
  }
  async function weg(id) {
    if (zekerWeg !== id) { zekerWeg = id; return; }
    zekerWeg = null; await doe('vertaal_weg', { id }); await laad();
  }
  const leeg = $derived(v?.delen.filter((d) => !d.tekst.trim()) ?? []);
  const klaar = $derived(v?.delen.filter((d) => d.nagekeken && d.tekst.trim()).length ?? 0);
  const alles = $derived(!!v && klaar === v.delen.length);
  const doel = $derived(!v ? '' : kladblok ? nl(`Gebruiker:${v.account}/${v.titel}`) : v.titel);
  const ai = $derived(v?.delen.some((d) => d.ai && d.tekst.trim()));
  $effect(() => {
    if (!v || eigenSam) return;
    samenvatting = nl(`Vertaald vanaf [[:${v.taal}:${v.bron}]], versie ${v.rev}${ai ? `; AI-ontwerp, ${alles ? 'volledig nagekeken' : 'nog niet volledig nagekeken'}` : ''}`);
  });
  const kwijt = $derived(!v ? [] : [['Links zonder Nederlands artikel, nu gewone tekst', v.verlies.links], ['Sjablonen die nlwiki niet kent', v.verlies.sjablonen], ['Categorieën zonder Nederlandse tegenhanger', v.verlies.categorieen], ['Afbeeldingen die niet op Commons staan', v.verlies.bestanden]].filter((x) => x[1].length));
  let titelKlok;
  function titel() { clearTimeout(titelKlok); titelKlok = setTimeout(() => { doe('vertaal_titel', { id: v.id, titel: v.titel }); tab.naam = v.titel || 'Vertaling'; }, 300); }
  async function vertaalAi(delen) { await voerUit('vertaal_ai', { id: v.id, delen }); }
  async function toonVoorbeeld() {
    if (voorbeeld) { voorbeeld = ''; return; }
    bezig = true;
    const r = await doe('vertaal_voorbeeld', { id: v.id, titel: v.titel });
    bezig = false;
    if (r) voorbeeld = `<style>body{font:15px/1.6 sans-serif;color:#202122;background:#fff;margin:16px;overflow-wrap:anywhere}a{color:#36c;text-decoration:none;pointer-events:none}a.new{color:#d73333}img{max-width:100%;height:auto}table{border-collapse:collapse}td,th{border:1px solid #a2a9b1;padding:4px 8px}</style>${r.replace(/(src(?:set)?=")\/\//g, '$1https://')}`;
  }
  async function naarArtikel() {
    bezig = true;
    // De secties bewaren zichzelf met een korte vertraging.
    await new Promise((r) => setTimeout(r, 450));
    const r = await doe('artikel_vertaling', { id: v.artikel, vertaling: v.id });
    bezig = false;
    if (r) { open('artikel', { id: v.artikel }); zeg(r); }
  }
  async function plaats() {
    bezig = true;
    await invoke('vertaal_titel', { id: v.id, titel: v.titel }).catch(() => {});
    const r = await doe('vertaal_plaatsen', { id: v.id, kladblok, samenvatting });
    bezig = false;
    if (r) { zeg(r); const n = await doe('vertaling', { id: v.id }); if (n) v.geplaatst = n.geplaatst; }
  }
</script>

{#if v}
  <div class="rol">
    <div class="kop">
      {#if !v.artikel}<label class="titel">Titel op de Nederlandstalige Wikipedia<input bind:value={v.titel} oninput={titel} /></label>{/if}
      <p>Bron: <button class="link" onclick={() => doe('open_bron', { taal: v.taal, rev: v.rev, wikidata: '' })}>{v.bron}</button> ({v.taal}). {klaar} van {v.delen.length} secties nagekeken.</p>
      {#if v.bestaand}<p class="blok letop">Er bestaat al een Nederlands artikel: <button class="link" onclick={() => doe('open_wiki', { titel: v.bestaand })}>{v.bestaand}</button>. Vul dat liever aan.</p>{/if}
      <p class="blok">Nlwiki heeft geen overeenstemming over AI-teksten: een artikel dat ermee geschreven is, kan verwijderd worden. Gebruik een AI-ontwerp als kladversie, controleer de bronnen en herschrijf waar nodig.</p>
      {#if kwijt.length}<details><summary>Niet overgenomen</summary>{#each kwijt as [n, xs]}<p><strong>{n}:</strong> {xs.join(', ')}</p>{/each}</details>{/if}
      <p class="rij">{#if leeg.length}<button class="hoofd" disabled={stand.bezig} onclick={() => vertaalAi(leeg.map((d) => d.id))}>AI-ontwerp voor {leeg.length} lege {leeg.length === 1 ? 'sectie' : 'secties'}</button>{/if}<button disabled={bezig || leeg.length === v.delen.length} aria-pressed={!!voorbeeld} onclick={toonVoorbeeld}>{voorbeeld ? 'Voorbeeld sluiten' : 'Voorbeeld'}</button></p>
    </div>
    {#if voorbeeld}<iframe title="Voorbeeld van {v.titel}" sandbox="" srcdoc={voorbeeld}></iframe>
    {:else}{#each v.delen as d, n (d.id + (d.ai ? 'a' : ''))}<VertaalDeel bind:d={v.delen[n]} ai={() => vertaalAi([d.id])} />{/each}{/if}
  </div>
  {#if v.artikel}
  <footer><button class="hoofd" disabled={bezig || !klaar} onclick={naarArtikel}>Nagekeken secties in het artikel zetten</button><span class="zacht">Het artikel krijgt meteen de verplichte bronvermelding.</span></footer>
  {:else}
  <footer>
    <label>Plaatsen als<select bind:value={kladblok}><option value={true}>Kladblok bij mijn gebruikerspagina</option><option value={false} disabled={!alles}>Artikel{alles ? '' : ' (kijk eerst alles na)'}</option></select></label>
    <label class="sam">Bewerkingssamenvatting<input bind:value={samenvatting} oninput={() => (eigenSam = true)} maxlength="480" /></label>
    <button class="hoofd" disabled={bezig || !samenvatting.trim() || !v.titel.trim() || leeg.length === v.delen.length || (!kladblok && !alles)} onclick={plaats}>{v.geplaatst[doel] ? 'Bijwerken' : 'Plaatsen'}{stand.inst?.proefmodus ? ' (proef)' : ''}</button>
    {#if v.geplaatst[v.titel] && v.wikidata}<button onclick={() => doe('open_bron', { taal: '', rev: 0, wikidata: v.wikidata })}>Koppelen op Wikidata</button>{/if}
    <span class="zacht">Wordt {doel}</span>
  </footer>{/if}
{:else if !tab.s.id}
  <section>
    <h2>Artikel vertalen</h2>
    <form onsubmit={begin}>
      <label>Adres of titel van het bronartikel<input bind:value={nieuw.invoer} required placeholder="https://en.wikipedia.org/wiki/..." /></label>
      <label>Taal, als je een titel geeft<select bind:value={nieuw.taal}>{#each TALEN as [k, n]}<option value={k}>{n}</option>{/each}</select></label>
      <p><button class="hoofd" disabled={stand.bezig || !nieuw.invoer.trim()}>Bron ophalen</button></p>
    </form>
    <p class="zacht">De app zet links, categorieën, afbeeldingen en bronsjablonen om. Daarna vertaal je zelf, of je vraagt per sectie een AI-ontwerp.</p>
    {#if lijst.length}
      <h3>Je vertalingen</h3>
      <ul>{#each lijst as x (x.id)}<li><button class="link" onclick={() => kies(x.id)}>{x.titel}</button> <span class="zacht">uit {x.taal}: {x.bron}, {x.klaar} van {x.totaal} nagekeken</span> <button class="klein" onclick={() => weg(x.id)}>{zekerWeg === x.id ? 'Zeker verwijderen' : 'Verwijderen'}</button></li>{/each}</ul>
    {/if}
  </section>
{/if}

<style>
  .rol { flex: 1; min-height: 0; overflow-y: auto; border-top: 1px solid var(--rand); padding: 14px 20px 24px; }
  .kop { max-width: 900px; font-size: 14px; }
  .kop p, details { margin-top: 9px; }
  .titel input { font-size: 18px; font-weight: 600; margin-top: 3px; }
  .rij { display: flex; flex-wrap: wrap; gap: 8px; }
  iframe { width: 100%; height: 62vh; border: 1px solid var(--rand); border-radius: 7px; background: #fff; margin-top: 14px; }
  footer { display: flex; flex-wrap: wrap; gap: 6px 14px; align-items: end; padding: 9px 20px 11px; border-top: 1px solid var(--rand); font-size: 14px; }
  .sam { flex: 1 1 320px; }
  section { overflow-y: auto; flex: 1; padding: 26px; border-top: 1px solid var(--rand); }
  section form, section > p { max-width: 520px; }
  section label { display: block; margin-top: 10px; }
  section p { margin-top: 12px; }
  h2 { font-size: 21px; } h3 { font-size: 16px; margin-top: 24px; }
  ul { margin: 6px 0; padding-inline-start: 20px; } li { margin-top: 6px; }
  .klein { padding: 1px 9px; font-size: 13px; }
</style>
