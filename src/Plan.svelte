<script module>
  import { LOCALE, asis } from './i18n.js';
  import { shownValue } from './schedule.js';
  // Also for a proposal of the AI in ReplaceProposal.svelte.
  /** Where the pages of a run come from; with an empty name, only from the list of the task. */
  export const SOURCES = [
    ['', 'Only the pages that are in its list'],
    ['category', 'Category'],
    ['template', 'Pages with a template'],
    ['whatlinkshere', 'Links to a page'],
    ['external_links', 'External link'],
    ['search', 'Search'],
    ['quarry', 'Query on Quarry'],
    ['petscan', 'Query on PetScan'],
    ['pagepile', 'List on PagePile'],
    ['updated', 'New pages'],
    ['problemlist', 'Problem list (wiki page)'],
  ];
  /** What to fill in with such a source. */
  export const VALUES = {
    category: 'Name of the category',
    template: 'Name of the template',
    whatlinkshere: 'Page title',
    external_links: 'For example *.example.org',
    search: 'For example insource:"currently"',
    problemlist: 'Page title',
    quarry: 'Address or number of the query on Quarry',
    petscan: 'PSID or address of the query',
    pagepile: 'Number or address of the list',
  };
  // 1 January 2024 was a Monday.
  export const DAYS = [1, 2, 3, 4, 5, 6, 7].map((n) => [
    n,
    new Date(2024, 0, n, 12).toLocaleDateString(LOCALE, { weekday: 'long' }),
  ]);
  // For the list of tasks too: `r` is a schedule as the core gives it.
  export const running = (r) => r.runs[0]?.state === 'running';
  export const moment = (s) => new Date(s).toLocaleString(LOCALE, { dateStyle: 'medium', timeStyle: 'short' });
  const clock = (t) => new Date(`2024-01-01T${t}`).toLocaleTimeString(LOCALE, { timeStyle: 'short' });
  export const when = ({ plan: p }) =>
    p.every === 'day'
      ? `Every day at ${clock(p.time)}`
      : p.every === 'hours'
        ? `Every ${p.hours} hours`
        : p.every === 'once'
          ? `Once, on ${moment(`${p.date}T${p.time}`)}`
          : `Every week on ${DAYS.filter(([n]) => p.days.includes(n))
              .map((d) => d[1])
              .join(', ')}, at ${clock(p.time)}`;
  export const handled = (r) => r.saved + r.ready + r.skipped + r.errors;
  export const stateOf = (r, paused) =>
    running(r)
      ? paused
        ? 'Paused'
        : 'Busy'
      : r.after
        ? 'Starts after the current task'
        : r.queued
          ? 'Starts in a moment'
          : r.enabled && r.next
            ? `Next: ${moment(r.next * 1000)}`
            : 'Paused';
  const source = ({ by, plan: p }) =>
    by === 'versions'
      ? asis('Tweakers')
      : [
          p.source === 'address' ? 'Articles with the old address' : SOURCES.find((x) => x[0] === p.source)?.[1],
          shownValue(p),
        ]
          .filter(Boolean)
          .join(': ');
</script>

<script>
  // When a task starts by itself, on which pages, and what came of it. The core keeps the time and does the work; this shows it, and changes the plan.
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { flushSync, onMount, tick, untrack } from 'svelte';
  import { tm, parts } from './i18n.js';
  import { call, say, shared } from './shared.svelte.js';
  import { hostOf } from './wiki.js';
  import { percent } from './percent.js';
  import { open } from './tabs.svelte.js';
  import { startPlan } from './schedule.js';
  import { view } from './Settings.svelte';
  import QuarrySource from './QuarrySource.svelte';
  import Undone from './Undone.svelte';
  // `task`: its number, or null for the one that looks for new versions of software. `from`: where the pages of its list came from, if that is known.
  // `ready` saves what you changed in the edits. `review` and `changed` are for the screen around this.
  let {
    task = null,
    wiki = '',
    name = '',
    withAi = false,
    from = null,
    ready = async () => true,
    review,
    changed = () => {},
  } = $props();
  const software = $derived(task === null);
  const STATE = { running: 'Busy', done: 'Finished', stopped: 'Stopped', failed: 'Failed' };
  const STATUS = {
    published: 'Published',
    trial: 'Approved (test)',
    ready: 'To review',
    skipped: 'Skipped',
    error: 'Error',
  };
  const test = $derived(!!shared.inst?.testmode);
  // undefined: still loading. null: this task has no times.
  let r = $state.raw(undefined);
  async function load() {
    const rows = await call('schedules');
    if (rows) r = rows.find((x) => (software ? x.by === 'versions' : x.task === task)) ?? null;
    if (looking && r) look();
  }
  onMount(() => {
    load();
    const u = [
      listen('schedule', () => {
        load();
        changed();
      }),
      listen('refreshed', load),
    ];
    return () => u.forEach((x) => x.then((f) => f()));
  });
  // While it runs, the numbers go along.
  const busy = $derived(!!r && (running(r) || r.queued || r.after));
  $effect(() => {
    if (!busy) return;
    const h = setInterval(load, 1500);
    return () => clearInterval(h);
  });

  // The account that publishes: its name, or why it cannot do this work. New versions of software go to Wikidata.
  let account = $state.raw(null);
  const place = $derived(software ? 'wikidata' : wiki);
  const site = $derived(software ? 'www.wikidata.org' : hostOf(wiki));
  const publishes = $derived(!!(form ? form.publish : r?.plan.publish));
  function askAccount() {
    account = { busy: true };
    invoke('schedule_account', { wiki: place }).then(
      (n) => (account = { name: n }),
      (e) => (account = { error: String(e) }),
    );
  }
  $effect(() => {
    if (publishes)
      untrack(() => {
        if (!account) askAccount();
      });
  });

  // A run that publishes makes a few proposals at a time, and that number would go up and down.
  // So all its pages begin under "To review", and the number only goes down.
  const toReview = (x) =>
    running(r) && r.plan.publish && !software && x.total
      ? Math.max(x.total - x.saved - x.skipped - x.errors, 0)
      : x.ready;
  const last = $derived(r?.runs[0]);
  let looking = $state(false);
  let pages = $state.raw([]);
  async function look() {
    const x = await call('schedule_pages', { id: r.id });
    if (x && looking) pages = x;
  }
  function show() {
    looking = !looking;
    pages = [];
    if (looking) look();
  }
  async function act(cmd, args = {}) {
    await call(cmd, { id: r.id, ...args });
    await load();
    changed();
  }

  // The form: the plan itself, and whether the wiki approved the bot for it.
  let form = $state(null),
    sure = $state(false);
  let el = $state();
  const two = (n) => String(n).padStart(2, '0');
  const today = () => {
    const d = new Date();
    return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
  };
  const fresh = () => ({
    every: 'day',
    time: '03:00',
    days: [1],
    hours: 6,
    date: today(),
    pages: 25,
    publish: false,
    again: false,
    source: '',
    value: '',
    column: '',
    change: null,
    now: false,
  });
  /** New pages come from where the list came from, as far as a run can do that. */
  const begun = () =>
    from?.change
      ? { source: 'address', change: from.change }
      : from && SOURCES.some(([k]) => k && k === from.kind)
        ? { source: from.kind, value: from.value ?? '' }
        : {};
  const known = $derived(r?.plan.source === 'quarry' ? r.plan.value : '');
  async function begin() {
    sure = false;
    form = r ? { ...fresh(), ...r.plan, date: r.plan.date || today() } : { ...fresh(), ...begun() };
    await tick();
    el?.scrollIntoView({ block: 'nearest' });
    el?.querySelector('input, select')?.focus({ preventScroll: true });
  }
  const atOnce = $derived(form?.every === 'once' && form.now);
  const value = $derived(VALUES[form?.source]);
  const starting = $derived(form && startPlan(form, fresh(), !!r));
  let quarry = $state(),
    saving = $state(false);
  // When it only runs now, the browser must not check the fields for the time: off for a moment.
  let hurry = $state(false);
  const startNow = () => {
    if (starting.also) return;
    flushSync(() => (hurry = true));
    setTimeout(() => (hurry = false));
  };
  async function save(e) {
    e.preventDefault();
    if (saving) return;
    saving = true;
    try {
      await store(e.submitter?.value === 'now');
    } finally {
      saving = false;
    }
  }
  async function store(atonce) {
    if (!software && form.source === 'quarry' && !(await quarry.ready())) return;
    if (!(await ready())) return;
    const times = $state.snapshot(form);
    const { also, plan } = atonce ? startPlan(times, fresh(), !!r) : { also: false, plan: times };
    const id = await call('schedule_save', {
      task,
      wiki,
      name,
      config: null,
      plan: {
        ...plan,
        ...(software && { source: '' }),
        value: !software && value ? plan.value : '',
        now: plan.every === 'once' && plan.now,
      },
      software,
    });
    if (id === undefined) return;
    if (also) await call('schedule_now', { id });
    form = null;
    say(
      also || (plan.every === 'once' && plan.now)
        ? 'Saved. The task starts now.'
        : 'Saved. The task starts by itself at that time.',
    );
    await load();
    changed();
  }
</script>

<section class="plan">
  <h3>By itself, at set times</h3>
  {#if r === null || form}<p class="muted">
      The app, the AI or a script does this work by itself. It keeps the edits for you, or publishes them with a bot
      account. Keep the app open and the computer on. If the app was closed at the set time, the task starts when you
      open it again.
    </p>{/if}
  {#if publishes}
    <p class="block account" class:caution={account?.error}>
      {#if !account || account.busy}Busy
      {:else if account.name}<span>Bot account on {site}: <strong><bdi>{account.name}</bdi></strong> ✓</span>
      {:else}<span>{tm(account.error)}</span>
        <button
          type="button"
          onclick={() => {
            view.section = 'accounts';
            open('settings');
          }}
        >
          Accounts
        </button> <button type="button" onclick={askAccount}>Check again</button>{/if}
    </p>
    {#if test}<p class="block">Test mode is on: tasks run, but nothing is published.</p>{/if}
  {/if}

  {#if r === null && !form}<p class="row">
      <button onclick={begin}>Schedule</button><span class="muted">Nothing is scheduled yet.</span>
    </p>{/if}

  {#if r}
    <div class="block card" class:now={running(r)}>
      <div class="head">
        <strong>{stateOf(r, shared.paused)}</strong><span class="muted">
          {when(r)} · {r.plan.publish ? 'Publishes by itself' : 'Keeps the edits for you'} · {source(r)}
        </span>
      </div>
      {#if running(r)}
        <div class="going">
          <progress max={Math.max(last.total, handled(last), 1)} value={handled(last)} aria-label="This task is busy"
          ></progress>{#if last.total}<strong>{percent(handled(last), last.total)}</strong><span>
              {handled(last)} of {Math.max(last.total, handled(last))}
            </span>{/if}<button onclick={() => invoke('pause', { on: !shared.paused })}>
            {shared.paused ? 'Go on' : 'Pause'}
          </button><button onclick={() => invoke('stop')}>Stop</button>
        </div>
        <p class="clip">{shared.scheduled?.id === r.id ? (shared.scheduled.progress?.text ?? '') : ''}</p>
      {/if}
      {#if last}
        {#if !running(r)}<p>
            Last run: {moment(last.started)}. <strong class:error={last.state === 'failed'}>{STATE[last.state]}</strong>
          </p>{/if}
        <p class="numbers">
          {#each [['published', last.saved], ['ready', toReview(last)], ['skipped', last.skipped], ['error', last.errors]] as [k, n] (k)}<span
              class:zero={!n}
            >
              {STATUS[k]}: <strong>{n}</strong>
            </span>{/each}
        </p>
        {#if last.text}<p class={last.state === 'failed' ? 'error' : 'muted'}>{parts(last.text)}</p>{/if}
      {/if}
      {#if r.undone.length && !running(r)}<Undone
          task={r.task}
          wiki={r.wiki}
          edits={r.undone}
          done={async () => {
            await load();
            changed();
          }}
        />{/if}
      <p class="row">
        {#if !running(r)}<button disabled={r.queued} onclick={() => act('schedule_now')}>Run now</button>{/if}
        {#if r.review}<button class="main" onclick={review}>Review ({r.review})</button>{/if}
        <!-- During a run, Pause is about that run. -->
        {#if !running(r)}<button onclick={() => act('schedule_on', { on: !r.enabled })}>
            {r.enabled ? 'Pause' : 'Go on'}
          </button>{/if}
        {#if !form}<button onclick={begin}>Change</button>{/if}
        {#if last}<button aria-expanded={looking} onclick={show}>What it did</button>{/if}
        {#if !running(r)}<button
            title="The schedule stays in the trash for 30 days. The task stays."
            onclick={() => {
              form = null;
              looking = false;
              act('schedule_remove');
            }}
          >
            Remove schedule
          </button>{/if}
      </p>
      {#if looking}
        <div class="did">
          <h4>{software ? 'Versions of the last run' : 'Pages of the last run'}</h4>
          {#if pages.length}<ul class="pages">
              {#each pages as p (p.title)}<li>
                  {#if p.item}<button class="link" onclick={() => open('item', { id: p.item }, p.item)}>
                      <bdi>{p.title}</bdi>
                    </button>{:else}<strong data-page={p.title} data-wiki={r.wiki}><bdi>{p.title}</bdi></strong>{/if}
                  <span>{STATUS[p.status]}</span> <span class="muted">{tm(p.reason)}</span>{#if p.rev}
                    <button
                      class="link"
                      onclick={() => call('open_wiki', { wiki: r.wiki, title: p.title, diff: p.rev })}
                    >
                      View change
                    </button>{/if}
                </li>{/each}
            </ul>
          {:else}<p class="muted">Nothing found.</p>{/if}
          {#if r.runs.length > 1}<h4>Earlier runs</h4>
            <ul class="pages">
              {#each r.runs.slice(1) as x (x.id)}<li>
                  {moment(x.started)} <strong class:error={x.state === 'failed'}>{STATE[x.state]}</strong>
                  <span class="muted">{parts(x.text)}</span>
                </li>{/each}
            </ul>{/if}
        </div>
      {/if}
    </div>
  {/if}

  {#if form}
    <form class="block" bind:this={el} onsubmit={save}>
      {#if software}
        <fieldset>
          <legend>Which versions?</legend>
          <p class="muted">
            The app compares the latest articles of Tweakers, a Dutch website about software, with Wikidata.
          </p>
        </fieldset>
      {:else}<fieldset>
          <legend>On which pages?</legend>
          {#if form.source === 'address'}<p>{shownValue(form)}</p>
            <p class="muted">
              The articles with a link to the old address. The app looks for them at the start of each run.
            </p>
          {:else}<label>
              Get new pages before each run from<select
                bind:value={form.source}
                onchange={() => {
                  form.value = '';
                  form.column = '';
                }}
              >
                {#each SOURCES as [k, n] (k)}<option value={k}>{n}</option>{/each}
              </select>
            </label>
            {#if form.source === 'quarry'}<QuarrySource bind:this={quarry} bind:plan={form} {wiki} {known} />
            {:else if value}<label>{value}<input bind:value={form.value} required /></label>{/if}
            {#if form.source === 'petscan' || form.source === 'pagepile'}<p class="muted">
                You choose the namespaces there. Items on Wikidata become the pages of this wiki. The app refuses a list
                for another wiki.
              </p>{/if}{/if}
          <label class="checkrow">
            <input type="checkbox" bind:checked={form.again} /> Look again at pages that were skipped or went wrong before
          </label>
        </fieldset>{/if}
      <fieldset>
        <legend>When?</legend>
        <div class="row">
          <label>
            How often<select bind:value={form.every}>
              <option value="day">Every day</option><option value="week">On certain days</option><option value="hours">
                Every so many hours
              </option><option value="once">One time</option>
            </select>
          </label>
          {#if form.every === 'once' && !form.now}<label>
              Date<input type="date" min={today()} bind:value={form.date} required disabled={hurry} />
            </label>{/if}
          {#if form.every === 'hours'}<label>
              Number of hours<input type="number" min="1" max="720" bind:value={form.hours} required disabled={hurry} />
            </label>
          {:else if !atOnce}<label>
              Time<input type="time" bind:value={form.time} required disabled={hurry} />
            </label>{/if}
          {#if form.every === 'once'}<button
              type="button"
              class="at"
              aria-pressed={form.now}
              onclick={() => (form.now = !form.now)}
            >
              Now
            </button>{/if}
        </div>
        {#if atOnce}<p class="muted">The task starts as soon as you save.</p>{/if}
        {#if form.every === 'week'}<div class="days">
            {#each DAYS as [n, day] (n)}<label class="checkrow">
                <input type="checkbox" value={n} bind:group={form.days} />
                {day}
              </label>{/each}
          </div>{/if}
        {#if !software || form.publish}<label class="short">
            {withAi ? 'At most this many pages in each run' : 'At most this many edits in each run'}<input
              type="number"
              min="0"
              bind:value={form.pages}
              required
            />
          </label>
          <p class="muted">Zero means no limit.</p>{/if}
      </fieldset>
      <fieldset>
        <legend>What happens with the edits?</legend>
        <label class="checkrow">
          <input type="radio" value={false} bind:group={form.publish} />
          {software ? 'Keep them for me: I save them in Software versions' : 'Keep them for me: I review them first'}
        </label>
        <label class="checkrow">
          <input type="radio" value={true} bind:group={form.publish} /> Publish by itself, with the bot account
        </label>
        {#if form.publish}
          {#if software}<p class="muted">
              Only what is certain is published: the release is on GitHub, in the repository that the item names, or you
              chose or saved the item of that program yourself before. The others wait for you. A message on the talk
              page of the bot on Wikidata stops the work.
            </p>
          {:else}<p class="muted">
              Edits with a warning still wait for you. A message on the talk page of the bot stops the work.
            </p>{/if}
          {#if withAi}<p class="block caution">
              Nobody checks what the AI writes before it is published. Many wikis do not allow that.
            </p>{/if}
          <label class="checkrow">
            <input type="checkbox" bind:checked={sure} required /> The wiki approved my bot for exactly this work
          </label>
        {/if}
      </fieldset>
      <p class="row">
        <button class="main" disabled={saving}>Save</button><button value="now" disabled={saving} onclick={startNow}>
          Start now
        </button><button type="button" onclick={() => (form = null)}>Cancel</button>
      </p>
      <p class="muted">
        {starting.also
          ? '"Start now" saves the task and also runs it right away, next to the times above.'
          : '"Start now" runs the task once, right away. You do not have to choose a time.'}
      </p>
    </form>
  {/if}
</section>

<style>
  .plan {
    display: grid;
    gap: 12px;
    font-size: 14px;
  }
  .head,
  .row,
  .going,
  .numbers,
  .days {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }
  h3 {
    font-size: 16px;
  }
  h4 {
    margin: 10px 0 4px;
    font-size: 14px;
  }
  .card {
    display: grid;
    gap: 7px;
  }
  .now {
    border-color: var(--accent);
  }
  .going progress {
    flex: 1;
    min-width: 120px;
    height: 14px;
    accent-color: var(--accent);
  }
  .clip {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-height: 1.5em;
  }
  .zero {
    color: var(--muted);
  }
  .numbers {
    gap: 4px 18px;
    font-variant-numeric: tabular-nums;
  }
  .pages {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 280px;
    overflow-y: auto;
  }
  .pages li {
    padding: 3px 0;
    border-top: 1px solid var(--edge);
    overflow-wrap: anywhere;
  }
  form {
    display: grid;
    gap: 14px;
  }
  fieldset {
    display: grid;
    gap: 9px;
    margin: 0;
    padding: 10px 14px 14px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    min-width: 0;
  }
  legend {
    padding: 0 6px;
    font-weight: 650;
    font-size: 15px;
  }
  .row .at {
    align-self: end;
  }
  .at[aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--choose);
    font-weight: 600;
  }
  .row label {
    flex: 0 1 220px;
  }
  .short {
    max-width: 280px;
  }
</style>
