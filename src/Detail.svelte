<script>
  import { LOKAAL, nl } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, tick, untrack } from 'svelte';
  import { diff } from './diff.js';
  let { item, proef, klaar, zeg, herlaad } = $props();

  const oudConcept = untrack(() => { try { return item.concept ? JSON.parse(item.concept) : null; } catch { return null; } });
  let tekst = $state(untrack(() => oudConcept?.tekst ?? item.nieuw));
  let samenvatting = $state(untrack(() => oudConcept?.samenvatting ?? item.samenvatting));
  let reden = $state('');
  let zeker = $state(false);
  let bewerken = $state(false);
  let bezig = $state(false);
  let controles = $state([]);
  let veld = $state();
  const open = $derived(['voorstel', 'twijfel', 'proef', 'conflict'].includes(item.status));
  const d = $derived(diff(item.zin, tekst));
  const kan = $derived(open && !bezig && tekst.trim() && tekst.trim() !== item.zin && samenvatting.trim() && !(proef && item.status === 'proef'));
  const datum = $derived(item.toegevoegd ? new Date(item.toegevoegd).toLocaleDateString(LOKAAL, { month: 'long', year: 'numeric' }) : null);

  $effect(() => {
    const t = tekst;
    if (!open || !t.trim()) { controles = []; return; }
    let oud = false;
    const h = setTimeout(() => invoke('controleer', { id: item.id, tekst: t }).then((r) => { if (!oud) controles = r; }), 150);
    return () => { oud = true; clearTimeout(h); };
  });

  // Onafgewerkt werk blijft bewaard, ook als je van zin wisselt of de app sluit.
  let laatst = untrack(() => item.concept);
  let weg = false;
  const concept = () => (tekst !== item.nieuw || samenvatting !== item.samenvatting ? JSON.stringify({ tekst, samenvatting }) : '');
  function bewaar(c) {
    if (!open || weg || c === laatst) return;
    laatst = c; item.concept = c;
    invoke('zin_concept', { id: item.id, concept: c }).catch((e) => zeg(e, true));
  }
  $effect(() => { const c = concept(); const h = setTimeout(() => bewaar(c), 400); return () => clearTimeout(h); });
  onDestroy(() => bewaar(concept()));

  async function doe(f) {
    if (bezig) return;
    bezig = true;
    try { await f(); } catch (e) { zeg(e, true); }
    bezig = false;
  }
  const goedkeuren = () => kan && doe(async () => {
    const r = await invoke('goedkeur', { id: item.id, tekst, samenvatting });
    weg = true;
    if (r.status === 'conflict') { await klaar(`${r.titel}: ${r.melding} Het voorstel staat bij Conflict.`); return; }
    await klaar(r.status === 'proef' ? `${r.titel}: goedgekeurd in proefmodus, niet gepubliceerd.` : `${r.titel}: gepubliceerd.`);
  });
  const afkeuren = () => doe(async () => { await invoke('keur_af', { id: item.id, reden }); weg = true; await klaar(`${item.titel}: afgekeurd.`); });
  const terug = () => doe(async () => { await invoke('zet_terug', { id: item.id }); await klaar(`${item.titel}: teruggezet.`); });
  const terugdraaien = () => doe(async () => { const r = await invoke('zin_terugdraaien', { id: item.id }); await klaar(r); });
  async function bewerk() {
    if (!open) return;
    if (!tekst) tekst = item.zin;
    if (!samenvatting) samenvatting = nl('Verouderde informatie bijgewerkt');
    bewerken = !bewerken;
    if (bewerken) { await tick(); veld?.focus(); }
  }
  const link = (wat) => invoke('open_link', { id: item.id, wat }).catch((e) => zeg(e, true));
  export function toets(k) {
    if (k === 'g') goedkeuren();
    else if (k === 'a' && !['gepubliceerd', 'afgekeurd', 'teruggedraaid'].includes(item.status)) afkeuren();
    else if (k === 'b') bewerk();
  }
</script>

<section aria-label={item.titel}>
  <div class="inhoud">
    <h2>{item.titel}</h2>
    <p class="zacht">
      {item.categorie}{datum ? `, zin toegevoegd rond ${datum}` : ''}.
      <button class="link" onclick={() => link('artikel')}>Artikel</button>
      <button class="link" onclick={() => link('geschiedenis')}>Geschiedenis</button>
      {#if item.revisie}<button class="link" onclick={() => link('wijziging')}>Wijziging bekijken</button>{/if}
    </p>
    {#if oudConcept && open}<p class="blok letop">Je eerdere aanpassingen zijn teruggezet. <button class="link" onclick={() => { tekst = item.nieuw; samenvatting = item.samenvatting; }}>Weggooien</button></p>{/if}
    {#if item.afkeurreden}<p class="blok letop">Afgekeurd: {item.afkeurreden}</p>{/if}
    {#if item.melding}<p class="blok letop">{item.melding}</p>{/if}

    <h3>Nu in het artikel</h3>
    <p class="blok wiki">{#if tekst}{#each d.oud as s}{#if s.w}<del>{s.t}</del>{:else}{s.t}{/if}{/each}{:else}{item.zin}{/if}</p>

    {#if tekst || bewerken}
      <h3>Voorstel</h3>
      {#if bewerken}
        <textarea bind:this={veld} bind:value={tekst} rows="6" aria-label="Nieuwe zin in wikitekst" spellcheck="true" lang="nl"></textarea>
      {:else}
        <p class="blok wiki">{#each d.nieuw as s}{#if s.w}<ins>{s.t}</ins>{:else}{s.t}{/if}{/each}</p>
      {/if}
      {#if controles.length}<ul class="blok letop">{#each controles as c}<li>{c}</li>{/each}</ul>{/if}
    {/if}

    {#if item.reden}<h3>Uitleg van de AI{item.herkomst ? ` (${item.herkomst})` : ''}</h3><p>{item.reden}</p>{/if}

    {#if item.bron_url}
      <h3>Bron</h3>
      <p><button class="link" onclick={() => link('bron')}>{item.bron_titel || item.bron_url}</button> <span class="zacht url">{item.bron_url}</span></p>
      {#if item.bron_citaat}<blockquote>{item.bron_citaat}</blockquote>{/if}
      {#if item.bron_fout}<p class="blok letop">Citaat niet bevestigd: {item.bron_fout}. Er is geen voetnoot toegevoegd.</p>
      {:else if item.soort === 'actualiseren'}<p class="zacht">Het citaat staat letterlijk op deze pagina.</p>{/if}
    {/if}

    {#if open && (tekst || bewerken)}
      <label class="sam"><h3>Bewerkingssamenvatting</h3><input bind:value={samenvatting} maxlength="400" /></label>
      <label class="sam"><h3>Reden bij afkeuren (optioneel)</h3><input bind:value={reden} maxlength="300" onkeydown={(e) => { if (e.key === 'Enter' && reden.trim()) afkeuren(); }} /></label>
    {/if}
  </div>

  <footer>
    {#if open}
      <button class="hoofd" disabled={!kan} onclick={goedkeuren}>{proef ? 'Goedkeuren (proef)' : 'Goedkeuren en publiceren'}</button>
      <button onclick={bewerk} aria-pressed={bewerken}>{bewerken ? 'Voorbeeld tonen' : 'Bewerken'}</button>
    {/if}
    {#if item.status === 'gepubliceerd' && item.revisie}
      <button disabled={bezig} onclick={() => (zeker ? terugdraaien() : (zeker = true))}>{zeker ? 'Definitief terugdraaien op Wikipedia' : 'Terugdraaien'}</button>
      {#if zeker}<button onclick={() => (zeker = false)}>Annuleren</button>{/if}
    {/if}
    {#if !['gepubliceerd', 'afgekeurd', 'teruggedraaid'].includes(item.status)}<button disabled={bezig} onclick={afkeuren}>Afkeuren</button>{/if}
    {#if ['afgekeurd', 'proef', 'conflict', 'tijdloos'].includes(item.status)}<button disabled={bezig} onclick={terug}>Terug in de wachtrij</button>{/if}
    {#if open}<span class="zacht">F1 toont sneltoetsen</span>{/if}
  </footer>
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .inhoud { flex: 1; overflow-y: auto; padding: 18px 26px 26px; }
  .inhoud > * { max-width: 820px; }
  h2 { font-size: 22px; line-height: 1.25; }
  h3 { font-size: 14px; margin: 20px 0 5px; }
  .blok { background: var(--vlak); border: 1px solid var(--rand); border-radius: 7px; padding: 10px 13px; }
  .wiki, textarea { font: 14px/1.6 ui-monospace, Consolas, monospace; overflow-wrap: anywhere; white-space: pre-wrap; }
  textarea { padding: 10px 13px; resize: vertical; }
  del { background: var(--weg); }
  ins { background: var(--bij); }
  .letop { background: var(--let-op); margin: 8px 0 0; font-size: 14px; }
  ul.letop { padding-inline-start: 30px; }
  blockquote { margin: 6px 0; padding-inline-start: 14px; border-inline-start: 2px solid var(--rand); }
  .url { font-size: 13px; overflow-wrap: anywhere; }
  .sam { display: block; }
  footer { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 11px 26px; border-top: 1px solid var(--rand); background: var(--vlak); }
  footer span { font-size: 13px; margin-inline-start: 8px; }
</style>
