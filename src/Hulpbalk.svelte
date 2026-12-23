<script>
  import { tick } from 'svelte';
  import { doe, zeg } from './stand.svelte.js';
  import { nl } from './i18n.js';
  import { nuWiki } from './tabs.svelte.js';
  import SjabloonHulp from './SjabloonHulp.svelte';
  import WikidataPaneel from './WikidataPaneel.svelte';
  let { veld, tekst = $bindable(), samenvatting = $bindable(), titel, hulp, ai = true } = $props();
  // Het tabblad kan niet van wiki veranderen terwijl dit scherm openstaat.
  const wiki = nuWiki();
  let paneel = $state('');
  let vergelijken = false;
  let plek = $state(null);
  /** Voegt in op de cursor, of vervangt een stuk tekst. */
  export function voegIn(nieuw, van = veld.selectionStart, tot = veld.selectionEnd) { schrijf(van, tot, nieuw); }
  async function sjabloon() {
    if (paneel === 'sjabloon') { paneel = ''; return; }
    // Staat de cursor in een sjabloon, dan pas je dat aan.
    plek = (await doe('sjabloon_plek', { tekst, cursor: veld.selectionStart })) ?? { begin: veld.selectionStart, eind: veld.selectionStart, naam: '', waarden: [] };
    paneel = 'sjabloon';
  }
  let zoekt = $state(false);
  let zoek = $state('');
  let door = $state('');
  let opdracht = $state(null);
  let bezig = $state('');
  let invoer = $state();
  const treffers = $derived.by(() => {
    if (!zoekt || !zoek) return [];
    const [t, z, uit] = [tekst.toLowerCase(), zoek.toLowerCase(), []];
    // Bij zeldzame tekens verandert de lengte door kleine letters; dan exact zoeken.
    const [a, b] = t.length === tekst.length && z.length === zoek.length ? [t, z] : [tekst, zoek];
    for (let i = a.indexOf(b); i >= 0; i = a.indexOf(b, i + b.length)) uit.push(i);
    return uit;
  });
  /** Via de browser zelf, zodat Ctrl+Z de wijziging ongedaan maakt. */
  function schrijf(van, tot, nieuw) {
    veld.focus(); veld.setSelectionRange(van, tot);
    if (!document.execCommand(nieuw ? 'insertText' : 'delete', false, nieuw)) tekst = tekst.slice(0, van) + nieuw + tekst.slice(tot);
  }
  function toon(i) {
    veld.focus(); veld.setSelectionRange(i, i + zoek.length);
    veld.scrollTop = Math.max(0, (veld.scrollHeight * i) / Math.max(1, tekst.length) - veld.clientHeight / 2);
  }
  function volgende(terug = false) {
    if (!treffers.length) return;
    toon(terug ? treffers.findLast((i) => i < veld.selectionStart) ?? treffers.at(-1) : treffers.find((i) => i >= veld.selectionEnd) ?? treffers[0]);
  }
  function vervang() {
    if (treffers.includes(veld.selectionStart) && veld.selectionEnd - veld.selectionStart === zoek.length) schrijf(veld.selectionStart, veld.selectionEnd, door);
    tick().then(() => volgende());
  }
  function alles() {
    const n = treffers.length;
    let [uit, van] = ['', 0];
    for (const i of treffers) { uit += tekst.slice(van, i) + door; van = i + zoek.length; }
    schrijf(0, tekst.length, uit + tekst.slice(van));
    zeg(`${n} keer vervangen.`);
  }
  async function vraag(wat) {
    const voor = tekst;
    bezig = wat;
    const r = await doe('los_hulp', { wiki, titel, tekst, wat, opdracht: opdracht ?? '' });
    bezig = '';
    if (!r) return;
    if (!r.gewijzigd) { zeg(r.reden || 'Geen wijziging nodig.'); return; }
    // Wie intussen verder typte, houdt zijn tekst.
    if (tekst !== voor || !veld?.isConnected) { zeg('Je tekst veranderde intussen, dus dit voorstel is niet toegepast. Probeer opnieuw.', true); return; }
    schrijf(0, tekst.length, r.tekst);
    if (r.samenvatting && !samenvatting.includes(r.samenvatting)) samenvatting = [samenvatting, r.samenvatting].filter(Boolean).join('; ').slice(0, 480);
    zeg(['Toegepast in je tekst; bekijk het verschil. Ctrl+Z maakt het ongedaan.', ...r.meldingen].join(' '));
    if (wat === 'ai') opdracht = null;
  }
  /** Een werkpunt uit de beoordeling: de plaats tonen, of het passende hulpmiddel openen. */
  export async function punt(x, wat) {
    if (wat === 'toon') {
      const i = tekst.indexOf(x.citaat);
      if (i < 0) { zeg('Dit stuk staat niet meer zo in je tekst.', true); return; }
      veld.focus(); veld.setSelectionRange(i, i + x.citaat.length);
      veld.scrollTop = Math.max(0, (veld.scrollHeight * i) / Math.max(1, tekst.length) - veld.clientHeight / 2);
    } else if (wat === 'ai') {
      if (bezig) return;
      if (x.citaat && !tekst.includes(x.citaat)) { zeg('Dit stuk staat niet meer zo in je tekst.', true); return; }
      opdracht = x.citaat ? nl(`${x.opdracht} Wijzig alleen dit stuk: "${x.citaat}"`) : x.opdracht;
      await vraag('ai');
    } else if (wat === 'links') await vraag('links');
    else if (wat === 'sjabloon') { if (paneel !== 'sjabloon') await sjabloon(); }
    else { vergelijken = wat === 'vergelijk'; paneel = vergelijken ? 'wikidata' : wat; }
  }
  async function toets(e) {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'f') { e.preventDefault(); zoekt = true; await tick(); invoer.focus(); invoer.select(); }
  }
</script>

<svelte:window onkeydown={toets} />

<div class="hulp">
  <button aria-expanded={zoekt} onclick={() => (zoekt = !zoekt)}>Zoeken en vervangen</button>
  <button aria-expanded={paneel === 'sjabloon'} onclick={sjabloon}>Sjabloon</button>
  <button aria-expanded={paneel === 'wikidata'} onclick={() => { vergelijken = false; paneel = paneel === 'wikidata' ? '' : 'wikidata'; }}>Wikidata</button>
  {#if hulp}
    <button disabled={!!bezig} onclick={() => vraag('opruimen')}>{bezig === 'opruimen' ? 'Bezig' : 'Opmaak opruimen'}</button>
    {#if !wiki}<button disabled={!!bezig} onclick={() => vraag('links')}>{bezig === 'links' ? 'Links controleren' : 'Dode links herstellen'}</button>{/if}
    {#if ai}<button disabled={!!bezig} aria-expanded={opdracht !== null} onclick={() => (opdracht = opdracht === null ? '' : null)}>AI vragen</button>{/if}
  {/if}
</div>
{#if zoekt}
  <form class="hulp" onsubmit={(e) => { e.preventDefault(); volgende(); }}>
    <input aria-label="Zoek in tekst" placeholder="Zoeken" bind:value={zoek} bind:this={invoer} onkeydown={(e) => { if (e.key === 'Enter' && e.shiftKey) { e.preventDefault(); volgende(true); } }} />
    <input aria-label="Vervang in tekst door" placeholder="Vervangen door" bind:value={door} />
    <button disabled={!treffers.length}>Volgende</button>
    <button type="button" disabled={!treffers.length} onclick={vervang}>Vervangen</button>
    <button type="button" disabled={!treffers.length} onclick={alles}>Alles vervangen</button>
    <span class="zacht">{zoek ? `Gevonden: ${treffers.length}` : ''}</span>
  </form>
{/if}
{#if paneel === 'sjabloon'}
  <SjabloonHulp {plek} {titel} {tekst} klaar={(van, tot, nieuw) => { voegIn(nieuw, van, tot); paneel = ''; }} dicht={() => (paneel = '')} />
{:else if paneel === 'wikidata'}
  <WikidataPaneel {vergelijken} {titel} {tekst} zet={(van, tot, nieuw) => voegIn(nieuw, van, tot)} kies={(w) => voegIn(w)} dicht={() => (paneel = '')} />
{/if}
{#if opdracht !== null}
  <form class="hulp" onsubmit={(e) => { e.preventDefault(); vraag('ai'); }}>
    <input class="lang" aria-label="Opdracht voor de AI" placeholder="Bijvoorbeeld: maak de inleiding korter en neutraler" bind:value={opdracht} />
    <button disabled={!!bezig || !opdracht.trim()}>{bezig === 'ai' ? 'AI denkt na' : 'Voorstel toepassen'}</button>
  </form>
{/if}

<style>
  .hulp { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 10px; font-size: 14px; }
  .hulp input { width: 200px; }
  .hulp .lang { flex: 1; min-width: 260px; }
</style>
