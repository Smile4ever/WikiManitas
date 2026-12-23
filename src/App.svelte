<script>
  import { vb } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick } from 'svelte';
  import { stand, zeg, laadInst } from './stand.svelte.js';
  import Werkbank from './Werkbank.svelte';
  import Zinnen from './Zinnen.svelte';
  import Instellingen from './Instellingen.svelte';
  import Sneltoetsen from './Sneltoetsen.svelte';
  import Start from './Start.svelte';
  import Vandalisme from './Vandalisme.svelte';
  import Links from './Links.svelte';
  import Artikel from './Artikel.svelte';
  import Beoordeling from './Beoordeling.svelte';
  import Wikidata from './Wikidata.svelte';
  import Vertaling from './Vertaling.svelte';
  import Logboek from './Logboek.svelte';
  import LossePagina from './LossePagina.svelte';
  import { cijfer } from './stand.svelte.js';
  import { tabs, actief, kies, open, sluit, schuif, heropen, laadTabs, beeld, kort } from './tabs.svelte.js';

  const tab = $derived(actief());
  $effect(() => {
    if (!tabs.klaar) return;
    const b = beeld();
    const h = setTimeout(() => invoke('tabs_bewaar', { tabs: b }).catch((e) => zeg(e, true)), 300);
    return () => clearTimeout(h);
  });
  let noodrem = $state(null);
  const kijk = async () => (noodrem = await invoke('noodrem'));
  // Elke mislukte opslag kan de noodrem zijn.
  $effect(() => { stand.tekst; kijk(); });
  async function vrij() { try { await invoke('noodrem_vrij'); zeg('Opslaan kan weer.'); } catch (e) { zeg(e, true); } await kijk(); }
  let hulp = $state(false);
  function toets(e) {
    const n = cijfer(e);
    const typt = /INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
    const ctrl = (e.ctrlKey || e.metaKey) && !e.altKey;
    const k = e.key.toLowerCase();
    if (ctrl && n) { if (tabs.lijst[n - 1]) kies(tabs.lijst[n - 1].id); }
    else if (ctrl && k === 't') e.shiftKey ? heropen() : open('start');
    // Het venster herladen heeft hier geen zin.
    else if (k === 'f5' || (ctrl && k === 'r')) { /* alleen tegenhouden */ }
    else if (ctrl && k === 'w') { if (!e.repeat) sluit(tabs.actief); }
    else if (e.ctrlKey && k === 'tab') schuif(e.shiftKey ? -1 : 1);
    else if (e.key === 'F1' || (e.key === '?' && !typt)) hulp = !hulp;
    else if (e.key === 'Escape' && typt) e.target.blur();
    else if (e.key === 'Escape' && hulp) hulp = false;
    else return;
    e.preventDefault();
  }
  // Met veel tabbladen het actieve in beeld houden.
  $effect(() => { tabs.actief; tabs.lijst.length; tick().then(() => document.querySelector('.tab[data-actief=true]')?.scrollIntoView({ inline: 'nearest', block: 'nearest' })); });
  onMount(() => {
    laadInst().catch((e) => zeg(e, true));
    laadTabs();
    const u = [
      listen('voortgang', (e) => (stand.voortgang = { ...e.payload, tekst: vb(e.payload.tekst) })),
      // Komt ook binnen als het tabblad met vandalisme niet actief is.
      listen('oordeel', (e) => { const v = tabs.lijst.find((t) => t.soort === 'vandalisme' && t.wiki === e.payload.wiki); if (v?.s.oordelen) v.s.oordelen[e.payload.rev] = e.payload; }),
    ];
    return () => u.forEach((x) => x.then((f) => f()));
  });
</script>

<svelte:window onkeydown={toets} />

<header>
  <h1 class="verborgen">WikiManitas</h1>
  <nav aria-label="Tabbladen">
    {#each tabs.lijst as t (t.id)}
      <span class="tab" data-actief={t.id === tabs.actief}>
        <button class="naam" dir="auto" aria-current={t.id === tabs.actief ? 'page' : undefined} title={t.wiki ? `${t.naam} (${t.wiki})` : t.naam} onclick={() => kies(t.id)} onauxclick={(e) => { if (e.button === 1) sluit(t.id); }}>{t.naam}</button>{#if t.wiki}<span class="wiki" aria-hidden="true">{kort(t.wiki)}</span>{/if}
        <button class="dicht" aria-label="{t.naam} sluiten" onclick={() => sluit(t.id)}>×</button>
      </span>
    {/each}
  </nav>
  <button class="plus" aria-label="Nieuw tabblad" title="Nieuw tabblad (Ctrl+T)" onclick={() => open('start')}>+</button>
  <span class="ruimte"></span>
  <button class="hulpknop" aria-expanded={hulp} onclick={() => (hulp = !hulp)}>Sneltoetsen</button>
  <button onclick={() => open('instellingen')}>Instellingen</button>
  {#if stand.inst}<span class="modus" data-live={!stand.inst.proefmodus} title={stand.inst.proefmodus ? 'Er wordt niets gepubliceerd' : 'Goedkeuren publiceert op Wikipedia'}>{stand.inst.proefmodus ? 'Proefmodus' : 'Publiceren aan'}{tab?.wiki ? `: ${tab.wiki}` : ''}</span>{/if}
</header>

<div class="status" role="status">
  {#if stand.bezig}
    {#if stand.voortgang?.totaal}<progress max={stand.voortgang.totaal} value={stand.voortgang.klaar}></progress>{/if}
    <span class="knip">{stand.voortgang?.tekst ?? 'Bezig'}{!stand.voortgang?.totaal ? '' : stand.voortgang.tekst.endsWith('%') ? '' : ` (${stand.voortgang.klaar} van ${stand.voortgang.totaal})`}</span>
    <button class="klein" onclick={() => invoke('stop')}>Stoppen</button>
  {:else if stand.tekst}<span class={stand.fout ? 'fout' : ''}>{stand.tekst}</span>{/if}
  {#if stand.opslaan}<span class="zacht">Nog {stand.opslaan} op te slaan</span>{/if}
</div>

{#if hulp}<Sneltoetsen letters={stand.inst?.letters ?? true} />{/if}
{#if noodrem}
  <div class="noodrem" role="alert">
    <span>{vb(noodrem.tekst)} Er wordt niets opgeslagen tot je het bericht gelezen hebt.</span>
    <button onclick={() => invoke('open_adres', { wat: 'overleg' }).catch((e) => zeg(e, true))}>Overlegpagina openen</button>
    <button onclick={vrij}>Gelezen, verdergaan</button>
  </div>
{/if}

{#key tabs.actief}
  {#if !tab || !stand.inst}<p></p>
  {:else if tab.soort === 'start'}<Start {tab} />
  {:else if tab.soort === 'werkbank'}<Werkbank {tab} />
  {:else if tab.soort === 'vandalisme'}<Vandalisme {tab} />
  {:else if tab.soort === 'links'}<Links {tab} />
  {:else if tab.soort === 'pagina'}<LossePagina {tab} />
  {:else if tab.soort === 'artikel'}<Artikel {tab} />
  {:else if tab.soort === 'beoordeling'}<Beoordeling {tab} />
  {:else if tab.soort === 'wikidata'}<Wikidata {tab} />
  {:else if tab.soort === 'vertaling'}<Vertaling {tab} />
  {:else if tab.soort === 'zinnen'}<Zinnen {tab} />
  {:else if tab.soort === 'logboek'}<Logboek />
  {:else}<Instellingen inst={stand.inst} {zeg} opgeslagen={laadInst} />{/if}
{/key}

<style>
  header { display: flex; gap: 8px; align-items: center; padding: 7px 12px; border-bottom: 1px solid var(--rand); font-size: 14px; }
  header > button, .modus { flex: none; }
  @media (max-width: 900px) { header .hulpknop { display: none; } }
  nav { display: flex; flex: 0 1 auto; gap: 4px; min-width: 0; overflow-x: auto; scrollbar-width: thin; }
  .tab { display: flex; flex: 0 1 auto; min-width: 84px; max-width: 200px; border: 1px solid var(--rand); border-radius: 6px; }
  .tab[data-actief='true'] { background: var(--kies); border-color: var(--accent); font-weight: 600; }
  .tab button, header > .plus { border: 0; background: none; }
  .naam { unicode-bidi: plaintext; flex: 1; min-width: 0; text-align: start; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-inline-end: 2px; }
  .wiki { align-self: center; font-size: 12px; font-weight: 650; margin-inline-start: 3px; padding: 0 5px; border-radius: 4px; background: var(--accent); color: var(--op-accent); }
  .dicht { padding: 0 9px; }
  .ruimte { flex: 1; }
  .plus { font-size: 19px; line-height: 1; flex: none; }
  .modus { font-size: 13px; padding: 2px 9px; border-radius: 5px; border: 1px solid var(--rand); }
  .modus[data-live='true'] { background: var(--let-op); }
  .noodrem { display: flex; flex-wrap: wrap; gap: 8px 12px; align-items: center; padding: 9px 16px; background: var(--weg); }
  .status { min-height: 34px; padding: 4px 16px; display: flex; gap: 10px; align-items: center; font-size: 14px; }
  .knip { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .klein { padding: 1px 9px; font-size: 13px; }
  progress { width: 160px; accent-color: var(--accent); }
</style>
