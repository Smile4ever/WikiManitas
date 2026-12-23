<script>
  import { nl, LOKAAL, vb } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { tick, untrack } from 'svelte';
  import { stand, zeg, voerUit, doe, inVeld, letter } from './stand.svelte.js';
  import { paginadiff } from './paginadiff.js';
  import Verschil from './Verschil.svelte';
  let { tab } = $props();
  // De lijst hoort bij het tabblad; de teksten laden we per wijziging.
  untrack(() => { if (!tab.s.rijen) tab.s = { rijen: [], oordelen: {}, gekozen: null, aantal: 100, zonder: false, grens: 50, live: false, volglijst: false, berichten: [] }; });
  const s = $derived(tab.s);
  const OORDEEL = { vandalisme: 'Vandalisme', goedbedoeld: 'Goedbedoeld', in_orde: 'In orde', onzeker: 'Onzeker' };
  let d = $state.raw(null);
  let mis = $state('');
  let samenvatting = $state('');
  let bezig = $state(false);
  // Een half geschreven bericht blijft staan als je verdergaat of van tabblad wisselt.
  const bericht = $derived(tab.s.berichten[0]);
  const berichtWeg = () => tab.s.berichten.shift();
  let anders = $state(null);
  const rij = $derived(s.rijen.find((r) => r.rev === s.gekozen));
  const oordeel = $derived(s.oordelen[s.gekozen]);
  const verdacht = $derived(s.rijen.filter((r) => (r.risico ?? 0) * 100 >= s.grens && !s.oordelen[r.rev]));
  const pct = (r) => (r.risico === null ? '?' : `${Math.round(r.risico * 100)}%`);
  const verschil = $derived(d ? paginadiff(d.oud, d.nieuw) : []);

  async function ophalen() {
    if (stand.bezig) return;
    const r = await haal();
    if (!r) return;
    tab.s.rijen = r.rijen; tab.s.oordelen = {}; tab.s.gekozen = r.rijen[0]?.rev ?? null;
    zeg(r.melding);
  }
  async function haal() {
    stand.bezig = true; stand.voortgang = null;
    try { return await invoke('vandaal_ophalen', { wiki: tab.wiki, aantal: s.aantal, zonderAccount: s.zonder, bekend: [], stil: false, volglijst: s.volglijst }); }
    catch (e) { zeg(e, true); } finally { stand.bezig = false; stand.voortgang = null; }
  }
  // Live volgen: elke minuut alleen wat nieuw is, zolang dit tabblad open staat.
  let ververst = false;
  $effect(() => {
    if (!tab.s.live) return;
    const h = setInterval(async () => {
      if (ververst || stand.bezig) return;
      ververst = true;
      try {
        const r = await invoke('vandaal_ophalen', { wiki: tab.wiki, aantal: s.aantal, zonderAccount: s.zonder, bekend: s.rijen.map((x) => x.rev), stil: true, volglijst: s.volglijst });
        const titels = new Set(r.rijen.map((x) => x.titel));
        // Een nieuwere wijziging vervangt de oude van dezelfde pagina, behalve als je die net bekijkt.
        const over = s.rijen.filter((x) => x.rev === s.gekozen || !titels.has(x.titel));
        tab.s.rijen = [...r.rijen, ...over].sort((a, b) => (b.risico ?? -1) - (a.risico ?? -1)).slice(0, 500);
        tab.s.gekozen ??= tab.s.rijen[0]?.rev ?? null;
        for (const k of Object.keys(tab.s.oordelen)) if (!tab.s.rijen.some((x) => x.rev === Number(k))) delete tab.s.oordelen[k];
      } catch (e) { zeg(e, true); }
      ververst = false;
    }, window.__liveMs ?? 60000);
    return () => clearInterval(h);
  });
  async function toonAnders() { anders = anders ? null : ((await doe('vandaal_bijdragen', { wiki: tab.wiki, gebruiker: rij.gebruiker })) ?? null); }
  const vraagAi = (rs) => voerUit('vandaal_ai', { wiki: tab.wiki, rijen: rs.map(({ titel, rev, samenvatting }) => ({ titel, rev, samenvatting })) });

  $effect(() => {
    const r = rij;
    d = null; mis = ''; anders = null;
    if (!r) return;
    let oud = false;
    samenvatting = tab.wiki ? '' : nl(`Wijziging door [[Speciaal:Bijdragen/${r.gebruiker}|${r.gebruiker}]] teruggedraaid`);
    // Een andere wiki heeft haar eigen standaardtekst, in haar eigen taal.
    if (tab.wiki) invoke('vandaal_samenvatting', { wiki: tab.wiki, rev: r.rev, gebruiker: r.gebruiker }).then((x) => { if (!oud && !samenvatting) samenvatting = x; }, () => {});
    invoke('vandaal_bekijken', { wiki: tab.wiki, titel: r.titel, rev: r.rev }).then((x) => { if (!oud) d = x; }, (e) => { if (!oud) mis = String(e); });
    return () => { oud = true; };
  });
  function volgende(rev) {
    const n = s.rijen.findIndex((r) => r.rev === rev);
    const v = s.rijen[n + 1] ?? s.rijen[n - 1];
    if (s.gekozen === rev) tab.s.gekozen = v?.rev ?? null;
    tab.s.rijen = s.rijen.filter((r) => r.rev !== rev);
    delete tab.s.oordelen[rev];
    tick().then(() => document.querySelector('.rij[aria-current=true]')?.focus());
  }
  async function inOrde() {
    if (!rij || bezig) return;
    const r = rij;
    if (!mis) await doe('vandaal_gezien', { wiki: tab.wiki, titel: r.titel, rev: r.rev, gebruiker: r.gebruiker });
    volgende(r.rev);
  }
  async function terug() {
    if (!d || !rij || bezig || !samenvatting.trim()) return;
    const [r, o] = [rij, oordeel];
    bezig = true;
    const m = await doe('vandaal_terugdraaien', { wiki: tab.wiki, titel: r.titel, rev: r.rev, samenvatting });
    bezig = false;
    if (!m) return;
    volgende(r.rev);
    zeg(m);
    if (o?.oordeel !== 'vandalisme') tab.s.berichten.push({ gebruiker: r.gebruiker, titel: r.titel, kop: tab.wiki ? nl(`Your edit to ${r.titel}`) : nl(`Je wijziging in ${r.titel}`), open: false,
      tekst: o?.bericht || (tab.wiki ? '' : nl(`Hallo, bedankt voor je bijdrage aan [[${r.titel}]]. Ik heb ze teruggedraaid omdat `)) });
  }
  async function stuur() {
    bezig = true;
    const m = await doe('vandaal_bericht', { wiki: tab.wiki, gebruiker: bericht.gebruiker, kop: bericht.kop, tekst: bericht.tekst });
    bezig = false;
    if (m) { berichtWeg(); zeg(m); }
  }
  function toets(e) {
    if (inVeld(e)) return;
    const k = e.key.toLowerCase();
    const stap = { arrowdown: 1, arrowup: -1 }[k] ?? (letter(e, 'jk') ? (k === 'j' ? 1 : -1) : 0);
    if (stap) {
      const v = s.rijen[Math.min(s.rijen.length - 1, Math.max(0, s.rijen.findIndex((r) => r.rev === s.gekozen) + stap))];
      if (v) { tab.s.gekozen = v.rev; tick().then(() => document.querySelector('.rij[aria-current=true]')?.focus()); }
    } else if (letter(e, 't')) terug();
    else if (letter(e, 'o')) inOrde();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={toets} />

<div class="balk">
  <button class="hoofd" disabled={stand.bezig} onclick={ophalen}>Wijzigingen ophalen</button>
  <select class="bron" aria-label="Bron" bind:value={tab.s.volglijst}><option value={false}>Alle artikelen</option><option value={true}>Mijn volglijst</option></select>
  <label class="klein">Aantal<input type="number" min="1" max="500" bind:value={tab.s.aantal} /></label>
  <label class="vink"><input type="checkbox" bind:checked={tab.s.zonder} /> Alleen zonder account</label>
  <label class="vink"><input type="checkbox" bind:checked={tab.s.live} /> Live volgen</label>
  <span class="ruimte"></span>
  <label class="klein">AI vanaf risico (%)<input type="number" min="0" max="100" bind:value={tab.s.grens} /></label>
  <button disabled={stand.bezig || !verdacht.length} onclick={() => vraagAi(verdacht)}>Laat AI {verdacht.length} bekijken</button>
</div>

{#if bericht}
  <div class="bericht">
    {#if bericht.open}
      <label>Onderwerp<input bind:value={bericht.kop} /></label>
      <label>Bericht aan {bericht.gebruiker}<textarea rows="4" bind:value={bericht.tekst}></textarea></label>
      <p><button class="hoofd" disabled={bezig || !bericht.tekst.trim()} onclick={stuur}>Plaatsen op overlegpagina</button> <button onclick={() => berichtWeg()}>Niet sturen</button></p>
    {:else}
      <span>Uitleg geven aan {bericht.gebruiker}?</span> <button onclick={() => (bericht.open = true)}>Bericht schrijven</button> <button onclick={() => berichtWeg()}>Nee</button>
    {/if}
  </div>
{/if}

<main>
  <nav aria-label="Recente wijzigingen">
    <ul>{#each s.rijen as r (r.rev)}
      <li><button class="rij" aria-current={r.rev === s.gekozen} onclick={() => (tab.s.gekozen = r.rev)}>
        <span class="risico" data-hoog={(r.risico ?? 0) >= 0.9}>{pct(r)}</span>
        <span class="wat"><strong>{r.titel}</strong><span class="zacht">{r.gebruiker}</span>{#if s.oordelen[r.rev]}<span>AI: {OORDEEL[s.oordelen[r.rev].oordeel]}</span>{/if}</span>
      </button></li>
    {/each}</ul>
  </nav>
  {#if rij}
    <section aria-label={rij.titel}>
      <div class="inhoud">
        <h2>{rij.titel}</h2>
        <p class="zacht">{rij.gebruiker}{rij.zonder_account ? ', zonder account' : rij.bewerkingen !== null ? `, bewerkingen: ${rij.bewerkingen.toLocaleString(LOKAAL)}` : ''}, {new Date(rij.tijd).toLocaleTimeString(LOKAAL, { hour: '2-digit', minute: '2-digit' })}. Risico {pct(rij)}.
          <button class="link" onclick={() => doe('open_wiki', { wiki: tab.wiki, titel: rij.titel })}>Geschiedenis</button>
          <button class="link" onclick={() => doe('open_wiki', { wiki: tab.wiki, titel: rij.titel, diff: rij.rev })}>Op Wikipedia</button>
          <button class="link" aria-expanded={!!anders} onclick={toonAnders}>Andere wijzigingen van {rij.gebruiker}</button></p>
        {#if anders}<ul class="blok anders">{#each anders.filter((a) => a.rev !== rij.rev) as a}<li><button class="link" onclick={() => doe('open_wiki', { wiki: tab.wiki, titel: a.titel, diff: a.rev })}>{a.titel}</button> <span class="zacht">{a.verschil > 0 ? '+' : ''}{a.verschil} tekens{a.teruggedraaid ? ', teruggedraaid' : ''}{a.samenvatting ? `. ${a.samenvatting}` : ''}</span></li>{:else}<li>Geen andere wijzigingen in artikelen.</li>{/each}</ul>{/if}
        <p>Samenvatting: {rij.samenvatting || 'geen'}</p>
        {#if oordeel}<p class="blok ai"><strong>{OORDEEL[oordeel.oordeel]} volgens de AI.</strong> {oordeel.uitleg}</p>{/if}
        {#if mis}<p class="blok letop">{vb(mis)}</p>
        {:else if d}
          {#if d.aantal > 1}<p class="blok letop">Dit zijn {d.aantal} opeenvolgende wijzigingen van {d.gebruiker}. Terugdraaien geldt voor allemaal.</p>{/if}
          {#if d.eerder}<p class="blok letop">Je draaide deze pagina de voorbije 24 uur al {d.eerder} keer terug. Overleg eerst, om een bewerkingsoorlog te vermijden.</p>{/if}
          <Verschil rijen={verschil} koppen={['Vroeger', 'Na de wijziging']} />
          <label class="sam">Samenvatting bij terugdraaien<input bind:value={samenvatting} maxlength="480" /></label>
        {:else}<p class="zacht">Verschil laden</p>{/if}
      </div>
      <footer>
        <button class="hoofd" disabled={!d || bezig || !samenvatting.trim()} onclick={terug}>{stand.inst?.proefmodus ? 'Terugdraaien (proef)' : 'Terugdraaien'}</button>
        <button disabled={bezig} onclick={inOrde}>{mis ? 'Uit de lijst' : 'In orde'}</button>
        <button disabled={stand.bezig || !d || !!oordeel} onclick={() => vraagAi([rij])}>AI-oordeel</button>
        <span class="zacht">F1 toont sneltoetsen</span>
      </footer>
    </section>
  {:else}
    <section class="leeg"><h2>{s.rijen.length ? 'Kies een wijziging' : 'Geen wijzigingen in de lijst'}</h2>
      <p class="zacht">De score komt van Wikimedia en schat hoe waarschijnlijk een wijziging teruggedraaid wordt. Ze zit er vaak naast: kijk altijd zelf.</p></section>
  {/if}
</main>

<style>
  .ruimte { flex: 1; }
  .bron { width: auto; }
  .klein { display: flex; gap: 8px; align-items: center; }
  .klein input { width: 76px; }
  .bericht { padding: 10px 16px; border-top: 1px solid var(--rand); background: var(--kies); font-size: 14px; }
  .bericht label { display: block; margin-bottom: 6px; max-width: 760px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(210px, 290px) 1fr; border-top: 1px solid var(--rand); }
  nav { overflow-y: auto; border-inline-end: 1px solid var(--rand); padding: 6px; }
  ul { list-style: none; margin: 0; padding: 0; }
  .rij { width: 100%; display: flex; gap: 10px; text-align: start; border-color: transparent; background: none; padding: 6px 8px; font-size: 14px; }
  .rij[aria-current='true'] { background: var(--kies); border-color: var(--accent); }
  .wat { min-width: 0; } .wat > * { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; } .wat strong { font-size: 14px; }
  .risico { width: 40px; flex: none; text-align: end; font-variant-numeric: tabular-nums; }
  .risico[data-hoog='true'] { color: var(--fout); font-weight: 650; }
  section { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .inhoud { flex: 1; overflow-y: auto; padding: 14px 20px 22px; }
  .inhoud p { margin-top: 6px; font-size: 14px; }
  .inhoud .blok { margin-top: 10px; }
  .anders { font-size: 14px; } .anders li + li { margin-top: 3px; }
  .ai { background: var(--kies); }
  h2 { font-size: 21px; line-height: 1.25; }
  .sam { display: block; margin-top: 16px; font-weight: 600; font-size: 14px; } .sam input { font-weight: 400; margin-top: 4px; }
  footer { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 10px 20px; border-top: 1px solid var(--rand); font-size: 14px; }
  .leeg { padding: 30px 26px; } .leeg p { max-width: 520px; margin-top: 8px; }
</style>
