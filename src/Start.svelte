<script module>
  import { aiOn } from './shared.svelte.js';
  import { PHONE } from './phone.js';
  /** @typedef {[kind: import('./tabs.svelte.js').Kind, name: string, what: string]} Choice */
  /** @type {Choice[]} */
  export const CHOICES = [
    ['workbench', 'Tasks', PHONE ? 'The same edit on many pages' : 'The same edit on many pages, now or at a set time'],
    ['vandalism', 'Fighting vandalism', 'Check and revert recent changes'],
    ['links', 'Link maintenance', 'Repair dead links, yourself or with IABot'],
    ['page', 'Edit a single page', 'By hand, with difference and preview'],
    ['assessment', 'Assess and improve articles', 'Find points to improve and solve them one by one'],
    ['article', 'New article', 'With AI chat, writing yourself or translating, all in one text'],
    ['wikidata', 'Wikidata', 'Link articles, add labels and descriptions'],
    ['sentences', 'Outdated sentences', 'Have sentences such as "currently" updated'],
    ['log', 'Log', 'View or revert what you published'],
    ['trash', 'Trash', 'What you deleted in the last 30 days'],
    ['watchlist', 'Watchlist', 'What changed on the pages you follow, and your notifications'],
    ['chat', 'AI chat', 'Ask about articles, talk pages and users, and get proposals'],
    ['five', 'Five small things', 'Small improvements with an explanation, also if you never edited before'],
  ];
  /**
   * Without AI, the parts that are about AI have no use.
   * @returns {Choice[]}
   */
  export const choices = () =>
    aiOn()
      ? CHOICES
      : CHOICES.filter(([k]) => !['chat', 'sentences'].includes(k)).map((c) =>
          c[0] === 'article' ? ['article', 'New article', 'Write it yourself or translate, all in one text'] : c,
        );
</script>

<script>
  import { invoke } from '@tauri-apps/api/core';
  import { untrack } from 'svelte';
  import logo from '../brand/logo.svg';
  import { LANGUAGES, LOCALE, language, chooseLanguage, tm } from './i18n.js';
  import { askLogin, call, digit, say, shared, loadInst } from './shared.svelte.js';
  import UpdateNotice from './UpdateNotice.svelte';
  import NewsNotice from './NewsNotice.svelte';
  import { NAMES, active, open, openChat, taskName } from './tabs.svelte.js';
  import Arrange from './Arrange.svelte';
  import { arranged, isBlock, usual } from './startparts.js';
  import { RECIPES } from './recipes.js';
  import { hostOf } from './wiki.js';
  import { wikipedias, projects } from './wikis.js';
  import { itemIn } from './linkat.js';
  import { isHandled, settle, store, stored } from './handled.js';
  import TitleInput from './TitleInput.svelte';
  import TrashLink from './TrashLink.svelte';
  import Reminders from './Reminders.svelte';
  let { tab } = $props();
  let o = $state(null);
  // What you were working on: tasks with something to review, and pages, articles and translations that are not finished.
  let tasks = $state([]);
  let articles = $state([]);
  let translations = $state([]);
  /** Conversations in which the AI proposed something that you did not decide about yet. */
  let chats = $state([]);
  /** What is new on your watchlist and in your notifications. */
  let news = $state(null);
  /** What you published last, on this wiki and on Wikidata, and the names of those items. */
  let published = $state.raw([]);
  let labels = $state.raw({});
  /** Which of these were fetched: the first letters of their keys, or the whole key. */
  let fetched = $state([]);
  let handled = $state(stored());
  /** The one you just took away, so that you can put it back. */
  let gone = $state(null);
  $effect(() => {
    const wiki = tab.wiki;
    // What waits on the previous wiki must not open on this one.
    o = null;
    tasks = [];
    news = null;
    fetched = [];
    gone = null;
    const got = (...keys) => fetched.push(...keys);
    invoke('follow_news', { wiki }).then(
      (r) => {
        if (wiki === tab.wiki) {
          news = r;
          got('notices', 'watchlist');
        }
      },
      () => {},
    );
    call('overview', { wiki }).then((r) => {
      if (wiki === tab.wiki && r) {
        o = r;
        got('p', 'sentences');
      }
    });
    call('tasks', { wiki }).then((r) => {
      if (wiki === tab.wiki && r) {
        tasks = r.filter((t) => t.counts.ready);
        got('t');
      }
    });
    published = [];
    invoke('published_last', { wiki }).then(
      (r) => {
        if (wiki !== tab.wiki) return;
        published = r;
        const ids = r.filter((x) => x.item).map((x) => x.title);
        // Without a connection the number of the item stays.
        if (ids.length)
          invoke('wd_labels', { wiki, ids, language }).then(
            (x) => (labels = { ...labels, ...x }),
            () => {},
          );
      },
      () => {},
    );
    articles = [];
    translations = [];
    chats = [];
    if (aiOn())
      call('chats', { wiki: hostOf(wiki) }).then((r) => {
        if (wiki === tab.wiki && r) {
          chats = r.filter((x) => x.open);
          got('c');
        }
      });
    call('articles', { wiki }).then((r) => {
      if (wiki === tab.wiki && r) {
        articles = r.filter((x) => !x.placed);
        got('a');
      }
    });
    call('translations', { wiki }).then((r) => {
      if (wiki === tab.wiki && r) {
        translations = r.filter((x) => !x.placed);
        got('v');
      }
    });
  });
  const MOST = 5;
  const follow = (part) => {
    open('watchlist');
    active().s = { days: 7, which: 'all', unseen: true, bots: false, ...active().s, part };
  };
  // `n` is how much waits there, and `mark` changes when you work on it: see handled.js.
  const everything = $derived([
    ...(news?.notices
      ? [
          {
            key: 'notices',
            n: news.notices,
            name: 'Notifications',
            what: `Unread: ${news.notices}`,
            go: () => follow('notices'),
          },
        ]
      : []),
    ...(news?.changes
      ? [
          {
            key: 'watchlist',
            n: news.changes,
            name: 'Watchlist',
            what: `Changed: ${news.changes > 99 ? '99+' : news.changes}`,
            go: () => follow('changes'),
          },
        ]
      : []),
    ...(shared.versions
      ? [
          {
            key: 'versions',
            n: shared.versions,
            name: 'Software versions',
            what: `New: ${shared.versions}`,
            go: () => open('versions'),
          },
        ]
      : []),
    ...tasks.map((t) => ({
      key: `t${t.id}`,
      n: t.counts.ready,
      name: t.name,
      what: 'To review' + `: ${t.counts.ready}`,
      go: () => open('workbench', { task: t.id, step: 'reviewing' }, t.name),
    })),
    ...(o?.single ?? []).map((title, n) => ({
      key: `p${title}`,
      mark: o.marks[n],
      n: chats.find((x) => x.page && x.name === title)?.open ?? 0,
      name: title,
      what: 'Unfinished',
      go: () => open('page', { title }, title),
    })),
    // A page with changes of your own is already in the list above.
    ...chats
      .filter((x) => !x.page || !o?.single.includes(x.name))
      .map((x) => ({
        key: `c${x.key}`,
        n: x.open,
        name: x.title,
        what: `AI proposals: ${x.open}`,
        go: () => openChat(x, tab.wiki),
      })),
    ...articles.map((x) => ({
      key: `a${x.id}`,
      mark: x.mark,
      name: x.title,
      what: 'New article',
      go: () => open('article', { id: x.id }, x.title),
    })),
    ...translations.map((x) => ({
      key: `v${x.id}`,
      mark: x.mark,
      name: x.title || x.source,
      what: 'Translation' + `: ${x.ready}/${x.total}`,
      go: () => open('translation', { id: x.id }, x.title || x.source),
    })),
    ...(o?.sentences
      ? [
          {
            key: 'sentences',
            n: o.sentences,
            name: 'Outdated sentences',
            what: 'To review' + `: ${o.sentences}`,
            go: () => open('sentences', { filter: 'proposal' }),
          },
        ]
      : []),
  ]);
  // A page that you are working on again is already under "Continue".
  const recent = $derived(
    published
      .filter((x) => x.item || !o?.single.includes(x.title))
      .map((x) => ({ ...x, name: (x.item && labels[x.title]) || x.title })),
  );
  const again = (x) => (x.item ? open('item', { id: x.title }, x.name) : open('page', { title: x.title }, x.title));
  const host = $derived(hostOf(tab.wiki));
  const work = $derived(everything.filter((w) => !isHandled(handled[host]?.[w.key], w)));
  function keep(list) {
    handled[host] = list;
    store(handled);
  }
  // Only when everything is there: a page waits for its conversation too.
  $effect(() => {
    if (
      shared.versions === null ||
      !['notices', 'p', 't', 'a', 'v', ...(aiOn() ? ['c'] : [])].every((k) => fetched.includes(k))
    )
      return;
    const list = everything,
      h = host;
    untrack(() => {
      const old = handled[h] ?? {},
        next = settle($state.snapshot(old), list, (k) => k[0] !== 'c' || aiOn());
      if (JSON.stringify(next) !== JSON.stringify(old)) keep(next);
    });
  });
  function forget({ key, name, n = 0, mark = '' }) {
    keep({ ...handled[host], [key]: { n, mark } });
    gone = { key, name };
  }
  function putBack() {
    const { [gone.key]: _, ...rest } = handled[host];
    keep(rest);
    gone = null;
  }
  let all = $state(false);
  let page = $state('');
  const openPage = () => {
    const title = page.trim(),
      id = itemIn(title);
    if (id) open('item', { id }, id);
    else if (title) open('page', { title });
  };
  const fallback = $derived(new URL(shared.inst.api_url).hostname);
  /** The wikis you used before come first; the others are only stored once you choose them. */
  const used = $derived(shared.inst.wikis.filter((w) => w.host !== fallback).map((w) => w.host));
  const everyWikipedia = wikipedias(LOCALE);
  const names = new Map([...everyWikipedia, ...projects]);
  const named = (h) => (names.has(h) ? `${names.get(h)} – ${h}` : h);
  /** What you type yourself: the address of a wiki that is not in the list. */
  let typed = $state(null);
  let busy = $state(false);
  async function choose(e) {
    const field = e.currentTarget,
      wiki = field.value;
    if (wiki === '+') {
      typed = '';
      return;
    }
    typed = null;
    if (!wiki || wiki === fallback) tab.wiki = '';
    else if (used.includes(wiki)) tab.wiki = wiki;
    else await take(wiki);
    // Also when it did not work: the list shows the wiki that this tab is on.
    field.value = tab.wiki;
  }
  async function take(wiki) {
    const to = tab;
    busy = true;
    const host = await call('wiki_add', { wiki });
    if (host) {
      await loadInst();
      typed = null;
      to.wiki = host === fallback ? '' : host;
      say('');
    }
    busy = false;
  }
  // What you made of this screen. A part that is off because you do not use AI keeps its place.
  const standard = usual(CHOICES.map(([k]) => k));
  const items = $derived(arranged(shared.inst.start_parts, shared.inst.start_off, standard));
  const BLOCKS = {
    'block:continue': 'Continue',
    'block:published': 'Recently published',
    'block:links': 'Log, edits per week and trash',
    'block:new': 'Start something new',
  };
  /** The tasks of every wiki, for the buttons that you made of them. */
  let mine = $state.raw([]);
  const needTasks = $derived(shared.arranging || items.some((id) => id.startsWith('task:')));
  $effect(() => {
    if (needTasks) call('task_list').then((r) => (mine = r ?? []));
  });
  /** What a button says and does, or nothing if it is not there, such as a task that is in the trash. */
  function partOf(id) {
    const at = id.indexOf(':'),
      kind = id.slice(0, at),
      key = id.slice(at + 1);
    if (kind === 'task') {
      const t = mine.find((x) => String(x.id) === key),
        ready = t?.counts.ready;
      return (
        t && {
          name: taskName(t.name),
          what: ready ? 'To review' + `: ${ready}` : hostOf(t.wiki),
          go: () => open('workbench', { task: t.id, step: ready ? 'reviewing' : 'list' }, t.name, t.wiki),
        }
      );
    }
    if (kind === 'recipe') {
      const r = RECIPES.find((x) => x.id === key);
      return r && { name: tm(r.name), what: tm(r.what), go: () => open('workbench', { recipe: r.id }) };
    }
    const c = choices().find(([k]) => k === key);
    return c && { name: c[1], what: c[2], go: () => open(key) };
  }
  const blocks = $derived(items.filter(isBlock));
  const parts = $derived(
    items
      .filter((id) => !isBlock(id))
      .map((id) => ({ id, ...partOf(id) }))
      .filter((p) => p.name),
  );
  // Another tab shows this screen as it is now.
  $effect(() => () => {
    shared.arranging = false;
  });
  function onkey(e) {
    const n = digit(e);
    if (
      shared.arranging ||
      !blocks.includes('block:new') ||
      e.ctrlKey ||
      e.metaKey ||
      e.altKey ||
      !n ||
      n > parts.length ||
      /INPUT|SELECT/.test(e.target.tagName)
    )
      return;
    e.preventDefault();
    parts[n - 1].go();
  }
</script>

<svelte:window onkeydown={onkey} />

<section>
  <div class="head">
    <p class="marker">
      <img src={logo} width="44" height="44" alt="" /><span>
        <strong>WikiManitas</strong><span class="muted">handy tools for Wikipedia editors</span>
      </span>
    </p>
    <!-- What you seldom change. -->
    <form
      class="wiki"
      onsubmit={(e) => {
        e.preventDefault();
        take(typed);
      }}
    >
      <label>
        Wiki for this tab<select onchange={choose} value={typed === null ? tab.wiki : '+'} disabled={busy}>
          <optgroup label="Used before">
            <option value="">{named(fallback)}</option>{#each used as h (h)}<option value={h}>{named(h)}</option>{/each}
          </optgroup>
          <optgroup label="Other projects">
            {#each projects as [h] (h)}<option value={h}>{named(h)}</option>{/each}<option value="+">
              Another wiki
            </option>
          </optgroup>
          <optgroup label="All Wikipedias">
            {#each everyWikipedia as [h] (h)}<option value={h}>{named(h)}</option>{/each}
          </optgroup>
        </select>
      </label>
      <label>
        App language<select value={language} onchange={(e) => chooseLanguage(e.currentTarget.value)}>
          {#each LANGUAGES as [k, n]}<option value={k} lang={k}>{n}</option>{/each}
        </select>
      </label>
      {#if typed !== null}<!-- svelte-ignore a11y_autofocus -->
        <p class="other">
          <label>
            Language code or address<input
              bind:value={typed}
              placeholder="fr.wiktionary.org"
              autofocus
              autocomplete="off"
              spellcheck="false"
            />
          </label><button disabled={busy || !typed.trim()}>{busy ? 'Busy' : 'Choose'}</button>
        </p>{/if}
    </form>
  </div>
  {#if shared.arranging}
    <Arrange
      all={items}
      {standard}
      nameOf={(id) => BLOCKS[id] ?? partOf(id)?.name}
      tasks={mine.map((t) => `task:${t.id}`)}
      recipes={RECIPES.map((r) => `recipe:${r.id}`)}
      done={() => (shared.arranging = false)}
    />
  {:else}
    <NewsNotice />
    <UpdateNotice />
    <h2>What do you want to do?</h2>
    <form
      class="edit"
      onsubmit={(e) => {
        e.preventDefault();
        openPage();
      }}
    >
      <h3>Edit a single page</h3>
      <p>
        <TitleInput
          bind:value={page}
          wiki={tab.wiki}
          placeholder="Title or address"
          aria-label="Title or address"
        /><button class="main" disabled={!page.trim()}>Open page</button>
      </p>
    </form>
    <Reminders />
    {#each blocks as block (block)}
      {#if block === 'block:continue'}{#if work.length || gone}
          <h3>Continue</h3>
          {#if gone}<p class="gone">
              <span>{`${gone.name} is off this list until something changes.`}</span>
              <button class="link" onclick={putBack} {@attach (e) => e.focus()}>Undo</button>
            </p>{/if}
          {#if work.length}<ul class="work">
              {#each all ? work : work.slice(0, MOST) as w (w.key)}<li>
                  <button onclick={w.go}>
                    <strong><bdi>{w.name}</bdi></strong><span class="muted">{w.what}</span>
                  </button><button
                    class="away"
                    title="Done with this: take it off the list. Nothing is deleted."
                    aria-label="Take {w.name} off the list"
                    onclick={() => forget(w)}
                  >
                    ×
                  </button>
                </li>{/each}
            </ul>{/if}
          {#if work.length > MOST && !all}<p>
              <button class="link" onclick={() => (all = true)}>Show all ({work.length})</button>
            </p>{/if}
        {/if}
      {:else if block === 'block:published'}{#if recent.length}
          <h3>Recently published</h3>
          <ul class="recent">
            {#each recent as x (x.item + x.title)}<li>
                <button title={x.summary} data-page={x.item ? undefined : x.title} onclick={() => again(x)}>
                  <strong><bdi>{x.name}</bdi></strong><span class="muted">{x.item ? 'Wikidata' : NAMES.page}</span>
                </button>
              </li>{/each}
          </ul>
        {/if}
      {:else if block === 'block:links'}<p class="links">
          <button class="link" onclick={() => open('log')}>View or revert what you published</button>
          <button class="link" onclick={() => open('figures')}>Edits per week</button>
          <TrashLink />
        </p>
      {:else if block === 'block:new' && parts.length}<h3>Start something new</h3>
        <ul class="choices">
          {#each parts as p, i (p.id)}
            <li>
              <button data-part={p.id} title={p.what} onclick={p.go}>
                <span class="nr keys">{i < 9 ? i + 1 : ''}</span><span>
                  <strong><bdi>{p.name}</bdi></strong><span class="muted">{p.what}</span>
                </span>
              </button>
            </li>
          {/each}
        </ul>
        <p class="muted keys">Or press the number.</p>
      {/if}{/each}
    <p class="links"><button class="link" onclick={() => (shared.arranging = true)}>Customize start screen</button></p>
    {#if !shared.accounts.length}<p class="block">
        No Wikipedia account has been set up yet. You can try everything, but publish nothing. <button
          class="link"
          onclick={askLogin}
        >
          Log in
        </button>
      </p>{/if}
  {/if}
</section>

<style>
  /* In the middle, and wider when there is room: then the parts fit in three columns. */
  section {
    --wide: 860px;
  }
  @container screen (min-width: 1150px) {
    section {
      --wide: 1100px;
    }
  }
  section > :global(*) {
    max-width: var(--wide);
    margin-inline: auto;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px 24px;
    margin-bottom: 18px;
  }
  .marker {
    display: flex;
    gap: 12px;
    align-items: center;
    margin: 0;
  }
  .marker span {
    display: grid;
  }
  .marker strong {
    font-size: 19px;
  }
  section {
    overflow-y: auto;
    flex: 1;
    padding: 22px 26px;
    border-top: 1px solid var(--edge);
  }
  .wiki {
    flex: 0 1 400px;
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 8px 12px;
    font-size: 13px;
    color: var(--muted);
  }
  .wiki label {
    flex: 1 1 130px;
    min-width: 0;
  }
  .wiki label:first-child {
    flex-grow: 2;
  }
  .wiki select {
    padding: 4px 6px;
    text-overflow: ellipsis;
  }
  .other {
    flex: 1 1 100%;
    display: flex;
    align-items: end;
    gap: 8px;
    margin: 0;
  }
  .edit {
    margin-top: 14px;
    padding: 14px 16px 16px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    background: var(--calm);
  }
  .edit h3 {
    margin: 0;
  }
  .edit p {
    display: flex;
    gap: 10px;
    margin-top: 8px;
  }
  .edit p > :global(input) {
    flex: 1;
    min-width: 0;
    padding: 9px 12px;
    font-size: 16px;
  }
  .edit button {
    flex: none;
  }
  h2 {
    font-size: 24px;
  }
  ul {
    list-style: none;
    margin-block: 16px 10px;
    padding: 0;
    border: 1px solid var(--edge);
    border-radius: 8px;
    overflow: hidden;
  }
  li + li {
    border-top: 1px solid var(--edge);
  }
  .block {
    margin-top: 18px;
    font-size: 14px;
  }
  li button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 16px;
    text-align: start;
    border: 0;
    border-radius: 0;
    padding: 12px 16px;
  }
  li button:hover:not(:disabled) {
    background: var(--choose);
  }
  li button:focus-visible {
    outline-offset: -3px;
  }
  li button > span:nth-child(2) {
    flex: 1;
  }
  strong {
    display: block;
  }
  h3 {
    font-size: 16px;
    margin-top: 20px;
  }
  h3 + ul {
    margin-top: 6px;
  }
  .work li {
    display: flex;
  }
  .work button {
    padding: 8px 16px;
    min-width: 0;
  }
  .work .away {
    flex: none;
    width: auto;
    padding: 8px 14px;
    color: var(--muted);
    font-size: 17px;
    line-height: 1;
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
    margin-top: 12px;
  }
  .gone {
    margin-top: 6px;
    font-size: 14px;
  }
  .work strong,
  .recent strong {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .work li button > span:nth-child(2),
  .recent li button > span:nth-child(2) {
    flex: none;
    font-size: 14px;
  }
  /* Next to each other when there is room, so that everything fits in the window. */
  .choices,
  .recent {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr));
    gap: 8px;
    border: 0;
    border-radius: 0;
    overflow: visible;
  }
  .choices li,
  .recent li {
    min-width: 0;
    border: 1px solid var(--edge);
    border-radius: 8px;
    overflow: hidden;
  }
  .recent li button {
    padding: 7px 14px;
  }
  .choices li button {
    height: 100%;
    padding: 9px 14px;
  }
  /* The explanation of a ready-made task can be long. */
  .choices .muted {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    line-clamp: 3;
    -webkit-line-clamp: 3;
    overflow: hidden;
  }
  .nr {
    color: var(--accent);
    font-weight: 650;
    font-size: 18px;
    width: 14px;
  }
</style>
