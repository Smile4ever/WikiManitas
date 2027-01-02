<script>
  import { tabWiki } from './tabs.svelte.js';
  import { PHONE } from './phone.js';
  import { aiOn, shared, runCommand, call, say } from './shared.svelte.js';
  import { LOCALE, tm } from './i18n.js';
  // Reads a result on Quarry. Running a query happens on Quarry itself, in the browser.
  let { task, start = '', ready } = $props();
  /** @type {[kind: string, name: string, field?: string, usual?: string | number][]} */
  const KINDS = [
    ['no_image', 'Without an image'],
    ['no_item', 'Without a Wikidata item'],
    ['short', 'Shorter than a number of bytes', 'Bytes', 1500],
    ['old', 'Not edited for a number of years', 'Years', 5],
    ['template', 'With a particular template', 'Template', ''],
    ['red', 'With red links'],
    ['disambig', 'With links to disambiguation pages'],
  ];
  let v = $state({ source: '', table: 0, page: '', mode: 'add' });
  let info = $state(null);
  /** @type {{ kind: string, category: string, value: string | number }} */
  let q = $state({ kind: 'no_image', category: '', value: '' });
  let made = $state(null);
  // The query that the AI wrote: what you asked, its answer, and the run on Quarry that failed.
  const chat = `quarry-${crypto.randomUUID()}`;
  let wish = $state('');
  let told = $state(null);
  let asking = $state(false);
  let broken = $state('');
  const kind = $derived(KINDS.find((k) => k[0] === q.kind));
  const table = $derived(info?.tables[v.table]);
  const others = $derived(
    table?.columns.filter((c) => c !== v.page && !/^(page_namespace|naamruimte|namespace|ns|page_id)$/i.test(c)) ?? [],
  );
  const linked = $derived(task.problemlist.startsWith('quarry:') ? task.problemlist : '');
  const full = (s) => (/^\d+$/.test(s.trim()) ? `quarry:${s.trim()}` : s.trim());

  let previous = null;
  $effect(() => {
    const s = start || linked;
    if (`${task.id} ${start}` !== previous) {
      previous = `${task.id} ${start}`;
      v.source = s;
      info = null;
    }
  });
  async function look(e) {
    e?.preventDefault();
    info = await call('quarry_look', { wiki: tabWiki(), source: full(v.source) });
    if (!info) return;
    say('');
    v.table = info.table < info.tables.length ? info.table : 0;
    // Keep the column you chose before for this result.
    v.page =
      linked && linked === info.source && table?.columns.includes(task.problem_heading)
        ? task.problem_heading
        : (table?.page ?? '');
  }
  const load = async (source, page, mode) => {
    await runCommand('problemlist_load', { id: task.id, title: source, heading: page, mode });
    ready();
  };
  const fetchList = () =>
    load(info.source.split('#')[0] + (v.table ? `#${v.table}` : ''), v.page === table.page ? '' : v.page, v.mode);
  const open = (source) => call('open_address', { what: 'quarry', source });
  async function write(change, source = '') {
    if (asking || !wish.trim()) return;
    asking = true;
    say('');
    const r = await call('quarry_write', { wiki: tabWiki(), chat, wish, sql: change ? (made?.[1] ?? '') : '', source });
    asking = false;
    if (!r) return;
    told = r;
    broken = '';
    if (r.sql) made = [r.database, r.sql];
    else if (!change) made = null;
  }
  async function make(e) {
    e.preventDefault();
    told = null;
    broken = '';
    made = await call('quarry_sql', {
      wiki: tabWiki(),
      kind: q.kind,
      category: q.category,
      value: String(q.value ?? ''),
    });
  }
  // Quarry runs in its own window; you click there. The task that opened it gets the result.
  async function run(source) {
    if (PHONE) {
      if (!source) await copy();
      return open(source);
    }
    const r = await call('quarry_run', { source, sql: source ? '' : made[1], database: source ? '' : made[0] });
    if (r) {
      say(r);
      shared.quarry = { task: task.id, what: '', source: '' };
    }
  }
  const step = $derived(shared.quarry?.task === task.id ? shared.quarry.what : '');
  $effect(() => {
    if (step !== 'complete' && step !== 'failed') return;
    const source = shared.quarry.source;
    broken = step === 'failed' && told && made ? source : '';
    shared.quarry = null;
    v.source = source;
    info = null;
    look();
  });
  const copy = () =>
    navigator.clipboard.writeText(made[1]).then(
      () => say('Query copied.'),
      () => say('Copying failed. Select the query yourself.', true),
    );
</script>

{#if step === 'ready'}<p class="warn" role="status">
    Click "Submit Query" in Quarry's window. The result appears here once it is finished.
  </p>
{:else if step === 'other'}<p class="warn" role="status">
    This query belongs to someone else. Click "Fork" in Quarry's window for your own copy, and then "Submit Query".
  </p>{/if}
{#if broken}<p class="row">
    <span class="warn">The query failed on Quarry.</span><button disabled={asking} onclick={() => write(true, broken)}>
      Have the AI repair the query
    </button>
  </p>{/if}
<form onsubmit={look}>
  <label>
    Address or number of the query on Quarry<input
      bind:value={v.source}
      oninput={() => (info = null)}
      placeholder="https://quarry.wmcloud.org/query/..."
      required
    />
  </label>
  <p class="row">
    <button class:main={!info} disabled={shared.busy}>View result</button>{#if linked && !info}<button
        type="button"
        disabled={shared.busy}
        onclick={() => load(linked, task.problem_heading, 'add')}
      >
        Update list
      </button>{/if}
  </p>
</form>
{#if info}
  <div class="result">
    <h3>{info.title || `Query ${info.source.replace(/^quarry:/, '')}`}</h3>
    {#if info.description}<p class="description" dir="auto">{info.description}</p>{/if}
    <p>
      {#if info.time}Run on {new Date(info.time).toLocaleString(LOCALE, {
          dateStyle: 'long',
          timeStyle: 'short',
        })}.{/if} <button type="button" class="link" onclick={() => open(info.source)}>Open on Quarry</button>
    </p>
    {#if !info.source.startsWith('quarry:run/')}<p>
        <button type="button" onclick={() => run(info.source.split('#')[0])}>Run again on Quarry</button>
      </p>{/if}
    {#if info.elsewhere}<p class="warn">This query is about {info.database}, not about the wiki of this task.</p>{/if}
    {#if info.days > 30}<p class="warn">
        This result is {info.days} days old. Run the query again on Quarry for a current list.
      </p>{/if}
    {#if !table}<p>This query did not return a table.</p>{:else}
      {#if info.tables.length > 1}<label>
          Table<select bind:value={v.table} onchange={() => (v.page = table.page)}>
            {#each info.tables as t, i}<option value={i}>{i + 1}: {t.columns.join(', ')}</option>{/each}
          </select>
        </label>{/if}
      <p>{table.rows.toLocaleString(LOCALE)} rows</p>
      <label>
        Column with the page<select bind:value={v.page}>
          {#if !table.page}<option value="">Choose a column</option>{/if}{#each table.columns as c}<option value={c}>
              {c}
            </option>{/each}
        </select>
      </label>
      <label>
        What to do with the results?<select bind:value={v.mode}>
          <option value="add">Add to the list</option><option value="keep">Keep only these in the list</option><option
            value="drop"
          >
            Remove from the list
          </option>
        </select>
      </label>
      <p><button class="main" disabled={shared.busy || !v.page} onclick={fetchList}>Get list</button></p>
      {#if v.mode === 'add' && others.length}<p class="muted">
          You can use the other columns in your edits, for example as the value of a template parameter:
        </p>
        <p>
          {#each others as c}<code>%%quarry:{c.toLowerCase()}%%</code>
          {/each}
        </p>{/if}
    {/if}
  </div>
{/if}
<details>
  <summary>Make a query for Quarry</summary>
  {#if aiOn()}
    <form
      onsubmit={(e) => {
        e.preventDefault();
        write(false);
      }}
    >
      <label>
        Describe what you are looking for<textarea
          rows="3"
          bind:value={wish}
          placeholder="For example: articles about Belgian politicians without an image, longest first"
          required></textarea>
      </label>
      <p class="row">
        {#if asking}<span role="status">The AI is writing the query…</span><button
            type="button"
            onclick={() => call('chat_stop', { chat })}
          >
            Stop
          </button>
        {:else}<button class:main={!made}>Have the AI write a query</button>{#if told && made}<button
              type="button"
              disabled={!wish.trim()}
              onclick={() => write(true)}
            >
              Have the AI change this query
            </button>{/if}{/if}
      </p>
    </form>
    {#if told}
      <div class="told" dir="auto">
        <p>{told.explanation}</p>
        {#if told.doubts}<p>{told.doubts}</p>{/if}
      </div>
      {#each told.notes as n}<p class="warn">{tm(n)}</p>{/each}
      <p class="muted">{tm(told.usage)}</p>
    {/if}
    <h3 class="or">Or choose a ready-made query</h3>
  {/if}
  <form onsubmit={make}>
    <label>Articles in the category<input bind:value={q.category} oninput={() => (made = null)} required /></label>
    <label>
      Which articles?<select
        bind:value={q.kind}
        onchange={() => {
          q.value = kind[3] ?? '';
          made = null;
        }}
      >
        {#each KINDS as [k, n]}<option value={k}>{n}</option>{/each}
      </select>
    </label>
    {#if kind[2]}<label>
        {kind[2]}<input
          bind:value={q.value}
          type={q.kind === 'template' ? 'text' : 'number'}
          min="1"
          oninput={() => (made = null)}
          required
        />
      </label>{/if}
    <p><button>Make query</button></p>
  </form>
  {#if made}
    <label>Query<textarea class="mono" rows="10" readonly={!told} bind:value={made[1]}></textarea></label>
    <p class="row">
      <button class="main" onclick={() => run('')}>Run on Quarry</button><button onclick={copy}>Copy query</button>
    </p>
    {#if told}<p class="muted">
        Check the query first: the AI can make mistakes. Quarry opens in a separate window with the query filled in for {made[0]}.
        You log in there with your Wikimedia account and start it yourself.
      </p>
    {:else}<p class="muted">
        Quarry opens in a separate window with the query filled in for {made[0]}. You log in there with your Wikimedia
        account and start it yourself. Subcategories are not included.
      </p>{/if}
  {/if}
</details>

<style>
  label {
    display: block;
    margin-top: 9px;
  }
  p {
    margin-top: 9px;
    font-size: 14px;
  }
  h3 {
    font-size: 15px;
    margin: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .result {
    margin-top: 14px;
    padding-top: 12px;
    border-top: 1px solid var(--edge);
  }
  .description {
    white-space: pre-line;
    max-height: 6em;
    overflow: auto;
  }
  .warn {
    font-weight: 600;
  }
  .told p {
    white-space: pre-line;
  }
  .or {
    margin-top: 18px;
  }
  details {
    margin-top: 16px;
  }
  summary {
    cursor: pointer;
  }
  code {
    white-space: nowrap;
    margin-inline-end: 6px;
  }
</style>
