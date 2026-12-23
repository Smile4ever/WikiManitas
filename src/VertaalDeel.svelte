<script>
  import { vb } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, untrack } from 'svelte';
  import { stand, zeg } from './stand.svelte.js';
  let { d = $bindable(), ai } = $props();
  let controle = $state([]);
  let open = $state(untrack(() => !d.nagekeken));
  let zeker = $state(false);
  let bewaard = untrack(() => JSON.stringify([d.tekst, d.nagekeken]));
  function bewaar() {
    const nu = JSON.stringify([d.tekst, d.nagekeken]);
    if (nu === bewaard) return;
    bewaard = nu;
    invoke('vertaal_bewaar', { deel: d.id, tekst: d.tekst, nagekeken: d.nagekeken }).catch((e) => zeg(e, true));
  }
  $effect(() => { d.tekst; d.nagekeken; const h = setTimeout(bewaar, 400); return () => clearTimeout(h); });
  onDestroy(bewaar);
  $effect(() => {
    const t = d.tekst;
    if (!t.trim() || !open) { controle = []; return; }
    let oud = false;
    const h = setTimeout(() => invoke('vertaal_controle', { bron: d.bron, tekst: t }).then((r) => { if (!oud) controle = r; }), 350);
    return () => { oud = true; clearTimeout(h); };
  });
  function leeg() {
    if (!zeker) { zeker = true; return; }
    zeker = false; d.tekst = ''; d.nagekeken = false; d.meldingen = []; d.ai = false;
  }
  const rijen = $derived(Math.min(26, Math.max(6, Math.round(d.bron.length / 60))));
</script>

<article>
  <header>
    <button class="kopknop" aria-expanded={open} onclick={() => (open = !open)}><span aria-hidden="true">{open ? '▾' : '▸'}</span> {d.kop}</button>
    {#if d.ai}<span class="zacht">AI-ontwerp</span>{/if}
    <span class="ruimte"></span>
    <label class="vink"><input type="checkbox" bind:checked={d.nagekeken} disabled={!d.tekst.trim()} onchange={() => { if (d.nagekeken) open = false; }} /> Nagekeken met de bron</label>
  </header>
  {#if open}
    <div class="twee">
      <div><span class="zacht">Bron, met Nederlandse links</span><textarea class="mono" readonly rows={rijen} aria-label="Bron van {d.kop}" value={d.bron}></textarea></div>
      <div><span class="zacht">Vertaling</span><textarea class="mono" rows={rijen} aria-label="Vertaling van {d.kop}" lang="nl" spellcheck="true" bind:value={d.tekst} oninput={() => (d.nagekeken = false)}></textarea></div>
    </div>
    <p class="rij">
      {#if d.tekst.trim()}<button onclick={leeg}>{zeker ? 'Zeker leegmaken' : 'Leegmaken'}</button>
      {:else}<button disabled={stand.bezig} onclick={ai}>AI-ontwerp</button><button onclick={() => (d.tekst = d.bron)}>Bron overnemen en zelf vertalen</button>{/if}
    </p>
    {#if d.tekst.trim() && (controle.length || d.meldingen.length)}<ul class="blok letop">{#each [...controle, ...d.meldingen] as m}<li>{vb(m)}</li>{/each}</ul>{/if}
  {/if}
</article>

<style>
  article { border-top: 1px solid var(--rand); margin-top: 16px; padding-top: 8px; }
  header { display: flex; flex-wrap: wrap; gap: 6px 14px; align-items: center; font-size: 14px; }
  .kopknop { border: 0; background: none; padding: 2px 0; font-weight: 650; font-size: 17px; }
  .ruimte { flex: 1; }
  .twee { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; margin-top: 6px; font-size: 13px; }
  textarea { margin-top: 3px; font-size: 13px; resize: vertical; }
  textarea[readonly] { background: var(--rustig); }
  .rij { display: flex; gap: 8px; margin-top: 8px; font-size: 14px; }
  ul { margin: 8px 0 0; padding-inline-start: 30px; font-size: 14px; }
  @media (max-width: 860px) { .twee { grid-template-columns: 1fr; } }
</style>
