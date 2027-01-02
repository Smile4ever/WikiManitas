<script>
  import { fileText } from './filetext.js';
  import { shared, runCommand, call, say } from './shared.svelte.js';
  import { LOCALE } from './i18n.js';
  // A list from a table of your own (CSV). The other columns can be used in the edits.
  let { task, ready } = $props();
  let text = $state.raw(''),
    info = $state(null),
    page = $state(''),
    mode = $state('add');
  const others = $derived(info?.columns.filter((c) => c !== page) ?? []);
  async function choose(e) {
    const f = e.target.files[0];
    e.target.value = '';
    if (!f) return;
    text = await fileText(f);
    info = await call('table_look', { text });
    if (info) {
      say('');
      page = info.page;
    }
  }
  async function load() {
    const fine = await runCommand('table_load', { id: task.id, text, page, mode });
    ready(fine);
  }
</script>

<p><label class="file">Open a table<input type="file" accept=".csv,.tsv,.txt" onchange={choose} /></label></p>
<p class="muted">The first line must have the names of the columns. A spreadsheet can save a table as CSV.</p>
{#if info}
  <p>{info.rows.toLocaleString(LOCALE)} rows</p>
  <label>
    Column with the page<select bind:value={page}>
      {#each info.columns as c}<option value={c}>{c}</option>{/each}
    </select>
  </label>
  <label>
    What to do with the results?<select bind:value={mode}>
      <option value="add">Add to the list</option><option value="keep">Keep only these in the list</option><option
        value="drop"
      >
        Remove from the list
      </option>
    </select>
  </label>
  <p><button class="main" disabled={shared.busy} onclick={load}>Get list</button></p>
  {#if mode === 'add' && others.length}<p class="muted">
      You can use the other columns in your edits, for example as the value of a template parameter:
    </p>
    <p>
      {#each others as c}<code>%%csv:{c}%%</code>
      {/each}
    </p>{/if}
{/if}

<style>
  label:not(.file) {
    display: block;
    margin-top: 9px;
  }
  p {
    margin-top: 9px;
    font-size: 14px;
  }
  code {
    white-space: nowrap;
    margin-inline-end: 6px;
  }
</style>
