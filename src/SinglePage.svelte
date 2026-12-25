<script>
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, untrack } from 'svelte';
  import { saving, say, call, inField, letter, isApproveKey } from './shared.svelte.js';
  import { alreadyOpen, closetab, open, refreshed, tabs } from './tabs.svelte.js';
  import { allRight } from './assess.js';
  import { languageOf } from './wiki.js';
  import Points from './Points.svelte';
  import PageDetail from './PageDetail.svelte';
  import TitleInput from './TitleInput.svelte';
  let { tab: given } = $props();
  // After a switch the property is the visible tab; an answer that comes late belongs to this one.
  const tab = untrack(() => given);
  let p = $state.raw(null);
  let title = $state('');
  let loading = $state(false);
  let detail = $state();
  let helpBusy = $state(false);
  const open_ = $derived(p && ['ready', 'trial'].includes(p.status));
  async function run(point, what) { helpBusy = true; await detail?.point(point, what); helpBusy = false; }
  /** The list in Assess articles this page came from. */
  const assessed = $derived(p ? tabs.list.find((t) => t.kind === 'assessment' && t.wiki === tab.wiki && t.s.rows?.some((r) => r.title === p.title)) : undefined);
  /** Nothing to change after all: back to the list, at the next article. What you typed stays as a draft. */
  function fine() { allRight(assessed.s, p.title); open('assessment', {}, undefined, tab.wiki); closetab(tab.id); }
  // Another screen can ask to open a tool right away.
  $effect(() => { if (detail && open_ && tab.s.help) { const h = tab.s.help; delete tab.s.help; if (h === 'ai') run(tab.s.points[0], h); else detail.point({}, h); } });
  // Another screen can ask to take one edit out of the text.
  $effect(() => { if (detail && open_ && tab.s.undo) { const r = tab.s.undo; delete tab.s.undo; detail.undoEdit(r); } });
  let unfinished = $state([]);
  // The pages you published last, without those that are unfinished.
  let latest = $state([]);
  const recent = $derived([...new Set(latest.filter((r) => r.wiki === tab.wiki && !/^Q\d+$/.test(r.title)).map((r) => r.title))].filter((t) => !unfinished.includes(t)).slice(0, 8));
  async function load() {
    // Opened from a link: only the title is known.
    if (!tab.s.id && tab.s.title) { title = tab.s.title; delete tab.s.title; await begin(title); if (tab.s.id || !missing) return; }
    if (!tab.s.id) { unfinished = (await call('overview', { wiki: tab.wiki }))?.single ?? []; latest = await invoke('log', { find: '', kind: '' }).catch(() => []); return; }
    try {
      let r = await invoke('page', { id: tab.s.id });
      // After a refresh, take the newest version from the wiki. The core keeps unfinished work.
      if (refreshed(tab.id) && r.status === 'ready') {
        await invoke('single_open', { wiki: tab.wiki, title: r.title, fresh: false, create: false }).catch((e) => { if (!String(e).startsWith('This page does not exist: ')) say(e, true); });
        r = await invoke('page', { id: tab.s.id });
      }
      p = r; tab.name = p.title;
    }
    catch { tab.s = {}; await load(); }
  }
  let missing = $state('');
  /** True if the page is open. */
  async function begin(t, fresh = false, create = false) {
    loading = true; missing = '';
    let id;
    try { id = await invoke('single_open', { wiki: tab.wiki, title: t, fresh, create }); say(''); }
    catch (e) { if (String(e).startsWith('This page does not exist: ')) { if (p) say(e, true); else { missing = String(e).slice(26); say(''); } } else say(e, true); }
    loading = false;
    if (!id) return false;
    if (tab.s.id !== id && alreadyOpen(id, tab.id)) return true;
    tab.s = tab.s.id === id ? { ...tab.s, id } : { id };
    await load();
    return true;
  }
  async function approve(p, text, summary, minor, computed) {
    await saving('page_approve', p, { text, summary, minor, computed });
    await load();
  }
  async function reverting(p) {
    const r = await call('page_revert', { id: p.id });
    if (r) say(r);
    await load();
  }
  function onkey(e) {
    if (isApproveKey(e)) detail?.onkey('g');
    else if (!inField(e) && letter(e, 'gbvdh')) detail?.onkey(e.key.toLowerCase());
    else return;
    e.preventDefault();
  }
  onMount(() => {
    load();
    // Opened while it was still being saved.
    const u = listen('refreshed', () => { if (p?.status === 'saving') load(); });
    return () => u.then((f) => f());
  });
</script>

<svelte:window onkeydown={onkey} />

{#if p}
  <div class="room"><main class:along={tab.s.points?.length}>{#key p}<PageDetail bind:this={detail} {p} single differs={(x) => { if (!!tab.s.changed !== x) tab.s.changed = x; }} {approve} {reverting} againOpen={() => begin(p.title, true, !p.old)} />{/key}
    {#if tab.s.points?.length}<aside aria-label="Points to improve"><h2>Points to improve</h2><p class="muted">Still open: {tab.s.points.filter((x) => !x.ready).length}</p>{#if open_ && assessed}<p><button disabled={helpBusy} onclick={fine}>All right</button></p>{/if}<Points language={languageOf(tab.wiki)} bind:points={tab.s.points} busy={helpBusy} run={open_ ? run : undefined} /></aside>{/if}</main></div>
{:else if !tab.s.id}
  <section>
    <h2>Edit a single page</h2>
    <form onsubmit={(e) => { e.preventDefault(); begin(title); }}>
      <!-- svelte-ignore a11y_autofocus -->
      <label>Title or address<TitleInput bind:value={title} wiki={tab.wiki} required autofocus /></label>
      <p><button class="main" disabled={loading || !title.trim()}>{loading ? 'Busy' : 'Open page'}</button></p>
    </form>
    {#if missing}<p class="block">{missing} does not exist yet. {#if missing.includes(':')}<button onclick={() => begin(missing, false, true)}>Create new page</button>{:else}<button onclick={() => open('article', { title: missing })}>Start new article</button>{/if}</p>{/if}
    {#if unfinished.length}
      <h3>Unfinished</h3>
      <ul>{#each unfinished as t}<li><button class="link" data-page={t} onclick={() => begin(t)}>{t}</button></li>{/each}</ul>
    {/if}
    {#if recent.length}
      <h3>Recently published</h3>
      <ul>{#each recent as t}<li><button class="link" data-page={t} disabled={loading} onclick={() => begin(t)}>{t}</button></li>{/each}</ul>
    {/if}
  </section>
{/if}

<style>
  /* The tabs can stand beside this screen, so its own width counts, not that of the window. */
  .room { flex: 1; min-height: 0; display: grid; container-type: inline-size; border-top: 1px solid var(--edge); }
  main { min-height: 0; display: grid; }
  .along { grid-template-columns: minmax(0, 1fr) 330px; }
  aside { overflow-y: auto; padding: 14px; border-inline-start: 1px solid var(--edge); }
  aside h2 { font-size: 16px; margin: 0; }
  aside p { margin: 0; font-size: 13px; }
  @container (max-width: 860px) { .along { grid-template-columns: 1fr; grid-template-rows: minmax(0, 1fr) 220px; } aside { border-inline-start: 0; border-top: 1px solid var(--edge); } }
  /* A low window as well: scroll to the points, so that the text field keeps its room. */
  @media (max-height: 640px) { @container (max-width: 860px) { .along { grid-template-rows: 88% auto; overflow-y: auto; } aside { overflow: visible; } } }
  section { overflow-y: auto; flex: 1; padding: 26px; border-top: 1px solid var(--edge); }
  .block { max-width: 620px; font-size: 14px; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  form { max-width: 520px; }
  h2 { font-size: 21px; margin-bottom: 12px; }
  h3 { font-size: 16px; margin-top: 24px; }
  p { margin-top: 12px; }
  ul { margin: 6px 0; padding-inline-start: 20px; }
</style>
