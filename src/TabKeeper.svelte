<script>
  // Keeps the open tabs for the next start, and tells the other windows what is open here. Shows nothing itself.
  // What another window or your browser wants to open here also arrives here.
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, untrack } from 'svelte';
  import { PHONE } from './phone.js';
  import { previewTarget, wikiOrigin } from './preview.js';
  import { call, say, shared } from './shared.svelte.js';
  import {
    NAMES,
    active,
    choose,
    keysOf,
    onlyHere,
    open,
    openInWindow,
    showKey,
    snapshot,
    tabs,
    tabWiki,
    visited,
  } from './tabs.svelte.js';
  const tab = $derived(active());
  // For Back and Forward.
  $effect(() => {
    if (tabs.ready) {
      const t = active();
      t?.id;
      t?.s.id;
      t?.s.task;
      t?.s.step;
      untrack(visited);
    }
  });
  $effect(() => {
    if (!tabs.ready) return;
    const b = snapshot();
    const h = setTimeout(() => invoke('tabs_save', { tabs: b }).catch((e) => say(e, true)), 300);
    return () => clearTimeout(h);
  });
  // The other windows must know what is open here, right away.
  const keys = $derived(JSON.stringify(tabs.list.flatMap(keysOf)));
  $effect(() => {
    if (tabs.ready) invoke('window_keys', { keys: JSON.parse(keys) }).catch((e) => console.error(e));
  });
  const key = $derived(tab ? keysOf(tab)[0] : '');
  $effect(() => {
    if (tabs.ready && key) untrack(() => onlyHere(tab.id, key));
  });
  async function favouritesElsewhere() {
    tabs.favourites = JSON.parse((await invoke('favourites')) ?? '[]').filter((f) => NAMES[f.kind]);
  }
  /** Pages that the browser sent here, with an address such as wikimanitas://open?url=… */
  async function openAsked() {
    if (!tabs.ready || !shared.inst?.welcomed) return;
    for (const { wiki, title, item, error } of (await call('pages_asked')) ?? []) {
      if (error) {
        say(error, true);
        continue;
      }
      if (item) {
        open('item', { id: item }, item);
        continue;
      }
      const there = tabs.list.find((t) => t.kind === 'page' && t.wiki === wiki && t.name === title);
      if (there) choose(there.id);
      else open('page', { title }, title, wiki);
    }
  }
  $effect(() => {
    if (tabs.ready && shared.inst?.welcomed) untrack(openAsked);
  });
  /** "Open link in new window" in the ordinary menu, which you get with Shift or on selected text. A page of the wiki opens in the app, the rest in the browser. */
  function askedWindow(address) {
    const u = new URL(address),
      wiki = tabWiki();
    // A link within the wiki has the address of the app in a preview without scripts.
    const to =
      u.origin === location.origin
        ? previewTarget(u.pathname + u.search + u.hash, wikiOrigin(wiki))
        : u.hostname.endsWith('.localhost')
          ? null
          : previewTarget(u.href, wikiOrigin(wiki));
    if (to?.title && !PHONE) openInWindow(to.title, wiki);
    else if (to?.url) call('open_web', { url: to.url });
  }
  onMount(() => {
    const u = [
      listen('asked', openAsked),
      listen('new-window', (e) => askedWindow(e.payload)),
      listen('show-tab', (e) => showKey(e.payload)),
      listen('favourites', () => favouritesElsewhere().catch((e) => say(e, true))),
    ];
    return () => u.forEach((x) => x.then((f) => f()));
  });
</script>
