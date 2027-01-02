<script>
  import { untrack } from 'svelte';
  import { followLinks } from './preview.js';
  import Preview from './Preview.svelte';
  import { pageUrl, scriptsFor } from './webext.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  // A preview that changes while you type. The page in it stays, so that it does not flash and keeps its place.
  let { html, title } = $props();
  // Extensions need a frame of another kind, which does the same by itself.
  const extended = $derived(scriptsFor(pageUrl(title, tabWiki())).length > 0);
  let frame = $state();
  let first = $state('');
  let loaded = false;
  $effect(() => {
    const h = html;
    if (h)
      untrack(() => {
        const doc = frame?.contentDocument;
        if (!loaded || !doc?.body) {
          first = h;
          return;
        }
        const next = new DOMParser().parseFromString(h, 'text/html');
        if (doc.head.innerHTML !== next.head.innerHTML) doc.head.innerHTML = next.head.innerHTML;
        const top = doc.scrollingElement?.scrollTop;
        // Without this the layout of the wiki does not apply after a preview that had to do without it.
        doc.body.className = next.body.className;
        doc.body.innerHTML = next.body.innerHTML;
        if (top) doc.scrollingElement.scrollTop = top;
      });
  });
</script>

{#if extended && html}<Preview {html} {title} look="live" live />
{:else if first}<iframe
    title="Preview of {title}"
    sandbox="allow-same-origin"
    bind:this={frame}
    {@attach followLinks}
    onload={() => (loaded = true)}
    srcdoc={first}
  ></iframe>
{:else}<p class="muted">Loading preview</p>{/if}

<style>
  iframe,
  :global(iframe.live),
  p {
    flex: 1 1 0;
    min-width: 0;
    margin-top: 12px;
  }
  iframe,
  :global(iframe.live) {
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: #fff;
  }
</style>
