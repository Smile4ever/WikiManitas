<script>
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import Detail from './Detail.svelte';
  import { PHONE, fromTop } from './phone.js';
  import Dump from './Dump.svelte';
  import Insight from './Insight.svelte';
  import { view } from './Settings.svelte';
  import SentenceChoice from './SentenceChoice.svelte';
  import { open } from './tabs.svelte.js';
  import { languageOf } from './wiki.js';
  import ClaudeLimit from './ClaudeLimit.svelte';
  import { shared, say, runCommand, loadInst, inField, keyName, letter, isApproveKey } from './shared.svelte.js';

  let { tab: given } = $props();
  // The prop follows the visible tab, also while something here still runs. This screen keeps its own.
  const tab = untrack(() => given);
  const LISTS = [
    ['proposal', 'To review'],
    ['doubt', 'Doubt'],
    ['candidate', 'Candidates'],
    ['conflict', 'Conflict'],
    ['trial', 'Approved (test)'],
    ['published', 'Published'],
    ['reverted', 'Reverted'],
    ['rejected', 'Rejected'],
    ['timeless', 'Not outdated'],
  ];
  let filter = $state(untrack(() => tab.s.filter ?? 'proposal'));
  let items = $state([]);
  let tally = $state({});
  let chosen = $state(untrack(() => tab.s.chosen ?? null));
  $effect(() => {
    tab.s = { filter, chosen };
  });
  let detail = $state();
  let dump = $state(false);
  let insight = $state(null);
  async function showInsight() {
    if (insight) {
      insight = null;
      return;
    }
    try {
      insight = await invoke('sentences_insight', { wiki: tab.wiki });
    } catch (e) {
      say(e, true);
    }
  }
  const item = $derived(items.find((i) => i.id === chosen));
  const inst = $derived(shared.inst);
  const busy = $derived(shared.busy);
  // The categories and signal words of this wiki. Those of the default wiki are in Settings.
  let choice = $state.raw(null);
  let choosing = $state(false);

  async function load() {
    const f = filter;
    const { wiki } = tab;
    const [l, t, c] = await Promise.all([
      invoke('list', { wiki, status: f }),
      invoke('counts', { wiki }),
      invoke('sentence_choice', { wiki }),
      loadInst(),
    ]);
    choice = c;
    if (f !== filter) return;
    items = l;
    tally = t;
    if (!l.some((x) => x.id === chosen)) chosen = l[0]?.id ?? null;
  }
  async function task(cmd, to) {
    // Also when you are on another tab by then: this one shows the result when you come back.
    if (await runCommand(cmd, { wiki: tab.wiki })) {
      filter = to;
      chosen = null;
      tab.s = { filter: to, chosen: null };
    }
    await load();
  }
  // After a decision, on to the next item.
  async function ready(text) {
    const n = items.findIndex((i) => i.id === chosen);
    const next = items[n + 1]?.id ?? items[n - 1]?.id ?? null;
    chosen = next;
    say(text);
    await load();
    await tick();
    document.querySelector('.row[aria-current=true]')?.focus();
  }
  function shift(d) {
    const n = items.findIndex((i) => i.id === chosen);
    const v = items[Math.min(items.length - 1, Math.max(0, n + d))];
    if (v) {
      chosen = v.id;
      tick().then(() => document.querySelector('.row[aria-current=true]')?.focus());
    }
  }
  function onkey(e) {
    if (isApproveKey(e)) {
      e.preventDefault();
      detail?.onkey('g');
      return;
    }
    if (e.key === 'F5') {
      e.preventDefault();
      return;
    }
    if (inField(e)) return;
    const k = keyName(e);
    if (k === 'arrowdown' || letter(e, 'j')) shift(1);
    else if (k === 'arrowup' || letter(e, 'k')) shift(-1);
    else if (letter(e, 'gab')) detail?.onkey(k);
    else return;
    e.preventDefault();
  }
  onMount(() => {
    load()
      .then(() => {
        if (tab.wiki && !choice?.categories.length) choosing = true;
      })
      .catch((e) => say(e, true));
    const u = listen('refreshed', () => load());
    return () => u.then((f) => f());
  });
</script>

<svelte:window onkeydown={onkey} />

<div class="bar">
  <button disabled={busy} onclick={() => task('find', 'candidate')}>Search articles</button>
  <button disabled={busy || !tally.candidate} onclick={() => task('make_proposals', 'proposal')}>
    Make proposals{tally.candidate ? ` (${Math.min(tally.candidate, inst?.per_round ?? 10)})` : ''}
  </button>
  <ClaudeLimit />
  {#if !PHONE}<button aria-expanded={dump} onclick={() => (dump = !dump)}>Database dump</button>{/if}
  <button aria-expanded={!!insight} onclick={showInsight}>Insight</button>
  {#if choice?.categories.length}<span class="muted">
      Searches {choice.categories.join(', ')} for sentences that seem outdated.
    </span>{/if}
  <button
    class="link"
    aria-expanded={tab.wiki ? choosing : undefined}
    onclick={() => {
      if (tab.wiki) choosing = !choosing;
      else {
        view.section = 'sentences';
        open('settings');
      }
    }}
  >
    Change
  </button>
</div>
{#if choosing && choice}<div class="dump">
    <SentenceChoice
      wiki={tab.wiki}
      {choice}
      ready={async () => {
        choosing = false;
        await load();
      }}
    />
  </div>{/if}
{#if insight}<div class="insight"><Insight data={insight} heading="Signal" /></div>{/if}
{#if dump}<div class="dump">
    <Dump
      wiki={tab.wiki}
      ready={async () => {
        dump = false;
        filter = 'candidate';
        chosen = null;
        await load();
      }}
    />
  </div>{/if}
<main class="split" {@attach fromTop(chosen)}>
  <nav aria-label="Sentences">
    <label>
      <span class="muted">Show</span>
      <select
        bind:value={filter}
        onchange={() => {
          chosen = null;
          load();
        }}
      >
        {#each LISTS as [k, n]}<option value={k}>{n} ({tally[k] ?? 0})</option>{/each}
      </select>
    </label>
    <ul>
      {#each items as i (i.id)}
        <li>
          <button class="row" data-page={i.title} aria-current={i.id === chosen} onclick={() => (chosen = i.id)}>
            <strong>{i.title}</strong><span class="muted">{i.signal}</span>
          </button>
        </li>
      {/each}
    </ul>
  </nav>
  {#if item}
    {#key item.id + item.status}<Detail
        bind:this={detail}
        {item}
        wiki={tab.wiki}
        language={languageOf(tab.wiki)}
        trial={inst?.testmode}
        {ready}
        {say}
        reload={load}
      />{/key}
  {:else}
    <section class="empty">
      {#if filter === 'proposal'}
        <h2>Nothing to review</h2>
        <p class="muted">
          {tally.candidate
            ? 'There are candidates ready. Let the AI make proposals for them.'
            : 'First search the articles in your categories. Then the AI makes proposals.'}
        </p>
        <p class="next">
          {#if tally.candidate}<button class="main" disabled={busy} onclick={() => task('make_proposals', 'proposal')}>
              Make proposals
            </button>{:else}<button class="main" disabled={busy} onclick={() => task('find', 'candidate')}>
              Search articles
            </button>{/if}
        </p>
      {:else}<p class="muted">This list is empty.</p>{/if}
    </section>
  {/if}
</main>

<style>
  .insight {
    padding: 6px 20px 16px;
    max-height: 45vh;
    overflow-y: auto;
  }
  .dump {
    padding: 4px 20px 16px;
    max-width: 560px;
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(220px, 300px) 1fr;
    border-top: 1px solid var(--edge);
  }
  nav {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-inline-end: 1px solid var(--edge);
  }
  nav label {
    padding: 10px 12px;
    font-size: 13px;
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
    padding: 7px 10px;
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
  @container screen (max-width: 900px) {
    main {
      grid-template-columns: 210px minmax(0, 1fr);
    }
  }
  .empty {
    padding: 48px;
    max-width: 520px;
  }
  .next {
    margin-top: 14px;
  }
  .empty h2 {
    font-size: 20px;
    margin-bottom: 6px;
  }
</style>
