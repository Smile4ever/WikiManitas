<script>
  import { nl, vb } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, tick, untrack } from 'svelte';
  import { stand, zeg, doe } from './stand.svelte.js';
  import { paginadiff } from './paginadiff.js';
  import Dplinks from './Dplinks.svelte';
  import Verschil from './Verschil.svelte';
  import Hulpbalk from './Hulpbalk.svelte';
  let { p, goedkeuren, wijzig, terugdraaien, los = false, opnieuwOpenen } = $props();
  const oudConcept = untrack(() => { try { return p.concepttekst ? JSON.parse(p.concepttekst) : null; } catch { return null; } });
  let reden = $state('');
  let zeker = $state(false);
  let eerder = $state([]);
  if (untrack(() => los)) invoke('samenvattingen', { wiki: p.wiki }).then((r) => (eerder = r), () => {});

  const beginKeuze = untrack(() => p.dp.map((l) => l.gekozen ?? ''));
  let klein = $state(untrack(() => oudConcept?.klein ?? p.klein));
  let keuze = $state(untrack(() => (oudConcept?.keuze?.length === p.dp.length ? oudConcept.keuze : [...beginKeuze])));
  /** Zet de gekozen doelen in de berekende tekst; elke link is aangeduid met zijn volgnummer. */
  function metKeuzes(ks) {
    const w = [];
    p.dp.forEach((l, i) => {
      if (!ks[i]) return;
      let pos = -1;
      for (let n = 0; n <= l.nr; n++) { pos = p.nieuw.indexOf(l.raw, pos + 1); if (pos < 0) return; }
      const label = l.label;
      w.push([pos, l.raw.length, ks[i] === '-' ? label : ks[i] === label ? `[[${label}]]` : `[[${ks[i]}|${label}]]`]);
    });
    return w.sort((a, b) => b[0] - a[0]).reduce((t, [b, n, s]) => t.slice(0, b) + s + t.slice(b + n), p.nieuw);
  }
  function samenvattingMet(ks) {
    const d = [...new Set(p.dp.map((l, i) => (!ks[i] ? null : ks[i] === '-' ? nl(p.wiki ? `unlinked ${l.doel}` : `link ${l.doel} weg`) : `[[${l.doel}]] → [[${ks[i]}]]`)).filter(Boolean))];
    const merk = p.wiki ? nl('(AI-assisted, reviewed by a human)') : nl('(AI-voorstel, nagekeken door mens)');
    const ai = p.samenvatting.includes(merk) || p.dp.some((l, i) => l.gekozen && l.gekozen === ks[i]);
    const s = [p.samenvatting.replace(merk, '').trim(), d.length ? nl(p.wiki ? `disambiguated: ${d.join(', ')}` : `doorverwijslinks: ${d.join(', ')}`) : ''].filter(Boolean).join('; ').slice(0, 450);
    return ai && s ? `${s} ${merk}` : s;
  }
  let berekend = $state(untrack(() => metKeuzes(keuze)));
  let eigenSam = untrack(() => samenvattingMet(keuze));
  let tekst = $state(untrack(() => oudConcept?.tekst ?? berekend));
  let samenvatting = $state(untrack(() => oudConcept?.samenvatting ?? eigenSam));
  const handmatig = $derived(tekst !== berekend);
  $effect(() => {
    const ks = $state.snapshot(keuze);
    untrack(() => {
      const t = metKeuzes(ks);
      if (t === berekend || tekst !== berekend) return;
      berekend = t; tekst = t;
      // Een zelf getypte samenvatting blijft staan.
      const s = samenvattingMet(ks);
      if (samenvatting === eigenSam) samenvatting = s;
      eigenSam = s;
    });
  });
  let weergave = $state(untrack(() => (los && p.status === 'klaar' ? 'bewerken' : 'verschil')));
  let rijen = $state.raw([]);
  let extra = $state([]);
  let html = $state('');
  let veld = $state();
  const open = $derived(p.status === 'klaar' || p.status === 'proef');
  const proef = $derived(stand.inst?.proefmodus);
  const kan = $derived(open && tekst.trim() && tekst !== p.oud && samenvatting.trim() && !(proef && p.status === 'proef'));
  const heeftTekst = $derived(!!(p.oud || p.nieuw || (los && tekst)));

  $effect(() => {
    const t = tekst;
    let oud = false;
    const h = setTimeout(() => {
      rijen = heeftTekst ? paginadiff(p.oud, t) : [];
      if (t !== p.nieuw) invoke('pagina_meldingen', { id: p.id, tekst: t }).then((r) => { if (!oud) extra = r; });
      else extra = [];
    }, untrack(() => rijen.length) ? 250 : 0);
    return () => { oud = true; clearTimeout(h); };
  });
  async function kies(w) {
    weergave = weergave === w ? 'verschil' : w;
    if (weergave === 'bewerken') { await tick(); veld?.focus(); }
    if (weergave === 'voorbeeld') {
      html = '';
      const r = await doe('voorbeeld', { id: p.id, tekst });
      if (r === undefined) { weergave = 'verschil'; return; }
      html = `<style>body{font:15px/1.6 sans-serif;color:#202122;background:#fff;margin:16px;overflow-wrap:anywhere}a{color:#36c;text-decoration:none;pointer-events:none}a.new{color:#d73333}table{border-collapse:collapse;font-size:14px}.wikitable td,.wikitable th{border:1px solid #a2a9b1;padding:4px 8px}.infobox,.tright,figure{float:right;clear:right;margin:0 0 12px 16px;max-width:300px}img{max-width:100%;height:auto}.reference{font-size:.75em}</style>${r.replace(/(src(?:set)?=")\/\//g, '$1https://')}`;
    }
  }
  // Onafgewerkt werk blijft bewaard, ook als je van pagina wisselt of de app sluit.
  let laatst = untrack(() => p.concepttekst);
  let weg = false;
  function concept() {
    const anders = tekst !== berekend || samenvatting !== eigenSam || klein !== p.klein || keuze.some((k, i) => k !== beginKeuze[i]);
    return anders ? JSON.stringify({ tekst: tekst === berekend ? undefined : tekst, samenvatting: samenvatting === eigenSam ? undefined : samenvatting, klein, keuze }) : '';
  }
  function bewaar(c) {
    if (!open || weg || c === laatst) return;
    laatst = c;
    invoke('pagina_concept', { id: p.id, concept: c }).catch((e) => zeg(e, true));
  }
  $effect(() => { const c = concept(); const h = setTimeout(() => bewaar(c), 400); return () => clearTimeout(h); });
  onDestroy(() => bewaar(concept()));
  const ok = () => { if (kan) { weg = true; goedkeuren(p, tekst, samenvatting, klein, berekend); } };
  const afkeuren = () => { weg = true; wijzig(p, 'afgekeurd', reden); };
  const opnieuw = () => { weg = true; wijzig(p, 'wacht'); };
  function begin() { keuze = [...beginKeuze]; klein = p.klein; berekend = metKeuzes(beginKeuze); tekst = berekend; eigenSam = samenvattingMet(beginKeuze); samenvatting = eigenSam; }
  const link = (wat) => doe('open_pagina', { id: p.id, wat });
  let balk = $state();
  /** Voert een werkpunt uit in de editor. */
  export async function punt(x, wat) {
    if (weergave !== 'bewerken') { weergave = 'bewerken'; await tick(); }
    await balk?.punt(x, wat);
  }
  export function toets(k) {
    if (k === 'g') ok();
    else if (k === 'a' && open && !los) afkeuren();
    else if (k === 'b' && open) kies('bewerken');
    else if (k === 'd' && los && open && tekst !== p.oud) weergave = 'verschil';
    else if (k === 'v' && heeftTekst) kies('voorbeeld');
  }
</script>

{#snippet afronden()}
  <label class="sam">Bewerkingssamenvatting<input bind:value={samenvatting} maxlength="500" list={eerder.length ? 'eerder' : undefined} /></label>
  {#if eerder.length}<datalist id="eerder">{#each eerder as e}<option value={e}></option>{/each}</datalist>{/if}
  <label class="vink"><input type="checkbox" bind:checked={klein} /> Kleine wijziging</label>
{/snippet}

<section aria-label={p.titel}>
  <div class="inhoud" class:vol={los && weergave === 'bewerken'}>
    <h2>{p.titel}</h2>
    <p class="zacht">
      {p.acties.join('; ')}{p.acties.length ? '.' : ''}
      <button class="link" onclick={() => link('pagina')}>Pagina</button>
      <button class="link" onclick={() => link('geschiedenis')}>Geschiedenis</button>
      {#if p.nieuwe_revisie}<button class="link" onclick={() => link('wijziging')}>Wijziging bekijken</button>{/if}
    </p>
    {#if p.notitie}<p class="blok probleem"><strong>Probleem:</strong> {p.notitie}</p>{/if}
    {#if oudConcept && open}<p class="blok">Je eerdere aanpassingen zijn teruggezet. <button class="link" onclick={begin}>Weggooien</button></p>{/if}
    {#if p.afkeurreden}<p class="blok">Afgekeurd: {p.afkeurreden}</p>{/if}
    {#if p.reden}<p class="blok">{vb(p.reden)}</p>{/if}
    {#if p.meldingen.length || extra.length}<ul class="blok letop">{#each [...new Set([...p.meldingen, ...extra])] as m}<li>{vb(m)}</li>{/each}</ul>{/if}

    {#if p.dp.length && open}
      <Dplinks links={p.dp} bind:keuze vast={handmatig} />
      {#if handmatig}<p class="zacht">Je hebt de tekst zelf bewerkt. <button class="link" onclick={() => (tekst = berekend)}>Terug naar de berekende tekst</button></p>{/if}
    {/if}

    {#if weergave === 'bewerken'}
      <Hulpbalk bind:this={balk} {veld} bind:tekst bind:samenvatting titel={p.titel} hulp={los} />
      <textarea class="mono" rows={los ? 24 : 18} bind:this={veld} bind:value={tekst} aria-label="Nieuwe tekst van de pagina" lang={p.wiki ? undefined : 'nl'} dir={p.wiki ? 'auto' : undefined} spellcheck="true"></textarea>
    {:else if weergave === 'voorbeeld'}
      {#if html}<iframe title="Voorbeeld van {p.titel}" sandbox="" srcdoc={html}></iframe>{:else}<p class="zacht">Voorbeeld ophalen</p>{/if}
    {/if}
    {#if weergave !== 'voorbeeld' && heeftTekst && !(los && weergave === 'bewerken')}
      <Verschil {rijen} />
    {/if}
    {#if open}
      {#if !los}{@render afronden()}{/if}
      {#if !los}<label class="sam">Reden bij afkeuren (optioneel)<input bind:value={reden} maxlength="300" onkeydown={(e) => { if (e.key === 'Enter' && reden.trim()) afkeuren(); }} /></label>{/if}
    {/if}
  </div>
  {#if los && open}<div class="los">{@render afronden()}</div>{/if}
  <footer>
    {#if open}
      <button class="hoofd" disabled={!kan} onclick={ok}>{los ? (proef ? 'Opslaan (proef)' : 'Publiceren') : proef ? 'Goedkeuren (proef)' : 'Goedkeuren en publiceren'}</button>
      <button aria-pressed={weergave === 'bewerken'} onclick={() => { if (!los || weergave !== 'bewerken') kies('bewerken'); }}>Bewerken</button>
      {#if los}<button aria-pressed={weergave === 'verschil'} disabled={tekst === p.oud} onclick={() => (weergave = 'verschil')}>Verschil</button>{/if}
      {#if !los}<button onclick={afkeuren}>Afkeuren</button>{:else if tekst !== p.oud || p.nieuw !== p.oud}<button onclick={() => { if (!zeker) { zeker = true; return; } weg = true; opnieuwOpenen(); }}>{zeker ? 'Zeker, mijn wijzigingen weggooien' : 'Opnieuw beginnen'}</button>{#if zeker}<button onclick={() => (zeker = false)}>Behouden</button>{/if}{/if}
    {/if}
    {#if heeftTekst}<button aria-pressed={weergave === 'voorbeeld'} onclick={() => kies('voorbeeld')}>Voorbeeld</button>{/if}
    {#if los && !open}<button onclick={opnieuwOpenen}>Nieuwste versie bewerken</button>{/if}
    {#if !los && !['wacht', 'gepubliceerd', 'opslaan', 'teruggedraaid'].includes(p.status)}<button onclick={opnieuw}>{p.is_lijst ? 'Voorstel weggooien' : 'Opnieuw berekenen'}</button>{/if}
    {#if p.status === 'gepubliceerd' && p.nieuwe_revisie}
      <button onclick={() => (zeker ? terugdraaien(p) : (zeker = true))}>{zeker ? 'Definitief terugdraaien op Wikipedia' : 'Terugdraaien'}</button>
      {#if zeker}<button onclick={() => (zeker = false)}>Annuleren</button>{/if}
    {/if}
    {#if open}<span class="zacht">F1 toont sneltoetsen</span>{/if}
  </footer>
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .inhoud { flex: 1; overflow-y: auto; padding: 14px 20px 22px; }
  .vol { display: flex; flex-direction: column; }
  .vol textarea { flex: 1; min-height: 220px; resize: none; }
  .los { display: flex; flex-wrap: wrap; gap: 6px 18px; align-items: end; padding: 8px 20px 10px; border-top: 1px solid var(--rand); }
  .los .sam { flex: 1 1 340px; margin: 0; }
  .los .vink { padding-bottom: 7px; font-size: 14px; }
  h2 { font-size: 21px; line-height: 1.25; }
  .probleem { background: var(--kies); }
  .blok { margin: 10px 0 0; font-size: 14px; }
  ul.blok { padding-inline-start: 30px; }
  textarea { margin-top: 12px; padding: 10px 13px; resize: vertical; }
  iframe { width: 100%; height: 60vh; border: 1px solid var(--rand); border-radius: 7px; background: #fff; margin-top: 12px; }
  .sam { display: block; margin: 16px 0 8px; font-weight: 600; font-size: 14px; }
  .sam input { font-weight: 400; margin-top: 4px; }
  footer { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 10px 20px; border-top: 1px solid var(--rand); background: var(--vlak); }
  footer span { font-size: 13px; margin-inline-start: 6px; }
  button[aria-pressed='true'] { border-color: var(--accent); font-weight: 600; }
</style>
