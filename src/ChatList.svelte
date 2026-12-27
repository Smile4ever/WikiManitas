<script>
  // Earlier conversations with the AI, to go on with later. Those with a proposal you did not decide about come first.
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { LOCALE } from './i18n.js';
  import { call, say } from './shared.svelte.js';
  import { hostOf } from './wiki.js';
  import { forget } from './chats.svelte.js';
  import { openChat } from './tabs.svelte.js';
  import Confirm from './Confirm.svelte';
  let { wiki } = $props();
  const MOST = 8;
  let list = $state([]);
  let all = $state(false);
  const load = async () => (list = (await call('chats', { wiki: hostOf(wiki) })) ?? []);
  onMount(load);
  async function remove(x) { await forget(x.key).catch((e) => say(e, true)); load(); }
</script>

{#if list.length}
  <h3>Earlier conversations</h3>
  <p class="muted">They stay on this computer until you delete them.</p>
  <ul>{#each all ? list : list.slice(0, MOST) as x (x.key)}<li>
    <button type="button" class="link" dir="auto" onclick={() => openChat(x, wiki)}>{x.title}</button>
    {#if x.open}<strong>{`AI proposals: ${x.open}`}</strong>{/if}
    <span class="space"></span>
    <span class="muted">{new Date(x.time).toLocaleString(LOCALE, { dateStyle: 'short', timeStyle: 'short' })}</span>
    <Confirm label="Delete" yes="Yes, delete" action={() => remove(x)} />
  </li>{/each}</ul>
  {#if list.length > MOST && !all}<p><button type="button" class="link" onclick={() => (all = true)}>Show all ({list.length})</button></p>{/if}
{/if}

<style>
  h3 { font-size: 15px; margin-top: 24px; }
  p { font-size: 13px; margin-top: 3px; }
  ul { list-style: none; margin: 8px 0 0; padding: 0; border: 1px solid var(--edge); border-radius: 8px; }
  li { display: flex; flex-wrap: wrap; gap: 6px 10px; align-items: center; padding: 5px 8px 5px 14px; font-size: 14px; }
  li + li { border-top: 1px solid var(--edge); }
  li :global(button:not(.link)) { padding: 2px 10px; font-size: 13px; }
  .link { text-align: start; overflow-wrap: anywhere; }
  .space { flex: 1; }
</style>
