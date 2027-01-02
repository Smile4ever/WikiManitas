<script>
  import { asis, tm } from './i18n.js';
  import { onMount, tick, untrack } from 'svelte';
  import { aiOn, shared, say, call, inField, keyName, letter } from './shared.svelte.js';
  import { open, tabs } from './tabs.svelte.js';
  import PageFinder from './PageFinder.svelte';
  import TitleInput from './TitleInput.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Points from './Points.svelte';
  import { allRight, checkedAgain, improve as openEditor, runLong } from './assess.js';
  import { languageOf } from './wiki.js';
  import { previewPage } from './preview.js';
  import Preview from './Preview.svelte';
  let { tab: given } = $props();
  // The prop follows the visible tab, also while something here still runs. This screen keeps its own.
  const tab = untrack(() => given);
  untrack(() => {
    if (!tab.s.rows) tab.s = { text: '', source: '', links: false, rows: [], chosen: '' };
  });
  untrack(() => {
    tab.s.one ??= '';
  });
  const s = $derived(tab.s);
  // Three steps: choose the articles, check them, and improve them one by one. The last one is the list with what was found.
  const titles = $derived(
    (s.several ? s.text : s.one)
      .split('\n')
      .map((x) => x.trim())
      .filter(Boolean),
  );
  const step = $derived.by(() => {
    const now = s.step ?? (s.rows.length ? 'improve' : 'choose');
    return (now === 'improve' && !s.rows.length) || (now === 'check' && !titles.length) ? 'choose' : now;
  });
  let tasks = $state([]);
  let task = $state(null);
  /** How you choose several articles. The titles are always in the field below it. */
  const WAYS = $derived([
    ['paste', 'Paste titles'],
    ['suggest', 'Suggest pages'],
    ['source', 'From a category or Quarry'],
    ...(tasks.length ? [['task', 'Waiting pages of a task']] : []),
  ]);
  const way = $derived(WAYS.some(([k]) => k === s.way) ? s.way : 'paste');
  const row = $derived(s.rows.find((r) => r.title === s.chosen));
  // What is all right folds away below the work that is left. With nothing left it is open, unless you closed it.
  const work = $derived(s.rows.filter((r) => !r.fine)),
    done = $derived(s.rows.filter((r) => r.fine));
  const showDone = $derived(s.done ?? !work.length);
  onMount(async () => (tasks = ((await call('tasks', { wiki: tab.wiki })) ?? []).filter((t) => t.counts.waiting)));
  const added = (t) => {
    tab.s.text = [
      ...new Set([
        ...s.text
          .split('\n')
          .map((x) => x.trim())
          .filter(Boolean),
        ...t,
      ]),
    ].join('\n');
  };
  async function copyTitles() {
    added(((await call('pages', { id: task, statuses: ['waiting'] })) ?? []).map((x) => x.title));
  }
  async function fromSource() {
    const r = await runLong('assess_source', { wiki: tab.wiki, source: s.source });
    if (r) {
      added(r);
      say(`${r.length} titles added.`);
    }
  }
  const along = (x) =>
    checkedAgain(
      s.rows.find((y) => y.title === x.title),
      x,
    );
  async function check() {
    const r = await runLong('assess', { wiki: tab.wiki, titles: s.text, deadLinks: s.links });
    if (!r) return;
    tab.s.rows = r.map(along);
    tab.s.chosen = r[0]?.title ?? '';
    tab.s.step = 'improve';
    // Right on to the article that needs the most work, unless you went to another tab in the meantime.
    const first = s.rows.find((x) => !x.reason && !x.fine);
    if (first && tabs.active === tab.id) {
      tab.s.chosen = first.title;
      await improve();
    }
    say(`${r.length} articles checked.`);
  }
  /** Checks the one article you filled in, and opens it with its points. A list that was there already stays. */
  async function checkOne() {
    const r = await runLong('assess', { wiki: tab.wiki, titles: s.one, deadLinks: s.links });
    if (!r?.[0]) return;
    const x = along(r[0]),
      n = s.rows.findIndex((y) => y.title === x.title);
    if (n < 0) tab.s.rows.unshift(x);
    else tab.s.rows[n] = x;
    Object.assign(tab.s, { chosen: x.title, one: '', step: 'improve' });
    if (!x.reason && tabs.active === tab.id) await improve();
  }
  /** Several titles do not fit in the field for one. */
  function paste(e) {
    const titles = (e.clipboardData?.getData('text') ?? '')
      .split('\n')
      .map((x) => x.trim())
      .filter(Boolean);
    if (titles.length < 2) return;
    e.preventDefault();
    added(titles);
    Object.assign(tab.s, { several: true, way: 'paste' });
  }
  /** Checks one article again and keeps the points of the AI. */
  async function again() {
    const t = row.title;
    const r = await runLong('assess', { wiki: tab.wiki, titles: t, deadLinks: s.links });
    const n = tab.s.rows.findIndex((x) => x.title === t);
    if (r?.[0] && n >= 0) tab.s.rows[n] = along(r[0]);
  }
  async function questionAi() {
    const t = row.title;
    const r = await runLong('assess_ai', { wiki: tab.wiki, title: t });
    const x = tab.s.rows.find((y) => y.title === t);
    if (!r || !x) return;
    x.points = [...r.points, ...x.points.filter((p) => !p.ai)];
    say(r.note);
  }
  // The next article appears under the same button, so the second click of a double click would skip it unseen.
  const fine = (e) => {
    if (e.detail < 2) allRight(tab.s, row.title);
  };
  const MISSING = asis('Page does not exist');
  /** Takes an article that cannot be assessed out of the results, and shows the one after it. */
  function leave() {
    const n = s.rows.indexOf(row),
      title = row.title;
    tab.s.text = s.text
      .split('\n')
      .filter((t) => t.trim() !== title)
      .join('\n');
    tab.s.rows.splice(n, 1);
    tab.s.chosen = (s.rows[n] ?? s.rows[n - 1])?.title ?? '';
  }
  let list = $state();
  $effect(() => {
    s.chosen;
    list?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest' });
  });
  // The article below its points, to read before you call it all right. A moment later, so that stepping through the list doesn't ask for every page.
  let preview = $state.raw({ html: '', error: '' });
  const reading = $derived(row && !row.reason ? row.title : '');
  $effect(() => {
    preview = { html: '', error: '' };
    const title = reading;
    if (!title) return;
    let old = false;
    const h = setTimeout(
      () =>
        invoke('page_preview', { wiki: tab.wiki, title }).then(
          (x) => {
            if (!old) preview = { html: previewPage(x), error: '' };
          },
          (e) => {
            if (!old) preview = { html: '', error: String(e) };
          },
        ),
      400,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  let opening = $state(false);
  async function improve() {
    if (opening) return;
    opening = true;
    await openEditor($state.snapshot(row), tab.wiki);
    opening = false;
  }
  // A point that you dealt with in the editor is no work any more.
  const todo = (r) => r.points.filter((p) => !p.ready);
  /** How many points are left in the editor, when the article is open there. */
  const left = (title) =>
    tabs.list
      .find((t) => t.kind === 'page' && t.wiki === tab.wiki && t.name === title && t.s.points?.length)
      ?.s.points.filter((p) => !p.ready).length;
  function onkey(e) {
    if (step !== 'improve' || !row || inField(e)) return;
    const k = keyName(e);
    const by = { arrowdown: 1, arrowup: -1 }[k] ?? (letter(e, 'jk') ? (k === 'j' ? 1 : -1) : 0);
    if (by) {
      const seen = showDone ? [...work, ...done] : work,
        n = seen.findIndex((r) => r.title === s.chosen) + by;
      if (seen[n]) {
        tab.s.chosen = seen[n].title;
        tick().then(() => list?.querySelector('[aria-current=true]')?.focus());
      }
    } else if (letter(e, 'o') && !row.reason && !row.fine) allRight(tab.s, row.title);
    else if (letter(e, 'b') && !row.reason && !opening && !shared.busy) improve();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={onkey} />

{#snippet deadLinks()}<label class="checkrow">
    <input type="checkbox" bind:checked={tab.s.links} /> Also look for dead links (slower)
  </label>{/snippet}

{#snippet item(r)}<li class:fine={r.fine}>
    <button
      class="rowbutton"
      data-page={r.title}
      aria-current={r.title === s.chosen}
      onclick={() => {
        if (opening) return;
        tab.s.chosen = r.title;
        if (!r.reason && !r.fine) improve();
      }}
    >
      <strong>{r.title}</strong><span class="muted">
        {r.reason
          ? tm(r.reason)
          : r.fine
            ? 'All right'
            : left(r.title) !== undefined
              ? `Still open: ${left(r.title)}`
              : `Points: ${todo(r).length}`}
      </span>
    </button>
  </li>{/snippet}

<div class="frame">
  <div class="steps" role="group" aria-label="Steps">
    <button aria-current={step === 'choose' ? 'step' : undefined} onclick={() => (tab.s.step = 'choose')}>
      {asis('1.')} <span>Choose articles</span>
    </button>
    <button
      aria-current={step === 'check' ? 'step' : undefined}
      disabled={!titles.length}
      onclick={() => (tab.s.step = 'check')}
    >
      {asis('2.')} <span>Check</span>
    </button>
    <button
      aria-current={step === 'improve' ? 'step' : undefined}
      disabled={!s.rows.length}
      onclick={() => (tab.s.step = 'improve')}
    >
      {asis('3.')} <span>Improve</span>
    </button>
  </div>
  {#if step === 'choose'}<div class="step">
      <h2>Which articles do you want to improve?</h2>
      <div class="ways" role="group">
        <button aria-pressed={!s.several} onclick={() => (tab.s.several = false)}>One article</button>
        <button aria-pressed={!!s.several} onclick={() => (tab.s.several = true)}>Several articles</button>
      </div>
      {#if !s.several}
        <form
          onsubmit={(e) => {
            e.preventDefault();
            tab.s.step = 'check';
          }}
        >
          <!-- svelte-ignore a11y_autofocus -->
          <label>
            Title or address<TitleInput bind:value={tab.s.one} wiki={tab.wiki} required autofocus onpaste={paste} />
          </label>
          <p class="go"><button class="main" disabled={!titles.length}>Next</button></p>
        </form>
      {:else}
        <div class="ways small" role="group">
          {#each WAYS as [k, n] (k)}<button aria-pressed={way === k} onclick={() => (tab.s.way = k)}>{n}</button>{/each}
        </div>
        {#if way === 'suggest'}<PageFinder wiki={tab.wiki} bind:text={tab.s.text} category={false} />
        {:else if way === 'source'}<form
            class="row"
            onsubmit={(e) => {
              e.preventDefault();
              fromSource();
            }}
          >
            <label>Add from a category, or address on Quarry<input bind:value={tab.s.source} /></label><button
              disabled={shared.busy || !s.source.trim()}
            >
              Add
            </button>
          </form>
        {:else if way === 'task'}<p class="row">
            <label>
              Waiting pages of a task<select bind:value={task}>
                <option value={null}>Choose a task</option>{#each tasks as t}<option value={t.id}>
                    {`${t.name} (${t.counts.waiting})`}
                  </option>{/each}
              </select>
            </label><button disabled={!task} onclick={copyTitles}>Accept</button>
          </p>{/if}
        <label>Articles, one title per line<textarea rows="7" bind:value={tab.s.text}></textarea></label>
        <p class="go">
          <button class="main" disabled={!titles.length} onclick={() => (tab.s.step = 'check')}>Next</button><span
            class="muted"
          >
            {`Articles to check: ${titles.length}`}
          </span>
        </p>
      {/if}
    </div>
  {:else if step === 'check'}<div class="step">
      <h2>{titles.length === 1 ? asis(titles[0]) : `Articles to check: ${titles.length}`}</h2>
      <p class="muted">
        The app looks for paragraphs without a footnote, outdated sentences, a short introduction, long paragraphs,
        maintenance templates and missing parts, such as a category or image. On request the AI looks at neutrality,
        structure and readability. At most 200 articles at a time.
      </p>
      {@render deadLinks()}
      <p class="go">
        <button onclick={() => (tab.s.step = 'choose')}>Back</button><button
          class="main"
          disabled={shared.busy}
          onclick={() => (s.several ? check() : checkOne())}
          {@attach (e) => e.focus()}
        >
          Check
        </button>
      </p>
    </div>
  {:else}
    <main>
      <nav aria-label="Articles" bind:this={list}>
        {#if work.length}<p class="muted">Articles needing the most work first.</p>
          <ul>
            {#each work as r (r.title)}{@render item(r)}{/each}
          </ul>{/if}
        {#if done.length}
          <button class="done" aria-expanded={showDone} onclick={() => (tab.s.done = !showDone)}>
            All right <span class="muted">({done.length})</span>
          </button>
          {#if showDone}<ul>
              {#each done as r (r.title)}{@render item(r)}{/each}
            </ul>{/if}
        {/if}
        {#if !work.length}<p class="ready">You have been through all articles.</p>
          <button onclick={() => (tab.s.step = 'choose')}>Choose other articles</button>{/if}
      </nav>
      {#if row}
        <section aria-label={row.title}>
          <h2>{row.title}</h2>
          <p class="muted">
            <button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: row.title })}>
              History
            </button>
          </p>
          {#if row.reason}<p>{tm(row.reason)}</p>
            <p class="row middle">
              {#if row.reason === MISSING}<button onclick={() => open('article', { title: row.title })}>
                  Start new article
                </button>{/if}<button onclick={leave}>Remove from the list</button>
            </p>
          {:else}
            <p class="row middle">
              <button class="main" disabled={opening || shared.busy} onclick={improve}>Improve</button>
              {#if row.fine}<span class="muted">All right</span><button onclick={() => (row.fine = false)}>
                  Undo
                </button>{:else}<button onclick={fine}>All right</button>{/if}
              {#if aiOn()}<button disabled={shared.busy} onclick={questionAi}>Have the AI check it too</button>{/if}
              <button disabled={shared.busy} onclick={again}>Check again</button>{@render deadLinks()}
            </p>
            <Points points={todo(row)} language={languageOf(tab.wiki)} />
            {#if row.points.length && !todo(row).length}<p class="block">
                You have dealt with all points.
              </p>{:else if !row.points.length}<p class="block">
                No measurable points found. That does not mean the article is fine: the app does not check facts.
              </p>{/if}
            <h3>Article</h3>
            {#if preview.html}<Preview html={preview.html} title={row.title} look="in-assessment" />{:else}<p
                class="muted"
              >
                {preview.error ? tm(preview.error) : 'Loading preview'}
              </p>{/if}
          {/if}
        </section>
      {/if}
    </main>
  {/if}
</div>

<style>
  .frame {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    container-type: inline-size;
    border-top: 1px solid var(--edge);
  }
  .steps {
    flex: none;
    display: flex;
    gap: 4px;
    padding: 9px 20px;
    font-size: 14px;
    overflow-x: auto;
    scrollbar-width: none;
    border-bottom: 1px solid var(--edge);
  }
  .steps button {
    flex: none;
    background: none;
  }
  .steps button[aria-current='step'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  .step {
    flex: none;
    display: grid;
    gap: 14px;
    width: 100%;
    max-width: 720px;
    padding: 22px 20px;
    font-size: 14px;
  }
  .step form:not(.row) {
    display: grid;
    gap: 14px;
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .ways button {
    flex: 1 1 200px;
    padding: 12px 16px;
    font-size: 15px;
    font-weight: 600;
  }
  .ways.small button {
    flex: 0 1 auto;
    padding: 5px 12px;
    font-size: 14px;
    font-weight: 400;
  }
  .ways button[aria-pressed='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
  .go {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 12px;
    align-items: center;
  }
  .go .main {
    min-width: 120px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  .row > label:not(.checkrow) {
    flex: 1 1 200px;
  }
  .middle {
    align-items: center;
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 250px 1fr;
  }
  nav {
    overflow-y: auto;
    padding: 10px;
    border-inline-end: 1px solid var(--edge);
  }
  nav p {
    font-size: 13px;
    padding: 0 6px 6px;
  }
  nav .ready {
    padding-top: 14px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .rowbutton {
    width: 100%;
    text-align: start;
    border-color: transparent;
    background: none;
  }
  .rowbutton[aria-current='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
  .rowbutton strong,
  .rowbutton span {
    display: block;
    overflow-wrap: anywhere;
  }
  .rowbutton span {
    font-size: 13px;
  }
  .done {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 8px 6px;
    border: 0;
    background: none;
    font-size: 14px;
    font-weight: 600;
  }
  .done .muted {
    font-weight: 400;
  }
  .done::before {
    content: '' / '';
    flex: none;
    width: 7px;
    height: 7px;
    margin-inline: 2px 4px;
    border: solid var(--muted);
    border-width: 0 2px 2px 0;
    rotate: -45deg;
  }
  :global([dir='rtl']) .done::before {
    rotate: 135deg;
  }
  .done[aria-expanded='true']::before {
    rotate: 45deg;
    translate: 0 -2px;
  }
  .done:hover {
    text-decoration: underline;
  }
  ul + .done {
    margin-top: 8px;
    border-top: 1px solid var(--edge);
    border-radius: 0;
  }
  /* Dimmed with a colour that stays readable. */
  .fine strong {
    font-weight: 400;
    color: var(--muted);
  }
  .fine .muted::before {
    content: '✓ ' / '';
  }
  section {
    overflow-y: auto;
    padding: 14px 20px 24px;
    min-width: 0;
  }
  h2 {
    font-size: 21px;
  }
  h3 {
    font-size: 15px;
    margin-top: 18px;
  }
  :global(iframe.in-assessment) {
    width: 100%;
    height: 60vh;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: #fff;
    margin-top: 6px;
  }
  section > p {
    margin-top: 10px;
    font-size: 14px;
    max-width: 760px;
  }
  @container (max-width: 760px) {
    main {
      grid-template-columns: 200px minmax(0, 1fr);
    }
  }
  @container (max-width: 520px) {
    main {
      display: block;
      flex: none;
    }
    section {
      overflow: visible;
    }
    .steps,
    .step,
    section {
      padding-inline: 16px;
    }
    nav {
      max-height: 45vh;
      border-inline-end: 0;
      border-bottom: 1px solid var(--edge);
    }
  }
</style>
