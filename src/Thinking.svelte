<script module>
  /** What the AI can look at. */
  export const SEEN = {
    read_page: 'Page',
    page_history: 'History',
    compare_revisions: 'Changes',
    user_info: 'User',
    user_contributions: 'Contributions',
    search_pages: 'Search',
    page_links: 'Links',
    category_members: 'Category',
    wiki_log: 'Log',
    wikidata_item: 'Wikidata',
    read_web_page: 'Web page',
    read_manual: 'Manual',
    archive: 'Archive link',
  };
</script>

<script>
  // The AI is at work: moving dots and a clock, so that you see it is still busy. `now` is what it is looking at, if that is known.
  import { onDestroy } from 'svelte';
  let { since = Date.now(), now = null, stop } = $props();
  let time = $state(Date.now());
  const h = setInterval(() => (time = Date.now()), 1000);
  onDestroy(() => clearInterval(h));
  const seconds = $derived(Math.max(0, Math.round((time - since) / 1000)));
</script>

<p class="thinking">
  <span class="dots" aria-hidden="true"><i></i><i></i><i></i></span>
  <span>
    {#if now}{SEEN[now.kind] ?? now.kind}: <bdi>{now.what}</bdi>{:else}AI is thinking{/if}
  </span>
  <!-- Not read out: it changes every second. -->
  <span class="muted clock" aria-hidden="true">{Math.floor(seconds / 60)}:{String(seconds % 60).padStart(2, '0')}</span>
  <button type="button" onclick={stop}>Stop</button>
</p>

<style>
  .thinking {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    align-items: center;
    font-size: 14px;
    overflow-wrap: anywhere;
  }
  .dots {
    display: inline-flex;
    gap: 4px;
  }
  i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    animation: pulse 1.2s ease-in-out infinite;
  }
  i:nth-child(2) {
    animation-delay: 0.2s;
  }
  i:nth-child(3) {
    animation-delay: 0.4s;
  }
  @keyframes pulse {
    0%,
    70%,
    100% {
      opacity: 0.25;
      transform: none;
    }
    35% {
      opacity: 1;
      transform: translateY(-3px);
    }
  }
  /* Without movement the clock still shows that something happens. */
  @media (prefers-reduced-motion: reduce) {
    i {
      animation: none;
    }
  }
  .clock {
    font-variant-numeric: tabular-nums;
  }
  button {
    padding: 2px 10px;
    font-size: 13px;
  }
</style>
