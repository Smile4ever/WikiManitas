<script>
  import { tm } from './i18n.js';
  import { fileText } from './filetext.js';
  import { PHONE, fromTop } from './phone.js';
  import { percent } from './percent.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import ClaudeLimit from './ClaudeLimit.svelte';
  import {
    shared,
    say,
    saving,
    settled,
    runCommand,
    call,
    inField,
    digit,
    isKey,
    keyName,
    letter,
    isApproveKey,
    isSaveKey,
  } from './shared.svelte.js';
  import { tabs, NAMES, choose as chooseTab, closetab, open } from './tabs.svelte.js';
  import List from './List.svelte';
  import Rules from './Rules.svelte';
  import PageDetail from './PageDetail.svelte';
  import Insight from './Insight.svelte';
  import Groups from './Groups.svelte';
  import Confirm from './Confirm.svelte';
  import Recipes from './Recipes.svelte';
  import NewTask from './NewTask.svelte';
  import Plan from './Plan.svelte';
  import Tasks from './Tasks.svelte';
  import { RECIPES } from './recipes.js';
  import Trial from './Trial.svelte';
  import Undone from './Undone.svelte';
  import { verdict } from './trial.js';
  let { tab: given } = $props();
  // The property follows the visible tab; this screen belongs to one tab, also after a wait.
  const tab = untrack(() => given);
  const begin = untrack(() => ({ ...tab.s }));

  const FILTERS = [
    ['ready', 'To review'],
    ['trial', 'Approved (test)'],
    ['published', 'Published'],
    ['reverted', 'Reverted'],
    ['rejected', 'Rejected'],
    ['skipped', 'Skipped'],
    ['error', 'Error'],
  ];
  let tasks = $state([]);
  let loaded = $state(false);
  let taskId = $state(null);
  let step = $state(begin.step ?? 'list');
  let name = $state('');
  let config = $state(null);
  let dirty = $state(false);
  // What a new task should do, instead of the list of tasks: 'all' choices, or the form of one. Before 0.22 a tab had `address`.
  let recipe = $state(begin.recipe ?? (begin.address ? 'address' : ''));
  // Where the pages of a ready-made task came from, for the form in step 1.
  let source = $state.raw(null);
  // The same for the times at which the task starts by itself: { task, kind, value, change }. It stays with the tab.
  let came = $state.raw(begin.came ?? null);
  // The task that looks for new versions of software: it has only a schedule, no pages and no edits.
  let software = $state(!!begin.software);
  async function revertAll() {
    await runCommand('task_revert', { id: taskId });
    chosen = null;
    await load();
  }
  // Which statuses are ticked above the list. A tab from an older version remembers one.
  let shown = $state(begin.shown ?? [begin.filter ?? 'ready']);
  const statuses = $derived(FILTERS.map(([k]) => k).filter((k) => shown.includes(k)));
  const nameOf = (status) => FILTERS.find(([k]) => k === status)?.[1] ?? '';
  // Only the pages that this rule or other part changed; and which parts there are, with their number of pages.
  let cause = $state(''),
    causes = $state.raw([]);
  // The overview of identical changes, and the group of which you look at the pages.
  let grouping = $state(false),
    group = $state.raw(null);
  function ungroup() {
    cause = '';
    grouping = false;
    group = null;
  }
  function tickStatus(k, on) {
    shown = on ? [...shown, k] : shown.filter((x) => x !== k);
    loadRows();
  }
  /** What is ready must be in the list; what else you ticked stays. */
  const showReady = () => {
    ungroup();
    if (!shown.includes('ready')) shown = ['ready'];
  };
  let rows = $state([]);
  let chosen = $state(null);
  let page = $state.raw(null);
  let target = $state(25);
  let detail = $state();
  let insight = $state(null);
  $effect(() => {
    if (step === 'insight' && task) call('task_insight', { id: task.id }).then((r) => (insight = r ?? null));
  });
  const task = $derived(tasks.find((t) => t.id === taskId));
  // Only the place stays in memory, not the list or the text.
  $effect(() => {
    if (!loaded) return;
    const kept = untrack(() => dirty && tab.s.unsaved);
    tab.s = {
      task: taskId,
      step,
      shown: [...shown],
      chosen,
      cause,
      ...(begin.fill && taskId === begin.task && { fill: true, search: begin.search }),
      ...(kept ? { unsaved: kept } : {}),
      ...(came && came.task === taskId && { came }),
      ...(recipe && !taskId && { recipe }),
      ...(software && !taskId && { software }),
    };
    tab.name = taskId ? name || tab.name : software ? NAMES.versions : NAMES.workbench;
  });
  // Edits you did not save stay with the tab, also when the app closes.
  $effect(() => {
    if (!loaded) return;
    if (!dirty) {
      untrack(() => {
        if (tab.s.unsaved) tab.s = { ...tab.s, unsaved: undefined };
      });
      return;
    }
    const unsaved = { name, config: $state.snapshot(config) };
    const h = setTimeout(() => {
      tab.s = { ...tab.s, unsaved };
    }, 400);
    return () => clearTimeout(h);
  });
  const tally = $derived(task?.counts ?? {});
  const inGroups = $derived(grouping && tally.ready > 0);
  const total = $derived(Object.values(tally).reduce((a, b) => a + b, 0));
  // Is there anything the task would do on a page?
  const edits = $derived(
    !!config &&
      (config.rules.some((r) => r.on && (r.find || r.sub.length)) ||
        config.templates.length > 0 ||
        config.dead_links ||
        config.dead_links_plain ||
        config.dp ||
        (config.module_on && !!config.module.trim()) ||
        [
          config.fixes,
          config.category_added,
          config.category_removed,
          config.cat_replace,
          config.files,
          config.unlink,
        ].some((x) => x.some((y) => y.trim())) ||
        [config.prepend, config.append, config.typo_page, config.ai_instruction, config.program].some((x) => x.trim())),
  );
  let calculating = $state(false);
  // Pages are being saved without review.
  let auto = $state(false);
  const ai = $derived(!!config && (!!config.ai_instruction.trim() || (config.dp && config.dp_ai)));

  async function load() {
    const r = await call('tasks', { wiki: tab.wiki });
    if (!r) return;
    tasks = r;
    if (!loaded && tasks.some((t) => t.id === begin.task)) {
      choose(begin.task);
      chosen = begin.chosen ?? null;
      cause = begin.cause ?? '';
      if (begin.unsaved) {
        name = begin.unsaved.name;
        config = begin.unsaved.config;
        dirty = true;
      }
    } else if (!tasks.some((t) => t.id === taskId)) choose(null);
    // Named after its pages in the meantime, by a list that was ready after you had left this tab.
    else if (!dirty) name = tasks.find((t) => t.id === taskId).name;
    loaded = true;
    await loadRows();
  }
  function choose(id) {
    if (id !== taskId) ungroup();
    taskId = id;
    typed = null;
    dirty = false;
    chosen = null;
    page = null;
    checks = {};
    trying = false;
    const t = tasks.find((x) => x.id === id);
    name = t?.name ?? '';
    config = t ? structuredClone($state.snapshot(t.config)) : null;
  }
  /** From the list of tasks. A task that is already open in another tab stays there. */
  async function enter(id, wiki = tab.wiki, to = null) {
    const other = tabs.list.find((t) => t.kind === 'workbench' && t.id !== tab.id && t.s.task === id);
    if (other) {
      if (to) other.s = { ...other.s, step: to };
      chooseTab(other.id);
      closetab(tab.id);
      return;
    }
    if (wiki !== tab.wiki) {
      tab.wiki = wiki;
      await load();
    }
    choose(id);
    step = to ?? (tasks.find((t) => t.id === id)?.counts.ready ? 'reviewing' : 'list');
    shown = ['ready'];
    await loadRows();
  }
  async function overview() {
    if (dirty && !(await save()) && dirty) return;
    software = false;
    recipe = '';
    choose(null);
    await load();
  }
  /** The choices for a new task. The task that is open here keeps its tab. */
  function adding() {
    if (taskId) open('workbench', { recipe: 'all' }, NAMES.workbench, tab.wiki);
    else {
      software = false;
      recipe = 'all';
    }
  }
  const numbered = (n) => `Task ${n}`;
  /** Changes only the name: edits that are not saved yet stay that way. */
  async function rename(to, quiet = false) {
    const args = { id: taskId, name: to, config: $state.snapshot(tasks.find((t) => t.id === taskId).config) };
    const r = quiet ? await invoke('task_save', args).catch(() => null) : await call('task_save', args);
    // Also when this screen is gone by now: the tab is still there.
    if (r && taskId === args.id) {
      name = tab.name = to;
      await load();
    }
  }
  /** After a change of the list. A task that still has its number is named after where its pages came from. */
  async function listed(source, from = null) {
    const id = taskId;
    if (source && from) came = { task: id, ...from };
    await load();
    // Not the derived values: those stand still once you are on another tab.
    const t = tasks.find((x) => x.id === id),
      count = Object.values(t?.counts ?? {}).reduce((a, b) => a + b, 0);
    if (!source || !t || taskId !== id || !count || name !== t.name || name !== numbered(/\d+/.exec(name)?.[0])) return;
    // A problem list can be given as an address; the core knows its title.
    const base = (
      source === 'titles'
        ? count > 1
          ? `${t.first[0]} and ${count - 1} more`
          : t.first[0]
        : source === 'problemlist'
          ? t.problemlist || source
          : source
    ).slice(0, 120);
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
    e.preventDefault();
    e.stopPropagation();
    e.currentTarget.blur();
  }
  const putCursor = (el) => {
    el.focus();
    el.select();
  };
  async function remove(id) {
    if ((await call('task_delete', { id })) === undefined && shared.error) return;
    say('The task is in the trash for 30 days.');
    await load();
  }
  // Examples with the rules that do not come out right. A warning: you can save and start anyway.
  let failed = $state(0);
  // Goes up when the edits are read again, so that the form starts afresh.
  let round = $state(0);
  let making = $state(false);
  /** A double click makes one task. */
  const once = async (f) => {
    if (making) return;
    making = true;
    try {
      await f();
    } finally {
      making = false;
    }
  };
  const copy = () => once(() => makeTask(config, `Copy of ${name}`, 'rules'));
  /** A new task with these edits, or with none yet. It is named after its pages later on. */
  async function makeTask(edits, called, to) {
    if (dirty) await save();
    let nr = 1;
    while (tasks.some((t) => t.name === numbered(nr))) nr++;
    const id = await call('task_new', {
      wiki: tab.wiki,
      name: called || numbered(nr),
      config: edits && $state.snapshot(edits),
    });
    if (id === undefined) return;
    // A tab is one task, so the task that is open here keeps its tab.
    if (taskId) {
      open('workbench', { task: id, step: to }, NAMES.workbench, tab.wiki);
      return;
    }
    recipe = '';
    await load();
    choose(id);
    step = to;
    await loadRows();
  }
  /** The form of a ready-made task made one, perhaps with its pages already. */
  async function ready(id, from = null) {
    recipe = '';
    source = from && !from.change ? { task: id, ...from } : null;
    came = from && { task: id, kind: from.kind, value: from.value, change: from.change };
    await load();
    choose(id);
    step = 'list';
    await loadRows();
  }
  /** A new task from a file: the step with the edits reads it, and says what it took over. */
  let incoming = $state.raw(null);
  function fromFile(e) {
    const f = e.target.files[0];
    e.target.value = '';
    if (f) once(() => readTask(f));
  }
  async function readTask(f) {
    // Anything else than settings or rules is a list of titles. A file that cannot be read makes no task.
    const text = await fileText(f),
      titles = !/^\s*[<{]|<Typo/.test(text);
    if (titles ? !text.trim() : (await call('importfile', { text })) === undefined) return;
    const id = await call('task_new', {
      wiki: tab.wiki,
      name: f.name.replace(/\.[^.]*$/, '').slice(0, 80) || numbered(1),
      config: null,
    });
    if (id === undefined) return;
    if (titles) {
      const r = await call('list_paste', { id, text });
      if (r) say(r);
    } else incoming = f;
    recipe = '';
    await load();
    choose(id);
    step = titles ? 'list' : 'rules';
    await loadRows();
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
    // Also what you did not save yet comes back with it.
    if (dirty) await save();
    if ((await call('task_delete', { id: taskId })) === undefined && shared.error) return;
    taskId = null;
    dirty = false;
    say('The task is in the trash for 30 days.');
    await load();
  }
  async function exportfile(what) {
    const r = await call('exportfile', { id: taskId, what });
    if (r) say(r);
  }

  // How the trial of this task went, and its edits that others undid if those stopped it.
  let checks = $state.raw({});
  let trying = $state(false);
  const trial = $derived(checks.trial);
  async function loadRows() {
    if (!taskId) {
      rows = [];
      return;
    }
    const [t, f, c, g] = [taskId, statuses, cause, group];
    const [r, parts, now] = await Promise.all([
      g
        ? call('group_pages', { id: t, pages: g.pages })
        : call('pages', { id: t, statuses: f, find: long ? find : '', cause: c }),
      call('page_causes', { id: t, statuses: f }),
      call('task_checks', { id: t }),
    ]);
    if (t === taskId) checks = now ?? {};
    if (!r || t !== taskId || f.join() !== statuses.join() || c !== cause || g !== group) return;
    causes = parts ?? [];
    // Everything in the group is handled, or nothing is left of what this part changed.
    if (g && !r.length) {
      await toGroups();
      return;
    }
    if (c && parts && !parts.some(([n]) => n === c)) {
      cause = '';
      await loadRows();
      return;
    }
    rows = r;
    const er = r.some((x) => x.id === chosen);
    if (!er || page?.id !== chosen) await show(er ? chosen : (r[0]?.id ?? null), true);
  }
  // The list holds at most 500 pages; in a longer one the core does the searching.
  const MOST = 500,
    inList = $derived(
      group
        ? rows.length
        : cause
          ? (causes.find(([n]) => n === cause)?.[1] ?? 0)
          : statuses.reduce((n, k) => n + (tally[k] ?? 0), 0),
    ),
    long = $derived(inList > MOST);
  // Of what is ticked, only this can be calculated once more.
  const redo = $derived(statuses.filter((k) => ['ready', 'skipped', 'error', 'rejected'].includes(k) && tally[k]));
  let hunt;
  function search() {
    clearTimeout(hunt);
    if (!long) return;
    hunt = setTimeout(async () => {
      const [t, f, w, c] = [taskId, statuses, find, cause];
      const r = await call('pages', { id: t, statuses: f, find: w, cause: c });
      if (r && t === taskId && f.join() === statuses.join() && w === find && c === cause && !group) rows = r;
    }, 250);
  }
  /** `once`: not again if it came on the screen in the meantime, because that would empty what you just typed there. */
  async function show(id, once = false) {
    chosen = id;
    if (id === null) {
      page = null;
      return;
    }
    const p = await call('page', { id });
    if (chosen === id && !(once && page?.id === id)) page = p ?? null;
  }
  /** The page you were working on closes first, so that your changes are kept as a draft and stay out of the groups. */
  async function toGroups() {
    page = null;
    group = null;
    grouping = true;
    await tick();
    await loadRows();
  }
  async function pick(id) {
    await show(id);
    grouping = false;
  }
  async function look(g) {
    group = g;
    grouping = false;
    chosen = null;
    page = null;
    await loadRows();
  }
  async function approveGroup(g) {
    const fine = await work('group_approve', false, {
      group: { key: g.key, pages: g.pages, user: shared.inst?.user ?? '', testmode: !!shared.inst?.testmode },
    });
    await load();
    if (fine && !shared.stopped) goOn();
  }
  async function rejectGroup(g) {
    const ids = await call('group_reject', { id: taskId, key: g.key, pages: g.pages });
    if (!ids) return;
    rejected = ids.length ? { task: taskId, ids, title: `${ids.length} pages` } : null;
    say(`${ids.length} pages rejected.`);
    await load();
    goOn();
  }
  /** Runs a command for this task. Also after you left the tab and came back, it shows that this task is busy. */
  async function work(cmd, quiet, more = {}) {
    if (shared.busy) return false;
    shared.working = taskId;
    try {
      return await runCommand(cmd, { id: taskId, target: target || 25, ...more }, quiet);
    } finally {
      shared.working = null;
    }
  }
  const planned = $derived(!!task && shared.scheduled?.task === taskId);
  // How far this task is, when it is busy: at a set time, or because you started it.
  const live = $derived(
    !task
      ? null
      : planned
        ? { text: shared.scheduled.progress?.text, ready: shared.scheduled.done, total: shared.scheduled.total }
        : shared.busy && shared.working === taskId
          ? (shared.progress ?? {})
          : null,
  );
  async function preparing(quiet = false) {
    if (dirty && !(await save())) return;
    showReady();
    step = 'reviewing';
    calculating = true;
    await work('preparing', quiet);
    calculating = false;
    // The new proposals are at the top; a page you had already handled makes way for them.
    if (page?.status !== 'ready') chosen = null;
    await load();
  }
  /** The trial before saving automatically: some pages at random, to review like the others. */
  async function tryOut(n) {
    if (dirty && !(await save())) return;
    showReady();
    step = 'reviewing';
    find = '';
    trying = false;
    calculating = true;
    await work('trial_start', false, { target: n });
    calculating = false;
    chosen = null;
    await load();
    if (trial?.open.length) await show(trial.open[0]);
  }
  async function endTrial() {
    await call('trial_close', { id: taskId });
    await load();
  }
  const autoNote = $derived(
    [
      verdict(trial, dirty) === 'look' &&
        'Not everything was right. Look at the edits in step 2 first: the same mistake can be on the other pages.',
      'Pages with a warning stay for you to review.',
      !shared.inst?.testmode && `These edits are made by ${(shared.inst?.user ?? '').split('@')[0]}.`,
      !shared.inst?.testmode &&
        !shared.inst?.botflag &&
        'They get no bot flag. Most wikis only allow automatic edits by approved bot accounts.',
    ]
      .filter(Boolean)
      .join(' '),
  );
  // What the computer does once everything is saved, and the seconds until then.
  let after = $state(''),
    left = $state(0);
  $effect(() => {
    if (!left) return;
    const h = setTimeout(async () => {
      left -= 1;
      if (!left) {
        const what = after;
        after = '';
        if (dirty) await save();
        const r = await call('computer_off', { what });
        if (r) say(r);
      }
    }, 1000);
    return () => clearTimeout(h);
  });
  /** Saves without review what follows from rules alone. Pages with a warning stay. Without `n`: as many as you set. */
  async function autosave(n) {
    if (dirty && !(await save())) return;
    showReady();
    step = 'reviewing';
    chosen = null;
    auto = true;
    // The page you were looking at first keeps your changes as a draft.
    await tick();
    const fine = await work('autosave', false, n ? { target: n } : {});
    auto = false;
    await load();
    // After an error or Stop it stays on, so that you see what happened.
    if (after && fine && !shared.stopped && !gone) left = 60;
  }
  /** From the list to the next step. Proposals start by themselves when there are none yet, unless the AI costs something. */
  function toReview() {
    step = edits ? 'reviewing' : 'rules';
    if (canGoOn()) preparing();
  }
  const canGoOn = () =>
    edits && !tally.ready && tally.waiting && !shared.busy && !shared.scheduled && !ai && !(trial && !config.dp);
  /** You handled the last proposal: the next round starts by itself. The message about your last page stays. */
  let gone = false;
  function goOn() {
    if (!gone && step === 'reviewing' && shown.includes('ready') && !dirty && !find && !cause && canGoOn())
      preparing(true);
  }
  // Which rows of the list you see.
  let find = $state('');
  const seen = $derived(
    rows.filter((r) =>
      `${r.title} ${r.actions.join(' ')} ${tm(r.reason)}`.toLowerCase().includes(find.trim().toLowerCase()),
    ),
  );
  async function again() {
    const r = await call('pages_again', { id: taskId, statuses: redo });
    if (r) {
      say(r);
      chosen = null;
      showReady();
      find = '';
      await load();
    }
  }
  // Nothing waits any more, but these pages can be checked once more.
  const repeat = $derived(tally.waiting || tally.ready ? 0 : (tally.skipped ?? 0) + (tally.error ?? 0));
  /** The whole task once more, without looking for the skipped pages first. */
  async function startAgain() {
    if (dirty && !(await save())) return;
    if ((await call('pages_again', { id: taskId, statuses: ['skipped', 'error'] })) === undefined) return;
    chosen = null;
    find = '';
    await load();
    await preparing();
  }
  async function next() {
    const n = seen.findIndex((r) => r.id === chosen);
    // Not on to a page with another status, such as one that is already published.
    const v = [seen[n + 1], seen[n - 1]].find((r) => r && r.status === seen[n]?.status);
    rows = rows.filter((r) => r.id !== chosen);
    await show(v?.id ?? null);
    await tick();
    document.querySelector('.row[aria-current=true]')?.focus();
  }
  // The user can go on at once; saving runs in the background, with the configured pause.
  async function approve(p, text, summary, minor, computed, byHand) {
    const v = next();
    await saving('page_approve', p, { text, summary, minor, computed, byHand });
    await v;
    await load();
    goOn();
  }
  async function reverting(p) {
    await saving('page_revert', p);
    chosen = null;
    await load();
  }
  // The proposal you rejected last, to put it back after a slip.
  let rejected = $state.raw(null);
  async function putBack() {
    const { id = null, ids, task } = rejected;
    rejected = null;
    if (ids) {
      if ((await call('group_put_back', { id: task, pages: ids })) === undefined && shared.error) return;
      say('');
      await load();
      return;
    }
    if ((await call('page_status', { id, status: 'ready', reason: '' })) === undefined && shared.error) return;
    showReady();
    find = '';
    chosen = id;
    say('');
    await load();
  }
  /** A skipped page became a proposal: it stays on the screen, now to review. */
  async function proposed(id) {
    showReady();
    find = '';
    chosen = id;
    say('');
    await load();
  }
  async function modify(p, status, reason = '') {
    const v = next();
    const ok = (await call('page_status', { id: p.id, status, reason })) !== undefined;
    rejected = ok && status === 'rejected' && p.status === 'ready' ? { id: p.id, title: p.title } : null;
    settled(p.id);
    if (ok) say(status === 'waiting' ? `${p.title}: will be recalculated in the next round.` : `${p.title}: rejected.`);
    await v;
    await load();
    if (ok && status === 'rejected') goOn();
  }
  function onkey(e) {
    if (!task) return;
    const n = digit(e);
    const ctrl = (e.ctrlKey || e.metaKey) && !e.altKey;
    if (e.altKey && !e.ctrlKey && !e.metaKey && n >= 1 && n <= 5) {
      step = ['list', 'rules', 'run', 'reviewing', 'insight'][n - 1];
      e.preventDefault();
      return;
    }
    if (isSaveKey(e)) {
      e.preventDefault();
      if (dirty) save();
      return;
    }
    if (isKey(e, 'calculate')) {
      e.preventDefault();
      if (!shared.busy && !shared.scheduled && tally.waiting && !e.repeat) preparing();
      return;
    }
    if (step !== 'reviewing') return;
    if (isApproveKey(e)) {
      e.preventDefault();
      detail?.onkey('g');
      return;
    }
    if (ctrl && e.key.toLowerCase() === 'z' && rejected && !/INPUT|TEXTAREA/.test(e.target.tagName)) {
      e.preventDefault();
      putBack();
      return;
    }
    if (inField(e)) return;
    const k = keyName(e);
    const d = { arrowdown: 1, arrowup: -1 }[k] ?? (letter(e, 'jk') ? (k === 'j' ? 1 : -1) : 0);
    if (d) {
      const v = seen[Math.min(seen.length - 1, Math.max(0, seen.findIndex((r) => r.id === chosen) + d))];
      if (v)
        pick(v.id)
          .then(tick)
          .then(() => document.querySelector('.row[aria-current=true]')?.focus());
    } else if (letter(e, 'gabvh')) detail?.onkey(k);
    else return;
    e.preventDefault();
  }
  /** You leave the tab. While a task runs, saving is refused; then the edits wait in the tab until you come back. */
  function leave() {
    const { task } = tab.s,
      keep = (unsaved) => {
        if (tab.s.task === task) tab.s = { ...tab.s, unsaved };
      };
    const mine = { name, config: $state.snapshot(config) };
    invoke('task_save', { id: taskId, ...mine }).then(
      (errors) => {
        keep(undefined);
        if (errors.length) say(errors.join(' '), true);
      },
      () => keep(mine),
    );
  }
  onMount(() => {
    load().then(() => {
      if (begin.start) preparing();
    });
    const u = listen('refreshed', () => load());
    return () => {
      gone = true;
      u.then((f) => f());
      if (dirty) leave();
    };
  });
</script>

<svelte:window onkeydown={onkey} />

{#snippet fileButton()}<label class="file">
    Import<input
      type="file"
      accept=".xml,.json,.txt"
      aria-label="Import a task or AWB settings"
      title="Import a task or AWB settings"
      onchange={fromFile}
    />
  </label>{/snippet}
{#snippet againButton()}<button
    class="main"
    title="Checks the skipped pages and the errors once more. What is published, reverted or rejected stays as it is."
    disabled={shared.busy || !!shared.scheduled}
    onclick={startAgain}
  >
    {`Start again (${repeat})`}
  </button>{/snippet}
{#snippet trialForm()}{@const rest = Math.min(1000, (tally.waiting ?? 0) + (tally.ready ?? 0))}
  <Trial
    {trial}
    {dirty}
    {rest}
    bind:asking={trying}
    disabled={shared.busy || !!shared.scheduled}
    noneWaiting={!tally.waiting}
    start={tryOut}
    show={(id) => {
      showReady();
      find = '';
      loadRows().then(() => show(id));
    }}
    look={() => (step = 'rules')}
    save={() => autosave(rest)}
    yes={shared.inst?.testmode
      ? `Yes: approve up to ${rest} pages in test mode`
      : `Yes: save up to ${rest} pages without review`}
    note={autoNote}
    close={endTrial}
  />{/snippet}
{#if !loaded}<p></p>
{:else if !task && software}
  <section class="run">
    <header>
      <h2>{NAMES.versions}</h2>
      <span class="space"></span><button onclick={() => open('versions')}>Open</button><button onclick={overview}>
        All tasks
      </button>
    </header>
    <p class="muted">
      The app compares the latest articles of Tweakers, a Dutch website about software, with Wikidata.
    </p>
    <Plan review={() => open('versions')} />
  </section>
{:else if !task && recipe && RECIPES.some((r) => r.id === recipe)}<Recipes
    wiki={tab.wiki}
    bind:which={recipe}
    made={ready}
  />
{:else if !task && recipe}<NewTask
    wiki={tab.wiki}
    bind:which={recipe}
    make={(edits, to, called = '') => once(() => makeTask(edits, called, to))}
    moved={(wiki) => {
      tab.wiki = wiki;
      load();
    }}
    software={() => {
      recipe = '';
      software = true;
    }}
    cancel={() => (recipe = '')}
    file={fileButton}
  />
{:else if !task}<Tasks {enter} software={() => (software = true)} add={adding} file={fileButton} />
{:else}
  <div class="bar">
    {#if typed === null}<h2 class="title" dir="auto">
        <button title="Click to rename: {name}" onclick={() => (typed = name)}>{name}</button>
      </h2>
    {:else}<input
        class="title"
        dir="auto"
        aria-label="Name of the task"
        maxlength="200"
        bind:value={typed}
        onkeydown={nameKey}
        onblur={named}
        {@attach putCursor}
      />{/if}
    <div class="steps" role="group" aria-label="Steps">
      <button aria-current={step === 'list' ? 'step' : undefined} onclick={() => (step = 'list')}>
        1. List ({total})
      </button>
      <button aria-current={step === 'rules' ? 'step' : undefined} onclick={() => (step = 'rules')}>
        2. Edits{dirty ? ' (not saved)' : ''}
      </button>
      <button aria-current={step === 'run' ? 'step' : undefined} onclick={() => (step = 'run')}>3. Run</button>
      <button aria-current={step === 'reviewing' ? 'step' : undefined} onclick={() => (step = 'reviewing')}>
        4. Review ({tally.ready ?? 0})
      </button>
      <button aria-current={step === 'insight' ? 'step' : undefined} onclick={() => (step = 'insight')}>Insight</button>
    </div>
    <div class="right"><button onclick={overview}>All tasks</button><button onclick={adding}>New task</button></div>
  </div>
  {#if left}
    <!-- In every step, because the computer goes off in every step. -->
    <section class="off">
      <h2 id="off">
        {after === 'sleep'
          ? `The computer goes to sleep in ${left} seconds`
          : `The computer shuts down in ${left} seconds`}
      </h2>
      <button
        class="main"
        aria-describedby="off"
        onclick={() => {
          left = 0;
          after = '';
        }}
        {@attach (el) => el.focus()}
      >
        Cancel
      </button>
    </section>
  {/if}

  {#if live}
    <!-- In every step: otherwise a task that is busy looks like one that does nothing. -->
    <section class="live" aria-label="This task is busy">
      <strong>{shared.paused ? 'Paused' : 'This task is busy'}</strong>
      <progress max={live.total || undefined} value={live.total ? live.ready : undefined} aria-label="This task is busy"
      ></progress>
      {#if live.total}<strong>{percent(live.ready, live.total)}</strong><span>{live.ready} of {live.total}</span>{/if}
      <span class="muted what">{live.text ?? ''}</span>
      <button onclick={() => invoke('pause', { on: !shared.paused })}>{shared.paused ? 'Go on' : 'Pause'}</button>
      <button
        onclick={() => {
          shared.stopped = true;
          invoke('stop');
        }}
      >
        Stop
      </button>
    </section>
  {/if}

  {#if step === 'list'}
    <div class="role">
      <List
        search={task.id === begin.task ? begin.search : ''}
        source={source?.task === task.id ? source : null}
        {task}
        {tasks}
        reload={listed}
        {edits}
        next={toReview}
        start={edits && tally.waiting && !tally.ready && !live ? () => preparing() : null}
        stored={async () => {
          if (dirty) await save();
          return !dirty;
        }}
        view={(k) => {
          ungroup();
          shown = [k];
          chosen = null;
          find = '';
          step = 'reviewing';
          loadRows();
        }}
      />
    </div>
  {:else if step === 'insight'}
    <div class="role insight">
      <h2>What works well in this task?</h2>
      <Insight data={insight} />
    </div>
  {:else if step === 'rules'}
    <div class="bar">
      <label class="name">Name<input bind:value={name} oninput={() => (dirty = true)} /></label>
      <button class:main={dirty && !edits} disabled={!dirty} onclick={save}>Save</button>
      <!-- The way on from here; it also saves what you changed. -->
      {#if edits}
        {#if !total}<button class="main" onclick={() => (step = 'list')}>Get pages</button>
        {:else if tally.waiting && !live}<button
            class="main"
            title="First you get proposals. Nothing is published until you approve it."
            disabled={shared.busy || !!shared.scheduled}
            onclick={() => preparing()}
          >
            Start task
          </button>
        {:else}<button class="main" onclick={() => (step = 'reviewing')}>Continue to reviewing</button>{/if}
      {/if}
      {#if failed}<span class="caution failed" role="status">Examples that fail: {failed}</span>{/if}
      {#if dirty}<Confirm
          label="Discard changes"
          yes="Yes, discard my changes"
          action={() => {
            incoming = null;
            choose(taskId);
            round += 1;
          }}
        />{/if}
      <button onclick={copy}>Copy</button>
      {#if !PHONE}<button onclick={() => exportfile('task')} disabled={dirty}>Export</button>{/if}
      <button title="It stays in the trash for 30 days. What you published stays in the log." onclick={dropped}>
        Remove
      </button>
    </div>
    <div class="role">
      {#key `${taskId} ${round}`}<Rules
          id={taskId}
          {listed}
          {incoming}
          taken={() => (incoming = null)}
          wiki={tab.wiki}
          first={task.first}
          fill={!!begin.fill && taskId === begin.task}
          summaries={[...new Set(tasks.map((t) => t.config.summary.trim()).filter(Boolean))]}
          bind:config
          bind:failed
          vies={() => (dirty = true)}
        />{/key}
    </div>
  {:else if step === 'run'}
    <div class="role run">
      {#if !edits}
        <h3>No edits chosen yet</h3>
        <p class="muted">Choose in step 2 what should happen on these pages.</p>
        <p><button class="main" onclick={() => (step = 'rules')}>Choose edits</button></p>
      {:else}
        <section class="self">
          <h3>Start it yourself</h3>
          {#if !total}<p class="muted">This task has no pages yet.</p>
            <p><button class="main" onclick={() => (step = 'list')}>Get pages</button></p>
          {:else}
            <p class="muted">First you get proposals. Nothing is published until you approve it.</p>
            <p class="row-of">
              {#if repeat && !live}{@render againButton()}{:else}<button
                  class="main"
                  disabled={shared.busy || !!shared.scheduled || !tally.waiting}
                  onclick={() => preparing()}
                >
                  Calculate proposals
                </button>{/if}
              <label class="target">
                {ai ? 'Pages per round' : 'Until this many are ready'}<input
                  type="number"
                  min="1"
                  max="1000"
                  bind:value={target}
                />
              </label>
              <span class="muted">Waiting: {tally.waiting ?? 0}</span>{#if ai}<ClaudeLimit />{/if}
            </p>
            {#if !ai && !config.dp}<div class="row-of">
                {#key taskId}<Confirm
                    label="Save automatically"
                    yes={shared.inst?.testmode
                      ? `Yes: approve up to ${target} pages in test mode`
                      : `Yes: save up to ${target} pages without review`}
                    note={autoNote}
                    disabled={shared.busy || !!shared.scheduled || !(tally.waiting || tally.ready)}
                    action={() => autosave()}
                  />{/key}
                <button
                  aria-expanded={trying}
                  disabled={shared.busy || !!shared.scheduled || !tally.waiting}
                  onclick={() => (trying = !trying)}
                >
                  Trial first
                </button>
              </div>
              {#if trying && !live && !calculating}{@render trialForm()}{/if}{/if}
          {/if}
        </section>
        {#if !PHONE}{#key taskId}<Plan
              task={taskId}
              wiki={tab.wiki}
              {name}
              withAi={ai}
              from={came?.task === taskId ? came : null}
              ready={async () => !dirty || (await save()) || !dirty}
              review={() => {
                showReady();
                step = 'reviewing';
                loadRows();
              }}
              changed={load}
            />{/key}{/if}
      {/if}
    </div>
  {:else}
    <div class="bar swipe">
      {#if repeat && edits && !live}{@render againButton()}{:else}<button
          class:main={edits && !live}
          disabled={shared.busy || !!shared.scheduled || !tally.waiting}
          onclick={() => preparing()}
        >
          Calculate proposals
        </button>{/if}
      <label class="target">
        {ai ? 'Pages per round' : 'Until this many are ready'}<input
          type="number"
          min="1"
          max="1000"
          bind:value={target}
        />
      </label>
      <span class="muted">Waiting: {tally.waiting ?? 0}</span>
      {#if ai}<ClaudeLimit />{/if}
      <span class="space"></span>
      <!-- The log lists what happened to the pages; there is nothing in it while they all wait. -->
      {#if !PHONE && total > (tally.waiting ?? 0)}<button onclick={() => exportfile('log')}>Export log</button>{/if}
    </div>
    {#if checks.undone?.length && !live}<Undone task={taskId} wiki={tab.wiki} edits={checks.undone} done={load} />{/if}
    {#if (trying || trial) && !live && !calculating && edits && !ai && !config.dp}{@render trialForm()}{/if}
    <main class="split" {@attach fromTop(page?.id)}>
      <nav aria-label="Pages">
        {#if group}<p class="all"><button onclick={toGroups}>Back to the groups</button></p>{:else}
          <div class="show" role="group" aria-label="Show">
            <span class="muted">Show</span>
            {#each FILTERS.filter(([k]) => k === 'ready' || shown.includes(k) || tally[k]) as [k, n] (k)}<label
                class="checkrow"
              >
                <input
                  type="checkbox"
                  value={k}
                  checked={shown.includes(k)}
                  onchange={(e) => tickStatus(k, e.currentTarget.checked)}
                /> <span>{n} ({tally[k] ?? 0})</span>
              </label>{/each}
          </div>
          {#if causes.length > 1 || cause}<label class="by">
              <span class="muted">Changed by</span><select
                value={cause}
                onchange={(e) => {
                  cause = e.currentTarget.value;
                  loadRows();
                }}
              >
                <option value="">All rules and parts</option>{#each causes as [c, n] (c)}<option value={c}>
                    {tm(c)} ({n})
                  </option>{/each}
              </select>
            </label>{/if}
          {#if shown.includes('ready') && (tally.ready > 1 || inGroups) && !auto}<p class="all">
              <button aria-pressed={inGroups} onclick={() => (inGroups ? pick(chosen) : toGroups())}>
                Group identical changes
              </button>
            </p>{/if}
        {/if}
        {#if redo.length && !cause && !group}<p class="all">
            {#key redo.join()}<Confirm
                label={`Recalculate all (${redo.reduce((n, k) => n + tally[k], 0)})`}
                yes={'Yes, put them back in the queue'}
                disabled={shared.busy || !!shared.scheduled}
                action={again}
              />{/key}
          </p>{/if}
        {#if rows.length > 8 || find}<input
            class="find"
            aria-label="Search in these pages"
            placeholder="Search in these pages"
            bind:value={find}
            oninput={search}
          />{/if}
        {#if long && !find}<p class="all muted">{rows.length} of {inList}</p>{/if}
        <ul>
          {#each seen as r (r.id)}
            <li>
              <button
                class="row"
                data-page={r.title}
                aria-current={!inGroups && r.id === chosen}
                onclick={() => pick(r.id)}
              >
                <strong dir="auto">{r.title}</strong><span class="muted">
                  {statuses.length > 1 ? nameOf(r.status) + '. ' : ''}{trial?.open.includes(r.id)
                    ? 'Trial' + '. '
                    : ''}{r.draft ? 'Draft. ' : ''}{r.warn ? 'Attention. ' : ''}{r.dp_count
                    ? `${r.dp_count} ${r.dp_count === 1 ? 'disambiguation link' : 'disambiguation links'}. `
                    : ''}{r.actions.join('; ') || tm(r.reason)}
                </span>
              </button>
            </li>
          {/each}
        </ul>
        {#if rejected}<p class="passed">
            <button title={rejected.title} onclick={putBack}>Put back: {rejected.title}</button>
          </p>{/if}
        <!-- Below the list, away from what you click all the time. One page has its own button; a search would hide what else is reverted. -->
        {#if shown.includes('published') && tally.published > 1 && !find && !cause && !group}<div class="all undo">
            {#key taskId}<Confirm
                danger
                label={`Revert everything (${tally.published})`}
                yes={`Yes: revert all ${tally.published} on Wikipedia`}
                typed={tally.published}
                disabled={shared.busy || !!shared.scheduled || shared.inst?.testmode}
                action={revertAll}
              />{/key}
          </div>{/if}
      </nav>
      {#if auto}
        <section class="empty">
          <h2>Saving automatically</h2>
          <p class="muted">
            You can stop at any time. What was saved is under Published, where you can also revert it.
          </p>
          {#if !PHONE}<label>
              When this is finished<select bind:value={after}>
                <option value="">Do nothing</option><option value="sleep">Put the computer to sleep</option><option
                  value="shutdown"
                >
                  Shut down the computer
                </option>
              </select>
            </label>{/if}{#if after}<p class="muted">Keep this tab open, otherwise the computer stays on.</p>{/if}
        </section>
      {:else if inGroups}
        <Groups
          id={taskId}
          {cause}
          {find}
          ready={tally.ready}
          note={autoNote}
          approve={approveGroup}
          reject={rejectGroup}
          {look}
          open={pick}
        />
      {:else if page}
        {#key page}<PageDetail bind:this={detail} p={page} {approve} {modify} {reverting} {proposed} />{/key}
      {:else}
        <section class="empty">
          {#if !shown.includes('ready')}<p class="muted">This list is empty.</p>
          {:else if calculating || live}<h2>Calculating proposals</h2>
            <p class="muted">The first one appears here as soon as it is ready.</p>
          {:else if !total}<h2>Nothing to review</h2>
            <p class="muted">Add pages in step 1 and choose in step 2 what should happen.</p>
            <p><button class="main" onclick={() => (step = 'list')}>Get pages</button></p>
          {:else if tally.waiting && !edits}<h2>No edits chosen yet</h2>
            <p class="muted">Choose in step 2 what should happen on these pages.</p>
            <p><button class="main" onclick={() => (step = 'rules')}>Choose edits</button></p>
          {:else if tally.waiting}
            {#if tally.waiting === total}<h2>Nothing calculated yet</h2>{:else}<h2>Everything reviewed so far</h2>{/if}
            <p class="muted">Click Calculate proposals to process the next pages.</p>
          {:else if tally.skipped === total}<h2>No page was changed</h2>
            <p class="muted">All pages were skipped. See why, or change the edits in step 2.</p>
            <p><button class="main" onclick={() => (step = 'rules')}>Choose edits</button></p>
          {:else}<h2>This task is finished</h2>
            <p class="muted">Every page in the list has been handled.</p>{/if}
          {#if repeat && tally.skipped && edits && shown.includes('ready') && !calculating && !live}<p class="muted">
              Nothing was changed on the skipped pages. Click Skipped to see why, or Start again to check them once
              more.
            </p>{/if}
          {#if shown.includes('ready') && !calculating && !live && total > (tally.waiting ?? 0)}
            <p class="outcome">
              {#each FILTERS.filter(([k]) => k !== 'ready' && tally[k]) as [k, n]}<button
                  onclick={() => {
                    shown = [k];
                    chosen = null;
                    loadRows();
                  }}
                >
                  {n} ({tally[k]})
                </button>{/each}
            </p>
          {/if}
        </section>
      {/if}
    </main>
  {/if}
{/if}

<style>
  .space {
    flex: 1;
  }
  .live {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding: 8px 14px;
    border-block: 1px solid var(--accent);
    background: var(--choose);
  }
  .live progress {
    flex: 1 1 140px;
    max-width: 320px;
    height: 12px;
    accent-color: var(--accent);
  }
  .live .what {
    flex: 1 1 160px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .title {
    display: flex;
    max-width: 360px;
    font-size: 16px;
  }
  h2.title {
    margin-inline-start: -9px;
  }
  .title button {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-color: transparent;
    background: none;
    padding: 5px 8px;
    font-weight: 650;
    cursor: text;
  }
  .title button:hover {
    border-color: var(--edge);
  }
  .bar input.title {
    width: 360px;
    font-weight: 650;
  }
  .outcome {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .right {
    display: flex;
    gap: 8px;
    margin-inline-start: auto;
  }
  .steps {
    display: flex;
    gap: 4px;
  }
  .steps button {
    background: none;
  }
  .steps button[aria-current='step'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  .name,
  .target {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .name input {
    width: 260px;
  }
  .target input {
    width: 84px;
  }
  .role {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border-top: 1px solid var(--edge);
  }
  .find {
    margin: 0 9px 8px;
    width: auto;
    font-size: 13px;
    padding: 5px 9px;
  }
  .all {
    padding: 6px 9px;
    display: grid;
    gap: 6px;
    font-size: 14px;
  }
  .passed {
    padding: 6px;
    border-top: 1px solid var(--edge);
  }
  .passed button {
    width: 100%;
    text-align: start;
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(200px, 270px) 1fr;
    border-top: 1px solid var(--edge);
  }
  nav {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-inline-end: 1px solid var(--edge);
  }
  .show {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    padding: 9px 12px;
    font-size: 13px;
  }
  .show > .muted {
    flex-basis: 100%;
  }
  .show label {
    gap: 6px;
  }
  .all button[aria-pressed='true'] {
    border-color: var(--accent);
    font-weight: 600;
  }
  .by {
    display: grid;
    gap: 4px;
    padding: 0 9px 8px;
    font-size: 13px;
  }
  .by select {
    width: 100%;
    min-width: 0;
  }
  .undo {
    border-top: 1px solid var(--edge);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 6px 12px;
    overflow-y: auto;
    flex: 1;
  }
  .row {
    width: 100%;
    text-align: start;
    border-color: transparent;
    background: none;
    display: flex;
    flex-direction: column;
    padding: 6px 10px;
  }
  .row span {
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row[aria-current='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
  .insight {
    padding: 14px 20px;
  }
  .run {
    padding: 18px 26px 28px;
  }
  section.run {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border-top: 1px solid var(--edge);
    display: grid;
    align-content: start;
    gap: 12px;
  }
  .run > :global(*) {
    max-width: 860px;
  }
  .run header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .run h3 {
    font-size: 16px;
  }
  .run p {
    margin-top: 6px;
  }
  .self {
    display: grid;
    gap: 8px;
    margin-bottom: 26px;
    padding-bottom: 22px;
    border-bottom: 1px solid var(--edge);
  }
  .row-of {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
  }
  .insight h2 {
    font-size: 18px;
    margin-bottom: 10px;
  }
  /* A narrow window: the name and the task buttons on one line, the steps below. */
  @container screen (max-width: 900px) {
    .right {
      order: 1;
    }
    .steps {
      order: 2;
    }
    main {
      grid-template-columns: 200px minmax(0, 1fr);
    }
  }
  @container screen (max-width: 600px) {
    .steps {
      width: 100%;
      gap: 2px;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .steps button {
      flex: 1 0 auto;
      padding-inline: 5px;
    }
    .name input {
      width: 100%;
    }
    .empty,
    .run {
      padding: 20px 16px;
    }
  }
  .off {
    display: flex;
    gap: 16px;
    align-items: center;
    padding: 10px 20px;
    background: var(--dropped);
  }
  .off h2 {
    font-size: 16px;
    font-variant-numeric: tabular-nums;
  }
  .failed {
    padding: 4px 9px;
    border-radius: 6px;
    font-size: 14px;
  }
  .empty {
    padding: 44px;
    max-width: 560px;
  }
  .empty h2 {
    font-size: 20px;
    margin-bottom: 6px;
  }
  .empty p {
    margin-top: 8px;
  }
</style>
