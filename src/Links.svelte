<script>
  import { LOKAAL } from './i18n.js';
  import { onMount, untrack } from 'svelte';
  import { stand, zeg, doe } from './stand.svelte.js';
  import { open } from './tabs.svelte.js';
  let { tab } = $props();
  let tekst = $state(untrack(() => tab.s.tekst ?? ''));
  let taken = $state([]);
  let taak = $state(null);
  let bezig = $state(false);
  let gewijzigd = $state(null);
  $effect(() => { tab.s = { tekst }; });
  const aantal = $derived(new Set(tekst.split('\n').map((t) => t.trim()).filter(Boolean)).size);
  onMount(async () => (taken = (await doe('taken', { wiki: tab.wiki })) ?? []));
  async function neemOver() {
    const r = (await doe('paginas', { id: taak, status: 'wacht' })) ?? [];
    tekst = r.map((x) => x.titel).join('\n');
    zeg(`${r.length} wachtende pagina's overgenomen${r.length === 500 ? ', het maximum' : ''}.`);
  }
  async function zelf() {
    const dag = new Date().toLocaleDateString(LOKAAL);
    const id = await doe('taak_nieuw', { wiki: tab.wiki, naam: `Dode links ${dag}`, config: { dode_links: true, dode_links_kaal: true } });
    if (!id || !(await doe('lijst_plakken', { id, tekst }))) return;
    open('werkbank', { taak: id, stap: 'beoordelen', start: true }, `Dode links ${dag}`);
  }
  async function iabot(browser) {
    bezig = true;
    const r = await doe('iabot_openen', { wiki: tab.wiki, tekst, browser });
    bezig = false;
    if (r) zeg(r);
  }
  const kopieer = () => navigator.clipboard.writeText(tekst).then(() => zeg('Titels gekopieerd.'), () => zeg('Kopiëren lukte niet. Selecteer de titels zelf.', true));
  async function nakijken() {
    bezig = true;
    gewijzigd = (await doe('iabot_nakijken', { wiki: tab.wiki })) ?? null;
    bezig = false;
  }
</script>

<div class="kolommen">
  <div>
    <h2>Welke pagina's?</h2>
    <label>Eén titel of adres per regel<textarea rows="12" bind:value={tekst}></textarea></label>
    {#if taken.length}
      <p class="rij"><label>Of de wachtende pagina's van een taak<select bind:value={taak}>{#each taken as t}<option value={t.id}>{t.naam}</option>{/each}</select></label><button disabled={!taak} onclick={neemOver}>Overnemen</button></p>
    {/if}
  </div>
  <div>
    {#if !tab.wiki}<h2>Zelf nakijken</h2>
    <p>De app zoekt dode links en een archiefversie. Je keurt elke pagina goed.</p>
    <p><button class="hoofd" disabled={!aantal || stand.bezig} onclick={zelf}>Dode links zoeken</button></p>
    {:else}<p class="blok">Zelf dode links nakijken kan alleen op je standaardwiki, want de app kent de bronsjablonen van {tab.wiki} niet.</p>{/if}

    <h2>InternetArchiveBot</h2>
    <p>IABot slaat zelf op bij Wikipedia, zonder voorstel vooraf. Eén pagina wijzigt hij onder je eigen naam; meer pagina's gaan naar zijn wachtrij.</p>
    <p class="rij">
      <button disabled={!aantal || bezig || stand.inst?.proefmodus} onclick={() => iabot(false)}>IABot openen{aantal > 1 ? ` met ${aantal} pagina's` : ''}</button>
      <button disabled={!aantal || bezig || stand.inst?.proefmodus} onclick={() => iabot(true)}>In mijn browser openen</button>
      {#if aantal > 1}<button onclick={kopieer}>Titels kopiëren</button>{/if}
    </p>
    {#if stand.inst?.proefmodus}<p class="blok letop">Dit kan niet in proefmodus, want IABot houdt daar geen rekening mee.</p>
    {:else}<p class="zacht">Je meldt je aan bij Wikimedia en start IABot daar zelf. De titels zijn al ingevuld.</p>{/if}

    <h2>Resultaat van IABot</h2>
    <p><button disabled={bezig} onclick={nakijken}>Nakijken wat er wijzigde</button></p>
    {#if gewijzigd?.length}
      <ul>{#each gewijzigd as g}<li><button class="link" onclick={() => doe('open_wiki', { wiki: tab.wiki, titel: g.titel, diff: g.nieuw, oud: g.oud })}>{g.titel}</button> <span class="zacht">{g.gebruiker}: {g.samenvatting || 'geen samenvatting'}</span></li>{/each}</ul>
    {:else if gewijzigd}<p class="zacht">Nog geen wijzigingen sinds je IABot opende. Een opdracht in de wachtrij kan lang duren.</p>{/if}
  </div>
</div>

<style>
  .kolommen { display: grid; grid-template-columns: minmax(280px, 440px) minmax(0, 560px); gap: 40px; padding: 6px 20px 24px; overflow-y: auto; flex: 1; border-top: 1px solid var(--rand); align-content: start; }
  h2 { font-size: 16px; margin: 18px 0 2px; }
  label { display: block; margin-top: 6px; }
  p { margin-top: 8px; font-size: 14px; }
  .rij { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  ul { margin: 8px 0; padding-inline-start: 20px; font-size: 14px; }
  @media (max-width: 860px) { .kolommen { grid-template-columns: 1fr; gap: 0; } }
</style>
