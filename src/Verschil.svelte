<script>
  let { rijen, koppen = ['Nu', 'Nieuw'] } = $props();
</script>

{#snippet delen(ds, tag)}{#each ds as d}{#if d.w}{#if tag === 'del'}<del>{d.t}</del>{:else}<ins>{d.t}</ins>{/if}{:else}{d.t}{/if}{/each}{/snippet}

<table class="mono"><thead><tr><th scope="col" class="nr">Regel</th><th scope="col">{koppen[0]}</th><th scope="col">{koppen[1]}</th></tr></thead><tbody>
  {#each rijen as r}
    {#if r.soort === '…'}<tr class="gat"><td colspan="3">Ongewijzigde regels</td></tr>
    {:else if r.soort === '='}<tr class="gelijk"><td class="nr">{r.nr}</td><td>{r.t}</td><td>{r.t}</td></tr>
    {:else}<tr><td class="nr">{r.nr ?? ''}</td><td class="oud">{@render delen(r.oud, 'del')}</td><td class="nieuw">{@render delen(r.nieuw, 'ins')}</td></tr>{/if}
  {/each}
</tbody></table>

<style>
  table { width: 100%; table-layout: fixed; border-collapse: collapse; margin-top: 12px; background: var(--vlak); font-size: 13px; }
  th { text-align: start; font: 600 13px system-ui, sans-serif; padding: 5px 8px; border: 1px solid var(--rand); }
  td { vertical-align: top; padding: 3px 8px; white-space: pre-wrap; overflow-wrap: anywhere; border-inline-start: 1px solid var(--rand); border-inline-end: 1px solid var(--rand); }
  tbody { border-bottom: 1px solid var(--rand); }
  .nr { width: 58px; color: var(--zacht); font-size: 12px; }
  .gelijk td { color: var(--zacht); }
  .gat td { text-align: center; color: var(--zacht); font: 12px system-ui, sans-serif; background: var(--rustig); }
  del { background: var(--weg); }
  ins { background: var(--bij); }
</style>
