<script module>
  import { LOCALE } from './i18n.js';
  // Also for a proposal of the AI in ReplaceProposal.svelte.
  /** Where the pages of a run come from; with an empty name, only from the list of the task. */
  export const SOURCES = [['', 'Only the pages that are in its list'], ['category', 'Category'], ['template', 'Pages with a template'], ['whatlinkshere', 'Links to a page'], ['external_links', 'External link'], ['search', 'Search'], ['quarry', 'Query on Quarry'], ['petscan', 'Query on PetScan'], ['pagepile', 'List on PagePile'], ['updated', 'New pages'], ['problemlist', 'Problem list (wiki page)']];
  /** What to fill in with such a source. */
  export const VALUES = { category: 'Name of the category', template: 'Name of the template', whatlinkshere: 'Page title', external_links: 'For example *.example.org', search: 'For example insource:"currently"', problemlist: 'Page title',
    quarry: 'Address or number of the query on Quarry', petscan: 'PSID or address of the query', pagepile: 'Number or address of the list' };
  // 1 January 2024 was a Monday.
  export const DAYS = [1, 2, 3, 4, 5, 6, 7].map((n) => [n, new Date(2024, 0, n, 12).toLocaleDateString(LOCALE, { weekday: 'long' })]);
</script>

<script>
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { flushSync, onMount, tick, untrack } from 'svelte';
  import { asis, tm, parts } from './i18n.js';
  import { aiOn, call, say, shared } from './shared.svelte.js';
  import { hostOf } from './wiki.js';
  import { percent } from './percent.js';
  import { open, taskName } from './tabs.svelte.js';
  import { compose, partsOf } from './improve.js';
  import { rule } from './newtask.js';
  import { nameOf, rulesOf, shownValue, simpleRules, startPlan } from './schedule.js';
  import { view } from './Settings.svelte';
  import AddressFields from './AddressFields.svelte';
  import QuarrySource from './QuarrySource.svelte';
  import RuleRow from './RuleRow.svelte';
  import TrashLink from './TrashLink.svelte';
  import Undone from './Undone.svelte';
  // Tasks that start by themselves. The core keeps the time and does the work; this shows it, and changes the plan.
  let { tab } = $props();
  let rows = $state.raw(null);
  const BY = { ai: 'AI', script: 'Script', rules: 'Rules', versions: 'Wikidata' };
  // What the AI can improve; the instruction for each part is in improve.js.
  const PARTS = { language: 'Spelling and grammar', readability: 'Long or unclear sentences', neutrality: 'Promotional or judging wording', outdated: 'Vague words for time, such as "currently"',
    introduction: 'An introduction that leaves out the most important things', links: 'Links to other articles', markup: 'Mistakes in the wikitext', sources: 'Sources for sentences without a footnote (uses more)' };
  const STATE = { running: 'Busy', done: 'Finished', stopped: 'Stopped', failed: 'Failed' };
  const STATUS = { published: 'Published', trial: 'Approved (test)', ready: 'To review', skipped: 'Skipped', error: 'Error' };
  const test = $derived(!!shared.inst?.testmode);
  const running = (r) => r.runs[0]?.state === 'running';

  async function load() { rows = (await call('schedules')) ?? rows ?? []; if (looking) look(looking); }
  onMount(() => {
    load();
    const u = [listen('schedule', load), listen('refreshed', load)];
    return () => u.forEach((x) => x.then((f) => f()));
  });
  // While one runs, the numbers go along.
  const busy = $derived(!!rows?.some((r) => running(r) || r.queued || r.after));
  $effect(() => { if (!busy) return; const h = setInterval(load, 1500); return () => clearInterval(h); });

  // The account per wiki: its name, or why it cannot do this work.
  let accounts = $state({});
  function askAccount(wiki) {
    if (accounts[wiki]) return;
    accounts[wiki] = { busy: true };
    invoke('schedule_account', { wiki }).then((name) => (accounts[wiki] = { name }), (e) => (accounts[wiki] = { error: String(e) }));
  }
  // Only publishing needs the account. New versions of software go to Wikidata.
  const place = (versions, publish, wiki) => (!publish ? [] : versions ? ['wikidata'] : [wiki]);
  const siteOf = (wiki) => (wiki === 'wikidata' ? 'www.wikidata.org' : hostOf(wiki));
  const wikis = $derived([...new Set([...(rows ?? []).flatMap((r) => place(r.by === 'versions', r.plan.publish, r.wiki)), ...(form ? place(form.by === 'versions', form.plan.publish, form.wiki) : [])])]);
  $effect(() => { const list = wikis; untrack(() => list.forEach(askAccount)); });
  function again() { accounts = {}; wikis.forEach(askAccount); }

  const moment = (s) => new Date(s).toLocaleString(LOCALE, { dateStyle: 'medium', timeStyle: 'short' });
  const clock = (t) => new Date(`2024-01-01T${t}`).toLocaleTimeString(LOCALE, { timeStyle: 'short' });
  const when = ({ plan: p }) => (p.every === 'day' ? `Every day at ${clock(p.time)}` : p.every === 'hours' ? `Every ${p.hours} hours` : p.every === 'once' ? `Once, on ${moment(`${p.date}T${p.time}`)}`
    : `Every week on ${DAYS.filter(([n]) => p.days.includes(n)).map((d) => d[1]).join(', ')}, at ${clock(p.time)}`);
  const source = ({ by, plan: p }) => by === 'versions' ? asis('Tweakers') : [p.source === 'address' ? 'Articles with the old address' : SOURCES.find((x) => x[0] === p.source)?.[1], shownValue(p)].filter(Boolean).join(': ');
  const handled = (r) => r.saved + r.ready + r.skipped + r.errors;

  // A run that publishes makes a few proposals at a time, and that number would go up and down.
  // So all its pages begin under "To review", and the number only goes down.
  const toReview = (r, x) => (running(r) && r.plan.publish && r.by !== 'versions' && x.total ? Math.max(x.total - x.saved - x.skipped - x.errors, 0) : x.ready);

  let looking = $state(0);
  let pages = $state.raw([]);
  async function look(id) { const r = await call('schedule_pages', { id }); if (r && looking === id) pages = r; }
  function show(id) { looking = looking === id ? 0 : id; pages = []; if (looking) look(id); }

  async function act(cmd, args) { await call(cmd, args); await load(); }
  const openTask = (r, step) => open('workbench', { task: r.task, step }, r.name, r.wiki);

  // The form: a new schedule, or one that you change.
  let form = $state(null);
  let tasks = $state.raw([]);
  let el = $state();
  const two = (n) => String(n).padStart(2, '0');
  const today = () => { const d = new Date(); return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`; };
  const fresh = () => ({ change: false, by: aiOn() ? 'improve' : 'links', task: null, wiki: '', name: '', instruction: '', improving: ['language', 'readability', 'neutrality', 'markup'], more: '', dead: false, program: '', args: '', sure: false, rules: [rule({})], address: { old: '', new: '', variants: true, starts: false }, known: '',
    plan: { every: 'day', time: '03:00', days: [1], hours: 6, date: today(), pages: 25, publish: false, again: false, source: 'category', value: '', column: '', change: null, now: false } });
  // What waited in the tab can come from an older version of the app.
  const filled = (kept) => ({ ...fresh(), ...kept, plan: { ...fresh().plan, ...kept?.plan } });
  async function begin(f) { form = f; await tick(); el?.scrollIntoView({ block: 'start' }); el?.querySelector('input, select')?.focus({ preventScroll: true }); }
  async function change(r) {
    const f = { ...fresh(), change: true, by: r.by === 'versions' ? 'versions' : 'task', task: r.task, wiki: r.wiki, name: taskName(r.name), known: r.plan.source === 'quarry' ? r.plan.value : '', plan: { ...fresh().plan, ...r.plan, date: r.plan.date || today() } };
    if (r.by === 'ai' || r.by === 'rules') {
      const config = (await invoke('tasks', { wiki: r.wiki }).catch(() => [])).find((t) => t.id === r.task)?.config;
      if (r.by === 'rules' && simpleRules(config, r.plan)) Object.assign(f, { by: 'replace', rules: structuredClone(config.rules), config });
      // The parts can be chosen again, unless you changed the instruction yourself in Bot edits.
      const made = r.by === 'ai' && config && partsOf(config.ai_instruction);
      if (made) Object.assign(f, { by: 'improve', improving: made.parts, more: made.more, dead: config.dead_links, config });
    }
    await begin(f);
  }
  // Most wikis have a category for dead links; that is a good beginning.
  $effect(() => {
    if (form?.by !== 'links' || form.change) return;
    const wiki = form.wiki;
    invoke('link_starts', { wiki }).then((r) => { if (r.category && form?.by === 'links' && form.wiki === wiki && form.plan.source === 'category' && !form.plan.value) form.plan.value = r.category.replace(/^[^:]+:/, ''); }, () => {});
  });
  $effect(() => {
    const wiki = form?.wiki;
    if (wiki === undefined) return;
    // An answer about the wiki you chose before comes too late.
    let old = false;
    invoke('tasks', { wiki }).then((r) => { if (!old) tasks = r; }, () => { if (!old) tasks = []; });
    return () => { old = true; };
  });
  /** Makes a task in Bot edits. What you filled in here waits in the tab until you come back. */
  let leaving = false;
  function newTask() {
    leaving = true;
    const { wiki } = form;
    tab.s = { form: $state.snapshot(form) };
    open('workbench', { updated: true }, undefined, wiki);
  }
  // "Schedule" in Bot edits: that task, and its plan if it has one.
  $effect(() => {
    if (leaving || !(tab.s.plan || tab.s.form) || !rows) return;
    untrack(async () => {
      const task = tab.s.plan, kept = $state.snapshot(tab.s.form);
      if (!task) { tab.s = {}; begin(filled(kept)); return; }
      const there = rows.find((r) => r.task === task);
      tab.s = {};
      if (there) { change(there); return; }
      for (const wiki of ['', ...shared.inst.wikis.map((w) => w.host)]) {
        const t = (await invoke('tasks', { wiki }).catch(() => [])).find((t) => t.id === task);
        if (t) { const f = filled(kept); begin({ ...f, sure: false, by: 'task', task, wiki, name: t.name, plan: { ...f.plan, source: f.plan.value || f.plan.source === 'updated' ? f.plan.source : '' } }); return; }
      }
    });
  });
  const atOnce = $derived(form?.plan.every === 'once' && form.plan.now);
  const chosen = $derived(form?.by === 'task' ? tasks.find((t) => t.id === form.task) : null);
  const withAi = $derived(form?.by === 'ai' || form?.by === 'improve' || !!chosen?.config.ai_instruction.trim());
  const value = $derived(VALUES[form?.plan.source]);
  // The articles with a web address: the task looks for them itself.
  const byAddress = $derived(form?.by === 'address' || form?.plan.source === 'address');
  const starting = $derived(form && startPlan(form.plan, fresh().plan, form.change));
  let quarry = $state(), saving = $state(false);
  // When it only runs now, the browser must not check the fields for the time: off for a moment.
  let hurry = $state(false);
  const startNow = () => { if (starting.also) return; flushSync(() => (hurry = true)); setTimeout(() => (hurry = false)); };
  async function save(e) {
    e.preventDefault();
    if (saving) return;
    saving = true;
    try { await store(e.submitter?.value === 'now'); } finally { saving = false; }
  }
  async function store(atonce) {
    if (form.by !== 'versions' && !byAddress && form.plan.source === 'quarry' && !(await quarry.ready())) return;
    const { change, by, task, wiki, name: given, instruction, program, args, plan: times, improving, more, dead, address, config: old, ...rest } = $state.snapshot(form);
    const software = by === 'versions', rules = rulesOf(rest.rules, old?.rules);
    const { also, plan } = atonce ? startPlan(times, fresh().plan, change) : { also: false, plan: times };
    if (by === 'replace') {
      if (!rules.length) { say('Fill in what should happen on each page.', true); return; }
      const wrong = (await Promise.all(rules.map((r) => call('rule_check', { rule: r })))).flat().filter(Boolean);
      if (wrong.length) { say(wrong.join(' '), true); return; }
    }
    const name = given.trim() || (by === 'replace' ? nameOf(rules) : '');
    if (by === 'address') Object.assign(plan, { source: 'address', change: address });
    const config = by === 'ai' ? { ai_instruction: instruction } : by === 'script' ? { program, program_args: args } : by === 'replace' ? { ...old, rules } : by === 'links' ? { dead_links: true, dead_links_plain: true }
      : by === 'improve' ? { redirects_skip: true, dp_skip: true, ...old, ai_instruction: compose(improving, more), dead_links: dead, dead_links_plain: dead } : null;
    if (change && config && (await call('task_save', { id: task, name, config })) === undefined) return;
    const id = await call('schedule_save', { task: !software && (change || by === 'task') ? task : null, wiki, name, config, plan: { ...plan, ...(software && { source: '' }), value: !software && value ? plan.value : '', now: plan.every === 'once' && plan.now }, software });
    if (id === undefined) return;
    if (also) await call('schedule_now', { id });
    form = null; say(also || (plan.every === 'once' && plan.now) ? 'Saved. The task starts now.' : 'Saved. The task starts by itself at that time.'); await load();
  }
</script>

<section>
  <header><h2>Scheduled tasks</h2>{#if !form}<button class="main" onclick={() => begin(fresh())}>New scheduled task</button>{/if}</header>
  <p class="muted">The app, the AI or a script does this work by itself. It keeps the edits for you, or publishes them with a bot account. Keep the app open and the computer on. If the app was closed at the set time, the task starts when you open it again.</p>

  {#each wikis as wiki (wiki)}{@const a = accounts[wiki]}
    <p class="block account" class:caution={a?.error}>
      {#if !a || a.busy}Busy
      {:else if a.name}<span>Bot account on {siteOf(wiki)}: <strong><bdi>{a.name}</bdi></strong> ✓</span>
      {:else}<span>{tm(a.error)}</span> <button onclick={() => { view.section = 'accounts'; open('settings'); }}>Accounts</button> <button onclick={again}>Check again</button>{/if}
    </p>
  {/each}
  {#if test}<p class="block">Test mode is on: tasks run, but nothing is published.</p>{/if}

  {#if form}
    <form class="block" bind:this={el} onsubmit={save}>
      <h3>{form.change ? form.name : 'New scheduled task'}</h3>
      {#if !form.change}
        <fieldset><legend>1. What should happen?</legend>
          {#if aiOn()}<label class="checkrow"><input type="radio" value="improve" bind:group={form.by} /> Improve articles with AI</label>{/if}
          <label class="checkrow"><input type="radio" value="replace" bind:group={form.by} /> Find and replace</label>
          <label class="checkrow"><input type="radio" value="address" bind:group={form.by} /> Replace a web address</label>
          <label class="checkrow"><input type="radio" value="links" bind:group={form.by} /> Find dead links, and add an archived version</label>
          {#if !rows?.some((r) => r.by === 'versions')}<label class="checkrow"><input type="radio" value="versions" bind:group={form.by} /> Update software versions on Wikidata</label>{/if}
          {#if aiOn()}<label class="checkrow"><input type="radio" value="ai" bind:group={form.by} /> The AI, with an instruction of your own</label>{/if}
          <label class="checkrow"><input type="radio" value="script" bind:group={form.by} /> A script on this computer</label>
          <label class="checkrow"><input type="radio" value="task" bind:group={form.by} /> A task that you already have in Bot edits</label>
          {#if shared.inst.wikis.length && form.by !== 'versions'}<label>Wiki<select bind:value={form.wiki} onchange={() => (form.task = null)}><option value="">{hostOf('')}</option>{#each shared.inst.wikis.filter((w) => w.host !== hostOf('')) as w (w.host)}<option value={w.host}>{w.host}</option>{/each}</select></label>{/if}
          {#if form.by === 'task'}
            <label>Task<select bind:value={form.task} required>{#each tasks as t (t.id)}<option value={t.id}>{t.name}</option>{/each}</select></label>
            <p><button type="button" onclick={newTask}>New task</button></p>
          {:else if form.by === 'address'}<AddressFields bind:change={form.address} />
          {:else if form.by !== 'versions'}
            <label>Name<input bind:value={form.name} maxlength="200" placeholder={form.by === 'replace' ? nameOf(form.rules) : ''} required={form.by !== 'replace'} /></label>
            {#if form.by === 'ai'}<label>What should the AI do on each page?<textarea rows="4" bind:value={form.instruction} required></textarea></label>
            {:else if form.by === 'script'}
              <label>Program or script<input class="mono" bind:value={form.program} spellcheck="false" placeholder={asis('python')} required /></label>
              <label>Arguments<input class="mono" bind:value={form.args} spellcheck="false" placeholder={'"C:\\scripts\\edit.py" "%%title%%"'} /></label>
              <p class="muted">The script gets the wikitext of each page as input, and prints the new wikitext.</p>
            {/if}
          {/if}
        </fieldset>
      {/if}
      {#if form.by === 'replace'}
        <fieldset><legend>Find and replace</legend>
          <div>{#each form.rules as _, i}<RuleRow bind:r={form.rules[i]} nr={String(i + 1)} compact={!form.change} first={i === 0} up={() => { const [x] = form.rules.splice(i, 1); form.rules.splice(i - 1, 0, x); }} dropped={() => form.rules.splice(i, 1)} vies={() => {}} />{/each}</div>
          <p><button type="button" onclick={() => form.rules.push(rule({}))}>Add rule</button></p>
          <p class="muted">Leave "Replace with" empty to remove the text.</p>
        </fieldset>
      {/if}
      {#if form.by === 'improve'}
        <fieldset><legend>What should be improved?</legend>
          {#each Object.entries(PARTS) as [k, n] (k)}<label class="checkrow"><input type="checkbox" value={k} bind:group={form.improving} /> {n}</label>{/each}
          <label class="checkrow"><input type="checkbox" bind:checked={form.dead} /> Dead links: add an archived version (slower)</label>
          <label>Something else (optional)<textarea rows="2" bind:value={form.more} required={!form.improving.length}></textarea></label>
          <details><summary>What the AI gets to read</summary><pre dir="ltr">{compose(form.improving, form.more)}</pre></details>
        </fieldset>
      {/if}
      {#if form.by === 'versions'}
        <fieldset><legend>2. Which versions?</legend><p class="muted">The app compares the latest articles of Tweakers, a Dutch website about software, with Wikidata.</p></fieldset>
      {:else}<fieldset><legend>2. On which pages?</legend>
        {#if byAddress}<p>{form.plan.change ? shownValue(form.plan) : 'The articles with a link to the old address. The app looks for them at the start of each run.'}</p>
        {:else}<label>Get new pages before each run from<select bind:value={form.plan.source} onchange={() => { form.plan.value = ''; form.plan.column = ''; }}>{#each SOURCES.filter(([k]) => k || form.change || form.by === 'task') as [k, n] (k)}<option value={k}>{n}</option>{/each}</select></label>
        {#if form.plan.source === 'quarry'}<QuarrySource bind:this={quarry} bind:plan={form.plan} wiki={form.wiki} known={form.known} />
        {:else if value}<label>{value}<input bind:value={form.plan.value} required /></label>{/if}
        {#if form.plan.source === 'petscan' || form.plan.source === 'pagepile'}<p class="muted">You choose the namespaces there. Items on Wikidata become the pages of this wiki. The app refuses a list for another wiki.</p>{/if}{/if}
        <label class="checkrow"><input type="checkbox" bind:checked={form.plan.again} /> Look again at pages that were skipped or went wrong before</label>
      </fieldset>{/if}
      <fieldset><legend>3. When?</legend>
        <div class="row">
          <label>How often<select bind:value={form.plan.every}><option value="day">Every day</option><option value="week">On certain days</option><option value="hours">Every so many hours</option><option value="once">One time</option></select></label>
          {#if form.plan.every === 'once' && !form.plan.now}<label>Date<input type="date" min={today()} bind:value={form.plan.date} required disabled={hurry} /></label>{/if}
          {#if form.plan.every === 'hours'}<label>Number of hours<input type="number" min="1" max="720" bind:value={form.plan.hours} required disabled={hurry} /></label>
          {:else if !atOnce}<label>Time<input type="time" bind:value={form.plan.time} required disabled={hurry} /></label>{/if}
          {#if form.plan.every === 'once'}<button type="button" class="at" aria-pressed={form.plan.now} onclick={() => (form.plan.now = !form.plan.now)}>Now</button>{/if}
        </div>
        {#if atOnce}<p class="muted">The task starts as soon as you save.</p>{/if}
        {#if form.plan.every === 'week'}<div class="days">{#each DAYS as [n, day] (n)}<label class="checkrow"><input type="checkbox" value={n} bind:group={form.plan.days} /> {day}</label>{/each}</div>{/if}
        {#if form.by !== 'versions' || form.plan.publish}<label class="short">{withAi ? 'At most this many pages in each run' : 'At most this many edits in each run'}<input type="number" min="0" bind:value={form.plan.pages} required /></label><p class="muted">Zero means no limit.</p>{/if}
      </fieldset>
      <fieldset><legend>4. What happens with the edits?</legend>
        <label class="checkrow"><input type="radio" value={false} bind:group={form.plan.publish} /> {form.by === 'versions' ? 'Keep them for me: I save them in Software versions' : 'Keep them for me: I review them in Bot edits'}</label>
        <label class="checkrow"><input type="radio" value={true} bind:group={form.plan.publish} /> Publish by itself, with the bot account</label>
        {#if form.plan.publish}
          {#if form.by === 'versions'}<p class="muted">Only what is certain is published: the release is on GitHub, in the repository that the item names, or you chose or saved the item of that program yourself before. The others wait for you. A message on the talk page of the bot on Wikidata stops the work.</p>
          {:else}<p class="muted">Edits with a warning still wait for you. A message on the talk page of the bot stops the work.</p>{/if}
          {#if withAi}<p class="block caution">Nobody checks what the AI writes before it is published. Many wikis do not allow that.</p>{/if}
          <label class="checkrow"><input type="checkbox" bind:checked={form.sure} required /> The wiki approved my bot for exactly this work</label>
        {/if}
      </fieldset>
      <p class="row"><button class="main" disabled={saving}>Save</button><button value="now" disabled={saving} onclick={startNow}>Start now</button><button type="button" onclick={() => (form = null)}>Cancel</button></p>
      <p class="muted">{starting.also ? '"Start now" saves the task and also runs it right away, next to the times above.' : '"Start now" runs the task once, right away. You do not have to choose a time.'}</p>
    </form>
  {/if}

  {#if rows && !rows.length && !form}<p class="none">Nothing is scheduled yet.</p>{/if}
  <ul>{#each rows ?? [] as r (r.id)}{@const last = r.runs[0]}
    <li class="block" class:now={running(r)}>
      <div class="head"><h3><bdi>{taskName(r.name)}</bdi></h3><span class="by">{BY[r.by]}</span>{#if r.wiki}<span class="muted">{r.wiki}</span>{/if}<span class="space"></span>
        <strong>{running(r) ? (shared.paused ? 'Paused' : 'Busy') : r.after ? 'Starts after the current task' : r.queued ? 'Starts in a moment' : r.enabled && r.next ? `Next: ${moment(r.next * 1000)}` : 'Paused'}</strong></div>
      <p class="muted">{when(r)} · {r.plan.publish ? 'Publishes by itself' : 'Keeps the edits for you'} · {source(r)}</p>
      {#if running(r)}
        <div class="going"><progress max={Math.max(last.total, handled(last), 1)} value={handled(last)} aria-label={taskName(r.name)}></progress>{#if last.total}<strong>{percent(handled(last), last.total)}</strong><span>{handled(last)} of {Math.max(last.total, handled(last))}</span>{/if}<button onclick={() => invoke('pause', { on: !shared.paused })}>{shared.paused ? 'Go on' : 'Pause'}</button><button onclick={() => invoke('stop')}>Stop</button></div>
        <p class="clip">{shared.scheduled?.id === r.id ? (shared.scheduled.progress?.text ?? '') : ''}</p>
      {/if}
      {#if last}
        {#if !running(r)}<p>Last run: {moment(last.started)}. <strong class:error={last.state === 'failed'}>{STATE[last.state]}</strong></p>{/if}
        <p class="numbers">{#each [['published', last.saved], ['ready', toReview(r, last)], ['skipped', last.skipped], ['error', last.errors]] as [k, n] (k)}<span class:zero={!n}>{STATUS[k]}: <strong>{n}</strong></span>{/each}</p>
        {#if last.text}<p class={last.state === 'failed' ? 'error' : 'muted'}>{parts(last.text)}</p>{/if}
      {/if}
      {#if r.undone.length && !running(r)}<Undone task={r.task} wiki={r.wiki} edits={r.undone} done={load} />{/if}
      <p class="row">
        {#if !running(r)}<button disabled={r.queued} onclick={() => act('schedule_now', { id: r.id })}>Run now</button>{/if}
        {#if r.review}<button class="main" onclick={() => (r.by === 'versions' ? open('versions') : openTask(r, 'reviewing'))}>Review ({r.review})</button>{/if}
        <!-- During a run, Pause is about that run. -->
        {#if !running(r)}<button onclick={() => act('schedule_on', { id: r.id, on: !r.enabled })}>{r.enabled ? 'Pause' : 'Go on'}</button>{/if}
        <button onclick={() => change(r)}>Change</button>
        <button onclick={() => (r.by === 'versions' ? open('versions') : openTask(r, 'rules'))}>{r.by === 'versions' ? 'Software versions' : 'Open the task'}</button>
        {#if last}<button aria-expanded={looking === r.id} onclick={() => show(r.id)}>What it did</button>{/if}
        {#if !running(r)}<button title={r.by === 'versions' ? undefined : 'The schedule stays in the trash for 30 days. The task stays in Bot edits.'} onclick={() => act('schedule_remove', { id: r.id })}>Remove</button>{/if}
      </p>
      {#if looking === r.id}
        <div class="did">
          <h4>{r.by === 'versions' ? 'Versions of the last run' : 'Pages of the last run'}</h4>
          {#if pages.length}<ul class="pages">{#each pages as p (p.title)}<li>{#if p.item}<button class="link" onclick={() => open('item', { id: p.item }, p.item)}><bdi>{p.title}</bdi></button>{:else}<strong data-page={p.title} data-wiki={r.wiki}><bdi>{p.title}</bdi></strong>{/if} <span>{STATUS[p.status]}</span> <span class="muted">{tm(p.reason)}</span>{#if p.rev} <button class="link" onclick={() => call('open_wiki', { wiki: r.wiki, title: p.title, diff: p.rev })}>View change</button>{/if}</li>{/each}</ul>
          {:else}<p class="muted">Nothing found.</p>{/if}
          {#if r.runs.length > 1}<h4>Earlier runs</h4>
            <ul class="pages">{#each r.runs.slice(1) as x (x.id)}<li>{moment(x.started)} <strong class:error={x.state === 'failed'}>{STATE[x.state]}</strong> <span class="muted">{parts(x.text)}</span></li>{/each}</ul>{/if}
        </div>
      {/if}
    </li>
  {/each}</ul>
  <p><TrashLink after={rows} /></p>
</section>

<style>
  section { flex: 1; overflow-y: auto; padding: 18px 26px 28px; border-top: 1px solid var(--edge); font-size: 14px; }
  section > :global(*) { max-width: 860px; }
  header, .head, .row, .going, .numbers, .days { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; }
  header { justify-content: space-between; margin-bottom: 6px; }
  h2 { font-size: 21px; } h3 { font-size: 16px; } h4 { margin: 10px 0 4px; font-size: 14px; }
  section > .block { margin-top: 12px; }
  .none { margin-top: 24px; font-size: 16px; }
  ul { list-style: none; margin: 14px 0 0; padding: 0; }
  li.block { display: grid; gap: 7px; margin-top: 12px; }
  .now { border-color: var(--accent); }
  .by { padding: 0 8px; border-radius: 9px; background: var(--choose); font-weight: 600; font-size: 13px; }
  .space { flex: 1; }
  .going progress { flex: 1; min-width: 120px; height: 14px; accent-color: var(--accent); }
  .clip { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-height: 1.5em; }
  .zero { color: var(--muted); }
  .numbers { gap: 4px 18px; font-variant-numeric: tabular-nums; }
  .pages { margin: 0; max-height: 280px; overflow-y: auto; } .pages li { padding: 3px 0; border-top: 1px solid var(--edge); overflow-wrap: anywhere; }
  form { display: grid; gap: 14px; }
  fieldset { display: grid; gap: 9px; margin: 0; padding: 10px 14px 14px; border: 1px solid var(--edge); border-radius: 7px; min-width: 0; }
  legend { padding: 0 6px; font-weight: 650; font-size: 15px; }
  pre { margin: 6px 0 0; white-space: pre-wrap; font-size: 13px; }
  summary { cursor: pointer; }
  .row .at { align-self: end; } .at[aria-pressed='true'] { border-color: var(--accent); background: var(--choose); font-weight: 600; }
  .row label { flex: 0 1 220px; } .short { max-width: 280px; }
</style>
