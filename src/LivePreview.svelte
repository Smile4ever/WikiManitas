<script>
  import { untrack } from 'svelte';
  import { followLinks } from './preview.js';
  // A preview that changes while you type. The page in it stays, so that it does not flash and keeps its place.
  let { html, title } = $props();
  let frame = $state();
  let first = $state('');
  let loaded = false;
  $effect(() => {
    const h = html;
    if (h) untrack(() => {
      const doc = frame?.contentDocument;
      if (!loaded || !doc?.body) { first = h; return; }
      const next = new DOMParser().parseFromString(h, 'text/html');
      if (doc.head.innerHTML !== next.head.innerHTML) doc.head.innerHTML = next.head.innerHTML;
      const top = doc.scrollingElement?.scrollTop;
      doc.body.innerHTML = next.body.innerHTML;
      if (top) doc.scrollingElement.scrollTop = top;
    });
  });
</script>

{#if first}<iframe title="Preview of {title}" sandbox="allow-same-origin" bind:this={frame} {@attach followLinks} onload={() => (loaded = true)} srcdoc={first}></iframe>
{:else}<p class="muted">Loading preview</p>{/if}

<style>
  iframe, p { flex: 1 1 0; min-width: 0; margin-top: 12px; }
  iframe { border: 1px solid var(--edge); border-radius: 7px; background: #fff; }
</style>
