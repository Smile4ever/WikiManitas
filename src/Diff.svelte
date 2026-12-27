<script>
  // With `undo` you can take back one change, with `go` jump to its line in the editor.
  let { rows, headings = ['Now', 'New'], undo = null, go = null } = $props();
  const several = (r) => !!undo && r.kind === '~' && r.changes.filter((c) => !c.same).length > 1;
  /** A line that is there but has nothing in it: without a word and a colour nobody sees that it was added or removed. */
  const empty = (r, side) => r.kind !== (side === 'old' ? '+' : '-') && !r[side].some((d) => d.t.trim());
  // Selecting text to copy it is no click on a change.
  const one = (r, n) => { if (!String(getSelection())) undo(r, n); };
</script>

{#snippet part(d, tag)}{#if tag === 'del'}<del>{d.t}</del>{:else}<ins>{d.t}</ins>{/if}{/snippet}
{#snippet parts(r, ds, tag)}{#each ds as d}{#if d.w}{#if several(r)}<span class="one" role="button" tabindex="0" title="Click to undo only this change" onclick={() => one(r, d.n)} onkeydown={(e) => { if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey) { e.preventDefault(); e.stopPropagation(); undo(r, d.n); } }}>{@render part(d, tag)}</span>{:else}{@render part(d, tag)}{/if}{:else}{d.t}{/if}{/each}{/snippet}
{#snippet line(r)}{#if go}<button class="link" title="Edit this line" onclick={() => go(r)}>{r.nr ?? '+'}</button>{:else}{r.nr ?? ''}{/if}{/snippet}

<table class="mono" class:tools={undo}><thead><tr><th scope="col" class="nr">Line</th><th scope="col">{headings[0]}</th><th scope="col">{headings[1]}</th>{#if undo}<th class="do"><span class="hidden">Undo</span></th>{/if}</tr></thead><tbody>
  {#each rows as r}
    {#if r.kind === '…'}<tr class="hole"><td colspan={undo ? 4 : 3}>Unchanged lines</td></tr>
    {:else if r.kind === '='}<tr class="same"><td class="nr">{r.nr}</td><td>{r.t}</td><td>{r.t}</td>{#if undo}<td class="do"></td>{/if}</tr>
    {:else}<tr><td class="nr">{@render line(r)}</td><td class="old" class:empty={empty(r, 'old')}>{#if empty(r, 'old')}<span>Empty line</span>{:else}{@render parts(r, r.old, 'del')}{/if}</td><td class="updated" class:empty={empty(r, 'updated')}>{#if empty(r, 'updated')}<span>Empty line</span>{:else}{@render parts(r, r.updated, 'ins')}{/if}</td>{#if undo}<td class="do"><button title="Undo all changes in this line" aria-label="Undo the change in line {r.nr ?? r.at + 1}" onclick={() => undo(r)}>↶</button></td>{/if}</tr>{/if}
  {/each}
</tbody></table>

<style>
  table { width: 100%; table-layout: fixed; border-collapse: collapse; margin-top: 12px; background: var(--surface); font-size: 13px; }
  th { text-align: start; font: 600 13px system-ui, sans-serif; padding: 5px 8px; border: 1px solid var(--edge); }
  td { vertical-align: top; padding: 3px 8px; white-space: pre-wrap; overflow-wrap: anywhere; border-inline-start: 1px solid var(--edge); border-inline-end: 1px solid var(--edge); }
  tbody { border-bottom: 1px solid var(--edge); }
  .nr { width: 58px; color: var(--muted); font-size: 12px; }
  .nr button { font-size: 12px; }
  .same td { color: var(--muted); }
  .hole td { text-align: center; color: var(--muted); font: 12px system-ui, sans-serif; background: var(--calm); }
  del { background: var(--dropped); }
  ins { background: var(--at); }
  .old.empty { background: var(--dropped); }
  .updated.empty { background: var(--at); }
  .empty span { font: italic 12px system-ui, sans-serif; user-select: none; }
  .do { width: 40px; padding: 2px 4px; text-align: center; }
  .do button { padding: 0 6px; font: 15px/1.35 system-ui, sans-serif; border-color: transparent; background: none; }
  .do button:is(:hover, :focus-visible) { border-color: var(--edge); background: var(--calm); }
  .one { cursor: pointer; }
  .one:hover :is(del, ins) { outline: 1px solid var(--accent); }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
