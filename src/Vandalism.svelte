<script>
  import { nl, LOCALE, tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { tick, untrack } from 'svelte';
  import { shared, say, runCommand, call, inField, letter } from './shared.svelte.js';
  import { pagediff } from './pagediff.js';
  import Diff from './Diff.svelte';
  let { tab } = $props();
  // The list belongs to the tab; the texts are loaded per edit.
  untrack(() => { if (!tab.s.rows) tab.s = { rows: [], verdicts: {}, chosen: null, count: 100, without: false, limit: 50, live: false, watchlist: false, messages: [] }; });
  const s = $derived(tab.s);
  const VERDICT = { vandalism: 'Vandalism', goodfaith: 'Good faith', fine: 'All right', unsure: 'Uncertain' };
  let d = $state.raw(null);
  let missed = $state('');
  let summary = $state('');
  let busy = $state(false);
  // A half-written message stays when you go on or switch tabs.
  const message = $derived(tab.s.messages[0]);
  const messageDropped = () => tab.s.messages.shift();
  let different = $state(null);
  const row = $derived(s.rows.find((r) => r.rev === s.chosen));
  const verdict = $derived(s.verdicts[s.chosen]);
  const suspicious = $derived(s.rows.filter((r) => (r.risk ?? 0) * 100 >= s.limit && !s.verdicts[r.rev]));
  const pct = (r) => (r.risk === null ? '?' : `${Math.round(r.risk * 100)}%`);
  const diff = $derived(d ? pagediff(d.old, d.updated) : []);

  async function fetching() {
    if (shared.busy) return;
    const r = await fetch();
    if (!r) return;
    tab.s.rows = r.rows; tab.s.verdicts = {}; tab.s.chosen = r.rows[0]?.rev ?? null;
    say(r.note);
  }
  async function fetch() {
    shared.busy = true; shared.progress = null;
    try { return await invoke('vandal_fetching', { wiki: tab.wiki, count: s.count, withoutAccount: s.without, known: [], quiet: false, watchlist: s.watchlist }); }
    catch (e) { say(e, true); } finally { shared.busy = false; shared.progress = null; }
  }
  // Follow live: every minute only what is new, as long as this tab is open.
  let refreshed = false;
  $effect(() => {
    if (!tab.s.live) return;
    const h = setInterval(async () => {
      if (refreshed || shared.busy) return;
      refreshed = true;
      try {
        const r = await invoke('vandal_fetching', { wiki: tab.wiki, count: s.count, withoutAccount: s.without, known: s.rows.map((x) => x.rev), quiet: true, watchlist: s.watchlist });
        const titles = new Set(r.rows.map((x) => x.title));
        // A newer edit replaces the old one of the same page, except if you are looking at it.
        const over = s.rows.filter((x) => x.rev === s.chosen || !titles.has(x.title));
        tab.s.rows = [...r.rows, ...over].sort((a, b) => (b.risk ?? -1) - (a.risk ?? -1)).slice(0, 500);
        tab.s.chosen ??= tab.s.rows[0]?.rev ?? null;
        for (const k of Object.keys(tab.s.verdicts)) if (!tab.s.rows.some((x) => x.rev === Number(k))) delete tab.s.verdicts[k];
      } catch (e) { say(e, true); }
      refreshed = false;
    }, window.__liveMs ?? 60000);
    return () => clearInterval(h);
  });
  async function showDifferent() { different = different ? null : ((await call('vandal_contributions', { wiki: tab.wiki, user: row.user })) ?? null); }
  const questionAi = (rs) => runCommand('vandal_ai', { wiki: tab.wiki, rows: rs.map(({ title, rev, summary }) => ({ title, rev, summary })) });

  $effect(() => {
    const r = row;
    d = null; missed = ''; different = null;
    if (!r) return;
    let old = false;
    summary = tab.wiki ? '' : nl(`Wijziging door [[Speciaal:Bijdragen/${r.user}|${r.user}]] teruggedraaid`);
    // Another wiki has its own standard text, in its own language.
    if (tab.wiki) invoke('vandal_summary', { wiki: tab.wiki, rev: r.rev, user: r.user }).then((x) => { if (!old && !summary) summary = x; }, () => {});
    invoke('vandal_viewing', { wiki: tab.wiki, title: r.title, rev: r.rev }).then((x) => { if (!old) d = x; }, (e) => { if (!old) missed = String(e); });
    return () => { old = true; };
  });
  function next(rev) {
    const n = s.rows.findIndex((r) => r.rev === rev);
    const v = s.rows[n + 1] ?? s.rows[n - 1];
    if (s.chosen === rev) tab.s.chosen = v?.rev ?? null;
    tab.s.rows = s.rows.filter((r) => r.rev !== rev);
    delete tab.s.verdicts[rev];
    tick().then(() => document.querySelector('.row[aria-current=true]')?.focus());
  }
  async function inOrder() {
    if (!row || busy) return;
    const r = row;
    if (!missed) await call('vandal_seen', { wiki: tab.wiki, title: r.title, rev: r.rev, user: r.user });
    next(r.rev);
  }
  async function back() {
    if (!d || !row || busy || !summary.trim()) return;
    const [r, o] = [row, verdict];
    busy = true;
    const m = await call('vandal_reverting', { wiki: tab.wiki, title: r.title, rev: r.rev, summary });
    busy = false;
    if (!m) return;
    next(r.rev);
    say(m);
    if (o?.verdict !== 'vandalism') tab.s.messages.push({ user: r.user, title: r.title, heading: tab.wiki ? nl(`Your edit to ${r.title}`) : nl(`Je wijziging in ${r.title}`), open: false,
      text: o?.message || (tab.wiki ? '' : nl(`Hallo, bedankt voor je bijdrage aan [[${r.title}]]. Ik heb ze teruggedraaid omdat `)) });
  }
  async function send() {
    busy = true;
    const m = await call('vandal_message', { wiki: tab.wiki, user: message.user, heading: message.heading, text: message.text });
    busy = false;
    if (m) { messageDropped(); say(m); }
  }
  function onkey(e) {
    if (inField(e)) return;
    const k = e.key.toLowerCase();
    const step = { arrowdown: 1, arrowup: -1 }[k] ?? (letter(e, 'jk') ? (k === 'j' ? 1 : -1) : 0);
    if (step) {
      const v = s.rows[Math.min(s.rows.length - 1, Math.max(0, s.rows.findIndex((r) => r.rev === s.chosen) + step))];
      if (v) { tab.s.chosen = v.rev; tick().then(() => document.querySelector('.row[aria-current=true]')?.focus()); }
    } else if (letter(e, 't')) back();
    else if (letter(e, 'o')) inOrder();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="bar">
  <button class="main" disabled={shared.busy} onclick={fetching}>Get changes</button>
  <select class="source" aria-label="Source" bind:value={tab.s.watchlist}><option value={false}>All articles</option><option value={true}>My watchlist</option></select>
  <label class="minor">Number<input type="number" min="1" max="500" bind:value={tab.s.count} /></label>
  <label class="checkrow"><input type="checkbox" bind:checked={tab.s.without} /> Only without account</label>
  <label class="checkrow"><input type="checkbox" bind:checked={tab.s.live} /> Follow live</label>
  <span class="space"></span>
  <label class="minor">AI from risk (%)<input type="number" min="0" max="100" bind:value={tab.s.limit} /></label>
  <button disabled={shared.busy || !suspicious.length} onclick={() => questionAi(suspicious)}>Let AI look at {suspicious.length}</button>
</div>

{#if message}
  <div class="message">
    {#if message.open}
      <label>Subject<input bind:value={message.heading} /></label>
      <label>Message to {message.user}<textarea rows="4" bind:value={message.text}></textarea></label>
      <p><button class="main" disabled={busy || !message.text.trim()} onclick={send}>Post on talk page</button> <button onclick={() => messageDropped()}>Do not send</button></p>
    {:else}
      <span>Give {message.user} an explanation?</span> <button onclick={() => (message.open = true)}>Write message</button> <button onclick={() => messageDropped()}>No</button>
    {/if}
  </div>
{/if}

<main>
  <nav aria-label="Recent changes">
    <ul>{#each s.rows as r (r.rev)}
      <li><button class="row" aria-current={r.rev === s.chosen} onclick={() => (tab.s.chosen = r.rev)}>
        <span class="risk" data-high={(r.risk ?? 0) >= 0.9}>{pct(r)}</span>
        <span class="what"><strong>{r.title}</strong><span class="muted">{r.user}</span>{#if s.verdicts[r.rev]}<span>AI: {VERDICT[s.verdicts[r.rev].verdict]}</span>{/if}</span>
      </button></li>
    {/each}</ul>
  </nav>
  {#if row}
    <section aria-label={row.title}>
      <div class="content">
        <h2>{row.title}</h2>
        <p class="muted">{row.user}{row.without_account ? ', without account' : row.changes !== null ? `, edits: ${row.changes.toLocaleString(LOCALE)}` : ''}, {new Date(row.time).toLocaleTimeString(LOCALE, { hour: '2-digit', minute: '2-digit' })}. Risk {pct(row)}.
          <button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: row.title })}>History</button>
          <button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: row.title, diff: row.rev })}>On Wikipedia</button>
          <button class="link" aria-expanded={!!different} onclick={showDifferent}>Other changes by {row.user}</button></p>
        {#if different}<ul class="block different">{#each different.filter((a) => a.rev !== row.rev) as a}<li><button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: a.title, diff: a.rev })}>{a.title}</button> <span class="muted">{a.diff > 0 ? '+' : ''}{a.diff} characters{a.reverted ? ', reverted' : ''}{a.summary ? `. ${a.summary}` : ''}</span></li>{:else}<li>No other changes in articles.</li>{/each}</ul>{/if}
        <p>Summary: {row.summary || 'none'}</p>
        {#if verdict}<p class="block ai"><strong>{VERDICT[verdict.verdict]} according to the AI.</strong> {verdict.explanation}</p>{/if}
        {#if missed}<p class="block caution">{tm(missed)}</p>
        {:else if d}
          {#if d.count > 1}<p class="block caution">These are {d.count} consecutive changes by {d.user}. Reverting applies to all of them.</p>{/if}
          {#if d.earlier}<p class="block caution">You already reverted this page {d.earlier} times in the past 24 hours. Discuss first, to avoid an edit war.</p>{/if}
          <Diff rows={diff} headings={['Before', 'After the change']} />
          <label class="sam">Summary when reverting<input bind:value={summary} maxlength="480" /></label>
        {:else}<p class="muted">Loading difference</p>{/if}
      </div>
      <footer>
        <button class="main" disabled={!d || busy || !summary.trim()} onclick={back}>{shared.inst?.testmode ? 'Revert (test)' : 'Revert'}</button>
        <button disabled={busy} onclick={inOrder}>{missed ? 'Remove from list' : 'All right'}</button>
        <button disabled={shared.busy || !d || !!verdict} onclick={() => questionAi([row])}>AI judgement</button>
        <span class="muted">F1 shows shortcuts</span>
      </footer>
    </section>
  {:else}
    <section class="empty"><h2>{s.rows.length ? 'Choose a change' : 'No changes in the list'}</h2>
      <p class="muted">The score comes from Wikimedia and estimates how likely a change is to be reverted. It is often wrong: always look yourself.</p></section>
  {/if}
</main>

<style>
  .space { flex: 1; }
  .source { width: auto; }
  .minor { display: flex; gap: 8px; align-items: center; }
  .minor input { width: 76px; }
  .message { padding: 10px 16px; border-top: 1px solid var(--edge); background: var(--choose); font-size: 14px; }
  .message label { display: block; margin-bottom: 6px; max-width: 760px; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(210px, 290px) 1fr; border-top: 1px solid var(--edge); }
  nav { overflow-y: auto; border-inline-end: 1px solid var(--edge); padding: 6px; }
  ul { list-style: none; margin: 0; padding: 0; }
  .row { width: 100%; display: flex; gap: 10px; text-align: start; border-color: transparent; background: none; padding: 6px 8px; font-size: 14px; }
  .row[aria-current='true'] { background: var(--choose); border-color: var(--accent); }
  .what { min-width: 0; } .what > * { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; } .what strong { font-size: 14px; }
  .risk { width: 40px; flex: none; text-align: end; font-variant-numeric: tabular-nums; }
  .risk[data-high='true'] { color: var(--error); font-weight: 650; }
  section { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .content { flex: 1; overflow-y: auto; padding: 14px 20px 22px; }
  .content p { margin-top: 6px; font-size: 14px; }
  .content .block { margin-top: 10px; }
  .different { font-size: 14px; } .different li + li { margin-top: 3px; }
  .ai { background: var(--choose); }
  h2 { font-size: 21px; line-height: 1.25; }
  .sam { display: block; margin-top: 16px; font-weight: 600; font-size: 14px; } .sam input { font-weight: 400; margin-top: 4px; }
  footer { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 10px 20px; border-top: 1px solid var(--edge); font-size: 14px; }
  .empty { padding: 30px 26px; } .empty p { max-width: 520px; margin-top: 8px; }
</style>
