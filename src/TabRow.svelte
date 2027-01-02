<script>
  // The open tabs, with the button for a new one: in the header, or in the column at the side (`vertical`).
  import { onDestroy } from 'svelte';
  import { overlay, toggle } from './overlay.svelte.js';
  import { shared, withKey } from './shared.svelte.js';
  import { choose, closetab, move, open, short, tabs } from './tabs.svelte.js';
  import { tabMenu } from './webext.svelte.js';
  // `far` says how far the running task is.
  let { vertical = false, far } = $props();
  // When a task started by itself, the tab with the tasks and that of the task itself begin with how far it is. Only what you see changes: the name itself is kept, and is in the title of the window.
  const label = (t) =>
    t.kind === 'workbench' && shared.scheduled && far && (!t.s.task || t.s.task === shared.scheduled.task)
      ? `${far} – ${t.name}`
      : t.name;
  const rtl = () => document.documentElement.dir === 'rtl';
  // Dragging a tab to another place. Not with the drag events of the browser: on Windows, Tauri keeps those for files.
  function grab(e, id) {
    if (e.button === 0 && e.pointerType !== 'touch' && !e.target.closest('.close'))
      overlay.drag = { id, x: e.clientX, y: e.clientY, on: false };
  }
  function dragging(e) {
    if (!overlay.drag) return;
    if (!(e.buttons & 1)) {
      overlay.drag = null;
      return;
    }
    if (!overlay.drag.on) {
      if (Math.hypot(e.clientX - overlay.drag.x, e.clientY - overlay.drag.y) < 7) return;
      overlay.drag = { ...overlay.drag, on: true };
    }
    /** @type {HTMLElement} */
    const over = document.elementFromPoint(e.clientX, e.clientY)?.closest('.tab');
    if (!over || Number(over.dataset.id) === overlay.drag.id) return;
    const from = tabs.list.findIndex((t) => t.id === overlay.drag.id),
      to = tabs.list.findIndex((t) => t.id === Number(over.dataset.id));
    // Only past the middle: otherwise tabs of different widths keep changing places.
    const r = over.getBoundingClientRect();
    const past = vertical
      ? e.clientY > r.top + r.height / 2
      : e.clientX > r.left + r.width / 2 !== (document.documentElement.dir === 'rtl');
    if (past === to > from) move(overlay.drag.id, to);
  }
  function drop() {
    if (overlay.drag?.on)
      addEventListener(
        'click',
        (e) => {
          e.stopPropagation();
          e.preventDefault();
        },
        { capture: true, once: true, signal: AbortSignal.timeout(50) },
      );
    overlay.drag = null;
  }
  // The tabs can move to the other place meanwhile.
  onDestroy(() => (overlay.drag = null));
  /** The wheel also moves the row of tabs. */
  function sideways(e) {
    if (!vertical && !e.deltaX) e.currentTarget.scrollLeft += rtl() ? -e.deltaY : e.deltaY;
  }
  function openMenu(e, t) {
    e.preventDefault();
    // The menu key gives no place of the mouse.
    const r = e.currentTarget.getBoundingClientRect();
    overlay.menu = tabMenu(t, e.clientX || e.clientY ? { x: e.clientX, y: e.clientY } : { x: r.left, y: r.bottom });
  }
</script>

<svelte:window onpointermove={dragging} onpointerup={drop} onblur={() => (overlay.drag = null)} />

<nav aria-label="Tabs" onwheel={sideways}>
  {#each tabs.list as t (t.id)}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <span
      class="tab"
      data-id={t.id}
      data-active={t.id === tabs.active}
      class:home={t.kind === 'start'}
      class:dragged={overlay.drag?.on && overlay.drag.id === t.id}
      onpointerdown={(e) => {
        if (t.kind !== 'start') grab(e, t.id);
      }}
      oncontextmenu={(e) => openMenu(e, t)}
    >
      <button
        class="name"
        dir="auto"
        aria-current={t.id === tabs.active ? 'page' : undefined}
        title={t.wiki ? `${t.s?.question ?? t.name} (${t.wiki})` : (t.s?.question ?? label(t))}
        onclick={() => choose(t.id)}
        onauxclick={(e) => {
          if (e.button === 1) closetab(t.id);
        }}
      >
        <span>{label(t)}</span>
      </button>{#if t.s?.changed}<span
          class="changed"
          role="img"
          aria-label="Not published yet"
          title="Not published yet"
        >
          ●
        </span>{/if}{#if t.wiki}<span class="wiki" aria-hidden="true">{short(t.wiki)}</span>{/if}
      {#if t.kind !== 'start'}<button class="close" aria-label="Close {t.name}" onclick={() => closetab(t.id)}>
          ×
        </button>{/if}
    </span>
  {/each}
</nav>
<button class="plus" aria-label="New tab" title={withKey('New tab', 'newtab')} onclick={() => open('start')}>
  +
</button>
{#if !vertical && tabs.list.length > 4}<button
    class="plus all"
    aria-expanded={overlay.panel === 'tabs'}
    aria-label="All tabs: {tabs.list.length}"
    title={withKey(`All tabs: ${tabs.list.length}`, 'search')}
    onclick={() => toggle('tabs')}
  >
    {tabs.list.length}
  </button>{/if}

<style>
  /* `header` is in TopBar.svelte and `aside` in TabColumn.svelte. */
  :global(header) > nav {
    min-width: 120px;
  }
  /* A phone: the tabs on a row of their own. */
  @media (max-width: 600px) {
    :global(header) > nav {
      order: 2;
      flex: 0 1 auto;
      min-width: 0;
      max-width: calc(100% - 100px);
    }
    :global(header) > .plus {
      order: 3;
    }
    :global(header) > nav .tab {
      flex: none;
    }
    :global(header) > button {
      padding-inline: 9px;
    }
  }
  nav {
    display: flex;
    flex: 0 1 auto;
    gap: 4px;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tab {
    display: flex;
    flex: 0 1 auto;
    min-width: 116px;
    max-width: 200px;
    border: 1px solid var(--edge);
    border-radius: 6px;
  }
  /* The start screen stays in view while the other tabs scroll. */
  .home {
    position: sticky;
    inset-inline-start: 0;
    z-index: 1;
    flex: none;
    min-width: 0;
    background: var(--surface);
  }
  /* A tab that scrolls below it stops at a gap, instead of running into its name. */
  :global(header) .home {
    box-shadow: 0 0 0 4px var(--bg);
  }
  .home .name {
    padding-inline-end: 13px;
  }
  nav {
    scroll-padding-inline-start: 96px;
  }
  .tab {
    user-select: none;
  }
  .dragged {
    opacity: 0.6;
    cursor: grabbing;
  }
  .tab[data-active='true'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  .tab button,
  .plus {
    border: 0;
    background: none;
  }
  :global(aside) nav {
    flex-direction: column;
    overflow: hidden auto;
    scrollbar-width: thin;
  }
  :global(aside) .tab {
    flex: none;
    max-width: none;
    border-color: transparent;
  }
  :global(aside) .home {
    top: 0;
    background: var(--calm);
  }
  :global(aside) nav {
    scroll-padding: 40px 0 0;
  }
  :global(aside) .tab:hover {
    border-color: var(--edge);
  }
  :global(aside) .tab[data-active='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
  /* There is room for longer names here. */
  :global(aside) .name {
    white-space: normal;
  }
  :global(aside) .name span {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    overflow-wrap: anywhere;
    line-height: 1.35;
  }
  :global(aside) .plus {
    align-self: start;
    margin-top: 4px;
  }
  .changed {
    align-self: center;
    font-size: 9px;
    color: var(--accent);
  }
  .name {
    unicode-bidi: plaintext;
    flex: 1;
    min-width: 0;
    text-align: start;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding-inline-end: 2px;
  }
  .wiki {
    align-self: center;
    font-size: 12px;
    font-weight: 650;
    margin-inline-start: 3px;
    padding: 0 5px;
    border-radius: 4px;
    background: var(--accent);
    color: var(--on-accent);
  }
  .close {
    padding: 0 9px;
  }
  .plus {
    font-size: 19px;
    line-height: 1;
    flex: none;
  }
  .all {
    font-size: 13px;
  }
  .all::after {
    content: '▾' / '';
    margin-inline-start: 4px;
  }
</style>
