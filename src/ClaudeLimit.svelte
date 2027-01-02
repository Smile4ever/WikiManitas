<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { LOCALE } from './i18n.js';
  import { shared } from './shared.svelte.js';
  /** How much of the limit of your Claude subscription is used. `warn` only shows it from 80% on, and never asks Claude Code. */
  let { warn = false } = $props();
  let limits = $state([]);
  let busy = $state(false);
  const seen = $derived(warn ? limits.filter((l) => l.used >= 80) : limits);
  const time = (l) =>
    new Date(l.resets * 1000).toLocaleString(LOCALE, { weekday: 'short', hour: '2-digit', minute: '2-digit' });
  async function load(measure) {
    busy = true;
    // Not knowing it is no reason to disturb you: the AI itself says it when something is wrong.
    try {
      limits = await invoke('claude_limits', { measure });
    } catch {
      limits = [];
    }
    busy = false;
  }
  $effect(() => {
    if (shared.inst?.ai_route === 'claude_code') load(!warn);
    else limits = [];
  });
  // Every answer of the AI brings new numbers.
  onMount(() => {
    const h = setInterval(() => {
      if (!busy && shared.inst?.ai_route === 'claude_code') load(false);
    }, 15000);
    return () => clearInterval(h);
  });
</script>

{#if seen.length}<span class:muted={!warn}>
    Your Claude limit
    {#each seen as l (l.kind)}<span class="one">
        {#if l.kind === 'five_hour'}{#if l.resets}5 hours: {l.used}% used, starts again {time(l)}{:else}5 hours: {l.used}%
            used{/if}{:else if l.resets}Week: {l.used}% used, starts again {time(l)}{:else}Week: {l.used}% used{/if}
      </span>{/each}
  </span>{/if}

<style>
  .one {
    margin-inline-start: 10px;
  }
</style>
