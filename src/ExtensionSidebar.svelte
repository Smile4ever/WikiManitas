<script>
  import { untrack } from 'svelte';
  import { installed } from './extensions.svelte.js';
  import { frame, openPanel, pageAddress } from './webext.svelte.js';
  // The panel of an extension beside the page. It stays while you go to another tab.
  const panel = $derived(openPanel());
  const [NARROW, WIDE] = [160, 600];
  const fits = (w) => Math.round(Math.min(WIDE, Math.max(NARROW, w)));
  let width = $state(fits(Number(localStorage.getItem('sidebar-width')) || 260));
  let sizing = $state(false);
  let box = $state();
  const rtl = () => document.documentElement.dir === 'rtl';
  function setWidth(w) {
    width = fits(w);
    localStorage.setItem('sidebar-width', String(width));
  }
  function drag(e) {
    if (!sizing) return;
    const r = box.getBoundingClientRect();
    setWidth(rtl() ? r.right - e.clientX : e.clientX - r.left);
  }
  function key(e) {
    const d = { ArrowLeft: -20, ArrowRight: 20 }[e.key];
    if (!d) return;
    e.preventDefault();
    e.stopPropagation();
    setWidth(width + (rtl() ? -d : d));
  }
  const show = (e) =>
    untrack(() => {
      const off = frame('options', [panel.x], { view: 'sidebar' })(e);
      e.src = pageAddress(panel.x, panel.popup);
      return off;
    });
</script>

{#if panel}
  <aside bind:this={box} style:width="{width}px" aria-label={panel.title}>
    {#key `${panel.x.id} ${panel.popup} ${panel.x.version} ${installed.round}`}<iframe
        title={panel.title}
        class:sizing
        sandbox="allow-scripts allow-same-origin allow-forms allow-modals"
        allow="clipboard-write"
        {@attach show}
      ></iframe>{/key}
  </aside>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class="edge"
    class:sizing
    role="separator"
    aria-orientation="vertical"
    aria-label="Width of the panel"
    aria-valuenow={width}
    aria-valuemin={NARROW}
    aria-valuemax={WIDE}
    tabindex="0"
    onpointerdown={(e) => {
      if (e.button === 0) {
        e.preventDefault();
        e.currentTarget.setPointerCapture(e.pointerId);
        sizing = true;
      }
    }}
    onpointermove={drag}
    onpointerup={() => (sizing = false)}
    onpointercancel={() => (sizing = false)}
    ondblclick={() => setWidth(260)}
    onkeydown={key}
  ></div>
{/if}

<style>
  aside {
    display: flex;
    flex: none;
    min-height: 0;
  }
  iframe {
    flex: 1;
    width: 100%;
    border: 0;
  }
  /* Otherwise the frame gets the mouse. */
  iframe.sizing {
    pointer-events: none;
  }
  .edge {
    flex: none;
    width: 5px;
    border-inline-end: 1px solid var(--edge);
    cursor: col-resize;
    touch-action: none;
  }
  .edge:hover,
  .edge:focus-visible,
  .edge.sizing {
    background: var(--choose);
  }
</style>
