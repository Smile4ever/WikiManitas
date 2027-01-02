<script>
  import { tm } from './i18n.js';
  import { fileText } from './filetext.js';
  import { PHONE } from './phone.js';
  import { untrack } from 'svelte';
  import { call, runCommand, shared, say } from './shared.svelte.js';
  import Dump from './Dump.svelte';
  import Quarry from './Quarry.svelte';
  import Table from './Table.svelte';
  import Fold from './Fold.svelte';
  import TitleInput from './TitleInput.svelte';
  import { tabWiki } from './tabs.svelte.js';
  let { task, tasks, reload, edits, next, start: startTask, view, stored, search = '', source: from = null } = $props();
  const SOURCES = [
    ['category', 'Category', 'Name of the category'],
    ['problemlist', 'Problem list (wiki page)', ''],
    ['quarry', 'Query on Quarry', ''],
    ['petscan', 'Query on PetScan', 'PSID or address of the query'],
    ['pagepile', 'List on PagePile', 'Number or address of the list'],
    ['wikidata', 'Query on Wikidata', ''],
    ['random', 'Random articles', ''],
    ['search', 'Search', 'For example insource:"currently"'],
    ['template', 'Pages with a template', 'Name of the template'],
    ['whatlinkshere', 'Links to a page', 'Page title'],
    ['links', 'Links on a page', 'Page title'],
    ['redirects', 'Redirects to a page', 'Page title'],
    ['fileusage', 'Pages with a file', 'Name of the file'],
    ['external_links', 'External link', 'For example *.example.org'],
    ['contributions', 'Contributions of a user', 'Username'],
    ['prefix', 'Titles starting with', 'Start of the title'],
    ['special', 'Wikipedia maintenance list', ''],
    ['watchlist', 'My watchlist', ''],
    ['updated', 'New pages', ''],
    ['title_search', 'Titles containing', 'Word in the title'],
    ['all', 'All pages', ''],
    ['all_redirects', 'All redirects', ''],
    ['protected', 'Protected pages', ''],
    ['disambiguation', 'Disambiguation pages', ''],
    ['without_langlinks', 'Pages without links to other languages', ''],
    ['property', 'Pages with a property', 'For example noindex'],
    ['here_redirects', 'Links to a page, also through redirects', 'Page title'],
    ['links_red', 'Red links on a page', 'Page title'],
    ['links_blue', 'Links on a page to existing pages', 'Page title'],
    ['page_categories', 'Categories of a page', 'Page title'],
    ['page_visible', 'Categories of a page, without hidden ones', 'Page title'],
    ['page_hidden', 'Hidden categories of a page', 'Page title'],
    ['page_files', 'Files on a page', 'Page title'],
    ['page_templates', 'Templates on a page', 'Page title'],
    ['users', 'Users', ''],
    ['new_files', 'New files', ''],
    ['random_redirects', 'Random redirects', ''],
    ['checkwiki', 'Errors from Check Wikipedia', ''],
    ['web', 'Links on any web page', ''],
    ['websearch', 'Google, Bing or DuckDuckGo', ''],
    ['recent', 'Recent changes', ''],
    ['dump', 'Database dump', ''],
    ['table', 'Table of your own (CSV)', ''],
    ['typos', 'Pages with likely spelling mistakes', ''],
  ];
  /** @type {[name: string, kinds: string[]][]} */
  const GROUPS = [
    [
      'By subject or title',
      [
        'category',
        'search',
        'title_search',
        'prefix',
        'random',
        'all',
        'without_langlinks',
        'disambiguation',
        'property',
      ],
    ],
    ['By links and use', ['template', 'whatlinkshere', 'here_redirects', 'redirects', 'fileusage', 'external_links']],
    [
      'What is on a page',
      [
        'links',
        'links_red',
        'links_blue',
        'page_categories',
        'page_visible',
        'page_hidden',
        'page_files',
        'page_templates',
      ],
    ],
    [
      'Lists and edits',
      [
        'problemlist',
        'special',
        'watchlist',
        'contributions',
        'updated',
        'recent',
        'protected',
        'all_redirects',
        'random_redirects',
        'new_files',
        'users',
        'checkwiki',
        'typos',
      ],
    ],
    ['Queries and files', ['wikidata', 'quarry', 'petscan', 'pagepile', 'table', 'dump', 'web', 'websearch']],
  ];
  const SPACES = [
    [0, 'Articles'],
    [1, 'Talk'],
    [2, 'Users'],
    [4, 'Wikipedia'],
    [6, 'Files'],
    [10, 'Templates'],
    [12, 'Help'],
    [14, 'Categories'],
    [100, 'Portals'],
    [828, 'Modules'],
  ];
  const SPECIAL = [
    ['Lonelypages', 'Orphaned pages'],
    ['Uncategorizedpages', 'Pages without category'],
    ['Deadendpages', 'Pages without links'],
    ['DoubleRedirects', 'Double redirects'],
    ['BrokenRedirects', 'Broken redirects'],
    ['Shortpages', 'Short pages'],
    ['Ancientpages', 'Pages not edited for a long time'],
    ['Longpages', 'Long pages'],
    ['Fewestrevisions', 'Pages with few edits'],
    ['Withoutinterwiki', 'Pages without links to other languages'],
    ['Wantedcategories', 'Wanted categories'],
    ['Wantedtemplates', 'Wanted templates'],
    ['Wantedfiles', 'Wanted files'],
    ['Unusedcategories', 'Unused categories'],
    ['Unusedtemplates', 'Unused templates'],
    ['Unusedimages', 'Unused files'],
    ['Uncategorizedcategories', 'Categories without category'],
    ['Uncategorizedtemplates', 'Templates without category'],
    ['Uncategorizedimages', 'Files without category'],
  ];
  const STATUS = {
    waiting: 'Waiting',
    ready: 'To review',
    trial: 'Approved (test)',
    published: 'Published',
    reverted: 'Reverted',
    rejected: 'Rejected',
    skipped: 'Skipped',
    error: 'Error',
  };
  const wiki = tabWiki();
  // Sources that ask for a page, and the namespace of that page.
  const TITLES = {
    category: 14,
    template: 10,
    whatlinkshere: 0,
    links: 0,
    redirects: 0,
    fileusage: 6,
    here_redirects: 0,
    links_red: 0,
    links_blue: 0,
    page_categories: 0,
    page_visible: 0,
    page_hidden: 0,
    page_files: 0,
    page_templates: 0,
  };
  // These lists can begin further on.
  const FROM = ['all', 'all_redirects', 'protected', 'without_langlinks'];
  let talkToo = $state(false),
    pattern = $state('');
  let v = $state({
    kind: untrack(() => search) ? 'search' : 'category',
    value: untrack(() => search),
    spaces: [0],
    max: 1000,
    depth: 0,
    mode: 'add',
    ...untrack(() => from && { kind: from.kind, value: from.value, spaces: from.spaces, depth: from.depth }),
  });
  const spacesNow = $derived([
    ...new Set((v.spaces.length ? v.spaces : [0]).flatMap((n) => (talkToo ? [n, n | 1] : [n]))),
  ]);
  let combo = $state({ others: null, mode: 'keep' });
  let per = $state(500);
  const others = $derived(tasks.filter((t) => t.id !== task.id));
  let special = $state('Lonelypages');
  let paste = $state('');
  let filter = $state('');
  let titles = $state([]);
  const source = $derived(SOURCES.find((b) => b[0] === v.kind));
  const total = $derived(Object.values(task.counts).reduce((a, b) => a + b, 0));

  $effect(() => {
    task.counts;
    let old = false;
    call('pages', { id: task.id, statuses: ['waiting'] }).then((r) => {
      if (!old) titles = r ?? [];
    });
    return () => {
      old = true;
    };
  });
  // What the last removal took out of this list, until it is put back.
  let removed = $state(0);
  $effect(() => {
    task.counts;
    let old = false;
    call('list_removed', { id: task.id }).then((r) => {
      if (!old) removed = r ?? 0;
    });
    return () => {
      old = true;
    };
  });
  async function make(e) {
    e.preventDefault();
    const fine = await runCommand('list_build', {
      id: task.id,
      kind: v.kind,
      value: v.kind === 'special' ? special : v.kind === 'web' ? `${v.value.trim()}\n${pattern}` : v.value,
      spaces: spacesNow.join('|'),
      max: v.max,
      depth: v.depth,
      mode: total ? v.mode : 'add',
    });
    // What the list was made from; for a new task this becomes the name.
    const what =
      v.kind === 'special'
        ? SPECIAL.find((x) => x[0] === special)[1]
        : asks && v.kind !== 'wikidata' && v.value.trim()
          ? `${source[1]}: ${v.value.trim()}`
          : source[1];
    reload(fine && what, { kind: v.kind, value: v.value });
  }
  async function pasteList(mode = 'add') {
    const r = await call('list_paste', { id: task.id, text: paste, mode });
    if (r) {
      say(r);
      paste = '';
      reload('titles');
    }
  }
  /** The titles come in the field first, so you see what you add. */
  async function readFile(e) {
    const f = e.target.files[0];
    e.target.value = '';
    if (f) paste = [paste.trimEnd(), (await fileText(f)).trim()].filter(Boolean).join('\n');
  }
  async function instruction(cmd, args = {}) {
    const r = await call(cmd, { id: task.id, ...args });
    if (r) {
      say(r);
      reload();
    }
  }
  let pl = $state({ title: '', heading: '' });
  // An address on Quarry pasted as a problem list goes to the right form.
  let start = $state('');
  const toQuarry = () => {
    if (/^quarry:|quarry\.[^/]+\/(query|run|history)\/\d/.test(pl.title.trim())) {
      start = pl.title.trim();
      pl.title = '';
      v.kind = 'quarry';
    }
  };
  let previousTask = null;
  $effect(() => {
    if (task.id !== previousTask) {
      previousTask = task.id;
      const q = task.problemlist.startsWith('quarry:');
      start = '';
      pl = q ? { title: '', heading: '' } : { title: task.problemlist, heading: task.problem_heading };
      if (task.problemlist) v.kind = q ? 'quarry' : 'problemlist';
    }
  });
  async function loadProblemlist(e) {
    e?.preventDefault();
    const fine = await runCommand('problemlist_load', {
      id: task.id,
      title: pl.title,
      heading: pl.heading,
      mode: 'add',
    });
    reload(fine && 'problemlist', { kind: 'problemlist', value: pl.title });
  }
  // These sources accept several names at once.
  const SEVERAL = [
    'category',
    'template',
    'whatlinkshere',
    'links',
    'redirects',
    'fileusage',
    'contributions',
    'prefix',
    'title_search',
    'here_redirects',
    'links_red',
    'links_blue',
    'page_categories',
    'page_visible',
    'page_hidden',
    'page_files',
    'page_templates',
  ];
  async function one(cmd, t) {
    if ((await call(cmd, { id: t.id })) !== undefined) reload();
  }
  async function talk(to) {
    if (await runCommand('list_talk', { id: task.id, talk: to })) reload();
  }
  const spaced = $derived(
    !['problemlist', 'wikidata', 'quarry', 'petscan', 'pagepile', 'table', 'websearch'].includes(v.kind),
  );
  let engine = $state('duckduckgo'),
    words = $state('');
  async function takeResults() {
    if (await runCommand('websearch_take', { id: task.id })) reload(words.trim() || source[1]);
  }
  let which = $state('spaces');
  const choosing = async (preserve) => {
    if (await runCommand('list_choose', { id: task.id, what: which, spaces: spacesNow, preserve })) reload();
  };
  let format = $state('list');
  // Kinds with a field for the value; the others can still hold what you typed for another source.
  const asks = $derived(!!source[2] || FROM.includes(v.kind) || ['users', 'checkwiki', 'web'].includes(v.kind));
  let find = $state('');
  const seen = $derived(
    titles.filter((t) => `${t.title} ${t.problem_note}`.toLowerCase().includes(find.trim().toLowerCase())),
  );
  async function filtering(preserve, pattern = filter) {
    const r = await call('list_filter', { id: task.id, pattern, preserve });
    if (r) {
      say(r);
      reload();
    }
  }
</script>

<div class="columns">
  <div>
    <h2>Get pages</h2>
    <label>
      Source<select bind:value={v.kind}>
        {#each GROUPS as [group, kinds]}<optgroup label={group}>
            {#each kinds.filter((k) => !PHONE || !['dump', 'websearch'].includes(k)) as k}<option value={k}>
                {SOURCES.find((x) => x[0] === k)[1]}
              </option>{/each}
          </optgroup>{/each}
      </select>
    </label>
    {#if spaced}<fieldset>
        <legend>Namespaces</legend>
        {#each SPACES as [n, name]}<label class="checkrow">
            <input type="checkbox" value={n} bind:group={v.spaces} />
            {name}
          </label>{/each}
        <label class="checkrow"><input type="checkbox" bind:checked={talkToo} /> Also their talk pages</label>
      </fieldset>{/if}
    {#if v.kind === 'problemlist'}
      <form onsubmit={loadProblemlist}>
        <label>Wiki page with the list<input bind:value={pl.title} oninput={toQuarry} required /></label>
        <label>Only under this heading (optional)<input bind:value={pl.heading} /></label>
        <p>
          <button class="main" disabled={shared.busy}>
            {task.problemlist && !task.problemlist.startsWith('quarry:') ? 'Update list' : 'Get list'}
          </button>
        </p>
        <p class="muted">
          The app takes the first link of each list line or table row. You see the rest of the line as a description
          when reviewing.
        </p>
      </form>
      {#if task.problemlist && !task.problemlist.startsWith('quarry:')}
        <h2>Finished pages on {task.problemlist}</h2>
        <p class="row">
          <button
            disabled={shared.busy || !task.counts.published}
            onclick={() => instruction('problemlist_finish', { strike: false })}
          >
            Remove from the list
          </button><button
            disabled={shared.busy || !task.counts.published}
            onclick={() => instruction('problemlist_finish', { strike: true })}
          >
            Strike through
          </button>
        </p>
        <p class="muted">
          Applies to pages you published in this task. You get a proposal that you still approve yourself.
        </p>
      {/if}
    {:else if v.kind === 'quarry'}<Quarry {task} {start} ready={() => reload(source[1])} />
    {:else if v.kind === 'table'}{#key task.id}<Table {task} ready={(fine) => reload(fine && source[1])} />{/key}
    {:else if v.kind === 'dump'}<Dump
        task={task.id}
        spaces={spacesNow}
        {edits}
        {stored}
        ready={() => reload(source[1])}
      />
    {:else if v.kind === 'websearch'}
      <form
        onsubmit={(e) => {
          e.preventDefault();
          runCommand('websearch_open', { id: task.id, engine, words });
        }}
      >
        <label>
          Search engine<select bind:value={engine}>
            <option value="duckduckgo">DuckDuckGo</option><option value="google">Google</option><option value="bing">
              Bing
            </option>
          </select>
        </label>
        <label>Search for<input bind:value={words} required /></label>
        <p class="row">
          <button class="main" disabled={shared.busy}>Open the search</button><button
            type="button"
            disabled={shared.busy}
            onclick={takeResults}
          >
            Add the pages from the window
          </button>
        </p>
        <p class="muted">
          The app searches on this wiki only, in a separate window. For more results, go to the next page there and add
          the pages again.
        </p>
      </form>{:else}
      <form onsubmit={make}>
        {#if v.kind === 'special'}<label>
            List<select bind:value={special}>
              {#each SPECIAL as [k, n]}<option value={k}>{n}</option>{/each}
            </select>
          </label>{/if}
        {#if v.kind === 'wikidata'}<label>
            Conditions or SPARQL<textarea
              rows="3"
              class="mono"
              bind:value={v.value}
              placeholder="P31=Q5; P27=Q145; P18="
              required></textarea>
          </label>
          <p class="muted">
            P27=Q145 finds that value, P31*=Q5 also subclasses, P18= finds articles without that property. This example
            gives British people without an image.
          </p>{/if}
        {#if source[2]}<label>
            {source[1]}{#if v.kind in TITLES}{#key v.kind}<TitleInput
                  bind:value={v.value}
                  {wiki}
                  space={TITLES[v.kind]}
                  several
                  placeholder={source[2]}
                  required
                />{/key}{:else}<input bind:value={v.value} placeholder={source[2]} required />{/if}
          </label>{/if}
        {#if FROM.includes(v.kind)}<label>Start at this title (optional)<input bind:value={v.value} /></label>{/if}
        {#if v.kind === 'petscan' || v.kind === 'pagepile'}<p class="muted">
            You choose the namespaces there. Items on Wikidata become the pages of this wiki. The app refuses a list for
            another wiki.
          </p>{/if}
        {#if v.kind === 'users'}<label>Name starts with (optional)<input bind:value={v.value} /></label>{/if}
        {#if v.kind === 'checkwiki'}<label>
            Number of the error<input inputmode="numeric" bind:value={v.value} placeholder="16" required />
          </label>
          <p class="muted">The numbers are on checkwiki.toolforge.org.</p>{/if}
        {#if v.kind === 'typos'}<label>Wiki page with &lt;Typo&gt; rules<input bind:value={v.value} required /></label>
          <p class="muted">
            The app searches the wiki for wrong words from this spelling list. It takes other words every time, so do it
            again for more pages.
          </p>{/if}
        {#if v.kind === 'web'}<label>
            Address<input type="url" bind:value={v.value} placeholder="https://" required />
          </label>
          <label>Pattern (regex, optional)<input class="mono" bind:value={pattern} spellcheck="false" /></label>
          <p class="muted">
            Without a pattern the app takes the links to this wiki. With a pattern it takes the first group, for example
            &lt;td&gt;(.*?)&lt;/td&gt;.
          </p>{/if}
        {#if SEVERAL.includes(v.kind)}<p class="muted">Several at once? Put | between them.</p>{/if}
        <div class="two">
          <label>At most<input type="number" min="1" max="1000000" bind:value={v.max} required /></label>
          {#if v.kind === 'category'}<label>
              Subcategory levels<input type="number" min="0" max="100" bind:value={v.depth} required />
            </label>{/if}
        </div>
        {#if total && v.kind !== 'typos'}<label>
            What to do with the results?<select bind:value={v.mode}>
              <option value="add">Add to the list</option><option value="keep">
                Keep only these in the list
              </option><option value="drop">Remove from the list</option>
            </select>
          </label>{/if}
        <p><button class="main" disabled={shared.busy}>Get</button></p>
      </form>{/if}
    <h2>Paste titles</h2>
    <label>One per line, also as [[link]] or URL<textarea rows="4" bind:value={paste}></textarea></label>
    <p class="row">
      <button disabled={!paste.trim()} onclick={() => pasteList()}>Add</button>{#if total}<button
          disabled={!paste.trim() || shared.busy}
          onclick={() => pasteList('keep')}
        >
          Keep only these
        </button><button disabled={!paste.trim() || shared.busy} onclick={() => pasteList('drop')}>
          Remove these
        </button>{/if}<label class="file">
        Open a text file<input type="file" accept=".txt,.csv,.tsv,.list" onchange={readFile} />
      </label>
    </p>
    <Fold heading="Filter list" open={removed > 0}>
      <label>Title contains (regex)<input bind:value={filter} /></label>
      <p class="row">
        <button disabled={!filter || shared.busy} onclick={() => filtering(true)}>Keep only these</button><button
          disabled={!filter || shared.busy}
          onclick={() => filtering(false)}
        >
          Remove these
        </button><button disabled={!total || shared.busy} onclick={() => filtering(false, '')}>Empty the list</button>
      </p>
      <label>
        Waiting pages<select bind:value={which}>
          <option value="spaces" disabled={!spaced}>In the namespaces ticked above</option><option value="missing">
            That do not exist
          </option><option value="redirects">That are redirects</option>
        </select>
      </label>
      <p class="row">
        <button
          disabled={!task.counts.waiting || shared.busy || (which === 'spaces' && !spaced)}
          onclick={() => choosing(true)}
        >
          Keep only these
        </button><button
          disabled={!task.counts.waiting || shared.busy || (which === 'spaces' && !spaced)}
          onclick={() => choosing(false)}
        >
          Remove these
        </button>
      </p>
      {#if removed}<p>
          <button disabled={shared.busy} onclick={() => instruction('list_restore')}>
            Put back removed pages ({removed})
          </button>
        </p>{/if}
      <p class="muted">Pages already reviewed stay in the log.</p>
    </Fold>
    <Fold heading="Talk pages and redirects">
      <p class="row">
        <button disabled={!task.counts.waiting || shared.busy} onclick={() => talk(true)}>
          Replace by their talk pages
        </button><button disabled={!task.counts.waiting || shared.busy} onclick={() => talk(false)}>
          Replace talk pages by their pages
        </button><button
          disabled={!task.counts.waiting || shared.busy}
          onclick={async () => {
            if (await runCommand('list_targets', { id: task.id })) reload();
          }}
        >
          Replace redirects by their targets
        </button>
      </p>
    </Fold>
    <Fold heading="Sort, split and export">
      <p class="row">
        <button disabled={!total || shared.busy} onclick={() => instruction('list_sort')}>
          Sort alphabetically
        </button><button disabled={!total || shared.busy} onclick={() => instruction('list_reverse')}>
          Reverse order
        </button>
      </p>
      {#if !PHONE}<p class="row below">
          <label>
            File format<select bind:value={format}>
              <option value="list">Wiki links</option><option value="titles">Plain titles</option><option value="csv">
                Table (CSV)
              </option>
            </select>
          </label><button disabled={!total} onclick={() => instruction('exportfile', { what: format })}>
            Export list
          </button>
        </p>{/if}
      <p class="row below">
        <label>Pages per part<input type="number" min="1" bind:value={per} /></label><button
          disabled={(task.counts.waiting ?? 0) <= per || shared.busy}
          onclick={async () => {
            if (await stored()) instruction('list_split', { per: per || 500 });
          }}
        >
          Split into tasks
        </button>
      </p>
      <p>
        <button
          disabled={!task.counts.waiting || shared.busy}
          onclick={() => runCommand('list_purge', { id: task.id })}
        >
          Refresh these pages on the wiki
        </button>
      </p>
      <p class="muted">
        The wiki then builds the pages again, for instance after a change in a template. Their text stays the same.
      </p>
    </Fold>
    {#if others.length}
      <Fold heading="Compare with another task">
        <label>
          Other task<select bind:value={combo.others}>
            {#each others as t}<option value={t.id}>{t.name}</option>{/each}
          </select>
        </label>
        <label>
          What to do?<select bind:value={combo.mode}>
            <option value="keep">Keep only pages that are also in it</option><option value="drop">
              Remove pages that are in it
            </option><option value="add">Add all its pages</option>
          </select>
        </label>
        <p>
          <button
            disabled={!combo.others || shared.busy}
            onclick={() => instruction('list_combine', { others: combo.others, mode: combo.mode })}
          >
            Compare
          </button>
        </p>
      </Fold>
    {/if}
  </div>
  <div>
    <h2>{total} pages in this task</h2>
    <dl>
      {#each Object.entries(STATUS) as [k, n]}{#if task.counts[k]}<dt>
            {#if k === 'waiting'}{n}{:else}<button class="link" onclick={() => view(k)}>{n}</button>{/if}
          </dt>
          <dd>{task.counts[k]}</dd>{/if}{/each}
    </dl>
    {#if !total}<p class="muted">The list is still empty. Get pages from a source, or paste titles.</p>{/if}
    {#if startTask}
      <p><button class="main" disabled={shared.busy || !!shared.scheduled} onclick={startTask}>Start task</button></p>
      <p class="muted">
        {shared.busy || shared.scheduled
          ? 'Wait until the running task is finished, or stop it first.'
          : 'First you get proposals. Nothing is published until you approve it.'}
      </p>
    {:else if total}<p>
        <button class="main" onclick={next}>{edits ? 'Continue to reviewing' : 'Choose edits'}</button>
      </p>{/if}
    {#if titles.length}
      <h2>Next in the list</h2>
      {#if titles.length > 12}<input
          class="find"
          aria-label="Search in the list"
          placeholder="Search in the list"
          bind:value={find}
        />{/if}
      <ul class="titles">
        {#each seen as t (t.id)}<li data-page={t.title}>
            <span dir="auto">
              {t.title}{t.problem_note ? `: ${t.problem_note}` : ''}{t.reason ? ` (${tm(t.reason)})` : ''}
            </span>
            <button
              class="minor"
              disabled={shared.busy || t.id === titles[0].id}
              title="Move to the front"
              aria-label="Move {t.title} to the front"
              onclick={() => one('list_first', t)}
            >
              ↑
            </button><button
              class="minor"
              disabled={shared.busy || t.id === titles.at(-1).id}
              title="Move to the end"
              aria-label="Move {t.title} to the end"
              onclick={() => one('list_last', t)}
            >
              ↓
            </button><button
              class="minor"
              disabled={shared.busy}
              title="Remove from the list"
              aria-label="Remove {t.title} from the list"
              onclick={() => one('list_remove', t)}
            >
              ×
            </button>
          </li>{/each}
      </ul>
      {#if (task.counts.waiting ?? 0) > titles.length}<p class="muted">
          And {task.counts.waiting - titles.length} more.
        </p>{/if}
    {/if}
  </div>
</div>

<style>
  .columns {
    display: grid;
    grid-template-columns: minmax(300px, 460px) 1fr;
    gap: 36px;
    padding: 6px 20px 24px;
  }
  h2 {
    font-size: 16px;
    margin: 16px 0 2px;
  }
  label {
    display: block;
    margin-top: 9px;
  }
  fieldset {
    border: 0;
    padding: 0;
    margin: 10px 0 0;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 4px 12px;
  }
  legend {
    padding: 0;
  }
  .checkrow {
    display: flex;
    margin-top: 3px;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  p {
    margin-top: 9px;
    font-size: 14px;
  }
  .below {
    align-items: end;
  }
  dl {
    display: grid;
    grid-template-columns: max-content auto;
    gap: 2px 18px;
    margin: 6px 0;
  }
  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
  }
  .titles {
    list-style: none;
    margin: 6px 0;
    padding: 0;
    max-width: 620px;
    font-size: 14px;
  }
  .titles li {
    display: flex;
    gap: 4px;
    align-items: center;
    padding-inline-start: 8px;
    border-radius: 5px;
  }
  .titles li:hover {
    background: var(--calm);
  }
  .titles span {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .minor {
    padding: 0 8px;
    border-color: transparent;
    background: none;
    color: var(--muted);
  }
  .minor:is(:hover, :focus-visible):not(:disabled) {
    border-color: var(--edge);
    color: inherit;
  }
  .find {
    max-width: 320px;
    margin-top: 6px;
  }
  @container screen (max-width: 860px) {
    .columns {
      grid-template-columns: 1fr;
    }
  }
</style>
