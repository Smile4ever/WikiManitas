<script module>
  // What was fetched stays while the app runs: going to another tab and back keeps what is open, and what is marked as new.
  const kept = new Map();
  const FRESH = 120_000;
</script>

<script>
  import { onDestroy, tick, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { LOCALE } from './i18n.js';
  import { call, say, shared } from './shared.svelte.js';
  import { choose, closetab, open, refreshed, short, tabs } from './tabs.svelte.js';
  import { hostOf, languageOf } from './wiki.js';
  import {
    answerable,
    archiveOf,
    arrange,
    begin,
    count,
    find,
    headerOf,
    inOrder,
    isHeader,
    keyOf,
    latest,
    newest,
    news,
    openFirst,
    people,
    targetOf,
    topicHtml,
  } from './talk.js';
  import Confirm from './Confirm.svelte';
  import Fold from './Fold.svelte';
  import TalkArchive from './TalkArchive.svelte';
  import TalkFrame from './TalkFrame.svelte';
  import TitleInput from './TitleInput.svelte';
  let { tab: given } = $props();
  // After a switch the property is the visible tab; an answer that comes late belongs to this one.
  const tab = untrack(() => given);
  const again = untrack(() => refreshed(tab.id));
  const before = untrack(() => {
    const k = kept.get(tab.id);
    return k?.asked === tab.s.title ? k : undefined;
  });
  let d = $state.raw(before?.d ?? null);
  let since = $state(before?.since);
  let opened = $state(before?.opened ?? []);
  let drafts = $state(before?.drafts ?? []);
  let order = $state(before?.order ?? 'new'),
    text = $state(''),
    only = $state(false),
    most = $state(50);
  let loading = $state(false),
    error = $state(''),
    title = $state('');
  // The message you are writing. `key` says what it answers; "new" is a new topic.
  let c = $state(before?.c ?? null);
  // What the message looks like. It belongs to exactly this text.
  let look = $state.raw(null);
  let busy = $state(false);
  let archiving = $state(false),
    saving = $state(false);
  let gone = false;
  const own = $derived(d?.account ?? '');
  const topics = $derived(d?.topics ?? []);
  const header = $derived(headerOf(topics));
  const talks = $derived(topics.filter((t) => !isHeader(t)));
  const shown = $derived(arrange(talks, { order, text, only, since, own }));
  const fresh = $derived(topics.reduce((n, t) => n + news(t, since, own), 0));
  const archive = $derived(d ? archiveOf(d.title) : '');
  const canReply = $derived(!!d?.open);
  // Only the talk page of a user itself, not the pages below it.
  const canArchive = $derived(canReply && !!own && d.space === 3 && !d.missing && !d.title.includes('/'));
  /** Drafts of answers to something that is no longer here. */
  const lost = $derived(drafts.filter((x) => x.key !== 'new' && x.key !== c?.key && !find(topics, x.key)));
  const target = $derived(c && c.key !== 'new' ? find(topics, c.key) : null);
  const typed = $derived(c ? JSON.stringify([c.key, c.heading, c.text]) : '');
  const ready = $derived(!!c?.text.trim() && (c.key !== 'new' || !!c.heading.trim()));
  const when = (x) => new Date(x).toLocaleString(LOCALE, { dateStyle: 'medium', timeStyle: 'short' });
  const words = { reply: 'Reply', fresh: 'New', nobody: 'Not signed', elsewhere: 'This is on another page' };
  const nameOf = (t) => t.heading || 'Top of the page';

  async function load() {
    if (!tab.s.title) return;
    loading = true;
    error = '';
    try {
      const r = await invoke('talk_load', { wiki: tab.wiki, page: tab.s.title });
      if (gone) return;
      const first = !d,
        there = tabs.list.find(
          (t) => t.kind === 'talk' && t.id !== tab.id && t.wiki === tab.wiki && t.s.title === r.title,
        );
      // One tab for each talk page, also when you came by another name of it.
      if (first && there) {
        choose(there.id);
        closetab(tab.id);
        return;
      }
      save();
      // What was new when you came here stays marked until you close the tab.
      if (first) since = r.since ?? null;
      drafts = [...drafts, ...(r.drafts ?? []).filter((x) => !drafts.some((y) => y.key === x.key))];
      d = r;
      // What you answered is gone: what you wrote is then above the topics.
      if (c && c.key !== 'new' && !find(r.topics, c.key)) c = look = null;
      tab.s.title = tab.name = r.title;
      const up = newest(r.topics);
      if (up) invoke('talk_seen', { wiki: tab.wiki, page: r.title, time: up }).catch((e) => console.error(e));
      if (first) opened = openFirst(r.topics, { since, own: r.account });
    } catch (e) {
      error = String(e);
    }
    loading = false;
  }
  if (untrack(() => again || !before || Date.now() - before.at > FRESH)) load();

  const flip = (t) => {
    opened = opened.includes(t.id) ? opened.filter((x) => x !== t.id) : [...opened, t.id];
  };
  // What you type is kept, also when the app closes.
  let saved = '';
  function save() {
    if (!c || !d || saved === typed) return;
    saved = typed;
    const { key, about, heading, text } = $state.snapshot(c);
    drafts = [
      ...drafts.filter((x) => x.key !== key),
      ...(text.trim() || heading.trim() ? [{ key, about, heading, text }] : []),
    ];
    return call('talk_draft', { wiki: tab.wiki, page: d.title, draft: { key, about, heading, text } });
  }
  $effect(() => {
    if (!typed) return;
    const h = setTimeout(save, 400);
    return () => clearTimeout(h);
  });
  onDestroy(() => {
    gone = true;
    save();
    if (!tabs.list.some((t) => t.id === tab.id)) kept.delete(tab.id);
    else if (d)
      kept.set(tab.id, {
        asked: tab.s.title,
        at: loading || saving ? 0 : Date.now(),
        d,
        since,
        opened: $state.snapshot(opened),
        drafts: $state.snapshot(drafts),
        order,
        c: $state.snapshot(c),
      });
  });
  async function write(key, about) {
    save();
    const old = drafts.find((x) => x.key === key);
    c = { key, about, heading: old?.heading ?? '', text: old?.text ?? '' };
    look = null;
    saved = typed;
    await tick();
    const el = /** @type {HTMLElement | null} */ (document.querySelector('.write :is(input, textarea)'));
    el?.scrollIntoView({ block: 'center' });
    el?.focus();
  }
  const answer = (t, x) => {
    if (!opened.includes(t.id)) flip(t);
    return write(keyOf(t, x), x ? `${x.author}: ${begin(x)}` : t.heading);
  };
  /** The button of a topic: answers what it began with. */
  const answerTopic = (t) => answer(t, answerable(t)[0]);
  /**
   * Another comment after all: what you typed goes along.
   * @param {{ t: any, x?: any }} place
   */
  async function turn({ t, x }) {
    const { key, text } = $state.snapshot(c);
    await answer(t, x);
    if (text.trim()) c.text = [c.text, text].filter((s) => s.trim()).join('\n');
    await save();
    forget(key);
  }
  async function forget(key) {
    drafts = drafts.filter((x) => x.key !== key);
    if (c?.key === key) c = look = null;
    await call('talk_draft', { wiki: tab.wiki, page: d.title, draft: { key } });
  }
  /** The comment is gone, but what you wrote about it can still be said. */
  async function asTopic(x) {
    await write('new', '');
    if (c.text.trim()) c.text += `\n\n${x.text}`;
    else c.text = x.text;
    await save();
    forget(x.key);
  }
  async function preview() {
    busy = true;
    const of = typed,
      html = await call('talk_look', {
        wiki: tab.wiki,
        page: d.title,
        heading: c.key === 'new' ? c.heading : null,
        text: c.text,
      });
    busy = false;
    if (html) {
      look = { of, html };
      await tick();
      document.querySelector('.place')?.scrollIntoView({ block: 'nearest' });
    }
  }
  async function place() {
    if (busy || look?.of !== typed) return;
    busy = true;
    const { key, heading, text } = $state.snapshot(c);
    const m = await call('talk_place', {
      wiki: tab.wiki,
      page: d.title,
      heading,
      text,
      to: target ? targetOf(target.t, target.x) : null,
    });
    busy = false;
    if (!m) return;
    // In test mode nothing was placed, so you can still post it later.
    if (!shared.inst?.testmode) {
      await forget(key);
      if (!gone) await load();
    }
    say(m);
  }
  const edit = () => open('page', { title: d.title }, d.title, tab.wiki);
  const other = (title) => open('talk', { title }, title, tab.wiki);
</script>

{#snippet compose()}
  <div class="block write">
    {#if c.key === 'new'}
      <h3>New topic</h3>
      <label>Subject<input dir="auto" maxlength="200" bind:value={c.heading} disabled={busy} /></label>
    {:else if target}
      <label>
        Reply to
        <select value={c.key} disabled={busy} onchange={(e) => turn(find(topics, e.currentTarget.value))}>
          {#each answerable(target.t) as x (keyOf(target.t, x))}<option value={keyOf(target.t, x)}>
              {x.author}: {begin(x, 60)}
            </option>{:else}<option value={c.key}>{nameOf(target.t)}</option>{/each}
        </select>
      </label>
    {/if}
    <label>
      Message<textarea
        dir="auto"
        spellcheck="true"
        rows={Math.min(14, 4 + Math.ceil(c.text.length / 90))}
        bind:value={c.text}
        disabled={busy}></textarea>
    </label>
    <p class="muted">
      Write ordinary text; every new line is a paragraph. [[Coffee]] becomes a link. Your signature is added by itself.
    </p>
    {#if look?.of === typed}
      <div class="place">
        <p>
          {#if c.key === 'new'}This comes at the bottom of {d.title}, as {own}:{:else if target?.x}This comes below the
            comment of {target.x.author} in "{nameOf(target.t)}", as {own}:{:else if target}This comes below "{nameOf(
              target.t,
            )}", as {own}:{/if}
        </p>
        <TalkFrame html={look.html} title="Preview" />
      </div>
    {/if}
    <p class="buttons">
      {#if look?.of === typed}<button
          class="main"
          disabled={busy || !ready || (c.key !== 'new' && !target)}
          onclick={place}
        >
          {shared.inst?.testmode ? 'Post on talk page (test)' : 'Post on talk page'}
        </button>
      {:else}<button class="main" disabled={busy || !ready} onclick={preview}>
          {busy ? 'Loading preview' : 'Preview'}
        </button>{/if}
      <button
        disabled={busy}
        onclick={() => {
          save();
          c = look = null;
        }}
      >
        Close
      </button>
      {#if c.text.trim() || c.heading.trim()}<Confirm
          label="Discard"
          yes="Yes, discard"
          disabled={busy}
          action={() => forget(c.key)}
        />{/if}
    </p>
  </div>
{/snippet}

<section>
  <div class="content">
    {#if !tab.s.title}
      <h2>Talk page</h2>
      <form
        class="buttons"
        onsubmit={(e) => {
          e.preventDefault();
          if (title.trim()) {
            tab.s.title = title.trim();
            load();
          }
        }}
      >
        <label class="wide">Page<TitleInput bind:value={title} wiki={tab.wiki} dir="auto" /></label>
        <button class="main" disabled={!title.trim()}>Open</button>
      </form>
    {:else}
      <h2 dir="auto">{d?.title ?? tab.s.title}</h2>
      <p class="buttons">
        {#if d && !d.other}<button class="main" disabled={!canReply || busy} onclick={() => write('new', '')}>
            New topic
          </button>{/if}
        {#if d && !d.other}<button onclick={edit}>Open in the editor</button>{/if}
        {#if canArchive}<button disabled={busy || saving || archiving} onclick={() => (archiving = true)}>
            Archive by year
          </button>{/if}
        <button disabled={loading || busy || saving} onclick={load}>{loading ? 'Loading' : 'Refresh'}</button>
        <button
          class="link"
          onclick={() => call('open_wiki', { wiki: tab.wiki, title: d?.title ?? tab.s.title, view: true })}
        >
          Open in my browser
        </button>
        {#if tab.wiki}<span class="muted">{short(hostOf(tab.wiki))}</span>{/if}
      </p>
      {#if error}<p class="error" role="alert">{error}</p>{/if}
    {/if}
    {#if d?.other}<p>This talk page is of a kind that the app cannot show. Open it in your browser.</p>
    {:else if d}
      {#if !d.account}<p class="block caution">You can read here. Log in to reply.</p>
      {:else if !d.open}<p class="block caution">
          You cannot edit this page: it may be protected, or your account blocked.
        </p>{/if}
      {#if archive}<p class="block caution">
          This looks like an archive. A new message belongs on the talk page itself: <button
            class="link"
            dir="auto"
            onclick={() => other(archive)}
          >
            {archive}
          </button>
        </p>{/if}
      {#if !d.tools}<p class="muted">
          The app read the text of this page itself, so who said what can be wrong here. New messages are not marked.
        </p>{/if}
      {#if archiving && canArchive}<TalkArchive
          wiki={tab.wiki}
          title={d.title}
          below={d.below}
          {own}
          bind:busy={saving}
          close={() => (archiving = false)}
          done={() => {
            archiving = false;
            load();
          }}
        />{/if}
      {#each lost as x (x.key)}<div class="block caution">
          <p>You were answering something that is no longer on this page: <span dir="auto">{x.about}</span></p>
          <p class="old" dir="auto">{x.text}</p>
          <p class="buttons">
            <button onclick={() => asTopic(x)}>Use in a new topic</button><Confirm
              label="Discard"
              yes="Yes, discard"
              action={() => forget(x.key)}
            />
          </p>
        </div>{/each}
      {#if c && (c.key === 'new' || !target)}{@render compose()}
      {:else if drafts.some((x) => x.key === 'new')}<p class="block">
          You have an unfinished new topic. <button class="link" onclick={() => write('new', '')}>Continue</button>
        </p>{/if}
      {#if header}<TalkFrame
          html={topicHtml(header, { language: languageOf(tab.wiki), words })}
          title={nameOf(header)}
        />{/if}
      {#if d.missing}<p>This talk page does not exist yet. Your first topic makes it.</p>
      {:else if !talks.length}<p>Nobody wrote anything here yet.</p>
      {:else}
        <div class="filter">
          <label>Search on this page<input type="search" bind:value={text} /></label>
          <label>
            Order<select bind:value={order}>
              <option value="new">Latest activity first</option><option value="page">As on the page</option>
            </select>
          </label>
          {#if fresh}<label class="checkrow">
              <input type="checkbox" bind:checked={only} /> Only what is new: {fresh}
            </label>{/if}
        </div>
        <ul class="topics">
          {#each shown.slice(0, most) as t (t.id)}{@const on = opened.includes(t.id)}{@const unread = news(
              t,
              since,
              own,
            )}
            <li>
              <h3>
                <button class="topic" aria-expanded={on} onclick={() => flip(t)}>
                  <span class="name" dir="auto">{nameOf(t)}</span>{#if unread}<span class="new">
                      New: {unread}
                    </span>{/if}{#if drafts.some((x) => find([t], x.key))}<span class="muted">Unfinished</span>{/if}
                  {#if count(t)}<span class="muted">
                      Comments: {count(t)}, people: {people(t)}
                    </span>{/if}{#if latest(t)}<span class="muted">{when(latest(t))}</span>{/if}
                </button>
              </h3>
              {#if on}<div class="inside">
                  <TalkFrame
                    html={topicHtml(t, { language: languageOf(tab.wiki), since, own, when, words, canReply })}
                    title={nameOf(t)}
                    reply={(n) => answer(t, t.items[n])}
                  />
                  {#if c && target?.t === t}{@render compose()}
                  {:else if canReply && t.heading}<p>
                      <button disabled={busy} onclick={() => answerTopic(t)}>Reply</button>
                    </p>{/if}
                </div>{/if}
            </li>
          {:else}<li class="muted">Nothing found.</li>{/each}
        </ul>
        {#if shown.length > most}<p><button onclick={() => (most += 50)}>Show more</button></p>{/if}
      {/if}
      {#if d.below.length}<Fold heading="Archives and other pages below this one" used={d.below.length}>
          <ul class="below">
            {#each inOrder(d.below) as x (x)}<li>
                <button class="link" dir="auto" onclick={() => other(x)}>{x}</button>
              </li>{/each}
          </ul>
        </Fold>{/if}
    {:else if loading}<p class="muted">Loading</p>{/if}
  </div>
</section>

<style>
  section {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border-top: 1px solid var(--edge);
  }
  .content {
    max-width: 980px;
    padding: 18px 26px 40px;
  }
  .content > :global(* + *) {
    margin-top: 12px;
  }
  h2 {
    font-size: 21px;
    overflow-wrap: anywhere;
  }
  h3 {
    font-size: 16px;
  }
  .buttons,
  .filter {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 12px;
    align-items: center;
  }
  .filter {
    align-items: end;
  }
  .filter label:first-child,
  .wide {
    flex: 0 1 380px;
  }
  form.buttons {
    align-items: end;
  }
  .write {
    display: grid;
    gap: 9px;
  }
  .place > :global(* + *) {
    margin-top: 6px;
  }
  .old {
    margin-block: 6px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .topics {
    border-top: 1px solid var(--edge);
  }
  .topics li {
    border-bottom: 1px solid var(--edge);
  }
  .topic {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 12px;
    align-items: baseline;
    width: 100%;
    padding: 9px 6px;
    border: 0;
    background: none;
    text-align: start;
    font-weight: 400;
    font-size: 13px;
  }
  .topic:hover {
    background: var(--choose);
  }
  .name {
    flex: 1 1 260px;
    min-width: 0;
    font-size: 15px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .new {
    padding: 0 8px;
    border-radius: 9px;
    background: var(--accent);
    color: var(--on-accent);
  }
  .inside {
    display: grid;
    gap: 10px;
    padding: 2px 6px 14px;
  }
  .below li {
    padding-block: 3px;
  }
  @container screen (max-width: 600px) {
    .content {
      padding-inline: 14px;
    }
  }
</style>
