<script>
  // Find and replace on many pages, as the AI proposes it: now or at a set time. Your click makes the task and its schedule.
  import { call, say, shared } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import { replaceConfig } from './newtask.js';
  import { DAYS, SOURCES, VALUES } from './Schedule.svelte';
  let { p = $bindable(), wiki, busy = $bindable(false) } = $props();
  // The AI cannot choose these two; they are not kept with the conversation either.
  let publish = $state(false), sure = $state(false);
  const off = $derived(busy || p.state !== 'open');
  const now = $derived(p.every === 'now');
  const value = $derived(VALUES[p.source]);
  async function start(e) {
    e.preventDefault();
    if (off || p.find === p.replace) return;
    busy = true;
    // Better to hear now that there is no bot account than when the task starts.
    if (!publish || shared.inst?.testmode || (await call('schedule_account', { wiki })) !== undefined) {
      const { find, replace, source, value: from, every, time, date, days, hours, pages } = $state.snapshot(p);
      const plan = { every: now ? 'once' : every, now, time, date, days, hours, pages: pages || 0, publish, again: false, source, value: value ? from : '' };
      const id = await call('schedule_save', { task: null, wiki, name: p.name.trim() || `${find} → ${replace}`.slice(0, 80), config: replaceConfig(find, replace), plan, software: false });
      if (id !== undefined) { p.state = 'scheduled'; say(now ? 'Saved. The task starts now.' : 'Saved. The task starts by itself at that time.'); }
    }
    busy = false;
  }
</script>

<form onsubmit={start}>
  <label>Find<input class="mono" dir="auto" spellcheck="false" bind:value={p.find} required disabled={off} /></label>
  <label>Replace with<input class="mono" dir="auto" spellcheck="false" bind:value={p.replace} disabled={off} /></label>
  <div class="row">
    <label>Source<select bind:value={p.source} disabled={off}>{#each SOURCES.filter(([k]) => k) as [k, n] (k)}<option value={k}>{n}</option>{/each}</select></label>
    {#if value}<label class="wide">{value}<input dir="auto" bind:value={p.value} required disabled={off} /></label>{/if}
  </div>
  <div class="row">
    <label>How often<select bind:value={p.every} disabled={off}><option value="now">Now</option><option value="once">One time</option><option value="day">Every day</option><option value="week">On certain days</option><option value="hours">Every so many hours</option></select></label>
    {#if p.every === 'once'}<label>Date<input type="date" bind:value={p.date} required disabled={off} /></label>{/if}
    {#if p.every === 'hours'}<label>Number of hours<input type="number" min="1" max="720" bind:value={p.hours} required disabled={off} /></label>
    {:else if !now}<label>Time<input type="time" bind:value={p.time} required disabled={off} /></label>{/if}
    <label title="Zero means no limit.">At most this many edits in each run<input type="number" min="0" bind:value={p.pages} required disabled={off} /></label>
  </div>
  {#if p.every === 'week'}<div class="row">{#each DAYS as [n, day] (n)}<label class="checkrow"><input type="checkbox" value={n} bind:group={p.days} disabled={off} /> {day}</label>{/each}</div>{/if}
  {#if p.state === 'open'}
    <label class="checkrow"><input type="radio" value={false} bind:group={publish} disabled={off} /> Keep them for me: I review them in Bot edits</label>
    <label class="checkrow"><input type="radio" value={true} bind:group={publish} disabled={off} /> Publish by itself, with the bot account</label>
    {#if publish}
      <p class="muted">Edits with a warning still wait for you. A message on the talk page of the bot stops the work.</p>
      <label class="checkrow"><input type="checkbox" bind:checked={sure} required disabled={off} /> The wiki approved my bot for exactly this work</label>
    {/if}
  {/if}
  <p class="row">
    {#if p.state === 'scheduled'}<span class="muted" aria-hidden="true">✓</span><button type="button" onclick={() => open('schedule')}>Scheduled tasks</button>
    {:else if p.state === 'open'}<button class="main" disabled={off || !p.find || p.find === p.replace}>{now ? 'Start task' : 'Schedule'}</button><button type="button" disabled={busy} onclick={() => (p.state = 'refused')}>Do not use</button>
    {:else}<span class="muted">Not used</span><button type="button" onclick={() => (p.state = 'open')}>Change</button>{/if}
  </p>
</form>

<style>
  form { display: grid; gap: 7px; }
  label { display: block; font-size: 13px; }
  .row { display: flex; flex-wrap: wrap; gap: 6px 10px; align-items: end; }
  .row > label:not(.checkrow) { flex: 0 1 200px; }
  .row > .wide { flex: 1 1 260px; }
  .row button { padding: 2px 10px; font-size: 13px; }
</style>
