<script>
  import { tm } from './i18n.js';
  import { onMount, untrack } from 'svelte';
  import { shared, say, call } from './shared.svelte.js';
  import { open, tabs } from './tabs.svelte.js';
  import PageFinder from './PageFinder.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Points from './Points.svelte';
  let { tab: given } = $props();
  // The prop follows the visible tab, also while something here still runs. This screen keeps its own.
  const tab = untrack(() => given);
  untrack(() => { if (!tab.s.rows) tab.s = { text: '', source: '', links: false, rows: [], chosen: '' }; });
  const s = $derived(tab.s);
  let tasks = $state([]);
  let task = $state(null);
  // Once there are results they get the room.
  let choosing = $state(untrack(() => !s.rows.length));
  const row = $derived(s.rows.find((r) => r.title === s.chosen));
  onMount(async () => (tasks = (await call('tasks', { wiki: '' })) ?? []));
  const added = (t) => { tab.s.text = [...new Set([...s.text.split('\n').map((x) => x.trim()).filter(Boolean), ...t])].join('\n'); };
  async function copyTitles() { added(((await call('pages', { id: task, status: 'waiting' })) ?? []).map((x) => x.title)); }
  async function runLong(cmd, args) {
    if (shared.busy) return;
    shared.busy = true; shared.progress = null; say('');
    try { return await invoke(cmd, args); } catch (e) { say(e, true); } finally { shared.busy = false; shared.progress = null; }
  }
  async function fromSource() { const r = await runLong('assess_source', { source: s.source }); if (r) { added(r); say(`${r.length} titles added.`); } }
  /** Measured again, but the AI was not asked again: its points stay. */
  const withAi = (x) => (x.reason ? x : { ...x, points: [...(s.rows.find((y) => y.title === x.title)?.points.filter((p) => p.ai) ?? []), ...x.points] });
  async function check() {
    const r = await runLong('assess', { titles: s.text, deadLinks: s.links });
    if (!r) return;
    tab.s.rows = r.map(withAi); tab.s.chosen = r[0]?.title ?? ''; choosing = !r.length;
    say(`${r.length} articles checked.`);
  }
  /** Checks one article again and keeps the points of the AI. */
  async function again() {
    const t = row.title;
    const r = await runLong('assess', { titles: t, deadLinks: s.links });
    const n = tab.s.rows.findIndex((x) => x.title === t);
    if (r?.[0] && n >= 0) tab.s.rows[n] = withAi(r[0]);
  }
  async function questionAi() {
    const t = row.title;
    const r = await runLong('assess_ai', { title: t });
    const x = tab.s.rows.find((y) => y.title === t);
    if (!r || !x) return;
    x.points = [...r.points, ...x.points.filter((p) => !p.ai)];
    say(r.note);
  }
  let opening = $state(false);
  async function improve() {
    opening = true;
    const { title, points } = $state.snapshot(row);
    const id = await call('single_open', { wiki: '', title, fresh: false, create: false });
    opening = false;
    if (!id) return;
    // What you ticked off in the editor stays ticked off.
    const old = tabs.list.find((t) => t.kind === 'page' && t.s.id === id)?.s.points ?? [];
    open('page', { id, points: points.map((p) => (old.some((o) => o.ready && o.kind === p.kind && o.text === p.text && o.quote === p.quote) ? { ...p, ready: true } : p)) }, title, '');
  }
  /** How many points are left in the editor, when the article is open there. */
  const left = (title) => tabs.list.find((t) => t.kind === 'page' && !t.wiki && t.name === title && t.s.points?.length)?.s.points.filter((p) => !p.ready).length;
</script>

{#snippet deadLinks()}<label class="checkrow"><input type="checkbox" bind:checked={tab.s.links} /> Also look for dead links (slower)</label>{/snippet}

<div class="frame">
{#if s.rows.length}<p class="top"><button aria-expanded={choosing} onclick={() => (choosing = !choosing)}>Choose articles</button></p>{/if}
{#if choosing || !s.rows.length}<div class="heading">
  <label>Articles, one title per line<textarea rows="4" bind:value={tab.s.text}></textarea></label>
  <div>
    <PageFinder bind:text={tab.s.text} category={false} />
    <form class="row" onsubmit={(e) => { e.preventDefault(); fromSource(); }}><label>Add from a category, or address on Quarry<input bind:value={tab.s.source} /></label><button disabled={shared.busy || !s.source.trim()}>Add</button></form>
    {#if tasks.length}<p class="row"><label>Or the waiting pages of a task<select bind:value={task}>{#each tasks as t}<option value={t.id}>{t.name}</option>{/each}</select></label><button disabled={!task} onclick={copyTitles}>Accept</button></p>{/if}
    <p class="row middle"><button class="main" disabled={shared.busy || !s.text.trim()} onclick={check}>Check</button>
      {@render deadLinks()}</p>
  </div>
</div>{/if}
{#if s.rows.length}
  <main>
    <nav aria-label="Articles">
      <p class="muted">Articles needing the most work first.</p>
      <ul>{#each s.rows as r (r.title)}<li><button class="rowbutton" data-page={r.title} aria-current={r.title === s.chosen} onclick={() => (tab.s.chosen = r.title)}><strong>{r.title}</strong><span class="muted">{r.reason ? tm(r.reason) : left(r.title) !== undefined ? `Still open: ${left(r.title)}` : `Points: ${r.points.length}`}</span></button></li>{/each}</ul>
    </nav>
    {#if row}
      <section aria-label={row.title}>
        <h2>{row.title}</h2>
        <p class="muted"><button class="link" onclick={() => call('open_wiki', { title: row.title })}>History</button></p>
        {#if row.reason}<p>{tm(row.reason)}</p>
        {:else}
          <p class="row middle"><button class="main" disabled={opening || shared.busy} onclick={improve}>Improve</button>
            <button disabled={shared.busy} onclick={questionAi}>Have the AI check it too</button>
            <button disabled={shared.busy} onclick={again}>Check again</button>{#if !choosing}{@render deadLinks()}{/if}</p>
          <Points points={row.points} />
          {#if !row.points.length}<p class="block">No measurable points found. That does not mean the article is fine: the app does not check facts.</p>{/if}
        {/if}
      </section>
    {/if}
  </main>
{:else}
  <p class="explanation muted">The app looks for paragraphs without a footnote, outdated sentences, a short introduction, long paragraphs, maintenance templates and missing parts, such as a category or image. On request the AI looks at neutrality, structure and readability. At most 200 articles at a time.</p>
{/if}
</div>

<style>
  .frame { flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; container-type: inline-size; border-top: 1px solid var(--edge); }
  .top { padding: 9px 20px; font-size: 14px; }
  .heading, .explanation { flex: none; }
  .heading { display: grid; grid-template-columns: minmax(260px, 420px) minmax(0, 520px); gap: 8px 32px; padding: 14px 20px; }
  .heading > div { display: grid; gap: 8px; align-content: start; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  .row > label:not(.checkrow) { flex: 1 1 200px; }
  .middle { align-items: center; }
  .explanation { max-width: 760px; padding: 6px 20px; font-size: 14px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: 250px 1fr; border-top: 1px solid var(--edge); }
  nav { overflow-y: auto; padding: 10px; border-inline-end: 1px solid var(--edge); }
  nav p { font-size: 13px; padding: 0 6px 6px; }
  ul { list-style: none; margin: 0; padding: 0; }
  .rowbutton { width: 100%; text-align: start; border-color: transparent; background: none; }
  .rowbutton[aria-current='true'] { background: var(--choose); border-color: var(--accent); }
  .rowbutton strong, .rowbutton span { display: block; overflow-wrap: anywhere; }
  .rowbutton span { font-size: 13px; }
  section { overflow-y: auto; padding: 14px 20px 24px; min-width: 0; }
  h2 { font-size: 21px; }
  section > p { margin-top: 10px; font-size: 14px; max-width: 760px; }
  @container (max-width: 760px) { .heading { grid-template-columns: minmax(0, 1fr); } main { grid-template-columns: 200px minmax(0, 1fr); } }
  @container (max-width: 520px) { main { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); } nav { max-height: 180px; border-inline-end: 0; border-bottom: 1px solid var(--edge); } }
</style>
