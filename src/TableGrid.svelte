<script>
  import { tick, untrack } from 'svelte';
  import * as T from './wikitable.js';
  import Confirm from './Confirm.svelte';
  // A table of the text as a grid. `grid`: { table, steps, fresh, ... }; the text itself only changes with "Put in the text".
  let { grid = $bindable(), put, close } = $props();
  const t = $derived(grid.table);
  const shape = $derived(T.layout(t));
  /** The cell that you edit, as row and column. */
  let at = $state.raw([0, 0]);
  const spot = $derived(shape.at[at[0]]?.[at[1]]);
  const cell = $derived(spot && t.rows[spot.r].cells[spot.i]);
  const text = $derived(cell?.text ?? '');
  // What you type, with the spaces at the end that the table itself does not get.
  let typed = $state(untrack(() => text));
  let problem = $state('');
  let field = $state(),
    caption = $state();
  const MERGED = 'Merged cells are in the way. Do this in the text.';
  /** A new table, and a step that can be undone. With the same `key` it is still the same step, for what you type. */
  function change(table, key = '') {
    problem = '';
    if (!table) {
      problem = MERGED;
      return false;
    }
    if (table === t) return true;
    const steps = key && grid.steps.at(-1)?.key === key ? grid.steps : [...grid.steps.slice(-99), { table: t, key }];
    grid = { ...grid, table, steps };
    return true;
  }
  function undo() {
    problem = '';
    grid = { ...grid, table: grid.steps.at(-1).table, steps: grid.steps.slice(0, -1) };
    go(at[0], at[1], false);
  }
  /** To a cell; the nearest one if it is gone. */
  async function go(r, c, focus = true) {
    const row = Math.max(0, Math.min(r, t.rows.length - 1)),
      p = shape.at[row][Math.max(0, Math.min(c, shape.width - 1))] ?? shape.at[row].findLast(Boolean);
    at = [p.r, p.c];
    typed = text;
    if (!focus) return;
    await tick();
    field?.focus();
  }
  const row = (make, to = 0) => {
    if (change(make(t, spot.r))) go(at[0] + to, at[1], false);
  };
  const column = (make, to = 0) => {
    if (change(make(t, spot.c))) go(at[0], at[1] + to, false);
  };
  const heads = (spots) => change(T.setHead(t, spots, !spots.every(([r, i]) => t.rows[r].cells[i].head)));
  function key(e) {
    if (e.isComposing || e.ctrlKey || e.metaKey || e.altKey) return;
    const last = at[0] + spot.rs >= t.rows.length;
    if (e.key === 'Enter' && !e.shiftKey && !last) go(at[0] + spot.rs, at[1]);
    else if (e.key === 'Tab') {
      // At the last cell, Tab goes on to the buttons.
      const all = t.rows.flatMap((_, r) => [...new Set(shape.at[r])].filter((p) => p?.r === r)),
        next = all[all.indexOf(spot) + (e.shiftKey ? -1 : 1)];
      if (!next) return;
      go(next.r, next.c);
    } else if (e.key !== 'Enter' || e.shiftKey) return;
    e.preventDefault();
  }
  function paste(e) {
    const s = e.clipboardData.getData('text/plain');
    // One column of a spreadsheet has no tabs.
    if (!s.includes('\t') && !(/<table/i.test(e.clipboardData.getData('text/html')) && s.trim().includes('\n'))) return;
    e.preventDefault();
    const values = T.cellsIn(s);
    if (change(grid.fresh && T.isBlank(t) ? T.newTable(values) : T.paste(t, spot.r, spot.c, values))) go(at[0], at[1]);
  }
  async function use() {
    const r = T.finished(t);
    if (!r.wrong) {
      problem = '';
      put(r.text);
      return;
    }
    problem =
      r.wrong === 'table'
        ? 'This table cannot be written safely. Undo your last step, or do this in the text.'
        : 'Brackets or a tag are not closed here. Correct that first.';
    if (r.wrong === 'caption') caption.focus();
    else if (r.wrong !== 'table') {
      const p = shape.at[r.wrong[0]].find((x) => x?.r === r.wrong[0] && x.i === r.wrong[1]);
      await go(p.r, p.c);
    }
  }
  const focused = (el) =>
    untrack(() => {
      if (!grid.steps.length) el.focus();
    });
</script>

{#snippet moves(what, n, long, many, before, after, back, on, drop, head)}
  <span class="group" role="group" aria-label={what}>
    <strong>{what}</strong>
    <button onclick={before}>Insert before</button><button onclick={after}>Insert after</button><button
      disabled={!n}
      onclick={back}
    >
      Move back
    </button><button disabled={n + long >= many} onclick={on}>Move forward</button><button onclick={head}>
      Header
    </button><button disabled={many < 2} onclick={drop}>Delete</button>
  </span>
{/snippet}

<section aria-label="Table">
  <div class="row">
    <label>
      Caption<input
        bind:this={caption}
        value={t.caption?.text ?? ''}
        oninput={(e) => change(T.setCaption(t, e.currentTarget.value), 'caption')}
      />
    </label>
    <label class="checkrow">
      <input
        type="checkbox"
        checked={T.sortable(t)}
        onchange={(e) => change(T.setSortable(t, e.currentTarget.checked))}
      /> Readers can sort the table
    </label>
  </div>
  <div class="row">
    {@render moves(
      'Row',
      spot.r,
      spot.rs,
      t.rows.length,
      () => row(T.addRow, 1),
      () => row((x) => T.addRow(x, spot.r + spot.rs)),
      () => row((x, r) => T.moveRow(x, r, -1), -1),
      () => row((x, r) => T.moveRow(x, r, 1), 1),
      () => row(T.dropRow),
      () => heads(T.inRow(t, spot.r)),
    )}
    {@render moves(
      'Column',
      spot.c,
      spot.cs,
      shape.width,
      () => column(T.addColumn, 1),
      () => column((x) => T.addColumn(x, spot.c + spot.cs)),
      () => column((x, c) => T.moveColumn(x, c, -1), -1),
      () => column((x, c) => T.moveColumn(x, c, 1), 1),
      () => column(T.dropColumn),
      () => heads(T.inColumn(t, spot.c)),
    )}
    <label class="checkrow">
      <input type="checkbox" checked={cell.head} onchange={() => heads([[spot.r, spot.i]])} /> This cell is a header
    </label>
  </div>
  <div class="sheet">
    <table>
      <tbody>
        {#each t.rows as line, r}
          <tr>
            {#each shape.at[r].filter((p, n, all) => p?.r === r && all.indexOf(p) === n) as p (p.i)}
              {@const c = line.cells[p.i]}
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions, a11y_no_static_element_interactions -->
              <svelte:element
                this={c.head ? 'th' : 'td'}
                colspan={p.cs}
                rowspan={p.rs}
                class:chosen={p === spot}
                dir="auto"
                onclick={() => {
                  if (p !== spot) go(p.r, p.c);
                }}
              >
                {#if p === spot}<textarea
                    class="mono"
                    aria-label="Row {p.r + 1}, column {p.c + 1}"
                    rows={Math.min(12, typed.split('\n').length)}
                    spellcheck="true"
                    bind:this={field}
                    bind:value={typed}
                    oninput={(e) => change(T.setText(t, spot.r, spot.i, e.currentTarget.value), `${spot.r},${spot.c}`)}
                    onkeydown={key}
                    onpaste={paste}
                    {@attach focused}></textarea>{:else}{c.text}{/if}
              </svelte:element>
            {/each}
            {#each { length: shape.width - shape.at[r].length } as _, n}
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
              <td
                class="hole"
                onclick={() => {
                  const c = shape.at[r].length + n;
                  if (change(T.fillRow(t, r, c))) go(r, c);
                }}
              ></td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <p class="muted">
    Enter goes to the next row, Shift+Enter starts a new line. Cells that you copied in a spreadsheet can be pasted here
    at once.
  </p>
  {#if problem}<p class="error" role="alert">{problem}</p>{/if}
  <div class="row">
    <button class="main" onclick={use}>Put in the text</button>
    <button disabled={!grid.steps.length} onclick={undo}>Undo</button>
    {#if grid.steps.length}<Confirm label="Close" yes={'Yes, discard my changes'} action={close} />{:else}<button
        onclick={close}
      >
        Close
      </button>{/if}
  </div>
</section>

<style>
  section {
    flex: none;
    margin-top: 10px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
  }
  .row,
  .group {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    align-items: center;
  }
  .row + .row {
    margin-top: 8px;
  }
  .row > label:first-child {
    flex: 0 1 380px;
  }
  .group button {
    padding: 2px 9px;
    font-size: 13px;
  }
  .group {
    margin-inline-end: 12px;
  }
  .sheet {
    max-height: 42vh;
    overflow: auto;
    margin-top: 10px;
    background: var(--surface);
    border: 1px solid var(--edge);
  }
  table {
    border-collapse: collapse;
  }
  td,
  th {
    min-width: 90px;
    max-width: 420px;
    height: 30px;
    padding: 4px 7px;
    border: 1px solid var(--edge);
    text-align: start;
    vertical-align: top;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    cursor: text;
  }
  th {
    background: var(--choose);
  }
  .chosen {
    padding: 0;
    min-width: 200px;
    outline: 2px solid var(--accent);
    outline-offset: -1px;
  }
  .hole {
    background: var(--calm);
  }
  textarea {
    display: block;
    width: 100%;
    min-height: 0;
    field-sizing: content;
    padding: 4px 7px;
    border: 0;
    resize: none;
    background: transparent;
  }
  p {
    margin: 7px 0;
  }
</style>
