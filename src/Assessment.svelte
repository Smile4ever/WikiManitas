<script>
  import { tm } from './i18n.js';
  import { onMount, untrack } from 'svelte';
  import { shared, say, call } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import PageFinder from './PageFinder.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Points from './Points.svelte';
  let { tab } = $props();
  untrack(() => { if (!tab.s.rows) tab.s = { text: '', source: '', links: false, rows: [], chosen: '' }; });
  const s = $derived(tab.s);
  let tasks = $state([]);
  let task = $state(null);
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
  async function check() {
    const r = await runLong('assess', { titles: s.text, deadLinks: s.links });
    if (!r) return;
    tab.s.rows = r; tab.s.chosen = r[0]?.title ?? '';
    say(`${r.length} articles checked.`);
  }
  /** Checks one article again and keeps the points of the AI. */
  async function again() {
    const t = row.title;
    const r = await runLong('assess', { titles: t, deadLinks: s.links });
    const n = tab.s.rows.findIndex((x) => x.title === t);
    if (r?.[0] && n >= 0) tab.s.rows[n] = r[0];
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
    const id = await call('single_open', { wiki: '', title: row.title, fresh: false, create: false });
    opening = false;
    if (id) open('page', { id, points: $state.snapshot(row.points) }, row.title, '');
  }
</script>

<div class="heading">
  <label>Articles, one title per line<textarea rows="4" bind:value={tab.s.text}></textarea></label>
  <div>
    <PageFinder bind:text={tab.s.text} category={false} />
    <form class="row" onsubmit={(e) => { e.preventDefault(); fromSource(); }}><label>Add from a category, or address on Quarry<input bind:value={tab.s.source} /></label><button disabled={shared.busy || !s.source.trim()}>Add</button></form>
    {#if tasks.length}<p class="row"><label>Or the waiting pages of a task<select bind:value={task}>{#each tasks as t}<option value={t.id}>{t.name}</option>{/each}</select></label><button disabled={!task} onclick={copyTitles}>Accept</button></p>{/if}
    <p class="row middle"><button class="main" disabled={shared.busy || !s.text.trim()} onclick={check}>Check</button>
      <label class="checkrow"><input type="checkbox" bind:checked={tab.s.links} /> Also look for dead links (slower)</label></p>
  </div>
</div>
{#if s.rows.length}
  <main>
    <nav aria-label="Articles">
      <p class="muted">Articles needing the most work first.</p>
      <ul>{#each s.rows as r (r.title)}<li><button class="rowbutton" data-page={r.title} aria-current={r.title === s.chosen} onclick={() => (tab.s.chosen = r.title)}><strong>{r.title}</strong><span class="muted">{r.reason ? tm(r.reason) : `Points: ${r.points.length}`}</span></button></li>{/each}</ul>
    </nav>
    {#if row}
      <section aria-label={row.title}>
        <h2>{row.title}</h2>
        <p class="muted"><button class="link" onclick={() => call('open_wiki', { title: row.title })}>History</button></p>
        {#if row.reason}<p>{tm(row.reason)}</p>
        {:else}
          <p class="row middle"><button class="main" disabled={opening || shared.busy} onclick={improve}>Improve</button>
            <button disabled={shared.busy} onclick={questionAi}>Have the AI check it too</button>
            <button disabled={shared.busy} onclick={again}>Check again</button></p>
          <Points points={row.points} />
          {#if !row.points.length}<p class="block">No measurable points found. That does not mean the article is fine: the app does not check facts.</p>{/if}
        {/if}
      </section>
    {/if}
  </main>
{:else}
  <p class="explanation muted">The app looks for paragraphs without a footnote, outdated sentences, a short introduction, long paragraphs, maintenance templates and missing parts, such as a category or image. On request the AI looks at neutrality, structure and readability. At most 200 articles at a time.</p>
{/if}

<style>
  .heading { display: grid; grid-template-columns: minmax(260px, 420px) minmax(0, 520px); gap: 8px 32px; padding: 14px 20px; border-top: 1px solid var(--edge); }
  .heading > div { display: grid; gap: 8px; align-content: start; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  .row > label:not(.checkrow) { flex: 1 1 200px; }
  .middle { align-items: center; }
  .explanation { max-width: 760px; padding: 6px 20px; font-size: 14px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: 250px 1fr; border-top: 1px solid var(--edge); }
  nav { overflow-y: auto; padding: 10px; border-inline-end: 1px solid var(--edge); }
  nav p { font-size: 13px; padding: 0 6px 6px; }
  ul { list-style: none; margin: 0; padding: 0; }
  .rowbutton { width: 100%; text-align: start; border-color: transparent; }
  .rowbutton[aria-current='true'] { background: var(--choose); border-color: var(--accent); }
  .rowbutton strong, .rowbutton span { display: block; overflow-wrap: anywhere; }
  .rowbutton span { font-size: 13px; }
  section { overflow-y: auto; padding: 14px 20px 24px; min-width: 0; }
  h2 { font-size: 21px; }
  section > p { margin-top: 10px; font-size: 14px; max-width: 760px; }
  @media (max-width: 760px) { .heading, main { grid-template-columns: 1fr; } nav { max-height: 180px; } }
</style>
