<script>
  // The table at the cursor as a grid, or a new one.
  import { placeNow } from './place.js';
  import { say } from './shared.svelte.js';
  import TableGrid from './TableGrid.svelte';
  import { blankTable, onOwnLine, placeFor, tableAt } from './wikitable.js';
  // `table` is what is open in the grid, or null. `write` changes a piece of the text, and `late` says that the text changed in the meantime.
  let { table = $bindable(), field, text, write, late } = $props();
  const REFUSED = {
    nested:
      'There is another table in this table, so it cannot be edited as a grid. Put the cursor in the inner table to edit that one.',
    template: 'Templates make a part of this table, so it cannot be edited safely as a grid. Edit it in the text.',
    broken: 'The markup of this table is not right, so it cannot be edited safely as a grid. Edit it in the text.',
  };
  /** Opens or closes the grid. It stays open while you use other tools. */
  export function toggle() {
    if (table) {
      if (table.steps.length) say('Put the table in the text or close it first.', true);
      else table = null;
      return;
    }
    say('');
    const t = tableAt(text, field.selectionStart);
    if (t?.error) {
      say(REFUSED[t.error], true);
      return;
    }
    const at = t ?? placeFor(text, field.selectionStart);
    table = {
      base: text,
      from: at.from ?? at,
      until: at.until ?? at,
      table: t?.table ?? blankTable(),
      steps: [],
      fresh: !t,
    };
  }
  function putTable(updated) {
    const line = placeFor(text, field.selectionStart);
    const at = placeNow(table.base, text, table.from, table.until) ?? (table.fresh ? [line, line] : null);
    if (!at) {
      say(late, true);
      return;
    }
    if (text.slice(...at) === updated) {
      table = null;
      say('No change needed.');
      return;
    }
    const { fresh } = table;
    table = null;
    write(...at, fresh ? onOwnLine(text, at[0], updated) : updated);
    say('Applied to your text; view the difference. Ctrl+Z undoes it.');
  }
</script>

{#if table}<TableGrid bind:grid={table} put={putTable} close={() => (table = null)} />{/if}
