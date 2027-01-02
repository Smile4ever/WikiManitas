<script>
  import { untrack } from 'svelte';
  import { WIKI_ACCOUNT } from './extensions.svelte.js';
  import { shared } from './shared.svelte.js';
  import { diffPage, diffUrl, frameKey, pressIn, scripted, scriptsFor, SHELL } from './webext.svelte.js';
  // User scripts on a change of the watchlist. They run on a page that is not in view, with the buttons they know from the wiki.
  // `can` says which of those there are now; `act` does what one stands for.
  let { wiki, title, rev, base, can, act, busy } = $props();
  const url = $derived(diffUrl(title, rev, base, wiki));
  const scripts = $derived(scriptsFor(url, 'changes').filter((s) => s.x.page.userscript && s.x.id !== WIKI_ACCOUNT));
  const key = $derived(frameKey(scripts, url));
  let frame = $state();
  // Patrolling and thanking are public. So it only counts shortly after you pressed a key, and once for each key. A busy computer can need a few seconds.
  const SHORTLY = 10000;
  let pressed = -Infinity;
  const done = new Set();
  /** Gives the scripts a key that this screen does not use itself. */
  export function press(e) {
    // Holding a key down would go through the whole list.
    if (!frame || e.repeat || e.defaultPrevented || (e.key.length === 1 && !(shared.inst?.letters ?? true))) return;
    pressed = performance.now();
    done.clear();
    pressIn(frame, e);
  }
  function asked(what) {
    if (performance.now() - pressed > SHORTLY || done.has(what)) return;
    done.add(what);
    act(what);
  }
  const attached = (element) =>
    scripted(
      untrack(() => scripts),
      untrack(() => url),
      wiki,
      () => ({ html: diffPage(title, url, can), title, keep: true }),
      { act: asked, quiet: () => busy },
    )(element);
</script>

{#key key}{#if key}<iframe
      hidden
      bind:this={frame}
      {title}
      sandbox="allow-scripts allow-same-origin allow-forms allow-modals"
      src={SHELL}
      {@attach attached}
    ></iframe>{/if}{/key}
