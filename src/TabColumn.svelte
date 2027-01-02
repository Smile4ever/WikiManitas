<script module>
  const [NARROW, WIDE] = [180, 420];
  const fits = (w) => Math.round(Math.min(WIDE, Math.max(NARROW, w)));
  // Width of the column. A matter of this window only, so it stays with the window, also while the column is away.
  let width = $state(fits(Number(localStorage.getItem('tabs-width')) || 230));
</script>

<script>
  // The tabs at the side, with an edge you can drag to make the column wider.
  import { onDestroy } from 'svelte';
  import { overlay } from './overlay.svelte.js';
  import TabRow from './TabRow.svelte';
  let { far } = $props();
  function setWidth(w) {
    width = fits(w);
    localStorage.setItem('tabs-width', String(width));
  }
  const rtl = () => document.documentElement.dir === 'rtl';
  function sizeKey(e) {
    const d = { ArrowLeft: -20, ArrowRight: 20 }[e.key];
    if (!d) return;
    e.preventDefault();
    e.stopPropagation();
    setWidth(width + (rtl() ? -d : d));
  }
  function dragging(e) {
    if (!overlay.sizing) return;
    if (e.buttons & 1) setWidth(rtl() ? innerWidth - e.clientX : e.clientX);
    else overlay.sizing = false;
  }
  onDestroy(() => (overlay.sizing = false));
</script>

<svelte:window onpointermove={dragging} onpointerup={() => (overlay.sizing = false)} />

<aside style:width="{width}px"><TabRow vertical {far} /></aside>
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="edge"
  class:sizing={overlay.sizing}
  role="separator"
  aria-orientation="vertical"
  aria-label="Width of the tabs"
  aria-valuenow={width}
  aria-valuemin={NARROW}
  aria-valuemax={WIDE}
  tabindex="0"
  onpointerdown={(e) => {
    if (e.button === 0) {
      e.preventDefault();
      overlay.sizing = true;
    }
  }}
  ondblclick={() => setWidth(230)}
  onkeydown={sizeKey}
></div>

<style>
  aside {
    flex: none;
    max-width: 40vw;
    display: flex;
    flex-direction: column;
    padding: 8px;
    border-inline-end: 1px solid var(--edge);
    background: var(--calm);
    font-size: 14px;
  }
  /* Lies over the line, so that it is easy to grab without taking room. */
  .edge {
    flex: none;
    width: 9px;
    margin-inline: -5px -4px;
    z-index: 2;
    cursor: col-resize;
    touch-action: none;
  }
  .edge:hover,
  .edge.sizing {
    background: linear-gradient(to right, transparent 3px, var(--accent) 3px 6px, transparent 6px);
  }
</style>
