<script module>
  import { aiOn } from './shared.svelte.js';
  export const CHOICES = [
    ['workbench', 'Bot edits', 'The same edit on many pages'],
    ['vandalism', 'Fighting vandalism', 'Check and revert recent changes'],
    ['links', 'Link maintenance', 'Repair dead links, yourself or with IABot'],
    ['page', 'Edit a single page', 'By hand, with difference and preview'],
    ['assessment', 'Assess and improve articles', 'Find points to improve and solve them one by one'],
    ['article', 'New article', 'With AI chat, writing yourself or translating, all in one text'],
    ['wikidata', 'Wikidata', 'Link articles, add labels and descriptions'],
    ['sentences', 'Outdated sentences', 'Have sentences such as "momenteel" updated'],
    ['log', 'Log', 'View or revert what you published'],
    ['chat', 'AI chat', 'Ask about articles, talk pages and users, and get proposals'],
  ];
  /** Without AI, the parts that are about AI have no use. */
  export const choices = () => (aiOn() ? CHOICES : CHOICES.filter(([k]) => !['chat', 'sentences'].includes(k))
    .map((c) => (c[0] === 'article' ? ['article', 'New article', 'Write it yourself or translate, all in one text'] : c)));
</script>

<script>
    import { invoke } from '@tauri-apps/api/core';
  import logo from '../brand/logo.svg';
  import { LANGUAGES, language, chooseLanguage } from './i18n.js';
  import { call, digit, say, shared, loadInst } from './shared.svelte.js';
  import UpdateNotice from './UpdateNotice.svelte';
  import { open } from './tabs.svelte.js';
  import { view } from './Settings.svelte';
  import { itemIn } from './linkat.js';
  import TitleInput from './TitleInput.svelte';
  let { tab } = $props();
  let o = $state(null);
  // What you were working on: tasks with something to review, and pages, articles and translations that are not finished.
  let tasks = $state([]);
  let articles = $state([]);
  let translations = $state([]);
  $effect(() => {
    const wiki = tab.wiki;
    // What waits on the previous wiki must not open on this one.
    o = null; tasks = [];
    call('overview', { wiki }).then((r) => { if (wiki === tab.wiki) o = r ?? null; });
    call('tasks', { wiki }).then((r) => { if (wiki === tab.wiki) tasks = (r ?? []).filter((t) => t.counts.ready); });
    articles = []; translations = [];
    call('articles', { wiki }).then((r) => { if (wiki === tab.wiki) articles = (r ?? []).filter((x) => !x.placed); });
    call('translations', { wiki }).then((r) => { if (wiki === tab.wiki) translations = (r ?? []).filter((x) => !x.placed); });
  });
  const MOST = 5;
  const work = $derived([
    ...tasks.map((t) => ({ key: `t${t.id}`, name: t.name, what: 'To review' + `: ${t.counts.ready}`, go: () => open('workbench', { task: t.id, step: 'reviewing' }, t.name) })),
    ...(o?.single ?? []).map((title) => ({ key: `p${title}`, name: title, what: 'Unfinished', go: () => open('page', { title }, title) })),
    ...articles.map((x) => ({ key: `a${x.id}`, name: x.title, what: 'New article', go: () => open('article', { id: x.id }, x.title) })),
    ...translations.map((x) => ({ key: `v${x.id}`, name: x.title || x.source, what: 'Translation' + `: ${x.ready}/${x.total}`, go: () => open('translation', { id: x.id }, x.title || x.source) })),
    ...(o?.sentences ? [{ key: 'sentences', name: 'Outdated sentences', what: 'To review' + `: ${o.sentences}`, go: () => open('sentences', { filter: 'proposal' }) }] : []),
  ]);
  let all = $state(false);
  let page = $state('');
  const openPage = () => { const title = page.trim(), id = itemIn(title); if (id) open('item', { id }, id); else if (title) open('page', { title }); };
  const fallback = $derived(new URL(shared.inst.api_url).hostname);
  let updated = $state(null);
  let busy = $state(false);
  function choose(e) { if (e.currentTarget.value === '+') updated = ''; else { updated = null; tab.wiki = e.currentTarget.value; } }
  async function addNew() {
    busy = true;
    const host = await call('wiki_add', { wiki: updated });
    if (host) { await loadInst(); updated = null; tab.wiki = host === fallback ? '' : host; say(''); }
    busy = false;
  }
  function onkey(e) {
    const n = digit(e);
    if (e.ctrlKey || e.metaKey || e.altKey || !n || n > choices().length || /INPUT|SELECT/.test(e.target.tagName)) return;
    e.preventDefault(); open(choices()[n - 1][0]);
  }
</script>

<svelte:window onkeydown={onkey} />

<section>
  <p class="marker"><img src={logo} width="44" height="44" alt="" /><span><strong>WikiManitas</strong><span class="muted">handy tools for Wikipedia editors</span></span></p>
  <UpdateNotice />
  <header><h2>What do you want to do?</h2>
    <select aria-label="App language" value={language} onchange={(e) => chooseLanguage(e.currentTarget.value)}>{#each LANGUAGES as [k, n]}<option value={k} lang={k}>{n}</option>{/each}</select></header>
  <div class="top">
  <form class="wiki" onsubmit={(e) => { e.preventDefault(); addNew(); }}>
    <label>Wiki for this tab<select onchange={choose} value={updated === null ? tab.wiki : '+'}><option value="">{fallback}</option>{#each shared.inst.wikis.filter((w) => w.host !== fallback) as w}<option value={w.host}>{w.host}</option>{/each}<option value="+">Add another wiki</option></select></label>
    {#if updated !== null}<!-- svelte-ignore a11y_autofocus -->
      <label>Language code or address<input bind:value={updated} placeholder="fr, commons.wikimedia.org" autofocus autocomplete="off" spellcheck="false" /></label><button disabled={busy || !updated.trim()}>{busy ? 'Busy' : 'Add'}</button>{/if}
  </form>
  <form class="wiki" onsubmit={(e) => { e.preventDefault(); openPage(); }}>
    <label>Open a page to edit it<TitleInput bind:value={page} wiki={tab.wiki} placeholder="Title or address" /></label><button disabled={!page.trim()}>Open</button>
  </form>
  </div>
  {#if work.length}
    <h3>Continue</h3>
    <ul class="work">{#each all ? work : work.slice(0, MOST) as w (w.key)}<li><button onclick={w.go}><strong><bdi>{w.name}</bdi></strong><span class="muted">{w.what}</span></button></li>{/each}</ul>
    {#if work.length > MOST && !all}<p><button class="link" onclick={() => (all = true)}>Show all ({work.length})</button></p>{/if}
    <h3>Start something new</h3>
  {/if}
  <ul class="choices">{#each choices() as [k, n, explanation], i}
    <li><button onclick={() => open(k)}><span class="nr">{i < 9 ? i + 1 : ''}</span><span><strong>{n}</strong><span class="muted">{explanation}</span></span></button></li>
  {/each}</ul>
  <p class="muted">Or press the number.</p>
  {#if !shared.accounts.length}<p class="block">No Wikipedia account has been set up yet. You can try everything, but publish nothing. <button class="link" onclick={() => { view.section = 'accounts'; open('settings'); }}>Set up account</button></p>{/if}
</section>

<style>
  /* In the middle, and wider when there is room: then the parts fit in three columns. */
  section { --wide: 860px; }
  @container screen (min-width: 1150px) { section { --wide: 1100px; } }
  section > :global(*) { max-width: var(--wide); margin-inline: auto; }
  .marker { display: flex; gap: 12px; align-items: center; margin-block: 0 12px; }
  .marker span { display: grid; } .marker strong { font-size: 19px; }
  section { overflow-y: auto; flex: 1; padding: 22px 26px; border-top: 1px solid var(--edge); }
  header { display: flex; justify-content: space-between; align-items: center; gap: 16px; }
  header select { width: auto; font-size: 14px; }
  .top { display: flex; flex-wrap: wrap; gap: 0 22px; }
  .wiki { flex: 1 1 360px; display: flex; flex-wrap: wrap; align-items: end; gap: 10px; margin-top: 14px; font-size: 14px; }
  .wiki label { flex: 1 1 200px; }
  h2 { font-size: 24px; }
  ul { list-style: none; margin-block: 16px 10px; padding: 0; border: 1px solid var(--edge); border-radius: 8px; overflow: hidden; }
  li + li { border-top: 1px solid var(--edge); }
  .block { margin-top: 18px; font-size: 14px; }
  li button { width: 100%; display: flex; align-items: center; gap: 16px; text-align: start; border: 0; border-radius: 0; padding: 12px 16px; }
  li button:hover:not(:disabled) { background: var(--choose); }
  li button:focus-visible { outline-offset: -3px; }
  li button > span:nth-child(2) { flex: 1; }
  strong { display: block; }
  h3 { font-size: 16px; margin-top: 20px; }
  h3 + ul { margin-top: 6px; }
  .work button { padding: 8px 16px; }
  .work strong { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .work li button > span:nth-child(2) { flex: none; font-size: 14px; }
  /* Next to each other when there is room, so that everything fits in the window. */
  .choices { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr)); gap: 8px; border: 0; border-radius: 0; overflow: visible; }
  .choices li { border: 1px solid var(--edge); border-radius: 8px; overflow: hidden; }
  .choices li button { height: 100%; padding: 9px 14px; }
  .nr { color: var(--accent); font-weight: 650; font-size: 18px; width: 14px; }
</style>
