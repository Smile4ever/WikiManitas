<script>
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick } from 'svelte';
  import { shared, say, loadInst } from './shared.svelte.js';
  import Workbench from './Workbench.svelte';
  import Sentences from './Sentences.svelte';
  import Settings from './Settings.svelte';
  import Shortcuts from './Shortcuts.svelte';
  import Start from './Start.svelte';
  import Vandalism from './Vandalism.svelte';
  import Links from './Links.svelte';
  import Article from './Article.svelte';
  import Assessment from './Assessment.svelte';
  import Wikidata from './Wikidata.svelte';
  import Translation from './Translation.svelte';
  import Log from './Log.svelte';
  import SinglePage from './SinglePage.svelte';
  import { digit } from './shared.svelte.js';
  import { tabs, active, choose, open, closetab, shift, reopen, loadTabs, snapshot, short } from './tabs.svelte.js';

  const tab = $derived(active());
  $effect(() => {
    if (!tabs.ready) return;
    const b = snapshot();
    const h = setTimeout(() => invoke('tabs_save', { tabs: b }).catch((e) => say(e, true)), 300);
    return () => clearTimeout(h);
  });
  let stopswitch = $state(null);
  const look = async () => (stopswitch = await invoke('stopswitch'));
  // Every failed save can be the stop switch.
  $effect(() => { shared.text; look(); });
  async function clear() { try { await invoke('stopswitch_reset'); say('Saving works again.'); } catch (e) { say(e, true); } await look(); }
  let help = $state(false);
  function onkey(e) {
    const n = digit(e);
    const typing = /INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
    const ctrl = (e.ctrlKey || e.metaKey) && !e.altKey;
    const k = e.key.toLowerCase();
    if (ctrl && n) { if (tabs.list[n - 1]) choose(tabs.list[n - 1].id); }
    else if (ctrl && k === 't') e.shiftKey ? reopen() : open('start');
    // Reloading the window makes no sense here.
    else if (k === 'f5' || (ctrl && k === 'r')) { /* only prevent */ }
    else if (ctrl && k === 'w') { if (!e.repeat) closetab(tabs.active); }
    else if (e.ctrlKey && k === 'tab') shift(e.shiftKey ? -1 : 1);
    else if (e.key === 'F1' || (e.key === '?' && !typing)) help = !help;
    else if (e.key === 'Escape' && typing) e.target.blur();
    else if (e.key === 'Escape' && help) help = false;
    else return;
    e.preventDefault();
  }
  // With many tabs, keep the active one in view.
  $effect(() => { tabs.active; tabs.list.length; tick().then(() => document.querySelector('.tab[data-active=true]')?.scrollIntoView({ inline: 'nearest', block: 'nearest' })); });
  onMount(() => {
    loadInst().catch((e) => say(e, true));
    loadTabs();
    const u = [
      listen('progress', (e) => (shared.progress = { ...e.payload, text: tm(e.payload.text) })),
      // Also arrives when the tab with vandalism is not active.
      listen('quarry', (e) => { if (shared.quarry) shared.quarry = { ...shared.quarry, ...e.payload }; }),
      listen('verdict', (e) => { const v = tabs.list.find((t) => t.kind === 'vandalism' && t.wiki === e.payload.wiki); if (v?.s.verdicts) v.s.verdicts[e.payload.rev] = e.payload; }),
    ];
    return () => u.forEach((x) => x.then((f) => f()));
  });
</script>

<svelte:window onkeydown={onkey} />

<header>
  <h1 class="hidden">WikiManitas</h1>
  <nav aria-label="Tabs">
    {#each tabs.list as t (t.id)}
      <span class="tab" data-active={t.id === tabs.active}>
        <button class="name" dir="auto" aria-current={t.id === tabs.active ? 'page' : undefined} title={t.wiki ? `${t.name} (${t.wiki})` : t.name} onclick={() => choose(t.id)} onauxclick={(e) => { if (e.button === 1) closetab(t.id); }}>{t.name}</button>{#if t.wiki}<span class="wiki" aria-hidden="true">{short(t.wiki)}</span>{/if}
        <button class="close" aria-label="Close {t.name}" onclick={() => closetab(t.id)}>×</button>
      </span>
    {/each}
  </nav>
  <button class="plus" aria-label="New tab" title="New tab (Ctrl+T)" onclick={() => open('start')}>+</button>
  <span class="space"></span>
  <button class="helpbutton" aria-expanded={help} onclick={() => (help = !help)}>Shortcuts</button>
  <button onclick={() => open('settings')}>Settings</button>
  {#if shared.inst}<span class="mode" data-live={!shared.inst.testmode} title={shared.inst.testmode ? 'Nothing is published' : 'Approving publishes to Wikipedia'}>{shared.inst.testmode ? 'Test mode' : 'Publishing on'}{tab?.wiki ? `: ${tab.wiki}` : ''}</span>{/if}
</header>

<div class="status" role="status">
  {#if shared.busy}
    {#if shared.progress?.total}<progress max={shared.progress.total} value={shared.progress.ready}></progress>{/if}
    <span class="clip">{shared.progress?.text ?? 'Busy'}{!shared.progress?.total ? '' : shared.progress.text.endsWith('%') ? '' : ` (${shared.progress.ready} of ${shared.progress.total})`}</span>
    <button class="minor" onclick={() => invoke('stop')}>Stop</button>
  {:else if shared.text}<span class={shared.error ? 'error' : ''}>{shared.text}</span>{/if}
  {#if shared.saving}<span class="muted">{shared.saving} still to save</span>{/if}
</div>

{#if help}<Shortcuts letters={shared.inst?.letters ?? true} />{/if}
{#if stopswitch}
  <div class="stopswitch" role="alert">
    <span>{tm(stopswitch.text)} Nothing will be saved until you have read the message.</span>
    <button onclick={() => invoke('open_address', { what: 'talk' }).catch((e) => say(e, true))}>Open talk page</button>
    <button onclick={clear}>Read, continue</button>
  </div>
{/if}

{#key tabs.active}
  {#if !tab || !shared.inst}<p></p>
  {:else if tab.kind === 'start'}<Start {tab} />
  {:else if tab.kind === 'workbench'}<Workbench {tab} />
  {:else if tab.kind === 'vandalism'}<Vandalism {tab} />
  {:else if tab.kind === 'links'}<Links {tab} />
  {:else if tab.kind === 'page'}<SinglePage {tab} />
  {:else if tab.kind === 'article'}<Article {tab} />
  {:else if tab.kind === 'assessment'}<Assessment {tab} />
  {:else if tab.kind === 'wikidata'}<Wikidata {tab} />
  {:else if tab.kind === 'translation'}<Translation {tab} />
  {:else if tab.kind === 'sentences'}<Sentences {tab} />
  {:else if tab.kind === 'log'}<Log />
  {:else}<Settings inst={shared.inst} {say} stored={loadInst} />{/if}
{/key}

<style>
  header { display: flex; gap: 8px; align-items: center; padding: 7px 12px; border-bottom: 1px solid var(--edge); font-size: 14px; }
  header > button, .mode { flex: none; }
  @media (max-width: 900px) { header .helpbutton { display: none; } }
  nav { display: flex; flex: 0 1 auto; gap: 4px; min-width: 0; overflow-x: auto; scrollbar-width: thin; }
  .tab { display: flex; flex: 0 1 auto; min-width: 84px; max-width: 200px; border: 1px solid var(--edge); border-radius: 6px; }
  .tab[data-active='true'] { background: var(--choose); border-color: var(--accent); font-weight: 600; }
  .tab button, header > .plus { border: 0; background: none; }
  .name { unicode-bidi: plaintext; flex: 1; min-width: 0; text-align: start; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-inline-end: 2px; }
  .wiki { align-self: center; font-size: 12px; font-weight: 650; margin-inline-start: 3px; padding: 0 5px; border-radius: 4px; background: var(--accent); color: var(--on-accent); }
  .close { padding: 0 9px; }
  .space { flex: 1; }
  .plus { font-size: 19px; line-height: 1; flex: none; }
  .mode { font-size: 13px; padding: 2px 9px; border-radius: 5px; border: 1px solid var(--edge); }
  .mode[data-live='true'] { background: var(--warning); }
  .stopswitch { display: flex; flex-wrap: wrap; gap: 8px 12px; align-items: center; padding: 9px 16px; background: var(--dropped); }
  .status { min-height: 34px; padding: 4px 16px; display: flex; gap: 10px; align-items: center; font-size: 14px; }
  .clip { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .minor { padding: 1px 9px; font-size: 13px; }
  progress { width: 160px; accent-color: var(--accent); }
</style>
