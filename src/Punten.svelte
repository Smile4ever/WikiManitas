<script>
  import { vb } from './i18n.js';
  // Zonder `voer` is dit een leeslijst; in de editor krijgt elk punt knoppen.
  let { punten = $bindable(), bezig = false, voer } = $props();
  const SOORT = { bronnen: 'Bronnen', verouderd: 'Verouderd', onderhoud: 'Onderhoud', inleiding: 'Inleiding', structuur: 'Structuur', aanvulling: 'Ontbreekt', links: 'Dode links', opmaak: 'Opmaak', neutraliteit: 'Neutraliteit', leesbaarheid: 'Leesbaarheid', tegenspraak: 'Tegenspraak', ontbreekt: 'Ontbreekt' };
  const HULP = { links: 'Dode links herstellen', sjabloon: 'Sjabloon', wikidata: 'Wikidata' };
</script>

<ul class:smal={voer}>{#each punten as p}
  <li class:klaar={p.klaar}>
    <strong>{SOORT[p.soort] ?? p.soort}</strong>{#if p.ai}<span class="ai">AI</span>{/if}
    <p>{p.ai ? p.tekst : vb(p.tekst)}</p>
    {#if p.citaat}<blockquote lang="nl">{p.citaat.length > 180 ? `${p.citaat.slice(0, 180)}…` : p.citaat}</blockquote>{/if}
    {#if voer}<div class="knoppen">
      {#if p.citaat}<button onclick={() => voer(p, 'toon')}>Tonen</button>{/if}
      {#if p.opdracht}<button disabled={bezig} onclick={() => voer(p, 'ai')}>AI-voorstel</button>{/if}
      {#if p.hulp}<button disabled={bezig} onclick={() => voer(p, p.hulp)}>{HULP[p.hulp]}</button>{/if}
      <label class="vink"><input type="checkbox" bind:checked={p.klaar} /> Afgehandeld</label>
    </div>{/if}
  </li>
{/each}</ul>

<style>
  ul { list-style: none; margin: 14px 0 0; padding: 0; max-width: 760px; border: 1px solid var(--rand); border-radius: 8px; background: var(--vlak); }
  li { padding: 10px 14px; font-size: 14px; }
  li + li { border-top: 1px solid var(--rand); }
  .smal li { padding: 9px 11px; }
  .klaar > :not(.knoppen) { opacity: .5; }
  p { margin: 1px 0 0; }
  .ai { font-size: 12px; font-weight: 650; margin-inline-start: 7px; padding: 0 5px; border-radius: 4px; background: var(--kies); }
  blockquote { margin: 5px 0 0; padding-inline-start: 10px; border-inline-start: 3px solid var(--rand); color: var(--zacht); overflow-wrap: anywhere; }
  .knoppen { display: flex; flex-wrap: wrap; gap: 6px 8px; align-items: center; margin-top: 7px; }
  .knoppen button { padding: 3px 9px; font-size: 13px; }
  .knoppen .vink { font-size: 13px; }
</style>
