<script>
  import { onMount, untrack } from 'svelte';
  import { stand, zeg, doe } from './stand.svelte.js';
  import { open } from './tabs.svelte.js';
  import ItemKiezer from './ItemKiezer.svelte';
  import { invoke } from '@tauri-apps/api/core';
  let { tab } = $props();
  // De lijst hoort bij het tabblad, zodat ingevulde tekst blijft staan als je wisselt.
  untrack(() => { if (!tab.s.rijen) tab.s = { tekst: '', rijen: [], toon: 'werk' }; });
  const s = $derived(tab.s);
  let taken = $state([]);
  let taak = $state(null);
  let bezig = $state('');
  let kandidaten = $state({});
  let zeker = $state('');
  let isEen = $state({});
  onMount(async () => (taken = (await doe('taken', { wiki: '' })) ?? []));
  async function neemOver() { tab.s.tekst = ((await doe('paginas', { id: taak, status: 'wacht' })) ?? []).map((x) => x.titel).join('\n'); }
  async function lang(cmd, args) {
    if (stand.bezig) return;
    stand.bezig = true; stand.voortgang = null;
    try { return await invoke(cmd, args); } catch (e) { zeg(e, true); } finally { stand.bezig = false; stand.voortgang = null; }
  }
  async function nalopen() {
    const r = await lang('wd_nalopen', { titels: s.tekst });
    if (!r) return;
    tab.s.rijen = r.map((x) => ({ ...x, nl: x.label || (x.id ? x.titel.split(' (')[0] : ''), nb: x.beschrijving }));
    zeg(`${r.length} pagina's nagekeken: ${r.filter((x) => !x.id).length} zonder item, ${r.filter((x) => x.id && !x.label).length} zonder Nederlands label, ${r.filter((x) => x.id && !x.beschrijving).length} zonder Nederlandse beschrijving.`);
  }
  const zonder = $derived(s.rijen.filter((r) => r.id && !r.beschrijving && !r.nb.trim()));
  const werk = $derived(s.toon === 'alles' ? s.rijen : s.rijen.filter((r) => !r.id || !r.label || !r.beschrijving));
  async function ai() {
    const r = await lang('wd_ai', { rijen: zonder.map(({ titel, beschrijving_en }) => ({ titel, beschrijving_en })) });
    if (!r) return;
    for (const x of tab.s.rijen) if (r[x.titel] && !x.nb.trim()) { x.nb = r[x.titel]; x.ai = true; }
    zeg(`${Object.keys(r).length} beschrijvingen voorgesteld. Kijk ze na en bewaar per regel.`);
  }
  const nieuwLabel = (r) => r.id && r.nl.trim() && r.nl.trim() !== r.label;
  const nieuweTekst = (r) => r.id && r.nb.trim() && r.nb.trim() !== r.beschrijving;
  async function bewaar(r) {
    bezig = r.titel;
    let m;
    if (nieuwLabel(r) && (m = await doe('wd_zet', { id: r.id, wat: 'label', waarde: r.nl, was: r.label })) && !stand.inst?.proefmodus) r.label = r.nl.trim();
    if (nieuweTekst(r) && (m = await doe('wd_zet', { id: r.id, wat: 'beschrijving', waarde: r.nb, was: r.beschrijving })) && !stand.inst?.proefmodus) { r.beschrijving = r.nb.trim(); r.ai = false; }
    bezig = '';
    if (m) zeg(m);
  }
  async function zoek(r) { kandidaten[r.titel] = (await doe('wd_kandidaten', { titel: r.titel })) ?? []; }
  async function koppel(r, k) {
    bezig = r.titel;
    const m = await doe('wd_zet', { id: k.id, wat: 'koppeling', waarde: r.titel, was: '' });
    bezig = '';
    if (m) { zeg(m); if (!stand.inst?.proefmodus) { r.id = k.id; r.nl = r.titel.split(' (')[0]; r.beschrijving_en = k.beschrijving; } }
  }
  async function infobox(r) {
    bezig = r.titel;
    const id = await doe('los_openen', { wiki: '', titel: r.titel, vers: false, aanmaken: false });
    bezig = '';
    if (id) open('pagina', { id, hulp: 'vergelijk' }, r.titel, '');
  }
  async function maak(r) {
    if (zeker !== r.titel) { zeker = r.titel; return; }
    zeker = ''; bezig = r.titel;
    const m = await doe('wd_nieuw', { titel: r.titel, beschrijving: r.nb, isEen: isEen[r.titel]?.id ?? '' });
    bezig = '';
    if (m) { zeg(m); const q = /^(Q\d+)/.exec(m)?.[1]; if (q) { r.id = q; r.label = r.nl = r.titel.split(' (')[0]; r.beschrijving = r.nb; } }
  }
</script>

<section>
  <div class="kop">
    <label>Artikelen, één titel per regel<textarea rows="4" bind:value={tab.s.tekst}></textarea></label>
    <div>
      {#if taken.length}<p class="rij"><label>Of de wachtende pagina's van een taak<select bind:value={taak}>{#each taken as t}<option value={t.id}>{t.naam}</option>{/each}</select></label><button disabled={!taak} onclick={neemOver}>Overnemen</button></p>{/if}
      <p class="rij"><button class="hoofd" disabled={stand.bezig || !s.tekst.trim()} onclick={nalopen}>Nakijken op Wikidata</button>
        <button disabled={stand.bezig || !zonder.length} onclick={ai}>AI-beschrijving voor {zonder.length}</button></p>
    </div>
  </div>
  {#if s.rijen.length}
    <p><label class="toon">Toon<select bind:value={tab.s.toon}><option value="werk">Waar iets ontbreekt</option><option value="alles">Alle pagina's</option></select></label></p>
    <table><thead><tr><th scope="col">Artikel</th><th scope="col">Nederlands label</th><th scope="col">Nederlandse beschrijving</th><th scope="col"><span class="verborgen">Acties</span></th></tr></thead><tbody>
      {#each werk as r (r.titel)}<tr>
        <td><button class="link" onclick={() => doe('open_wiki', { titel: r.titel })}>{r.titel}</button>{#if r.id}<br /><button class="link klein" onclick={() => doe('open_bron', { taal: '', rev: 0, wikidata: r.id })}>{r.id}</button>{/if}</td>
        {#if r.id}
          <td><input aria-label="Label van {r.titel}" bind:value={r.nl} class:nieuw={nieuwLabel(r)} /></td>
          <td><input aria-label="Beschrijving van {r.titel}" bind:value={r.nb} class:nieuw={nieuweTekst(r)} maxlength="250" onkeydown={(e) => { if (e.key === 'Enter' && (nieuwLabel(r) || nieuweTekst(r))) bewaar(r); }} />{#if r.beschrijving_en}<span class="zacht">en: {r.beschrijving_en}</span>{/if}{#if r.ai}<span class="zacht ai">AI-voorstel</span>{/if}</td>
          <td><button disabled={bezig === r.titel || !(nieuwLabel(r) || nieuweTekst(r))} onclick={() => bewaar(r)}>{stand.inst?.proefmodus ? 'Bewaren (proef)' : 'Bewaren'}</button> <button disabled={bezig === r.titel} onclick={() => infobox(r)}>Infobox vergelijken</button></td>
        {:else}
          <td colspan="2">Niet gekoppeld aan Wikidata.
            {#if kandidaten[r.titel]}<ul>{#each kandidaten[r.titel] as k}<li><button class="link" onclick={() => doe('open_bron', { taal: '', rev: 0, wikidata: k.id })}>{k.label || k.id}</button> {k.beschrijving} <button class="klein" disabled={bezig === r.titel} onclick={() => koppel(r, k)}>Koppelen</button></li>{:else}<li>Geen bestaand item gevonden.</li>{/each}</ul>
              <div class="iseen"><ItemKiezer label="Het nieuwe item is een" placeholder="Bijvoorbeeld mens, gemeente of film" bind:gekozen={isEen[r.titel]} /></div>
              <p class="rij"><label>Beschrijving voor een nieuw item<input bind:value={r.nb} maxlength="250" /></label><button disabled={bezig === r.titel || !isEen[r.titel]} onclick={() => maak(r)}>{zeker === r.titel ? 'Zeker, bestaat nog niet' : 'Nieuw item maken'}</button></p>{/if}</td>
          <td><button onclick={() => zoek(r)}>Item zoeken</button></td>
        {/if}
      </tr>{:else}<tr><td colspan="4">Overal staat al een Nederlands label en een beschrijving.</td></tr>{/each}
    </tbody></table>
  {/if}
</section>

<style>
  section { overflow-y: auto; flex: 1; padding: 14px 20px 24px; border-top: 1px solid var(--rand); font-size: 14px; }
  .kop { display: grid; grid-template-columns: minmax(260px, 420px) 1fr; gap: 26px; align-items: end; }
  .rij { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  p { margin-top: 9px; }
  .toon { display: inline-flex; gap: 8px; align-items: center; } .toon select { width: auto; }
  table { border-collapse: collapse; width: 100%; margin-top: 8px; }
  th, td { text-align: start; vertical-align: top; padding: 6px 12px 6px 0; border-bottom: 1px solid var(--rand); }
  td:first-child { width: 22%; } td:nth-child(2):not([colspan]) { width: 24%; }
  .iseen { max-width: 420px; margin-top: 8px; }
  .nieuw { border-color: var(--accent); background: var(--kies); }
  .ai { margin-inline-start: 8px; }
  .klein { font-size: 13px; padding: 0 8px; } button.link.klein { padding: 0; }
  ul { margin: 5px 0; padding-inline-start: 20px; }
  @media (max-width: 860px) { .kop { grid-template-columns: 1fr; gap: 8px; } }
</style>
