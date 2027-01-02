<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { say } from './shared.svelte.js';
  /** What the app learned about the customs of a wiki. */
  let { wiki } = $props();
  let h = $state(null);
  let busy = $state(false);
  async function load(again) {
    busy = true;
    try {
      h = await invoke('habits', { wiki, again });
    } catch (e) {
      if (again) say(e, true);
    }
    busy = false;
  }
  onMount(() => load(false));
</script>

{#if h?.built_in}<span class="muted">The app knows the customs of this wiki.</span>
{:else}<span class="muted">
    {#if h?.learned}Customs learned from {h.articles} articles.{#if h.footnotes}<br />Footnotes: {h.footnotes}{/if}{#if h.date}<br
        />Dates: {h.date}{/if}{:else if busy}The app is looking at the customs of this wiki…{:else}The app does not know
      the customs of this wiki yet.{/if}
  </span>
  <button
    type="button"
    class="link"
    disabled={busy}
    aria-label="Learn the customs of {wiki} again"
    onclick={() => load(true)}
  >
    Learn again
  </button>{/if}
