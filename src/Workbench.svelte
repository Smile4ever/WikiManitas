<script>
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import { shared, say, saving, settled, runCommand, call, inField, digit, letter, isApproveKey } from './shared.svelte.js';
  import { tabs, NAMES, choose as chooseTab, closetab, open } from './tabs.svelte.js';
  import List from './List.svelte';
  import Rules from './Rules.svelte';
  import PageDetail from './PageDetail.svelte';
  import Insight from './Insight.svelte';
  import Confirm from './Confirm.svelte';
  let { tab: given } = $props();
  // The property follows the visible tab; this screen belongs to one tab, also after a wait.
  const tab = untrack(() => given);
  const begin = untrack(() => ({ ...tab.s }));

  const FILTERS = [['ready', 'To review'], ['trial', 'Approved (test)'], ['published', 'Published'], ['reverted', 'Reverted'], ['rejected', 'Rejected'], ['skipped', 'Skipped'], ['error', 'Error']];
  let tasks = $state([]);
  let loaded = $state(false);
  let taskId = $state(null);
  let step = $state(begin.step ?? 'list');
  let name = $state('');
  let config = $state(null);
  let dirty = $state(false);
  async function revertAll() {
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
  $effect(() => {
    if (!loaded) return;
    tab.s = { task: taskId, step, filter, chosen };
    tab.name = taskId ? name || tab.name : NAMES.workbench;
  });
  const tally = $derived(task?.counts ?? {});
  const total = $derived(Object.values(tally).reduce((a, b) => a + b, 0));
  // Is there anything the task would do on a page?
  const edits = $derived(!!config && (config.rules.some((r) => r.find) || config.templates.length > 0 || config.dead_links || config.dead_links_plain || config.dp
    || [config.fixes, config.category_added, config.category_removed, config.cat_replace, config.files].some((x) => x.some((y) => y.trim()))
    || [config.prepend, config.append, config.typo_page, config.ai_instruction].some((x) => x.trim())));
  let calculating = $state(false);

  async function load() {
    const r = await call('tasks', { wiki: tab.wiki });
    if (!r) return;
    tasks = r;
    if (!loaded && tasks.some((t) => t.id === begin.task)) {
      choose(begin.task); chosen = begin.chosen ?? null;
      if (begin.unsaved) { name = begin.unsaved.name; config = begin.unsaved.config; dirty = true; }
    }
    else if (!tasks.some((t) => t.id === taskId)) choose(null);
    // Named after its pages in the meantime, by a list that was ready after you had left this tab.
    else if (!dirty) name = tasks.find((t) => t.id === taskId).name;
    loaded = true;
    await loadRows();
  }
  function choose(id) {
    taskId = id; typed = null; dirty = false; chosen = null; page = null;
    const t = tasks.find((x) => x.id === id);
    name = t?.name ?? ''; config = t ? structuredClone($state.snapshot(t.config)) : null;
  }
  /** From the list of tasks. A task that is already open in another tab stays there. */
  async function enter(id) {
    const other = tabs.list.find((t) => t.kind === 'workbench' && t.id !== tab.id && t.s.task === id);
    if (other) { chooseTab(other.id); closetab(tab.id); return; }
    choose(id); step = tasks.find((t) => t.id === id)?.counts.ready ? 'reviewing' : 'list'; filter = 'ready';
    await loadRows();
  }
  async function overview() {
    if (dirty && !(await save()) && dirty) return;
    choose(null); await load();
  }
  const numbered = (n) => `Task ${n}`;
  /** Changes only the name: edits that are not saved yet stay that way. */
  async function rename(to, quiet = false) {
    const args = { id: taskId, name: to, config: $state.snapshot(tasks.find((t) => t.id === taskId).config) };
    const r = quiet ? await invoke('task_save', args).catch(() => null) : await call('task_save', args);
    // Also when this screen is gone by now: the tab is still there.
    if (r && taskId === args.id) { name = tab.name = to; await load(); }
  }
  /** After a change of the list. A task that still has its number is named after where its pages came from. */
  async function listed(source) {
    const id = taskId;
    await load();
    // Not the derived values: those stand still once you are on another tab.
    const t = tasks.find((x) => x.id === id), count = Object.values(t?.counts ?? {}).reduce((a, b) => a + b, 0);
    if (!source || !t || taskId !== id || !count || name !== t.name || name !== numbered(/\d+/.exec(name)?.[0])) return;
    // A problem list can be given as an address; the core knows its title.
    const base = (source === 'titles' ? (count > 1 ? `${t.first[0]} and ${count - 1} more` : t.first[0]) : source === 'problemlist' ? t.problemlist || source : source).slice(0, 120);
    let to = base;
    for (let n = 2; tasks.some((t) => t.name === to); n++) to = `${base} (${n})`;
    await rename(to, true);
  }
  // The new name while you type it in the title.
  let typed = $state(null);
  function named() {
    const to = typed?.trim();
    typed = null;
    if (to && to !== name) rename(to);
  }
  function nameKey(e) {
    if (e.key === 'Escape') typed = null;
    else if (e.key !== 'Enter' || e.isComposing) return;
    e.preventDefault(); e.stopPropagation();
    e.currentTarget.blur();
  }
  const putCursor = (el) => { el.focus(); el.select(); };
  async function remove(id) {
    if ((await call('task_delete', { id })) === undefined && shared.error) return;
    say('Task deleted.'); await load();
  }
  async function updated(since) {
    if (dirty) await save();
    let nr = 1;
    while (tasks.some((t) => t.name === numbered(nr))) nr++;
    const id = await call('task_new', { wiki: tab.wiki, name: since ? `Copy of ${name}` : numbered(nr), config: since ? $state.snapshot(config) : null });
    if (id === undefined) return;
    const to = since ? 'rules' : 'list';
    // A tab is one task, so the task that is open here keeps its tab.
    if (taskId) { open('workbench', { task: id, step: to }, NAMES.workbench, tab.wiki); return; }
    await load(); choose(id); step = to; await loadRows();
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
    calculating = true;
    await runCommand('preparing', { id: taskId, target });
    calculating = false;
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
    await saving('page_approve', p, { text, summary, minor, computed });
    await v; await load();
  }
  async function reverting(p) {
    await saving('page_revert', p);
    chosen = null; await load();
  }
  async function modify(p, status, reason = '') {
    const v = next();
    await call('page_status', { id: p.id, status, reason });
    settled(p.id);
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
  /** You leave the tab. While a task runs, saving is refused; then the edits wait in the tab until you come back. */
  function leave() {
    const mine = { name, config: $state.snapshot(config) };
    invoke('task_save', { id: taskId, ...mine }).then((errors) => { if (errors.length) say(errors.join(' '), true); }, () => { tab.s = { ...tab.s, unsaved: mine }; });
  }
  onMount(() => {
    load().then(() => { if (begin.updated) updated(false); else if (begin.start) preparing(); });
    const u = listen('refreshed', () => load());
    return () => { u.then((f) => f()); if (dirty) leave(); };
  });
</script>

<svelte:window onkeydown={onkey} />

{#if !loaded}<p></p>
{:else if !task && tasks.length}
  <section class="tasks">
    <header><h2>Tasks</h2><button class="main" onclick={() => updated(false)}>New task</button></header>
    <ul>{#each tasks as t (t.id)}
      {@const n = Object.values(t.counts).reduce((a, b) => a + b, 0)}
      <li><button class="open" onclick={() => enter(t.id)}>
        <span class="what"><strong dir="auto">{t.name}</strong><span class="muted" dir="auto">{t.first.join(', ')}{n > t.first.length ? ', …' : ''}</span></span>
        <span class="numbers">{#if t.counts.ready}<strong>{'To review'}: {t.counts.ready}</strong>{/if}<span class="muted">{'Pages'}: {n}</span></span>
      </button><span class="remove"><Confirm label="Remove" yes={'Yes, delete. What you published stays in the log.'} action={() => remove(t.id)} /></span></li>
    {/each}</ul>
  </section>
{:else if !task}
  <section class="empty">
    <h2>Start with a task</h2>
    <p>A task is a list of pages with the edits you want to make to them. You see every change before it is saved.</p>
    <p><button class="main" onclick={() => updated(false)}>New task</button></p>
  </section>
{:else}
  <div class="bar">
    {#if typed === null}<h2 class="title" dir="auto"><button title="Click to rename: {name}" onclick={() => (typed = name)}>{name}</button></h2>
    {:else}<input class="title" dir="auto" aria-label="Name of the task" maxlength="200" bind:value={typed} onkeydown={nameKey} onblur={named} {@attach putCursor} />{/if}
    <div class="steps" role="group" aria-label="Steps">
      <button aria-current={step === 'list' ? 'step' : undefined} onclick={() => (step = 'list')}>1. List ({total})</button>
      <button aria-current={step === 'rules' ? 'step' : undefined} onclick={() => (step = 'rules')}>2. Edits{dirty ? ' (not saved)' : ''}</button>
      <button aria-current={step === 'reviewing' ? 'step' : undefined} onclick={() => (step = 'reviewing')}>3. Review ({tally.ready ?? 0})</button>
      <button aria-current={step === 'insight' ? 'step' : undefined} onclick={() => (step = 'insight')}>Insight</button>
    </div>
    <div class="right"><button onclick={overview}>All tasks</button><button onclick={() => updated(false)}>New task</button></div>
  </div>

  {#if step === 'list'}
    <div class="role"><List {task} {tasks} reload={listed} {edits} next={() => (step = edits ? 'reviewing' : 'rules')} /></div>
  {:else if step === 'insight'}
    <div class="role insight"><h2>What works well in this task?</h2><Insight data={insight} /></div>
  {:else if step === 'rules'}
    <div class="bar">
      <label class="name">Name<input bind:value={name} oninput={() => (dirty = true)} /></label>
      <button class="main" disabled={!dirty} onclick={save}>Save</button>
      <button onclick={() => updated(true)}>Copy</button>
      <button onclick={() => exportfile('task')} disabled={dirty}>Export</button>
      {#key taskId}<Confirm label="Remove" yes={'Yes, delete. What you published stays in the log.'} action={dropped} />{/key}
    </div>
    <div class="role">{#key taskId}<Rules wiki={tab.wiki} bind:config vies={() => (dirty = true)} />{/key}</div>
  {:else}
    <div class="bar">
      <button class:main={edits} disabled={shared.busy || !tally.waiting} onclick={preparing}>Calculate proposals</button>
      <label class="target">{config.ai_instruction.trim() || (config.dp && config.dp_ai) ? 'Pages per round' : 'Until this many are ready'}<input type="number" min="1" max="1000" bind:value={target} /></label>
      <span class="muted">Waiting: {tally.waiting ?? 0}</span>
      <span class="space"></span>
      <!-- The log lists what happened to the pages; there is nothing in it while they all wait. -->
      {#if total > (tally.waiting ?? 0)}<button onclick={() => exportfile('log')}>Export log</button>{/if}
    </div>
    <main>
      <nav aria-label="Pages">
        <label><span class="muted">Show</span><select bind:value={filter} onchange={() => { chosen = null; loadRows(); }}>{#each FILTERS.filter(([k]) => k === 'ready' || k === filter || tally[k]) as [k, n]}<option value={k}>{n} ({tally[k] ?? 0})</option>{/each}</select></label>
        {#if filter === 'published' && tally.published}<p class="all">{#key taskId}<Confirm label={`Revert everything (${tally.published})`} yes={`Yes: revert all ${tally.published} on Wikipedia`} disabled={shared.busy || shared.inst?.testmode} action={revertAll} />{/key}</p>{/if}
        <ul>{#each rows as r (r.id)}
          <li><button class="row" data-page={r.title} aria-current={r.id === chosen} onclick={() => show(r.id)}><strong>{r.title}</strong><span class="muted">{r.draft ? 'Draft. ' : ''}{r.warn ? 'Attention. ' : ''}{r.dp_count ? `${r.dp_count} ${r.dp_count === 1 ? 'disambiguation link' : 'disambiguation links'}. ` : ''}{r.actions.join('; ') || tm(r.reason)}</span></button></li>
        {/each}</ul>
      </nav>
      {#if page}
        {#key page}<PageDetail bind:this={detail} p={page} {approve} {modify} {reverting} />{/key}
      {:else}
        <section class="empty">
          {#if filter !== 'ready'}<p class="muted">This list is empty.</p>
          {:else if calculating}<h2>Calculating proposals</h2><p class="muted">The first one appears here as soon as it is ready.</p>
          {:else if !total}<h2>Nothing to review</h2><p class="muted">Add pages in step 1 and choose in step 2 what should happen.</p>
            <p><button class="main" onclick={() => (step = 'list')}>Get pages</button></p>
          {:else if tally.waiting && !edits}<h2>No edits chosen yet</h2><p class="muted">Choose in step 2 what should happen on these pages.</p>
            <p><button class="main" onclick={() => (step = 'rules')}>Choose edits</button></p>
          {:else if tally.waiting}
            {#if tally.waiting === total}<h2>Nothing calculated yet</h2>{:else}<h2>Everything reviewed so far</h2>{/if}
            <p class="muted">Click Calculate proposals to process the next pages.</p>
          {:else}<h2>This task is finished</h2><p class="muted">Every page in the list has been handled.</p>{/if}
          {#if filter === 'ready' && !calculating && total > (tally.waiting ?? 0)}
            <p class="outcome">{#each FILTERS.filter(([k]) => k !== 'ready' && tally[k]) as [k, n]}<button onclick={() => { filter = k; chosen = null; loadRows(); }}>{n} ({tally[k]})</button>{/each}</p>
          {/if}
        </section>
      {/if}
    </main>
  {/if}
{/if}

<style>
  .space { flex: 1; }
  .title { display: flex; max-width: 360px; font-size: 16px; }
  h2.title { margin-inline-start: -9px; }
  .title button { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; border-color: transparent; background: none; padding: 5px 8px; font-weight: 650; cursor: text; }
  .title button:hover { border-color: var(--edge); }
  .bar input.title { width: 360px; font-weight: 650; }
  .outcome { display: flex; flex-wrap: wrap; gap: 8px; }
  .tasks { flex: 1; min-height: 0; overflow-y: auto; padding: 20px 26px; border-top: 1px solid var(--edge); }
  .tasks > * { max-width: 760px; }
  .tasks header { display: flex; justify-content: space-between; align-items: center; gap: 16px; }
  .tasks h2 { font-size: 20px; }
  .tasks ul { margin-top: 14px; padding: 0; border: 1px solid var(--edge); border-radius: 8px; overflow: hidden; }
  .tasks li + li { border-top: 1px solid var(--edge); }
  .tasks li { background: var(--surface); display: flex; flex-wrap: wrap; align-items: center; }
  .tasks .open { flex: 1; min-width: 0; display: flex; align-items: center; gap: 20px; text-align: start; border: 0; border-radius: 0; padding: 10px 16px; }
  .remove { display: flex; flex-wrap: wrap; gap: 6px; padding-inline: 4px 12px; font-size: 13px; }
  .tasks .open:hover { background: var(--choose); }
  .tasks .open:focus-visible { outline-offset: -3px; }
  .what { flex: 1; min-width: 0; display: grid; justify-items: start; }
  /* As wide as the name, so that a Latin name stays on the right in a right-to-left screen. */
  .what > * { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .what .muted, .numbers { font-size: 13px; }
  .numbers { flex: none; display: grid; text-align: end; }
  .right { display: flex; gap: 8px; margin-inline-start: auto; }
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
  /* A narrow window: the name and the task buttons on one line, the steps below. */
  @media (max-width: 900px) { .right { order: 1; } .steps { order: 2; } main { grid-template-columns: 200px minmax(0, 1fr); } }
  .empty { padding: 44px; max-width: 560px; }
  .empty h2 { font-size: 20px; margin-bottom: 6px; }
  .empty p { margin-top: 8px; }
</style>
