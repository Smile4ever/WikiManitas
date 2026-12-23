<script>
  let { rows, headings = ['Now', 'New'] } = $props();
</script>

{#snippet parts(ds, tag)}{#each ds as d}{#if d.w}{#if tag === 'del'}<del>{d.t}</del>{:else}<ins>{d.t}</ins>{/if}{:else}{d.t}{/if}{/each}{/snippet}

<table class="mono"><thead><tr><th scope="col" class="nr">Line</th><th scope="col">{headings[0]}</th><th scope="col">{headings[1]}</th></tr></thead><tbody>
  {#each rows as r}
    {#if r.kind === '…'}<tr class="hole"><td colspan="3">Unchanged lines</td></tr>
    {:else if r.kind === '='}<tr class="same"><td class="nr">{r.nr}</td><td>{r.t}</td><td>{r.t}</td></tr>
    {:else}<tr><td class="nr">{r.nr ?? ''}</td><td class="old">{@render parts(r.old, 'del')}</td><td class="updated">{@render parts(r.updated, 'ins')}</td></tr>{/if}
  {/each}
</tbody></table>

<style>
  table { width: 100%; table-layout: fixed; border-collapse: collapse; margin-top: 12px; background: var(--surface); font-size: 13px; }
  th { text-align: start; font: 600 13px system-ui, sans-serif; padding: 5px 8px; border: 1px solid var(--edge); }
  td { vertical-align: top; padding: 3px 8px; white-space: pre-wrap; overflow-wrap: anywhere; border-inline-start: 1px solid var(--edge); border-inline-end: 1px solid var(--edge); }
  tbody { border-bottom: 1px solid var(--edge); }
  .nr { width: 58px; color: var(--muted); font-size: 12px; }
  .same td { color: var(--muted); }
  .hole td { text-align: center; color: var(--muted); font: 12px system-ui, sans-serif; background: var(--calm); }
  del { background: var(--dropped); }
  ins { background: var(--at); }
</style>
