<script>
  import { fromTop } from './phone.js';
  import { asis, nl, LOCALE, tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { tick, untrack } from 'svelte';
  import { aiOn, shared, say, runCommand, call, inField, letter } from './shared.svelte.js';
  import { open, refreshed } from './tabs.svelte.js';
  import { pagediff } from './pagediff.js';
  import { previewPage } from './preview.js';
  import Preview from './Preview.svelte';
  import { noteAfterRevert, plain } from './summary.js';
  import { blockPage } from './phrases.js';
  import { hostOf, languageOf } from './wiki.js';
  import Diff from './Diff.svelte';
  import Confirm from './Confirm.svelte';
  import { isThanked, loadThanks } from './thanks.svelte.js';
  let { tab: given } = $props();
  // After a switch the property is the visible tab; an answer that comes late belongs to this one.
  const tab = untrack(() => given);
  // The list belongs to the tab; the texts are loaded per edit.
  untrack(() => { if (!tab.s.rows) tab.s = { rows: [], verdicts: {}, chosen: null, count: 100, without: false, waiting: false, limit: 50, live: false, watchlist: false, messages: [] }; });
  const s = $derived(tab.s);
  const VERDICT = { vandalism: 'Vandalism', goodfaith: 'Good faith', fine: 'All right', unsure: 'Uncertain' };
  let d = $state.raw(null);
  let missed = $state('');
  // Why the edit can no longer be reverted: { state, newest, mine, base }.
  let newer = $state.raw(null);
  let round = $state(0);
  let preview = $state.raw({ html: '', error: '' });
  let summary = $state('');
  let busy = $state(false);
  // A half-written message stays when you go on or switch tabs.
  const message = $derived(tab.s.messages[0]);
  const discardMessage = () => tab.s.messages.shift();
  let different = $state(null);
  // The last revert, which can be undone right away. Older ones are in the log.
  const last = $derived(tab.s.last);
  // Somebody edited on: you can still judge the edit itself.
  const judge = $derived(!missed || newer?.state === 'edited');
  const row = $derived(s.rows.find((r) => r.rev === s.chosen));
  // Where you ask for a block; empty on a wiki where the app does not know the page.
  const askBlock = $derived(row ? blockPage(hostOf(tab.wiki), row.without_account) : '');
  const verdict = $derived(s.verdicts[s.chosen]);
  const suspicious = $derived(s.rows.filter((r) => (r.risk ?? 0) * 100 >= s.limit && !s.verdicts[r.rev]));
  const pct = (r) => (r.risk === null ? '?' : `${Math.round(r.risk * 100)}%`);
  const diff = $derived(d ? pagediff(d.old, d.updated) : []);

  async function fetching() {
    if (shared.busy) return;
    // The answer belongs to this tab, also if you have switched to another one by then.
    const own = tab;
    shared.busy = true; shared.progress = null;
    // The changes appear while the scores come in, so that you can start with the first ones.
    const came = new Set();
    const order = (a, b) => (b.risk ?? -1) - (a.risk ?? -1);
    const listening = await listen('vandal', ({ payload }) => {
      if (!came.size) { own.s.rows = []; own.s.chosen = null; }
      payload.forEach((x) => came.add(x.rev));
      own.s.rows = [...own.s.rows, ...payload].sort(order);
      own.s.chosen ??= own.s.rows[0]?.rev ?? null;
    });
    try {
      const r = await invoke('vandal_fetch', { wiki: own.wiki, count: own.s.count, withoutAccount: own.s.without, known: [], quiet: false, watchlist: own.s.watchlist, waiting: !!own.s.waiting });
      if (!came.size) own.s.passed = null;
      const there = new Map(own.s.rows.map((x) => [x.rev, x]));
      // What you handled in the meantime stays away, and the change you are looking at stays the same one.
      own.s.rows = r.rows.filter((x) => !came.has(x.rev) || there.has(x.rev)).map((x) => (came.has(x.rev) ? Object.assign(there.get(x.rev), x) : x));
      // What the AI already judged stays with the changes that are still in the list.
      own.s.verdicts = Object.fromEntries(r.rows.filter((x) => own.s.verdicts[x.rev]).map((x) => [x.rev, $state.snapshot(own.s.verdicts[x.rev])]));
      if (!own.s.rows.some((x) => x.rev === own.s.chosen)) own.s.chosen = own.s.rows[0]?.rev ?? null;
      own.s.fetched = true;
      say(r.note);
    } catch (e) { say(e, true); } finally { listening(); shared.busy = false; shared.progress = null; }
  }
  // Fetches by itself when the tab opens or is refreshed; if another task is running, right after it.
  // Once per visit, so an error does not repeat itself. A list that is already there stays.
  let due = $state(untrack(() => refreshed(tab.id) || !tab.s.fetched));
  $effect(() => {
    if (!due || shared.busy) return;
    due = false;
    untrack(fetching);
  });
  // The list always shows what is chosen above it.
  // Also when you leave this tab before its turn: then it fetches when you come back.
  const again = () => { if (s.count >= 1) { tab.s.fetched = false; due = true; } };
  // Follow live: every minute only what is new, as long as this tab is open.
  let fetchingNew = false;
  $effect(() => {
    if (!tab.s.live) return;
    const h = setInterval(async () => {
      if (fetchingNew || shared.busy) return;
      fetchingNew = true;
      try {
        const r = await invoke('vandal_fetch', { wiki: tab.wiki, count: s.count, withoutAccount: s.without, known: s.rows.map((x) => x.rev), quiet: true, watchlist: s.watchlist, waiting: !!s.waiting });
        const titles = new Set(r.rows.map((x) => x.title));
        // A newer edit replaces the old one of the same page, except if you are looking at it.
        const over = s.rows.filter((x) => x.rev === s.chosen || !titles.has(x.title));
        tab.s.rows = [...r.rows, ...over].sort((a, b) => (b.risk ?? -1) - (a.risk ?? -1)).slice(0, 500);
        tab.s.chosen ??= tab.s.rows[0]?.rev ?? null;
        for (const k of Object.keys(tab.s.verdicts)) if (!tab.s.rows.some((x) => x.rev === Number(k))) delete tab.s.verdicts[k];
      } catch (e) { say(e, true); }
      fetchingNew = false;
    }, window.__liveMs ?? 60000);
    return () => clearInterval(h);
  });
  async function showDifferent() { different = different ? null : ((await call('vandal_contributions', { wiki: tab.wiki, user: row.user })) ?? null); }
  const questionAi = (rs) => runCommand('vandal_ai', { wiki: tab.wiki, rows: rs.map(({ title, rev, summary }) => ({ title, rev, summary })) });

  $effect(() => {
    const r = row;
    round;
    d = null; missed = ''; newer = null; different = null;
    if (!r) return;
    let old = false;
    const dutch = languageOf(tab.wiki) === 'nl';
    summary = !dutch ? '' : nl(`Wijziging door [[Speciaal:Bijdragen/${r.user}|${r.user}]] teruggedraaid`);
    // Another wiki has its own standard text, in its own language.
    if (!dutch) invoke('vandal_summary', { wiki: tab.wiki, rev: r.rev, user: r.user }).then((x) => { if (!old && !summary) summary = x; }, () => {});
    invoke('vandal_view', { wiki: tab.wiki, title: r.title, rev: r.rev }).then((x) => { if (!old) d = x; }, async (e) => {
      const n = await invoke('vandal_newer', { wiki: tab.wiki, title: r.title, rev: r.rev }).catch(() => null);
      if (old) return;
      newer = n; missed = String(e);
      // The explanation on the screen replaces the short message.
      if (n && shared.error && shared.text === tm(missed)) say('');
    });
    return () => { old = true; };
  });
  // Who made the change. What you already looked up is kept while this tab is open.
  const people = new Map();
  let about = $state.raw(null);
  const who = $derived(row?.user);
  $effect(() => {
    round;
    const user = who;
    about = people.get(user) ?? null;
    if (!user || about) return;
    let old = false;
    const h = setTimeout(() => invoke('vandal_user', { wiki: tab.wiki, user }).then((x) => { people.set(user, x); if (!old) about = x; }, () => {}), 300);
    return () => { old = true; clearTimeout(h); };
  });
  // Less than a month old: worth a closer look.
  const fresh = $derived(!!about?.since && Date.now() - new Date(about.since) < 30 * 864e5);
  // The page below the difference. A moment later, so that stepping through the list doesn't ask for every page.
  $effect(() => {
    preview = { html: '', error: '' };
    if (!d) return;
    const { wiki } = tab, rev = untrack(() => row?.rev);
    let old = false;
    const h = setTimeout(() => invoke('vandal_preview', { wiki, rev }).then((x) => { if (!old) preview = { html: previewPage(x), error: '' }; }, (e) => { if (!old) preview = { html: '', error: String(e) }; }), 400);
    return () => { old = true; clearTimeout(h); };
  });
  /** Replaces the outdated edit in the list by the newest one of the same page. */
  function toNewest() {
    const { newest } = newer, from = row.rev;
    const there = s.rows.some((r) => r.rev === newest.rev);
    tab.s.rows = there ? s.rows.filter((r) => r.rev !== from) : s.rows.map((r) => (r.rev === from ? newest : r));
    delete tab.s.verdicts[from];
    tab.s.chosen = newest.rev;
    say('');
  }
  function next(rev) {
    const n = s.rows.findIndex((r) => r.rev === rev);
    const v = s.rows[n + 1] ?? s.rows[n - 1];
    if (s.chosen === rev) tab.s.chosen = v?.rev ?? null;
    tab.s.rows = s.rows.filter((r) => r.rev !== rev);
    delete tab.s.verdicts[rev];
    // Saving takes a moment: whoever is typing by then stays in that field.
    tick().then(() => { if (!/INPUT|TEXTAREA|SELECT/.test(document.activeElement?.tagName)) document.querySelector('.row[aria-current=true]')?.focus(); });
  }
  async function inOrder() {
    if (row && !busy) await mark(row, judge);
  }
  /** Takes a change off the list. With `seen` it counts as judged, so it does not come back. */
  async function mark(r, seen) {
    // Kept with its place and judgement, so that a wrong key press can be put right.
    const passed = { row: $state.snapshot(r), place: s.rows.indexOf(r), verdict: $state.snapshot(s.verdicts[r.rev]) };
    if (seen) { await call('vandal_seen', { wiki: tab.wiki, title: r.title, rev: r.rev, user: r.user }); patrolled(r); }
    next(r.rev);
    tab.s.passed = passed;
  }
  /** Tells the wiki that this change, with the others of the same user around it, needs no more attention. In the background. */
  const patrolled = (r) => { if (r.unpatrolled && !shared.inst?.testmode) call('patrol', { wiki: tab.wiki, title: r.title, rev: r.rev, after: 0, user: r.user }); };
  /** Puts the change you last marked as all right back in the list. */
  async function putBack() {
    const { row: r, place, verdict: v } = $state.snapshot(s.passed);
    tab.s.passed = null;
    await call('vandal_seen', { wiki: tab.wiki, title: r.title, rev: r.rev, user: r.user, undo: true });
    if (!s.rows.some((x) => x.rev === r.rev)) tab.s.rows.splice(place, 0, r);
    if (v) tab.s.verdicts[r.rev] = v;
    tab.s.chosen = r.rev;
    tick().then(() => document.querySelector('.row[aria-current=true]')?.focus());
  }
  /** Opens the page in the editor, with the AI's judgement next to it. With `apply` the AI puts its suggestion in the text right away. */
  /** `apply` works out the proposal of the AI, `undo` takes this one change out of the newest text, `fine` also marks it as all right. */
  async function edit(apply = false, undo = false, fine = false) {
    if (!row || busy) return;
    const [r, v, wiki] = [row, $state.snapshot(verdict), tab.wiki];
    busy = true;
    const id = await call('single_open', { wiki, title: r.title, fresh: false, create: false });
    busy = false;
    // If the page cannot be opened, the change stays in the list.
    if (!id) return;
    if (fine) await mark(r, true);
    const points = v ? [{ kind: 'judgement', ai: true, text: v.explanation, quote: '', instruction: v.fix ?? '', help: '' }] : undefined;
    open('page', { id, ...(points && { points }), ...(apply && { help: 'ai' }), ...(undo && { undo: r.rev }) }, r.title, wiki);
  }
  /** A conversation about this change, its user and the talk pages. */
  const askAbout = () => open('chat', { about: { page: row.title, revision: row.rev, user: row.user } }, row.title);
  loadThanks(tab.wiki);
  async function thank() {
    if (!row || busy) return;
    const r = row;
    busy = true;
    const m = await call('vandal_thank', { wiki: tab.wiki, title: r.title, rev: r.rev, user: r.user });
    busy = false;
    if (!m) return;
    // In test mode nothing happened, so the edit stays.
    if (!shared.inst?.testmode) next(r.rev);
    say(m);
    loadThanks(tab.wiki);
  }
  async function back() {
    if (!d || d.alone || !row || busy) return;
    const [r, o] = [row, verdict];
    busy = true;
    const m = await call('vandal_revert', { wiki: tab.wiki, title: r.title, rev: r.rev, summary });
    busy = false;
    // Somebody may have been faster: look again, and show what is possible now.
    if (!m) { if (s.chosen === r.rev) round++; return; }
    // Nothing happened in test mode: the edit is still there, and there is nothing to explain.
    if (shared.inst?.testmode) { say(m); return; }
    patrolled(r);
    next(r.rev);
    say('');
    tab.s.last = { title: r.title, rev: r.rev };
    const { heading, text } = noteAfterRevert(languageOf(tab.wiki), r.title);
    // `start` is a sentence you still have to finish.
    if (o?.verdict !== 'vandalism') tab.s.messages.push({ rev: r.rev, user: r.user, title: r.title, start: o?.message ? '' : text, heading, open: false, text: o?.message || text });
  }
  async function undo() {
    const { rev } = last;
    busy = true;
    const m = await call('vandal_undo', { wiki: tab.wiki, rev });
    busy = false;
    if (!m) return;
    if (tab.s.last?.rev === rev) tab.s.last = null;
    // An explanation about a revert that is gone makes no sense.
    tab.s.messages = tab.s.messages.filter((x) => x.rev !== rev);
    say(m);
  }
  const unfinished = $derived(!message?.text.trim() || message.text.trim() === message.start?.trim());
  /** Puts the cursor behind the text that is already there. */
  const atEnd = (el) => untrack(() => { el.focus(); el.setSelectionRange(el.value.length, el.value.length); });
  async function send() {
    busy = true;
    const m = await call('vandal_message', { wiki: tab.wiki, user: message.user, heading: message.heading, text: message.text });
    busy = false;
    if (m) { discardMessage(); say(m); }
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
    else if (letter(e, 'b') && newer?.state !== 'gone') edit();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="bar swipe">
  <button class="main" disabled={shared.busy} onclick={fetching}>Get changes</button>
  <select class="source" aria-label="Source" bind:value={tab.s.watchlist} onchange={again}><option value={false}>All articles</option><option value={true}>My watchlist</option></select>
  <label class="minor">Number<input type="number" min="1" max="500" bind:value={tab.s.count} onchange={again} /></label>
  <label class="checkrow"><input type="checkbox" bind:checked={tab.s.without} onchange={again} /> Only without account</label>
  <label class="checkrow"><input type="checkbox" bind:checked={tab.s.live} /> Follow live</label>
  {#if s.waiting || s.rows.some((r) => r.unpatrolled)}<label class="checkrow"><input type="checkbox" bind:checked={tab.s.waiting} onchange={again} /> Only what is not patrolled yet</label>{/if}
  <span class="space"></span>
  {#if aiOn()}<label class="minor">AI from risk (%)<input type="number" min="0" max="100" bind:value={tab.s.limit} /></label>
  <button disabled={shared.busy || !suspicious.length} onclick={() => questionAi(suspicious)}>Let AI look at {suspicious.length}</button>{/if}
</div>

{#if last}
  <div class="message">
    <span>{last.title}: reverted.</span> <button disabled={busy} onclick={undo}>Undo</button> <button onclick={() => (tab.s.last = null)}>Close</button>
  </div>
{/if}
{#if message}
  <div class="message">
    {#if message.open}
      <label>Heading of the message<input bind:value={message.heading} /></label>
      <label>Message to {message.user}<textarea rows="4" bind:value={message.text} {@attach atEnd}></textarea></label>
      <p><button class="main" disabled={busy || unfinished} onclick={send}>Post on talk page</button> <button onclick={() => discardMessage()}>Do not send</button>{#if message.start && unfinished} <span class="muted">Finish the sentence first.</span>{/if}</p>
    {:else}
      <span>Give {message.user} an explanation?</span> <button onclick={() => (message.open = true)}>Write message</button> <button onclick={() => discardMessage()}>No</button>
    {/if}
  </div>
{/if}

<main class="split" {@attach fromTop(s.chosen)}>
  <nav aria-label="Recent changes">
    <ul>{#each s.rows as r (r.rev)}
      <li><button class="row" data-page={r.title} aria-current={r.rev === s.chosen} onclick={() => (tab.s.chosen = r.rev)}>
        <span class="risk" data-high={(r.risk ?? 0) >= 0.9}>{pct(r)}</span>
        <span class="what"><strong dir="auto">{r.title}</strong><span class="muted" dir="ltr">{r.user}</span>{#if s.verdicts[r.rev]}<span>AI: {VERDICT[s.verdicts[r.rev].verdict]}</span>{/if}{#if r.unpatrolled}<span class="mark">Not patrolled yet</span>{/if}</span>
      </button></li>
    {/each}</ul>
    {#if s.passed}<p class="passed"><button disabled={busy} title={s.passed.row.title} onclick={putBack}>Put back: {s.passed.row.title}</button></p>{/if}
  </nav>
  {#if row}
    <section aria-label={row.title}>
      <div class="content">
        <h2>{row.title}</h2>
        <p class="muted">{row.user}{row.without_account ? ', without account' : row.changes !== null ? `, edits: ${row.changes.toLocaleString(LOCALE)}` : ''}, {new Date(row.time).toLocaleTimeString(LOCALE, { hour: '2-digit', minute: '2-digit' })}. Risk {pct(row)}.
          <button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: row.title })}>History</button>
          <button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: row.title, diff: row.rev })}>On Wikipedia</button>
          <button class="link" aria-expanded={!!different} onclick={showDifferent}>Other changes by {row.user}</button></p>
        {#if different}<ul class="block different">{#each different.filter((a) => a.rev !== row.rev) as a}<li><button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: a.title, diff: a.rev })}>{a.title}</button> <span class="muted">{a.diff > 0 ? '+' : ''}{a.diff} characters{a.reverted ? ', reverted' : ''}{plain(a.summary) ? `. ${plain(a.summary)}` : ''}</span></li>{:else}<li>No other changes in articles.</li>{/each}</ul>{/if}
        {#if about}<p class="about">
          {#if about.blocked}<strong class="error">Blocked</strong>{/if}
          {#if about.since && !row.without_account}<span class:mark={fresh}>Account since {new Date(about.since).toLocaleDateString(LOCALE, { dateStyle: 'medium' })}</span>{/if}
          {#if about.reverted}<span class:mark={about.reverted * 4 >= about.recent}>Reverted: {about.reverted} of the last {about.recent} edits</span>{/if}
          {#if askBlock && !about.blocked && about.reverted > 1}<button class="link" title="Opens the page for requests to administrators in your browser" onclick={() => call('open_wiki', { wiki: tab.wiki, title: askBlock, view: true })}>Ask for a block</button>{/if}
          {#if about.talk}<span>Talk page: <button class="link" onclick={() => call('open_wiki', { wiki: tab.wiki, title: asis(`User talk:${row.user}`), view: true })} dir="auto">{about.talk.length ? about.talk.join(' · ') : 'no subjects'}</button></span>{:else}<span class="muted">No talk page yet</span>{/if}
        </p>{/if}
        <p>Summary: {plain(row.summary) || 'none'}</p>
        {#if verdict}<p class="block ai"><strong>{VERDICT[verdict.verdict]} according to the AI.</strong> {verdict.explanation}</p>
          {#if verdict.fix && newer?.state !== 'gone'}<div class="block ai"><p><strong>Suggestion:</strong> {verdict.fix}</p><p><button disabled={busy} onclick={() => edit(true)}>Work out in the editor</button></p></div>{/if}{/if}
        {#if newer}
          <div class="block caution">
            {#if newer.state === 'gone'}<p>This page no longer exists. You don't need to do anything.</p>
            {:else if newer.state === 'undone'}<p>This change is already gone: {newer.newest.user} put the page back as it was. You don't need to do anything.</p>
            {:else}{#if newer.mine}<p>You edited this page yourself after this change. Is the change all right, or did you already fix it? Then mark it as all right.</p>{:else}<p>{newer.newest.user} edited this page after this change, so you can no longer revert it here. Check whether it is still in the text.</p>{/if}
              <p class="steps">{#if !newer.mine}<button class="main" onclick={toNewest}>View newest change</button><button disabled={busy} onclick={() => edit(false, true)}>Undo it in the editor</button>{/if}{#if newer.base}<button onclick={() => call('open_wiki', { wiki: tab.wiki, title: row.title, diff: newer.newest.rev, old: newer.base })}>Compare with before, on Wikipedia</button>{/if}</p>{/if}
          </div>
        {:else if missed}<p class="block caution">{tm(missed)}</p>
        {:else if d}
          {#if d.alone === 'page'}<p class="block caution">Only {d.user} has edited this page, so there is no version by somebody else to go back to. Below you see the latest change. Does the page not belong on Wikipedia? Then request its deletion there.</p>
          {:else if d.alone}<p class="block caution">The last 50 edits of this page are all by {d.user}. The app looks back no further, so you cannot revert here. Below you see the latest change. If needed, revert on Wikipedia itself, via History.</p>{/if}
          {#if d.count > 1}<p class="block caution">These are {d.count} consecutive changes by {d.user}. Reverting applies to all of them.</p>{/if}
          {#if d.earlier}<p class="block caution">You already reverted this page {d.earlier} times in the past 24 hours. Discuss first, to avoid an edit war.</p>{/if}
          <Diff rows={diff} headings={['Before', 'After the change']} />
          {#if !d.alone}<label class="sam">Summary when reverting<input placeholder="Optional" bind:value={summary} maxlength="480" /></label>{/if}
          <h3>Page after the change</h3>
          {#if preview.html}<Preview html={preview.html} title={row.title} look="after-change" />{:else}<p class="muted">{preview.error ? tm(preview.error) : 'Loading preview'}</p>{/if}
        {:else}<p class="muted">Loading difference</p>{/if}
      </div>
      <footer>
        {#if !missed && !d?.alone}<button class="main" disabled={!d || busy} onclick={back}>{shared.inst?.testmode ? 'Revert (test)' : 'Revert'}</button>{/if}
        <button class:main={d?.alone || (missed && (!judge || newer.mine))} disabled={busy} title={judge && row.unpatrolled ? 'Also marks the change as patrolled, which everybody can see in the log' : undefined} onclick={inOrder}>{!judge ? 'Remove from list' : row.unpatrolled ? 'All right, patrolled' : 'All right'}</button>
        {#if newer?.state !== 'gone'}<button disabled={busy} onclick={() => edit()}>Edit</button>
          {#if judge}<button disabled={busy} title="Takes the change off the list and opens the page in the editor" onclick={() => edit(false, false, true)}>All right & edit</button>{/if}{/if}
        {#if isThanked(tab.wiki, row.rev)}<button disabled title="You can thank somebody once for each edit.">✓ Thanked</button>{:else if !missed}{#key row.rev}<Confirm label="Thank" once="thank" yes={'Yes, thank publicly'} disabled={!d || busy} action={thank} />{/key}{/if}
        {#if aiOn()}{#if !missed}<button disabled={shared.busy || !d || !!verdict} onclick={() => questionAi([row])}>AI judgement</button>{/if}
          <button onclick={askAbout}>Ask AI</button>{/if}
        <span class="muted keys">F1 shows shortcuts</span>
      </footer>
    </section>
  {:else}
    <section class="empty"><h2>{s.rows.length ? 'Choose a change' : shared.busy && !s.fetched ? 'Fetching recent changes' : 'No changes in the list'}</h2>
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
  .message .muted { margin-inline-start: 6px; }
  @media (max-height: 640px) { .message textarea { height: 60px; } }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(210px, 290px) 1fr; border-top: 1px solid var(--edge); }
  nav { display: flex; flex-direction: column; min-height: 0; border-inline-end: 1px solid var(--edge); }
  nav ul { flex: 1; min-height: 0; overflow-y: auto; padding: 6px; }
  .about { display: flex; flex-wrap: wrap; gap: 4px 16px; font-size: 14px; }
  .mark { padding: 0 7px; border-radius: 5px; background: var(--warning); }
  .about .link { text-align: start; }
  .passed { padding: 6px; border-top: 1px solid var(--edge); }
  .passed button { width: 100%; text-align: start; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  ul { list-style: none; margin: 0; padding: 0; }
  .row { width: 100%; display: flex; gap: 10px; text-align: start; border-color: transparent; background: none; padding: 6px 8px; font-size: 14px; }
  .row[aria-current='true'] { background: var(--choose); border-color: var(--accent); }
  .what { flex: 1; min-width: 0; } .what > * { display: block; width: fit-content; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; } .what strong { font-size: 14px; }
  .risk { width: 40px; flex: none; text-align: end; font-variant-numeric: tabular-nums; }
  .risk[data-high='true'] { color: var(--error); font-weight: 650; }
  section { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .content { flex: 1; overflow-y: auto; padding: 14px 20px 22px; }
  .content p { margin-top: 6px; font-size: 14px; }
  .content .block { margin-top: 10px; }
  .different { font-size: 14px; } .different li + li { margin-top: 3px; }
  .steps { display: flex; flex-wrap: wrap; gap: 8px; } .content .block > p:first-child { margin-top: 0; }
  .ai { background: var(--choose); }
  h2 { font-size: 21px; line-height: 1.25; }
  h3 { font-size: 14px; margin-top: 18px; }
  .sam { display: block; margin-top: 16px; font-weight: 600; font-size: 14px; } .sam input { font-weight: 400; margin-top: 4px; }
  footer { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 10px 20px; border-top: 1px solid var(--edge); font-size: 14px; }
  @container screen (max-width: 900px) { main { grid-template-columns: 210px minmax(0, 1fr); } }
  .empty { padding: 30px 26px; } .empty p { max-width: 520px; margin-top: 8px; }
</style>
