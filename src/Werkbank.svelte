<script>
  import { vb } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import { stand, zeg, voerUit, doe, inVeld, cijfer, letter, isGoedkeuren } from './stand.svelte.js';
  import Lijst from './Lijst.svelte';
  import Regels from './Regels.svelte';
  import PaginaDetail from './PaginaDetail.svelte';
  import Inzicht from './Inzicht.svelte';
  let { tab } = $props();
  const begin = untrack(() => ({ ...tab.s }));

  const FILTERS = [['klaar', 'Te beoordelen'], ['proef', 'Goedgekeurd (proef)'], ['gepubliceerd', 'Gepubliceerd'], ['teruggedraaid', 'Teruggedraaid'], ['afgekeurd', 'Afgekeurd'], ['overgeslagen', 'Overgeslagen'], ['fout', 'Fout']];
  let taken = $state([]);
  let taakId = $state(null);
  let stap = $state(begin.stap ?? 'lijst');
  let naam = $state('');
  let config = $state(null);
  let vuil = $state(false);
  let zeker = $state(false);
  let zekerAlles = $state(false);
  async function allesTerug() {
    if (!zekerAlles) { zekerAlles = true; return; }
    zekerAlles = false;
    await voerUit('taak_terugdraaien', { id: taakId });
    gekozen = null; await laad();
  }
  let filter = $state(begin.filter ?? 'klaar');
  let rijen = $state([]);
  let gekozen = $state(null);
  let pagina = $state.raw(null);
  let doel = $state(25);
  let detail = $state();
  let inzicht = $state(null);
  $effect(() => { if (stap === 'inzicht' && taak) doe('taak_inzicht', { id: taak.id }).then((r) => (inzicht = r ?? null)); });
  const taak = $derived(taken.find((t) => t.id === taakId));
  // Alleen de plaats blijft in het geheugen, niet de lijst of de tekst.
  $effect(() => { tab.s = { taak: taakId, stap, filter, gekozen }; if (naam) tab.naam = naam; });
  const tel = $derived(taak?.tellingen ?? {});

  async function laad() {
    const r = await doe('taken', { wiki: tab.wiki });
    if (!r) return;
    taken = r;
    if (!config && taken.some((t) => t.id === begin.taak)) { kies(begin.taak); gekozen = begin.gekozen ?? null; }
    else if (!taken.some((t) => t.id === taakId)) kies(taken[0]?.id ?? null);
    await laadRijen();
  }
  function kies(id) {
    taakId = id; zeker = false; vuil = false; gekozen = null; pagina = null;
    const t = taken.find((x) => x.id === id);
    naam = t?.naam ?? ''; config = t ? structuredClone($state.snapshot(t.config)) : null;
  }
  async function wissel(e) {
    const id = Number(e.target.value);
    if (vuil) await bewaar();
    kies(id); await laadRijen();
  }
  async function nieuw(vanaf) {
    if (vuil) await bewaar();
    const id = await doe('taak_nieuw', { wiki: tab.wiki, naam: vanaf ? `Kopie van ${naam}` : `Taak ${taken.length + 1}`, config: vanaf ? $state.snapshot(config) : null });
    if (id === undefined) return;
    await laad(); kies(id); stap = vanaf ? 'regels' : 'lijst'; await laadRijen();
  }
  async function bewaar() {
    const fouten = await doe('taak_bewaar', { id: taakId, naam, config: $state.snapshot(config) });
    if (!fouten) return false;
    vuil = false;
    zeg(fouten.length ? fouten.join(' ') : 'Taak opgeslagen.', fouten.length > 0);
    await laad();
    return fouten.length === 0;
  }
  async function weg() {
    if (!zeker) { zeker = true; return; }
    if ((await doe('taak_weg', { id: taakId })) === undefined && stand.fout) return;
    taakId = null; vuil = false; zeg('Taak verwijderd.'); await laad();
  }
  async function exporteer(wat) { const r = await doe('exporteer', { id: taakId, wat }); if (r) zeg(r); }

  async function laadRijen() {
    if (!taakId) { rijen = []; return; }
    const [t, f] = [taakId, filter];
    const r = await doe('paginas', { id: t, status: f });
    if (!r || t !== taakId || f !== filter) return;
    rijen = r;
    const er = r.some((x) => x.id === gekozen);
    if (!er || pagina?.id !== gekozen) await toon(er ? gekozen : r[0]?.id ?? null);
  }
  async function toon(id) {
    gekozen = id;
    if (id === null) { pagina = null; return; }
    const p = await doe('pagina', { id });
    if (gekozen === id) pagina = p ?? null;
  }
  async function voorbereiden() {
    if (vuil && !(await bewaar())) return;
    filter = 'klaar'; stap = 'beoordelen';
    await voerUit('voorbereiden', { id: taakId, doel });
    await laad();
  }
  async function volgende() {
    const n = rijen.findIndex((r) => r.id === gekozen);
    const v = rijen[n + 1] ?? rijen[n - 1];
    rijen = rijen.filter((r) => r.id !== gekozen);
    await toon(v?.id ?? null);
    await tick();
    document.querySelector('.rij[aria-current=true]')?.focus();
  }
  // De gebruiker kan meteen verder; opslaan loopt op de achtergrond, met de ingestelde pauze.
  async function goedkeuren(p, tekst, samenvatting, klein, berekend) {
    const v = volgende();
    stand.opslaan++;
    try { zeg(await invoke('pagina_goedkeur', { id: p.id, tekst, samenvatting, klein, berekend })); }
    catch (e) { zeg(e, true); }
    stand.opslaan--;
    await v; await laad();
  }
  async function terugdraaien(p) {
    stand.opslaan++;
    try { zeg(await invoke('pagina_terugdraaien', { id: p.id })); } catch (e) { zeg(e, true); }
    stand.opslaan--;
    gekozen = null; await laad();
  }
  async function wijzig(p, status, reden = '') {
    const v = volgende();
    await doe('pagina_status', { id: p.id, status, reden });
    if (!stand.fout) zeg(status === 'wacht' ? `${p.titel}: wordt opnieuw berekend bij de volgende ronde.` : `${p.titel}: afgekeurd.`);
    await v; await laad();
  }
  function toets(e) {
    if (!taak) return;
    const n = cijfer(e);
    const ctrl = (e.ctrlKey || e.metaKey) && !e.altKey;
    if (e.altKey && !e.ctrlKey && !e.metaKey && n >= 1 && n <= 4) { stap = ['lijst', 'regels', 'beoordelen', 'inzicht'][n - 1]; e.preventDefault(); return; }
    if (ctrl && e.key.toLowerCase() === 's') { e.preventDefault(); if (vuil && !e.repeat) bewaar(); return; }
    // F5 zou anders het venster herladen.
    if (e.key === 'F5') { e.preventDefault(); if (!stand.bezig && tel.wacht && !e.repeat) voorbereiden(); return; }
    if (stap !== 'beoordelen') return;
    if (isGoedkeuren(e)) { e.preventDefault(); detail?.toets('g'); return; }
    if (inVeld(e)) return;
    const k = e.key.toLowerCase();
    const d = { arrowdown: 1, arrowup: -1 }[k] ?? (letter(e, 'jk') ? (k === 'j' ? 1 : -1) : 0);
    if (d) {
      const v = rijen[Math.min(rijen.length - 1, Math.max(0, rijen.findIndex((r) => r.id === gekozen) + d))];
      if (v) toon(v.id).then(tick).then(() => document.querySelector('.rij[aria-current=true]')?.focus());
    } else if (letter(e, 'gabv')) detail?.toets(k);
    else return;
    e.preventDefault();
  }
  onMount(() => {
    laad().then(() => { if (begin.nieuw) nieuw(false); else if (begin.start) voorbereiden(); });
    const u = listen('bijgewerkt', () => laad());
    return () => { u.then((f) => f()); if (vuil) bewaar(); };
  });
</script>

<svelte:window onkeydown={toets} />

{#if !taak}
  <section class="leeg">
    <h2>Begin met een taak</h2>
    <p>Een taak is een lijst pagina's met de bewerkingen die je erop wilt uitvoeren. Je bekijkt elke wijziging voor ze wordt opgeslagen.</p>
    <p><button class="hoofd" onclick={() => nieuw(false)}>Nieuwe taak</button></p>
  </section>
{:else}
  <div class="balk">
    <label class="kies"><span class="verborgen">Taak</span><select value={taakId} onchange={wissel}>{#each taken as t}<option value={t.id}>{t.naam}</option>{/each}</select></label>
    <div class="stappen" role="group" aria-label="Stappen">
      <button aria-current={stap === 'lijst' ? 'step' : undefined} onclick={() => (stap = 'lijst')}>1. Lijst ({Object.values(tel).reduce((a, b) => a + b, 0)})</button>
      <button aria-current={stap === 'regels' ? 'step' : undefined} onclick={() => (stap = 'regels')}>2. Bewerkingen{vuil ? ' (niet opgeslagen)' : ''}</button>
      <button aria-current={stap === 'beoordelen' ? 'step' : undefined} onclick={() => (stap = 'beoordelen')}>3. Beoordelen ({tel.klaar ?? 0})</button>
      <button aria-current={stap === 'inzicht' ? 'step' : undefined} onclick={() => (stap = 'inzicht')}>Inzicht</button>
    </div>
    <span class="ruimte"></span>
    <button onclick={() => nieuw(false)}>Nieuwe taak</button>
  </div>

  {#if stap === 'lijst'}
    <div class="rol"><Lijst {taak} {taken} herlaad={laad} /></div>
  {:else if stap === 'inzicht'}
    <div class="rol inzicht"><h2>Wat werkt goed in deze taak?</h2><Inzicht data={inzicht} /></div>
  {:else if stap === 'regels'}
    <div class="balk">
      <label class="naam">Naam<input bind:value={naam} oninput={() => (vuil = true)} /></label>
      <button class="hoofd" disabled={!vuil} onclick={bewaar}>Opslaan</button>
      <button onclick={() => nieuw(true)}>Kopiëren</button>
      <button onclick={() => exporteer('taak')} disabled={vuil}>Exporteren</button>
      <button onclick={weg}>{zeker ? 'Definitief verwijderen, met logboek' : 'Verwijderen'}</button>
      {#if zeker}<button onclick={() => (zeker = false)}>Behouden</button>{/if}
    </div>
    <div class="rol">{#key taakId}<Regels wiki={tab.wiki} bind:config vies={() => (vuil = true)} />{/key}</div>
  {:else}
    <div class="balk">
      <button class="hoofd" disabled={stand.bezig || !tel.wacht} onclick={voorbereiden}>Voorstellen berekenen</button>
      <label class="doel">{config.ai_opdracht.trim() || (config.dp && config.dp_ai) ? "Pagina's per ronde" : 'Tot er zoveel klaarstaan'}<input type="number" min="1" max="1000" bind:value={doel} /></label>
      <span class="zacht">Wachtend: {tel.wacht ?? 0}</span>
      <span class="ruimte"></span>
      <button onclick={() => exporteer('log')}>Logboek exporteren</button>
    </div>
    <main>
      <nav aria-label="Pagina's">
        <label><span class="zacht">Toon</span><select bind:value={filter} onchange={() => { gekozen = null; zekerAlles = false; laadRijen(); }}>{#each FILTERS as [k, n]}<option value={k}>{n} ({tel[k] ?? 0})</option>{/each}</select></label>
        {#if filter === 'gepubliceerd' && tel.gepubliceerd}<p class="alles"><button disabled={stand.bezig || stand.inst?.proefmodus} onclick={allesTerug}>{zekerAlles ? `Zeker: alle ${tel.gepubliceerd} op Wikipedia terugdraaien` : `Alles terugdraaien (${tel.gepubliceerd})`}</button>{#if zekerAlles}<button onclick={() => (zekerAlles = false)}>Annuleren</button>{/if}</p>{/if}
        <ul>{#each rijen as r (r.id)}
          <li><button class="rij" aria-current={r.id === gekozen} onclick={() => toon(r.id)}><strong>{r.titel}</strong><span class="zacht">{r.concept ? 'Concept. ' : ''}{r.let_op ? 'Let op. ' : ''}{r.dp_aantal ? `${r.dp_aantal} ${r.dp_aantal === 1 ? 'doorverwijslink' : 'doorverwijslinks'}. ` : ''}{r.acties.join('; ') || vb(r.reden)}</span></button></li>
        {/each}</ul>
      </nav>
      {#if pagina}
        {#key pagina}<PaginaDetail bind:this={detail} p={pagina} {goedkeuren} {wijzig} {terugdraaien} />{/key}
      {:else}
        <section class="leeg">
          {#if filter !== 'klaar'}<p class="zacht">Deze lijst is leeg.</p>
          {:else if tel.wacht}<h2>Nog niets berekend</h2><p class="zacht">Klik op Voorstellen berekenen om de volgende pagina's te verwerken.</p>
          {:else}<h2>Niets te beoordelen</h2><p class="zacht">Voeg bij stap 1 pagina's toe en kies bij stap 2 wat er moet gebeuren.</p>{/if}
        </section>
      {/if}
    </main>
  {/if}
{/if}

<style>
  .ruimte { flex: 1; }
  .kies select { max-width: 260px; }
  .stappen { display: flex; gap: 4px; }
  .stappen button { background: none; }
  .stappen button[aria-current='step'] { background: var(--kies); border-color: var(--accent); font-weight: 600; }
  .naam, .doel { display: flex; gap: 8px; align-items: center; }
  .naam input { width: 260px; }
  .doel input { width: 84px; }
  .rol { flex: 1; min-height: 0; overflow-y: auto; border-top: 1px solid var(--rand); }
  .alles { padding: 6px 9px; display: grid; gap: 6px; font-size: 14px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(200px, 270px) 1fr; border-top: 1px solid var(--rand); }
  nav { display: flex; flex-direction: column; min-height: 0; border-inline-end: 1px solid var(--rand); }
  nav label { padding: 9px 12px; font-size: 13px; }
  ul { list-style: none; margin: 0; padding: 0 6px 12px; overflow-y: auto; flex: 1; }
  .rij { width: 100%; text-align: start; border-color: transparent; background: none; display: flex; flex-direction: column; padding: 6px 10px; }
  .rij span { font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .rij[aria-current='true'] { background: var(--kies); border-color: var(--accent); }
  .inzicht { padding: 14px 20px; }
  .inzicht h2 { font-size: 18px; margin-bottom: 10px; }
  .leeg { padding: 44px; max-width: 560px; }
  .leeg h2 { font-size: 20px; margin-bottom: 6px; }
  .leeg p { margin-top: 8px; }
</style>
