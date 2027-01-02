<script>
  import { untrack } from 'svelte';
  import { installed } from './extensions.svelte.js';
  import { tm } from './i18n.js';
  import { frame, onPages, pageAddress } from './webext.svelte.js';
  // A page of an extension in a tab. It says itself where it goes (`tab.s.path`), so that must not load it again.
  let { tab } = $props();
  const x = $derived(onPages().find((y) => y.id === tab.s.id));
  const show = (e) =>
    untrack(() => {
      const off = frame('options', [x], { view: 'tab', tab: tab.id })(e);
      e.src = pageAddress(x, tab.s.path);
      return off;
    });
</script>

{#if x}{#key `${x.version} ${installed.round}`}<iframe
      title={x.name}
      sandbox="allow-scripts allow-same-origin allow-forms allow-modals"
      allow="clipboard-write"
      {@attach show}
    ></iframe>{/key}
{:else}<p>{tm('This extension is not switched on.')}</p>{/if}

<style>
  iframe {
    flex: 1;
    width: 100%;
    min-height: 0;
    border: 0;
    border-top: 1px solid var(--edge);
  }
  p {
    padding: 12px;
  }
</style>
