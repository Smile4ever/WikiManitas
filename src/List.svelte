<script>
  import { tm } from './i18n.js';
  import { call, runCommand, shared, say } from './shared.svelte.js';
  import Dump from './Dump.svelte';
  import Quarry from './Quarry.svelte';
  let { task, tasks, reload, edits, next } = $props();
  const SOURCES = [
    ['category', 'Category', 'Name of the category'], ['problemlist', 'Problem list (wiki page)', ''], ['quarry', 'Query on Quarry', ''], ['wikidata', 'Query on Wikidata', ''], ['random', 'Random articles', ''], ['search', 'Search', 'For example insource:"momenteel"'],
    ['template', 'Pages with a template', 'Name of the template'], ['whatlinkshere', 'Links to a page', 'Page title'],
    ['links', 'Links on a page', 'Page title'], ['external_links', 'External link', 'For example *.example.org'],
    ['contributions', 'Contributions of a user', 'Username'], ['prefix', 'Titles starting with', 'Start of the title'],
    ['special', 'Wikipedia maintenance list', ''], ['watchlist', 'My watchlist', ''], ['updated', 'New pages', ''], ['recent', 'Recent changes', ''], ['dump', 'Database dump', ''],
  ];
  const SPACES = [[0, 'Articles'], [1, 'Talk'], [4, 'Wikipedia'], [6, 'Files'], [10, 'Templates'], [14, 'Categories'], [100, 'Portals']];
  const SPECIAL = [['Lonelypages', 'Orphaned pages'], ['Uncategorizedpages', 'Pages without category'], ['Deadendpages', 'Pages without links'], ['DoubleRedirects', 'Double redirects'], ['BrokenRedirects', 'Broken redirects'], ['Shortpages', 'Short pages'], ['Ancientpages', 'Pages not edited for a long time']];
  const STATUS = { waiting: 'Waiting', ready: 'To review', trial: 'Approved (test)', published: 'Published', reverted: 'Reverted', rejected: 'Rejected', skipped: 'Skipped', error: 'Error' };
  let v = $state({ kind: 'category', value: '', spaces: [0], max: 1000, depth: 0, mode: 'add' });
  let combo = $state({ others: null, mode: 'keep' });
  let per = $state(500);
  const others = $derived(tasks.filter((t) => t.id !== task.id));
  let special = $state('Lonelypages');
  let paste = $state('');
  let filter = $state('');
  let titles = $state([]);
  const source = $derived(SOURCES.find((b) => b[0] === v.kind));
  const total = $derived(Object.values(task.counts).reduce((a, b) => a + b, 0));

  $effect(() => { task.counts; call('pages', { id: task.id, status: 'waiting' }).then((r) => (titles = r ?? [])); });
  // What the last removal took out of this list, until it is put back.
  let removed = $state(0);
  $effect(() => { task.counts; call('list_removed', { id: task.id }).then((r) => (removed = r ?? 0)); });
  async function make(e) {
    e.preventDefault();
    await runCommand('list_build', { id: task.id, kind: v.kind, value: v.kind === 'special' ? special : v.value, spaces: (v.spaces.length ? v.spaces : [0]).join('|'), max: v.max, depth: v.depth, mode: v.mode });
    // What the list was made from; for a new task this becomes the name.
    const what = v.kind === 'special' ? SPECIAL.find((x) => x[0] === special)[1] : source[1] && v.kind !== 'wikidata' ? `${source[1]}: ${v.value.trim()}` : source[1];
    reload(what);
  }
  async function pasteList() { const r = await call('list_paste', { id: task.id, text: paste }); if (r) { say(r); paste = ''; reload('titles'); } }
  async function instruction(cmd, args = {}) { const r = await call(cmd, { id: task.id, ...args }); if (r) { say(r); reload(); } }
  let pl = $state({ title: '', heading: '' });
  // An address on Quarry pasted as a problem list goes to the right form.
  let start = $state('');
  const toQuarry = () => { if (/^quarry:|quarry\.[^/]+\/(query|run|history)\/\d/.test(pl.title.trim())) { start = pl.title.trim(); pl.title = ''; v.kind = 'quarry'; } };
  let previousTask = null;
  $effect(() => { if (task.id !== previousTask) { previousTask = task.id; const q = task.problemlist.startsWith('quarry:'); start = ''; pl = q ? { title: '', heading: '' } : { title: task.problemlist, heading: task.problem_heading }; if (task.problemlist) v.kind = q ? 'quarry' : 'problemlist'; } });
  async function loadProblemlist(e) { e?.preventDefault(); await runCommand('problemlist_load', { id: task.id, title: pl.title, heading: pl.heading, mode: 'add' }); reload(pl.title.trim()); }
  async function filtering(preserve, pattern = filter) { const r = await call('list_filter', { id: task.id, pattern, preserve }); if (r) { say(r); reload(); } }
</script>

<div class="columns">
  <div>
    <h2>Get pages</h2>
      <label>Source<select bind:value={v.kind}>{#each SOURCES as [k, n]}<option value={k}>{n}</option>{/each}</select></label>
      {#if !['problemlist', 'wikidata', 'quarry'].includes(v.kind)}<fieldset><legend>Namespaces</legend>
        {#each SPACES as [n, name]}<label class="checkrow"><input type="checkbox" value={n} bind:group={v.spaces} /> {name}</label>{/each}
      </fieldset>{/if}
    {#if v.kind === 'problemlist'}
      <form onsubmit={loadProblemlist}>
        <label>Wiki page with the list<input bind:value={pl.title} oninput={toQuarry} required /></label>
        <label>Only under this heading (optional)<input bind:value={pl.heading} /></label>
        <p><button class="main" disabled={shared.busy}>{task.problemlist && !task.problemlist.startsWith('quarry:') ? 'Update list' : 'Get list'}</button></p>
        <p class="muted">The app takes the first link of each list line or table row. You see the rest of the line as a description when reviewing.</p>
      </form>
      {#if task.problemlist && !task.problemlist.startsWith('quarry:')}
        <h2>Finished on {task.problemlist}</h2>
        <p class="row"><button disabled={shared.busy || !task.counts.published} onclick={() => instruction('problemlist_finish', { strike: false })}>Remove from the list</button><button disabled={shared.busy || !task.counts.published} onclick={() => instruction('problemlist_finish', { strike: true })}>Strike through</button></p>
        <p class="muted">Applies to pages you published in this task. You get a proposal that you still approve yourself.</p>
      {/if}
    {:else if v.kind === 'quarry'}<Quarry {task} {start} ready={() => reload(source[1])} />
    {:else if v.kind === 'dump'}<Dump task={task.id} spaces={v.spaces} ready={() => reload(source[1])} />{:else}
    <form onsubmit={make}>
      {#if v.kind === 'special'}<label>List<select bind:value={special}>{#each SPECIAL as [k, n]}<option value={k}>{n}</option>{/each}</select></label>{/if}
      {#if v.kind === 'wikidata'}<label>Conditions or SPARQL<textarea rows="3" class="mono" bind:value={v.value} placeholder="P31=Q5; P27=Q31; P18=" required></textarea></label>
        <p class="muted">P27=Q31 finds that value, P31*=Q5 also subclasses, P18= finds articles without that property. This example gives Belgians without an image.</p>{/if}
      {#if source[2]}<label>{source[1]}<input bind:value={v.value} placeholder={source[2]} required /></label>{/if}
      <div class="two">
        <label>At most<input type="number" min="1" max="100000" bind:value={v.max} required /></label>
        {#if v.kind === 'category'}<label>Subcategory levels<input type="number" min="0" max="10" bind:value={v.depth} required /></label>{/if}
      </div>
      <label>What to do with the results?<select bind:value={v.mode}><option value="add">Add to the list</option><option value="keep">Keep only these in the list</option><option value="drop">Remove from the list</option></select></label>
      <p><button class="main" disabled={shared.busy}>Get</button></p>
    </form>{/if}
    <h2>Paste titles</h2>
    <label>One per line, also as [[link]] or URL<textarea rows="4" bind:value={paste}></textarea></label>
    <p><button disabled={!paste.trim()} onclick={pasteList}>Add</button></p>
    <h2>Filter list</h2>
    <label>Title contains (regex)<input bind:value={filter} /></label>
    <p class="row"><button disabled={!filter || shared.busy} onclick={() => filtering(true)}>Keep only these</button><button disabled={!filter || shared.busy} onclick={() => filtering(false)}>Remove these</button><button disabled={!total || shared.busy} onclick={() => filtering(false, '')}>Empty the list</button></p>
    {#if removed}<p><button disabled={shared.busy} onclick={() => instruction('list_restore')}>Put back removed pages ({removed})</button></p>{/if}
    <p class="muted">Pages already reviewed stay in the log.</p>
    <h2>Sort list</h2>
    <p class="row"><button disabled={!total || shared.busy} onclick={() => instruction('list_sort')}>Sort alphabetically</button><button disabled={!total} onclick={() => instruction('exportfile', { what: 'list' })}>Export list</button></p>
    <p class="row below"><label>Pages per part<input type="number" min="1" bind:value={per} /></label><button disabled={(task.counts.waiting ?? 0) <= per || shared.busy} onclick={() => instruction('list_split', { per })}>Split into tasks</button></p>
    {#if others.length}
      <h2>Compare with another task</h2>
      <label>Other task<select bind:value={combo.others}>{#each others as t}<option value={t.id}>{t.name}</option>{/each}</select></label>
      <label>What to do?<select bind:value={combo.mode}><option value="keep">Keep only pages that are also in it</option><option value="drop">Remove pages that are in it</option><option value="add">Add all its pages</option></select></label>
      <p><button disabled={!combo.others || shared.busy} onclick={() => instruction('list_combine', { others: combo.others, mode: combo.mode })}>Compare</button></p>
    {/if}
  </div>
  <div>
    <h2>{total} pages in this task</h2>
    <dl>{#each Object.entries(STATUS) as [k, n]}{#if task.counts[k]}<dt>{n}</dt><dd>{task.counts[k]}</dd>{/if}{/each}</dl>
    {#if total}<p><button class="main" onclick={next}>{edits ? 'Continue to reviewing' : 'Choose edits'}</button></p>{/if}
    {#if titles.length}
      <h2>Next in the list</h2>
      <ul>{#each titles as t (t.id)}<li>{t.title}{t.problem_note ? `: ${t.problem_note}` : ''}{t.reason ? ` (${tm(t.reason)})` : ''}</li>{/each}</ul>
      {#if (task.counts.waiting ?? 0) > titles.length}<p class="muted">And {task.counts.waiting - titles.length} more.</p>{/if}
    {/if}
  </div>
</div>

<style>
  .columns { display: grid; grid-template-columns: minmax(300px, 460px) 1fr; gap: 36px; padding: 6px 20px 24px; }
  h2 { font-size: 16px; margin: 16px 0 2px; }
  label { display: block; margin-top: 9px; }
  fieldset { border: 0; padding: 0; margin: 10px 0 0; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 4px 12px; }
  legend { padding: 0; }
  .checkrow { display: flex; margin-top: 3px; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; }
  p { margin-top: 9px; font-size: 14px; }
  .below { align-items: end; }
  dl { display: grid; grid-template-columns: max-content auto; gap: 2px 18px; margin: 6px 0; }
  dd { margin: 0; font-variant-numeric: tabular-nums; }
  ul { margin: 6px 0; padding-inline-start: 20px; }
  @media (max-width: 860px) { .columns { grid-template-columns: 1fr; } }
</style>
