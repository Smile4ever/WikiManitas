<script>
  import { untrack } from 'svelte';
  import { tooNarrow } from './diffwidth.js';
  import { look, putBelow } from './difflook.svelte.js';
  // With `undo` you can take back one change, with `go` jump to its line in the editor.
  // `choice`: whether you can choose here how the two stand; the choice holds for every difference.
  let { rows, headings = ['Now', 'New'], undo = null, go = null, choice = true } = $props();
  let width = $state(0);
  let narrow = $state(false);
  $effect(() => {
    const w = width;
    untrack(() => (narrow = tooNarrow(w, narrow)));
  });
  const below = $derived(narrow || look.below);
  const several = (r) => !!undo && r.kind === '~' && r.changes.filter((c) => !c.same).length > 1;
  /** A line that is there but has nothing in it: without a word and a colour nobody sees that it was added or removed. */
  const empty = (r, side) => r.kind !== (side === 'old' ? '+' : '-') && !r[side].some((d) => d.t.trim());
  // Selecting text to copy it is no click on a change.
  const one = (r, n) => {
    if (!String(getSelection())) undo(r, n);
  };
</script>

{#snippet part(d, tag)}{#if tag === 'del'}<del>{d.t}</del>{:else}<ins>{d.t}</ins>{/if}{/snippet}
{#snippet parts(r, ds, tag)}{#each ds as d}{#if d.w}{#if several(r)}<span
          class="one"
          role="button"
          tabindex="0"
          title="Click to undo only this change"
          onclick={() => one(r, d.n)}
          onkeydown={(e) => {
            if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey) {
              e.preventDefault();
              e.stopPropagation();
              undo(r, d.n);
            }
          }}
        >
          {@render part(d, tag)}
        </span>{:else}{@render part(d, tag)}{/if}{:else}{d.t}{/if}{/each}{/snippet}
{#snippet line(r)}{#if go}<button class="link" title="Edit this line" onclick={() => go(r)}>
      {r.nr ?? '+'}
    </button>{:else}{r.nr ?? ''}{/if}{/snippet}

<div bind:clientWidth={width}>
  {#if choice && rows.length && !narrow}<p class="choice">
      <button class="link" aria-pressed={!look.below} onclick={() => putBelow(!look.below)}>Side by side</button>
    </p>{/if}
  <table class="mono" class:tools={undo} class:below>
    <thead>
      <tr>
        <th scope="col" class="nr">Line</th><th scope="col">{headings[0]}</th><th scope="col">
          {headings[1]}
        </th>{#if undo}<th class="do"><span class="hidden">Undo</span></th>{/if}
      </tr>
    </thead><tbody>
      {#each rows as r}
        {#if r.kind === '…'}<tr class="hole"><td colspan={undo ? 4 : 3}>Unchanged lines</td></tr>
        {:else if r.kind === '='}<tr class="same">
            <td class="nr">{r.nr}</td><td>{r.t}</td><td>{r.t}</td>{#if undo}<td class="do"></td>{/if}
          </tr>
        {:else}<tr>
            <td class="nr">{@render line(r)}</td><td
              class="old"
              class:nothing={r.kind === '+'}
              class:empty={empty(r, 'old')}
            >
              {#if empty(r, 'old')}<span>Empty line</span>{:else}{@render parts(r, r.old, 'del')}{/if}
            </td><td class="updated" class:nothing={r.kind === '-'} class:empty={empty(r, 'updated')}>
              {#if empty(r, 'updated')}<span>Empty line</span>{:else}{@render parts(r, r.updated, 'ins')}{/if}
            </td>{#if undo}<td class="do">
                <button
                  title="Undo all changes in this line"
                  aria-label="Undo the change in line {r.nr ?? r.at + 1}"
                  onclick={() => undo(r)}
                >
                  ↶
                </button>
              </td>{/if}
          </tr>{/if}
      {/each}
    </tbody>
  </table>
</div>

<style>
  table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
    margin-top: 12px;
    background: var(--surface);
    font-size: 13px;
  }
  th {
    text-align: start;
    font:
      600 13px system-ui,
      sans-serif;
    padding: 5px 8px;
    border: 1px solid var(--edge);
  }
  td {
    vertical-align: top;
    padding: 3px 8px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    border-inline-start: 1px solid var(--edge);
    border-inline-end: 1px solid var(--edge);
  }
  tbody {
    border-bottom: 1px solid var(--edge);
  }
  .nr {
    width: 58px;
    color: var(--muted);
    font-size: 12px;
  }
  .nr button {
    font-size: 12px;
  }
  .same td {
    color: var(--muted);
  }
  .hole td {
    text-align: center;
    color: var(--muted);
    font:
      12px system-ui,
      sans-serif;
    background: var(--calm);
  }
  del {
    background: var(--dropped);
  }
  ins {
    background: var(--at);
  }
  .old.empty {
    background: var(--dropped);
  }
  .updated.empty {
    background: var(--at);
  }
  .empty span {
    font:
      italic 12px system-ui,
      sans-serif;
    user-select: none;
  }
  .do {
    width: 40px;
    padding: 2px 4px;
    text-align: center;
  }
  .do button {
    padding: 0 6px;
    font:
      15px/1.35 system-ui,
      sans-serif;
    border-color: transparent;
    background: none;
  }
  .do button:is(:hover, :focus-visible) {
    border-color: var(--edge);
    background: var(--calm);
  }
  .one {
    cursor: pointer;
  }
  .one:hover :is(del, ins) {
    outline: 1px solid var(--accent);
  }
  .choice {
    margin: 10px 0 -6px;
    text-align: end;
    font-size: 13px;
  }
  .choice [aria-pressed='true'] {
    font-weight: 600;
    text-decoration: none;
  }
  .choice [aria-pressed='true']::before {
    content: '✓ ' / '';
  }
  /* No room for two columns, or you want whole lines: the new line below the old one. */
  .below,
  .below tbody {
    display: block;
  }
  .below {
    border: 1px solid var(--edge);
    border-bottom: 0;
  }
  .below thead {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .below tr {
    display: grid;
    grid-template-columns: 38px minmax(0, 1fr);
  }
  .below.tools tr {
    grid-template-columns: 38px minmax(0, 1fr) 44px;
  }
  .below td {
    border: 0;
    padding: 3px 6px;
  }
  .below .nr {
    grid-row: 1 / span 2;
    width: auto;
  }
  .below :is(.old, .updated) {
    grid-column: 2;
    border-inline-start: 4px solid var(--dropped);
  }
  .below .updated {
    border-color: var(--at);
  }
  .below .do {
    grid-area: 1 / 3 / span 2;
    width: auto;
  }
  .below .hole td {
    grid-column: 1 / -1;
  }
  .below :is(.same td:nth-child(3), .nothing) {
    display: none;
  }
  .below tr:not(.same, .hole) {
    padding-block: 3px;
  }
  .hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
