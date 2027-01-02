<script>
  // All your tasks, of every wiki, with when they start by themselves.
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import { LOCALE } from './i18n.js';
  import { PHONE } from './phone.js';
  import { percent } from './percent.js';
  import { call, say, shared } from './shared.svelte.js';
  import { taskName } from './tabs.svelte.js';
  import { hostOf } from './wiki.js';
  import TrashLink from './TrashLink.svelte';
  import { handled, running, stateOf, when } from './Plan.svelte';
  // `enter` opens a task, perhaps at a step; `software` opens the one that looks for new versions of software; `add` makes a new one.
  let { enter, software, add, file } = $props();
  let tasks = $state.raw(null),
    plans = $state.raw([]);
  async function loadPlans() {
    if (!PHONE) plans = (await call('schedules')) ?? plans;
  }
  async function load() {
    const [t] = await Promise.all([call('task_list'), loadPlans()]);
    tasks = t ?? tasks ?? [];
  }
  onMount(() => {
    load();
    const u = [listen('schedule', load), listen('refreshed', load)];
    return () => u.forEach((x) => x.then((f) => f()));
  });
  // While one runs, the numbers go along.
  const busy = $derived(plans.some((r) => running(r) || r.queued || r.after));
  $effect(() => {
    if (!busy) return;
    const h = setInterval(loadPlans, 1500);
    return () => clearInterval(h);
  });

  const KEY = 'tasks-wiki';
  // null: every wiki.
  let only = $state(localStorage.getItem(KEY));
  const choose = (e) => {
    only = e.currentTarget.value === '*' ? null : e.currentTarget.value;
    if (only === null) localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, only);
  };
  const all = $derived([
    ...(tasks ?? [])
      .map((t) => ({
        key: t.id,
        id: t.id,
        name: t.name,
        host: hostOf(t.wiki),
        wiki: t.wiki,
        first: t.first,
        count: Object.values(t.counts).reduce((a, b) => a + b, 0),
        plan: plans.find((r) => r.task === t.id),
        counts: t.counts,
      }))
      // What a run publishes by itself in a moment does not wait for you.
      .map((t) => ({ ...t, ready: t.plan?.review ?? t.counts.ready ?? 0 })),
    // This one has no list of pages.
    ...plans
      .filter((r) => r.by === 'versions')
      .map((r) => ({
        key: 'versions',
        name: taskName(r.name),
        host: 'www.wikidata.org',
        wiki: '',
        first: [],
        count: 0,
        ready: r.review,
        plan: r,
      })),
  ]);
  const hosts = $derived([...new Set(all.map((t) => t.host))].sort());
  const here = $derived(hosts.includes(only) ? only : null);
  const isBusy = (t) => (!!t.plan && running(t.plan)) || (!!t.id && shared.busy && t.id === shared.working);
  const rows = $derived(
    all
      .filter((t) => here === null || t.host === here)
      .sort((a, b) => Number(isBusy(b)) - Number(isBusy(a)) || a.name.localeCompare(b.name, LOCALE, { numeric: true })),
  );
  // Those that come back at set times first, then those that you start yourself or that run once.
  const again = (t) => !!t.plan && t.plan.plan.every !== 'once';
  const groups = $derived(
    [true, false].map((set) => ({ set, rows: rows.filter((t) => again(t) === set) })).filter((g) => g.rows.length),
  );
  async function act(cmd, args) {
    await call(cmd, args);
    await load();
  }
  async function remove(t) {
    if ((await call(t.id ? 'task_delete' : 'schedule_remove', { id: t.id ?? t.plan.id })) === undefined && shared.error)
      return;
    say('The task is in the trash for 30 days.');
    await load();
  }
</script>

{#if !tasks}<p></p>
{:else if !all.length}
  <section class="empty">
    <h2>Start with a task</h2>
    <p>A task is a list of pages with the edits you want to make to them. You see every change before it is saved.</p>
    <p class="first"><button class="main" onclick={add}>New task</button>{@render file()}</p>
    <p class="muted">Coming from AutoWikiBrowser? Import your settings file.</p>
    <p><TrashLink after={tasks} /></p>
  </section>
{:else}
  <section class="tasks">
    <header>
      <h2>Tasks</h2>
      {#if hosts.length > 1}<label>
          Wiki<select value={here ?? '*'} onchange={choose}>
            <option value="*">All wikis</option>{#each hosts as h (h)}<option value={h}>{h}</option>{/each}
          </select>
        </label>{/if}
      <span class="space"></span>{@render file()}<button class="main" onclick={add}>New task</button>
    </header>
    {#each groups as g (g.set)}
      {#if groups.length > 1}<h3>{g.set ? 'Scheduled tasks' : 'One-time tasks'}</h3>{/if}
      <ul>
        {#each g.rows as t (t.key)}{@const r = t.plan}{@const last = r?.runs[0]}
          <li class:now={isBusy(t)}>
            <button class="open" onclick={() => (t.id ? enter(t.id, t.wiki) : software())}>
              <span class="what">
                <strong dir="auto">
                  {t.name}{#if isBusy(t)}
                    <span class="doing">Busy</span>{/if}
                </strong><span class="muted" dir="auto">
                  {t.first.join(', ')}{t.count > t.first.length ? ', …' : ''}
                </span>{#if hosts.length > 1 && here === null}<span class="muted"><bdi>{t.host}</bdi></span>{/if}
              </span>
              <span class="numbers">
                {#if t.ready}<strong>{'To review'}: {t.ready}</strong>{/if}{#if t.id}<span class="muted">
                    {'Pages'}: {t.count}
                  </span>{/if}
              </span>
            </button>
            <span class="remove"><button onclick={() => remove(t)}>Remove</button></span>
            {#if r}
              <div class="plan">
                <span class="times">
                  <strong>{stateOf(r, shared.paused)}</strong>
                  <span class="muted">
                    {when(r)} · {r.plan.publish ? 'Publishes by itself' : 'Keeps the edits for you'}
                  </span>
                </span>
                {#if running(r)}
                  <progress max={Math.max(last.total, handled(last), 1)} value={handled(last)} aria-label={t.name}
                  ></progress>{#if last.total}<span>{percent(handled(last), last.total)}</span>{/if}
                  <button onclick={() => invoke('pause', { on: !shared.paused })}>
                    {shared.paused ? 'Go on' : 'Pause'}
                  </button><button onclick={() => invoke('stop')}>Stop</button>
                {:else}
                  <button disabled={r.queued} onclick={() => act('schedule_now', { id: r.id })}>Run now</button>
                  <button onclick={() => act('schedule_on', { id: r.id, on: !r.enabled })}>
                    {r.enabled ? 'Pause' : 'Go on'}
                  </button>
                {/if}
                {#if r.undone.length}<button class="link caution" onclick={() => enter(t.id, t.wiki, 'run')}>
                    Edits undone by somebody else: {r.undone.length}
                  </button>
                {:else if last?.state === 'failed' && !running(r)}<button
                    class="link error"
                    onclick={() => (t.id ? enter(t.id, t.wiki, 'run') : software())}
                  >
                    Failed
                  </button>{/if}
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/each}
    <p class="gone"><TrashLink after={all} /></p>
  </section>
{/if}

<style>
  .space {
    flex: 1;
  }
  .tasks {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 26px;
    border-top: 1px solid var(--edge);
  }
  .tasks > * {
    max-width: 860px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 16px;
  }
  header label {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
  }
  header select {
    width: auto;
  }
  h2 {
    font-size: 20px;
  }
  h3 {
    margin-top: 18px;
    font-size: 14px;
    color: var(--muted);
  }
  h3 + ul {
    margin-top: 6px;
  }
  ul {
    list-style: none;
    margin: 14px 0 0;
    padding: 0;
    border: 1px solid var(--edge);
    border-radius: 8px;
    overflow: hidden;
  }
  li + li {
    border-top: 1px solid var(--edge);
  }
  li {
    background: var(--surface);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
  }
  .now {
    border-inline-start: 3px solid var(--accent);
  }
  .open {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 20px;
    text-align: start;
    border: 0;
    border-radius: 0;
    padding: 10px 16px;
  }
  .open:hover {
    background: var(--choose);
  }
  .open:focus-visible {
    outline-offset: -3px;
  }
  .remove {
    padding-inline: 4px 12px;
    font-size: 13px;
  }
  .what {
    flex: 1;
    min-width: 0;
    display: grid;
    justify-items: start;
  }
  /* As wide as the name, so that a Latin name stays on the right in a right-to-left screen. */
  .what > * {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .what .muted,
  .numbers {
    font-size: 13px;
  }
  .numbers {
    flex: none;
    display: grid;
    text-align: end;
  }
  .doing {
    margin-inline-start: 6px;
    padding: 0 8px;
    border-radius: 9px;
    background: var(--choose);
    font-weight: 600;
    font-size: 13px;
  }
  .plan {
    flex: 1 0 100%;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    padding: 0 12px 10px 16px;
    font-size: 13px;
  }
  .times {
    flex: 1 1 240px;
    min-width: 0;
  }
  .plan progress {
    flex: 0 1 180px;
    height: 12px;
    accent-color: var(--accent);
  }
  .gone {
    margin-top: 10px;
  }
  .empty {
    padding: 44px;
    max-width: 560px;
  }
  .empty h2 {
    margin-bottom: 6px;
  }
  .empty p {
    margin-top: 8px;
  }
  .first {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
  }
  @container screen (max-width: 600px) {
    .numbers {
      text-align: start;
    }
    .open {
      flex-wrap: wrap;
      gap: 2px 16px;
    }
    .what {
      flex-basis: 170px;
    }
    .what > strong {
      white-space: normal;
    }
  }
</style>
