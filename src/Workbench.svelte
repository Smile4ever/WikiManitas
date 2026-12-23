<script>
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import { shared, say, runCommand, call, inField, digit, letter, isApproveKey } from './shared.svelte.js';
  import List from './List.svelte';
  import Rules from './Rules.svelte';
  import PageDetail from './PageDetail.svelte';
  import Insight from './Insight.svelte';
  let { tab } = $props();
  const begin = untrack(() => ({ ...tab.s }));

  const FILTERS = [['ready', 'To review'], ['trial', 'Approved (test)'], ['published', 'Published'], ['reverted', 'Reverted'], ['rejected', 'Rejected'], ['skipped', 'Skipped'], ['error', 'Error']];
  let tasks = $state([]);
  let taskId = $state(null);
  let step = $state(begin.step ?? 'list');
  let name = $state('');
  let config = $state(null);
  let dirty = $state(false);
  let sure = $state(false);
  let sureAll = $state(false);
  async function revertAll() {
    if (!sureAll) { sureAll = true; return; }
    sureAll = false;
    await runCommand('task_revert', { id: taskId });
    chosen = null; await load();
  }
  let filter = $state(begin.filter ?? 'ready');
  let rows = $state([]);
  let chosen = $state(null);
  let page = $state.raw(null);
  let target = $state(25);
  let detail = $state();
  let insight = $state(null);
  $effect(() => { if (step === 'insight' && task) call('task_insight', { id: task.id }).then((r) => (insight = r ?? null)); });
  const task = $derived(tasks.find((t) => t.id === taskId));
  // Only the place stays in memory, not the list or the text.
  $effect(() => { tab.s = { task: taskId, step, filter, chosen }; if (name) tab.name = name; });
  const tally = $derived(task?.counts ?? {});

  async function load() {
    const r = await call('tasks', { wiki: tab.wiki });
    if (!r) return;
    tasks = r;
    if (!config && tasks.some((t) => t.id === begin.task)) { choose(begin.task); chosen = begin.chosen ?? null; }
    else if (!tasks.some((t) => t.id === taskId)) choose(tasks[0]?.id ?? null);
    await loadRows();
  }
  function choose(id) {
    taskId = id; sure = false; dirty = false; chosen = null; page = null;
    const t = tasks.find((x) => x.id === id);
    name = t?.name ?? ''; config = t ? structuredClone($state.snapshot(t.config)) : null;
  }
  async function swap(e) {
    const id = Number(e.target.value);
    if (dirty) await save();
    choose(id); await loadRows();
  }
  async function updated(since) {
    if (dirty) await save();
    const id = await call('task_new', { wiki: tab.wiki, name: since ? `Copy of ${name}` : `Task ${tasks.length + 1}`, config: since ? $state.snapshot(config) : null });
    if (id === undefined) return;
    await load(); choose(id); step = since ? 'rules' : 'list'; await loadRows();
  }
  async function save() {
    const errors = await call('task_save', { id: taskId, name, config: $state.snapshot(config) });
    if (!errors) return false;
    dirty = false;
    say(errors.length ? errors.join(' ') : 'Task saved.', errors.length > 0);
    await load();
    return errors.length === 0;
  }
  async function dropped() {
    if (!sure) { sure = true; return; }
    if ((await call('task_delete', { id: taskId })) === undefined && shared.error) return;
    taskId = null; dirty = false; say('Task deleted.'); await load();
  }
  async function exportfile(what) { const r = await call('exportfile', { id: taskId, what }); if (r) say(r); }

  async function loadRows() {
    if (!taskId) { rows = []; return; }
    const [t, f] = [taskId, filter];
    const r = await call('pages', { id: t, status: f });
    if (!r || t !== taskId || f !== filter) return;
    rows = r;
    const er = r.some((x) => x.id === chosen);
    if (!er || page?.id !== chosen) await show(er ? chosen : r[0]?.id ?? null);
  }
  async function show(id) {
    chosen = id;
    if (id === null) { page = null; return; }
    const p = await call('page', { id });
    if (chosen === id) page = p ?? null;
  }
  async function preparing() {
    if (dirty && !(await save())) return;
    filter = 'ready'; step = 'reviewing';
    await runCommand('preparing', { id: taskId, target });
    await load();
  }
  async function next() {
    const n = rows.findIndex((r) => r.id === chosen);
    const v = rows[n + 1] ?? rows[n - 1];
    rows = rows.filter((r) => r.id !== chosen);
    await show(v?.id ?? null);
    await tick();
    document.querySelector('.row[aria-current=true]')?.focus();
  }
  // The user can go on at once; saving runs in the background, with the configured pause.
  async function approve(p, text, summary, minor, computed) {
    const v = next();
    shared.saving++;
    try { say(await invoke('page_approve', { id: p.id, text, summary, minor, computed })); }
    catch (e) { say(e, true); }
    shared.saving--;
    await v; await load();
  }
  async function reverting(p) {
    shared.saving++;
    try { say(await invoke('page_revert', { id: p.id })); } catch (e) { say(e, true); }
    shared.saving--;
    chosen = null; await load();
  }
  async function modify(p, status, reason = '') {
    const v = next();
    await call('page_status', { id: p.id, status, reason });
    if (!shared.error) say(status === 'waiting' ? `${p.title}: will be recalculated in the next round.` : `${p.title}: rejected.`);
    await v; await load();
  }
  function onkey(e) {
    if (!task) return;
    const n = digit(e);
    const ctrl = (e.ctrlKey || e.metaKey) && !e.altKey;
    if (e.altKey && !e.ctrlKey && !e.metaKey && n >= 1 && n <= 4) { step = ['list', 'rules', 'reviewing', 'insight'][n - 1]; e.preventDefault(); return; }
    if (ctrl && e.key.toLowerCase() === 's') { e.preventDefault(); if (dirty && !e.repeat) save(); return; }
    // F5 would otherwise reload the window.
    if (e.key === 'F5') { e.preventDefault(); if (!shared.busy && tally.waiting && !e.repeat) preparing(); return; }
    if (step !== 'reviewing') return;
    if (isApproveKey(e)) { e.preventDefault(); detail?.onkey('g'); return; }
    if (inField(e)) return;
    const k = e.key.toLowerCase();
    const d = { arrowdown: 1, arrowup: -1 }[k] ?? (letter(e, 'jk') ? (k === 'j' ? 1 : -1) : 0);
    if (d) {
      const v = rows[Math.min(rows.length - 1, Math.max(0, rows.findIndex((r) => r.id === chosen) + d))];
      if (v) show(v.id).then(tick).then(() => document.querySelector('.row[aria-current=true]')?.focus());
    } else if (letter(e, 'gabv')) detail?.onkey(k);
    else return;
    e.preventDefault();
  }
  onMount(() => {
    load().then(() => { if (begin.updated) updated(false); else if (begin.start) preparing(); });
    const u = listen('refreshed', () => load());
    return () => { u.then((f) => f()); if (dirty) save(); };
  });
</script>

<svelte:window onkeydown={onkey} />

{#if !task}
  <section class="empty">
    <h2>Start with a task</h2>
    <p>A task is a list of pages with the edits you want to make to them. You see every change before it is saved.</p>
    <p><button class="main" onclick={() => updated(false)}>New task</button></p>
  </section>
{:else}
  <div class="bar">
    <label class="choose"><span class="hidden">Task</span><select value={taskId} onchange={swap}>{#each tasks as t}<option value={t.id}>{t.name}</option>{/each}</select></label>
    <div class="steps" role="group" aria-label="Steps">
      <button aria-current={step === 'list' ? 'step' : undefined} onclick={() => (step = 'list')}>1. List ({Object.values(tally).reduce((a, b) => a + b, 0)})</button>
      <button aria-current={step === 'rules' ? 'step' : undefined} onclick={() => (step = 'rules')}>2. Edits{dirty ? ' (not saved)' : ''}</button>
      <button aria-current={step === 'reviewing' ? 'step' : undefined} onclick={() => (step = 'reviewing')}>3. Review ({tally.ready ?? 0})</button>
      <button aria-current={step === 'insight' ? 'step' : undefined} onclick={() => (step = 'insight')}>Insight</button>
    </div>
    <span class="space"></span>
    <button onclick={() => updated(false)}>New task</button>
  </div>

  {#if step === 'list'}
    <div class="role"><List {task} {tasks} reload={load} /></div>
  {:else if step === 'insight'}
    <div class="role insight"><h2>What works well in this task?</h2><Insight data={insight} /></div>
  {:else if step === 'rules'}
    <div class="bar">
      <label class="name">Name<input bind:value={name} oninput={() => (dirty = true)} /></label>
      <button class="main" disabled={!dirty} onclick={save}>Save</button>
      <button onclick={() => updated(true)}>Copy</button>
      <button onclick={() => exportfile('task')} disabled={dirty}>Export</button>
      <button onclick={dropped}>{sure ? 'Yes, delete, including the log' : 'Remove'}</button>
      {#if sure}<button onclick={() => (sure = false)}>Keep</button>{/if}
    </div>
    <div class="role">{#key taskId}<Rules wiki={tab.wiki} bind:config vies={() => (dirty = true)} />{/key}</div>
  {:else}
    <div class="bar">
      <button class="main" disabled={shared.busy || !tally.waiting} onclick={preparing}>Calculate proposals</button>
      <label class="target">{config.ai_instruction.trim() || (config.dp && config.dp_ai) ? 'Pages per round' : 'Until this many are ready'}<input type="number" min="1" max="1000" bind:value={target} /></label>
      <span class="muted">Waiting: {tally.waiting ?? 0}</span>
      <span class="space"></span>
      <button onclick={() => exportfile('log')}>Export log</button>
    </div>
    <main>
      <nav aria-label="Pages">
        <label><span class="muted">Show</span><select bind:value={filter} onchange={() => { chosen = null; sureAll = false; loadRows(); }}>{#each FILTERS as [k, n]}<option value={k}>{n} ({tally[k] ?? 0})</option>{/each}</select></label>
        {#if filter === 'published' && tally.published}<p class="all"><button disabled={shared.busy || shared.inst?.testmode} onclick={revertAll}>{sureAll ? `Yes: revert all ${tally.published} on Wikipedia` : `Revert everything (${tally.published})`}</button>{#if sureAll}<button onclick={() => (sureAll = false)}>Cancel</button>{/if}</p>{/if}
        <ul>{#each rows as r (r.id)}
          <li><button class="row" aria-current={r.id === chosen} onclick={() => show(r.id)}><strong>{r.title}</strong><span class="muted">{r.draft ? 'Draft. ' : ''}{r.warn ? 'Attention. ' : ''}{r.dp_count ? `${r.dp_count} ${r.dp_count === 1 ? 'disambiguation link' : 'disambiguation links'}. ` : ''}{r.actions.join('; ') || tm(r.reason)}</span></button></li>
        {/each}</ul>
      </nav>
      {#if page}
        {#key page}<PageDetail bind:this={detail} p={page} {approve} {modify} {reverting} />{/key}
      {:else}
        <section class="empty">
          {#if filter !== 'ready'}<p class="muted">This list is empty.</p>
          {:else if tally.waiting}<h2>Nothing calculated yet</h2><p class="muted">Click Calculate proposals to process the next pages.</p>
          {:else}<h2>Nothing to review</h2><p class="muted">Add pages in step 1 and choose in step 2 what should happen.</p>{/if}
        </section>
      {/if}
    </main>
  {/if}
{/if}

<style>
  .space { flex: 1; }
  .choose select { max-width: 260px; }
  .steps { display: flex; gap: 4px; }
  .steps button { background: none; }
  .steps button[aria-current='step'] { background: var(--choose); border-color: var(--accent); font-weight: 600; }
  .name, .target { display: flex; gap: 8px; align-items: center; }
  .name input { width: 260px; }
  .target input { width: 84px; }
  .role { flex: 1; min-height: 0; overflow-y: auto; border-top: 1px solid var(--edge); }
  .all { padding: 6px 9px; display: grid; gap: 6px; font-size: 14px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(200px, 270px) 1fr; border-top: 1px solid var(--edge); }
  nav { display: flex; flex-direction: column; min-height: 0; border-inline-end: 1px solid var(--edge); }
  nav label { padding: 9px 12px; font-size: 13px; }
  ul { list-style: none; margin: 0; padding: 0 6px 12px; overflow-y: auto; flex: 1; }
  .row { width: 100%; text-align: start; border-color: transparent; background: none; display: flex; flex-direction: column; padding: 6px 10px; }
  .row span { font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row[aria-current='true'] { background: var(--choose); border-color: var(--accent); }
  .insight { padding: 14px 20px; }
  .insight h2 { font-size: 18px; margin-bottom: 10px; }
  .empty { padding: 44px; max-width: 560px; }
  .empty h2 { font-size: 20px; margin-bottom: 6px; }
  .empty p { margin-top: 8px; }
</style>
