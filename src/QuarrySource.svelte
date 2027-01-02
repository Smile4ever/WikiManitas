<script>
  // A result on Quarry as the source of a scheduled task: which query, which column has the page, and how old it is.
  import { LOCALE } from './i18n.js';
  import { call, say } from './shared.svelte.js';
  import { quarryOf } from './schedule.js';
  // `known` is the value that was saved before: that needs no new look.
  let { plan = $bindable(), wiki, known = '' } = $props();
  let info = $state(null),
    nr = $state(0),
    looking = $state(false);
  const table = $derived(info?.tables[nr]);
  const others = $derived(
    table?.columns.filter(
      (c) =>
        c.toLowerCase() !== plan.column.toLowerCase() && !/^(page_namespace|naamruimte|namespace|ns|page_id)$/i.test(c),
    ) ?? [],
  );
  // Of another wiki, the result has to be looked at again.
  $effect(() => {
    wiki;
    info = null;
  });

  async function look() {
    looking = true;
    const source = quarryOf(plan.value),
      from = wiki;
    const r = await call('quarry_look', { wiki, source });
    looking = false;
    // You may have typed something else, or chosen another wiki, in the meantime.
    if (!r || quarryOf(plan.value) !== source || wiki !== from) return false;
    say('');
    info = r;
    choose(r.table < r.tables.length ? r.table : 0);
    return true;
  }
  function choose(n) {
    nr = n;
    plan.value = info.source.split('#')[0] + (n ? `#${n}` : '');
    const t = info.tables[n];
    plan.column = t?.columns.find((c) => c.toLowerCase() === plan.column.toLowerCase()) ?? t?.page ?? '';
  }
  /** Before saving: is there a table, and do we know where the page is? Says what is wrong. */
  export async function ready() {
    if (!info && known && plan.value === known) return true;
    if (!info && !(await look())) return false;
    if (table && plan.column) return true;
    say(table ? 'Choose the column with the page.' : 'This query did not return a table.', true);
    return false;
  }
</script>

<label>
  Address or number of the query on Quarry<input
    bind:value={plan.value}
    oninput={() => (info = null)}
    placeholder="https://quarry.wmcloud.org/query/..."
    required
  />
</label>
<p class="row">
  <button type="button" disabled={looking || !plan.value.trim()} onclick={look}>View result</button>{#if looking}<span
      role="status"
    >
      Busy
    </span>{/if}
</p>
{#if info}
  <div class="block">
    <p><strong dir="auto">{info.title || `Query ${info.source.replace(/^quarry:/, '')}`}</strong></p>
    <p>
      {#if info.time}Run on {new Date(info.time).toLocaleString(LOCALE, {
          dateStyle: 'long',
          timeStyle: 'short',
        })}.{/if}
      <button type="button" class="link" onclick={() => call('open_address', { what: 'quarry', source: info.source })}>
        Open on Quarry
      </button>
    </p>
    {#if info.elsewhere}<p class="warn">This query is about {info.database}, not about the wiki of this task.</p>{/if}
    {#if info.days > 30}<p class="warn">
        This result is {info.days} days old. Run the query again on Quarry for a current list.
      </p>{/if}
    {#if !table}<p>This query did not return a table.</p>{:else}
      {#if info.tables.length > 1}<label>
          Table<select value={nr} onchange={(e) => choose(Number(e.currentTarget.value))}>
            {#each info.tables as t, i}<option value={i}>{i + 1}: {t.columns.join(', ')}</option>{/each}
          </select>
        </label>{/if}
      <p>{table.rows.toLocaleString(LOCALE)} rows</p>
      <label>
        Column with the page<select bind:value={plan.column}>
          {#if !table.page}<option value="">Choose a column</option>{/if}{#each table.columns as c}<option value={c}>
              {c}
            </option>{/each}
        </select>
      </label>
      {#if others.length}<p class="muted">
          You can use the other columns in your edits, for example as the value of a template parameter:
        </p>
        <p>
          {#each others as c}<code>%%quarry:{c.toLowerCase()}%%</code>
          {/each}
        </p>{/if}
    {/if}
  </div>
{/if}
<p class="muted">
  Each run takes the latest result on Quarry. If the app cannot get it, the run stops and nothing is changed. The app
  does not run the query again: you do that on Quarry.
</p>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .block {
    display: grid;
    gap: 8px;
  }
  .warn {
    font-weight: 600;
  }
  code {
    white-space: nowrap;
    margin-inline-end: 6px;
  }
</style>
