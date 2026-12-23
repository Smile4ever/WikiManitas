<script>
  import { doe } from './stand.svelte.js';
  // Zoekt een item of eigenschap op Wikidata; `gekozen` is leeg of { id, label, beschrijving }.
  let { label, gekozen = $bindable(), begin = '', soort = 'item', placeholder = '', anders } = $props();
  let tekst = $state('');
  let lijst = $state(null);
  let klok;
  async function zoek(t) { const r = t.trim() ? ((await doe('wd_zoek', { wiki: '', tekst: t, soort })) ?? []) : null; if (t === tekst) lijst = r; }
  function typ() { gekozen = null; clearTimeout(klok); const t = tekst; klok = setTimeout(() => zoek(t), 300); }
  $effect(() => { if (begin && !gekozen) { tekst = begin; zoek(begin); } });
  function kies(x) { gekozen = x; lijst = null; anders?.(x); }
</script>

{#if gekozen}
  <p class="gekozen"><span class="zacht">{label}:</span> <strong>{gekozen.label || gekozen.id}</strong> <span class="zacht">{gekozen.beschrijving}</span> <button type="button" class="link" onclick={() => { gekozen = null; }}>Wijzigen</button></p>
{:else}
  <label>{label}<input bind:value={tekst} oninput={typ} {placeholder} autocomplete="off" /></label>
  {#if lijst}<ul>{#each lijst as x}<li><button type="button" onclick={() => kies(x)}><strong>{x.label || x.id}</strong> <span class="zacht">{x.beschrijving}</span></button></li>{:else}<li class="zacht">Niets gevonden.</li>{/each}</ul>{/if}
{/if}

<style>
  .gekozen { margin: 0; }
  ul { list-style: none; margin: 4px 0 0; padding: 0; max-height: 190px; overflow-y: auto; border: 1px solid var(--rand); border-radius: 6px; background: var(--vlak); }
  li button { width: 100%; text-align: start; border: 0; border-radius: 0; padding: 4px 9px; font-size: 14px; }
  li button:hover { background: var(--kies); }
  li.zacht { padding: 4px 9px; }
</style>
