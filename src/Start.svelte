<script>
    import logo from '../merk/logo.svg';
  import { TALEN, taal, kiesTaal } from './i18n.js';
  import { doe, cijfer, zeg, stand, laadInst } from './stand.svelte.js';
  import { open } from './tabs.svelte.js';
  let { tab } = $props();
  let o = $state(null);
  $effect(() => { doe('overzicht', { wiki: tab.wiki }).then((r) => (o = r ?? null)); });
  const standaard = $derived(new URL(stand.inst.api_url).hostname);
  let nieuw = $state(null);
  let bezig = $state(false);
  function kies(e) { if (e.currentTarget.value === '+') nieuw = ''; else { nieuw = null; tab.wiki = e.currentTarget.value; } }
  async function voegToe() {
    bezig = true;
    const host = await doe('wiki_toevoegen', { wiki: nieuw });
    if (host) { await laadInst(); nieuw = null; tab.wiki = host === standaard ? '' : host; zeg(''); }
    bezig = false;
  }
  // Deze onderdelen zijn gemaakt voor de afspraken en sjablonen van nlwiki.
  const ALLEEN_NL = ['beoordeling', 'artikel', 'wikidata', 'zinnen'];
  const kan = (k) => !tab.wiki || !ALLEEN_NL.includes(k);
  const KEUZES = [
    ['werkbank', 'Botwijzigingen', "Dezelfde bewerking op veel pagina's"],
    ['vandalisme', 'Vandalismebestrijding', 'Recente wijzigingen nakijken en terugdraaien'],
    ['links', 'Linkonderhoud', 'Dode links herstellen, zelf of met IABot'],
    ['pagina', 'Eén pagina bewerken', 'Met de hand, met verschil en voorbeeld'],
    ['beoordeling', 'Artikelen beoordelen en verbeteren', 'Werkpunten zoeken en één voor één oplossen'],
    ['artikel', 'Nieuw artikel', 'Met AI-chat, zelf schrijven of vertalen, alles in één tekst'],
    ['wikidata', 'Wikidata', 'Artikelen koppelen, labels en beschrijvingen aanvullen'],
    ['zinnen', 'Verouderde zinnen', 'Zinnen zoals "momenteel" laten bijwerken'],
    ['logboek', 'Logboek', 'Wat je publiceerde bekijken of terugdraaien'],
  ];
  const klaar = $derived({
    werkbank: o?.werkbank ? 'Te beoordelen' + `: ${o.werkbank}` : '', zinnen: o?.zinnen ? 'Te beoordelen' + `: ${o.zinnen}` : '',
    artikel: o?.vertalingen ? 'Onafgewerkt' + `: ${o.vertalingen}` : '',
    pagina: o?.los.length ? 'Onafgewerkt' + `: ${o.los.length}` : '',
  });
  function toets(e) {
    const n = cijfer(e);
    if (e.ctrlKey || e.metaKey || e.altKey || !n || n > KEUZES.length || /INPUT|SELECT/.test(e.target.tagName) || !kan(KEUZES[n - 1][0])) return;
    e.preventDefault(); open(KEUZES[n - 1][0]);
  }
</script>

<svelte:window onkeydown={toets} />

<section>
  <p class="merk"><img src={logo} width="44" height="44" alt="" /><span><strong>WikiManitas</strong><span class="zacht" lang="en">handy tools for Wikipedia editors</span></span></p>
  <header><h2>Wat wil je doen?</h2>
    <select aria-label="Taal van de app" value={taal} onchange={(e) => kiesTaal(e.currentTarget.value)}>{#each TALEN as [k, n]}<option value={k} lang={k}>{n}</option>{/each}</select></header>
  <form class="wiki" onsubmit={(e) => { e.preventDefault(); voegToe(); }}>
    <label>Wiki voor dit tabblad<select onchange={kies} value={nieuw === null ? tab.wiki : '+'}><option value="">{standaard}</option>{#each stand.inst.wikis as w}<option value={w.host}>{w.host}</option>{/each}<option value="+">Andere wiki toevoegen</option></select></label>
    {#if nieuw !== null}<!-- svelte-ignore a11y_autofocus -->
      <label>Taalcode of adres<input bind:value={nieuw} placeholder="fr, commons.wikimedia.org" autofocus autocomplete="off" spellcheck="false" /></label><button disabled={bezig || !nieuw.trim()}>{bezig ? 'Bezig' : 'Toevoegen'}</button>{/if}
  </form>
  <ul>{#each KEUZES as [k, n, uitleg], i}
    <li><button disabled={!kan(k)} onclick={() => open(k)}><span class="nr">{i + 1}</span><span><strong>{n}</strong><span class="zacht">{uitleg}</span></span><span class="stand">{#if !kan(k)}Alleen op {standaard}{:else}{klaar[k] ?? ''}{/if}</span></button></li>
  {/each}</ul>
  <p class="zacht">Of druk op het cijfer.</p>
  {#if o && !o.account}<p class="blok">Er is nog geen Wikipedia-account ingesteld. Je kunt alles uitproberen, maar niets publiceren. <button class="link" onclick={() => open('instellingen')}>Account instellen</button></p>{/if}
</section>

<style>
  .merk { display: flex; gap: 12px; align-items: center; margin: 0 0 18px; }
  .merk span { display: grid; } .merk strong { font-size: 19px; }
  section { overflow-y: auto; flex: 1; padding: 34px 26px; border-top: 1px solid var(--rand); }
  header { display: flex; justify-content: space-between; align-items: center; gap: 16px; max-width: 620px; }
  header select { width: auto; font-size: 14px; }
  .wiki { display: flex; flex-wrap: wrap; align-items: end; gap: 10px; margin-top: 14px; max-width: 620px; font-size: 14px; }
  .wiki label { flex: 1 1 220px; }
  h2 { font-size: 24px; }
  ul { list-style: none; margin: 16px 0 10px; padding: 0; max-width: 620px; border: 1px solid var(--rand); border-radius: 8px; overflow: hidden; }
  li + li { border-top: 1px solid var(--rand); }
  .blok { max-width: 620px; margin-top: 18px; font-size: 14px; }
  li button { width: 100%; display: flex; align-items: center; gap: 16px; text-align: start; border: 0; border-radius: 0; padding: 12px 16px; }
  li button:hover:not(:disabled) { background: var(--kies); }
  li button:focus-visible { outline-offset: -3px; }
  li button > span:nth-child(2) { flex: 1; }
  strong { display: block; }
  .nr { color: var(--accent); font-weight: 650; font-size: 18px; width: 14px; }
  .stand { font-size: 14px; }
</style>
