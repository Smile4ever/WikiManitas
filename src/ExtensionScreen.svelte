<script>
  import { untrack } from 'svelte';
  import { linkUnder } from './linkat.js';
  import { shared } from './shared.svelte.js';
  import { echoIn, frameKey, pageUrl, SCREEN, screenScripts, scripted, SHELL } from './webext.svelte.js';
  // Extensions on the screens of the app itself, if you allow that in Settings. Their scripts run in a frame that is not in view and cannot reach the app.
  // It only hears about clicks and keys, and never gets what is on the screen or in a field. So it can close a tab or scroll, but not press a button.
  let { tab } = $props();
  const url = $derived(pageUrl(SCREEN, tab.wiki));
  const scripts = $derived(tab.kind === 'extension' ? [] : screenScripts(url));
  // Each tab has a frame of its own, because an extension asks in which tab it is.
  const key = $derived(scripts.length ? `${tab.id} ${frameKey(scripts, url)}` : '');
  let frame = $state();
  let last = null;
  const FIELD = 'input, textarea, select, [contenteditable]',
    CONTROL = `${FIELD}, button, label, summary, video, audio, [role=button], [role=separator]`;
  const scrolls = (el) =>
    (el.scrollHeight > el.clientHeight + 1 || el.scrollWidth > el.clientWidth + 1) &&
    !el.matches(FIELD) &&
    /auto|scroll/.test(getComputedStyle(el).overflow);
  /** What scrolls on this screen: where you clicked last, or else the largest part. */
  function scroller() {
    for (let el = last?.isConnected ? last : null; el && !el.matches('.screen'); el = el.parentElement)
      if (scrolls(el)) return el;
    const size = (el) => el.clientWidth * el.clientHeight;
    return [...document.querySelectorAll('.screen *')]
      .filter(scrolls)
      .reduce((a, b) => (a && size(a) >= size(b) ? a : b), null);
  }
  function scroll({ by, left, top, smooth }) {
    const to = { behavior: smooth ? 'smooth' : 'auto' };
    if (Number.isFinite(left)) to.left = left;
    if (Number.isFinite(top)) to.top = top;
    scroller()?.[by ? 'scrollBy' : 'scrollTo'](to);
  }
  /** After the app itself: what it uses is not for an extension. */
  function pass(e, more) {
    const to = frame,
      { type, ctrlKey, altKey, shiftKey, metaKey } = e;
    setTimeout(() => {
      if (!e.defaultPrevented) echoIn(to, { type, ctrlKey, altKey, shiftKey, metaKey, ...more });
    });
  }
  function mouse(e) {
    const at = e.target.closest?.('.screen') ? e.target : null;
    if (e.type === 'mousedown' && at) last = at;
    if (!frame || !at) return;
    const link = linkUnder(e),
      image = at.closest('img')?.src;
    // A button of the app is not a part of a page, unless it leads to one.
    if (at.closest(link ? FIELD : CONTROL)) return;
    pass(e, {
      button: e.button,
      buttons: e.buttons,
      detail: e.detail,
      clientX: e.clientX,
      clientY: e.clientY,
      link: link ? (link.url ?? pageUrl(link.title, link.wiki ?? tab.wiki)) : '',
      image: /^https:/.test(image ?? '') ? image : '',
    });
  }
  // The keys that went down here. Another key that comes up was for a field or for the app.
  const down = new Set();
  function press(e) {
    const { key: k, code, keyCode, repeat } = e,
      up = e.type === 'keyup';
    if (up && !down.delete(code)) return;
    if (
      !frame ||
      e.isComposing ||
      (e.target !== document.body && (!e.target.closest?.('.screen') || e.target.closest(CONTROL)))
    )
      return;
    if (k.length === 1 && !e.ctrlKey && !e.metaKey && !(shared.inst?.letters ?? true)) return;
    if (up) {
      pass(e, { key: k, code, keyCode });
      return;
    }
    const el = scroller();
    setTimeout(() => {
      if (!e.defaultPrevented) down.add(code);
    });
    pass(e, { key: k, code, keyCode, repeat, room: el ? [el.scrollWidth, el.scrollHeight] : [0, 0] });
  }
  const attached = (element) =>
    scripted(
      untrack(() => scripts),
      untrack(() => url),
      untrack(() => tab.wiki),
      () => ({ html: '', title: SCREEN, screen: true }),
      { scroll },
    )(element);
</script>

<svelte:window
  onmousedown={mouse}
  onmouseup={mouse}
  onclick={mouse}
  onauxclick={mouse}
  ondblclick={mouse}
  onkeydown={press}
  onkeyup={press}
  onblur={() => down.clear()}
/>
{#key key}{#if key}<iframe
      hidden
      bind:this={frame}
      title="WikiManitas"
      sandbox="allow-scripts allow-same-origin"
      src={SHELL}
      {@attach attached}
    ></iframe>{/if}{/key}
