<script>
  import { untrack } from 'svelte';
  import { followLinks } from './preview.js';
  import { frameKey, pageUrl, scripted, scriptsFor, SHELL } from './webext.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  // A page as readers see it. Without extensions for pages it is a frame without scripts; with them, one that is closed off from the app.
  // The sandbox also counts for a page of an extension inside it. Its address is not the one of the app, so it cannot reach into it.
  // `wiki` is the one of the tab, unless the screen shows a page of another one.
  // `look` is a class for the screen it is on; `live` keeps the place in the text when the page changes.
  let { html, title, look = '', live = false, wiki: given = undefined } = $props();
  const wiki = untrack(() => given ?? tabWiki());
  const url = $derived(pageUrl(title, wiki));
  const scripts = $derived(scriptsFor(url));
  // When another extension is switched on, the frame starts again.
  const key = $derived(frameKey(scripts, url));
  const withScripts = (element) =>
    scripted(
      untrack(() => scripts),
      untrack(() => url),
      wiki,
      () => ({ html, title, keep: live }),
    )(element);
</script>

{#key key}
  {#if key}<iframe
      class={look}
      title="Preview of {title}"
      sandbox="allow-scripts allow-same-origin allow-forms allow-modals"
      allow="clipboard-write"
      src={SHELL}
      {@attach withScripts}
    ></iframe>
  {:else}<iframe
      class={look}
      title="Preview of {title}"
      sandbox="allow-same-origin"
      data-wiki={wiki}
      {@attach followLinks}
      srcdoc={html}
    ></iframe>{/if}
{/key}
