<script module>
  import { aiOn } from './shared.svelte.js';
  import { choices } from './Start.svelte';
  const NAMED = {
    back: 'Back',
    forward: 'Forward',
    tabs: 'Tabs',
    goto: 'Search',
    aihelp: 'AI, help me!',
    shortcuts: 'Shortcuts',
    settings: 'Settings',
    message: 'New message on your talk page',
    account: 'Accounts',
    mode: 'Test mode',
    refresh: 'Refresh',
    reopen: 'Reopen closed tab',
  };
  /** Buttons that are not in the bar until you put them there: the parts of the app, and what you otherwise do with keys. */
  export const extras = () => ['refresh', 'reopen', ...choices().map(([kind]) => `part:${kind}`)];
  /** The name of a part of the app, or nothing if it is not there, such as AI chat without AI. */
  export const partName = (id) => choices().find(([kind]) => id === `part:${kind}`)?.[1];
  const nameOf = (id) =>
    isSpace(id) || id === 'space'
      ? 'Flexible space'
      : id === 'aihelp' && !aiOn()
        ? undefined
        : (NAMED[id] ?? partName(id));
</script>

<script>
  import { tick } from 'svelte';
  import { START, isSpace, layout, put, takenOut } from './bar.js';
  import { shared, call } from './shared.svelte.js';
  import { actions } from './webext.svelte.js';
  // The bar at the top while you change it, with the buttons that are not in it below. `fixed` cannot be taken out.
  let { fixed, tabsHere, done } = $props();
  const buttons = $derived(Object.fromEntries(actions().map((a) => [`ext:${a.x.id}`, a])));
  const extensions = $derived(Object.keys(buttons));
  const all = $derived(layout(shared.inst.toolbar, shared.inst.toolbar_off, extensions, fixed));
  // An extension that is switched off, or tabs that are at the side now, keep their place without being in view.
  const seen = $derived(all.filter((id) => (id === 'tabs' ? tabsHere : buttons[id] || nameOf(id))));
  const spare = $derived([
    'space',
    ...[...START, ...extensions, ...extras()].filter(
      (id) => !isSpace(id) && !all.includes(id) && (buttons[id] || nameOf(id)),
    ),
  ]);
  const asBefore = $derived(!shared.inst.toolbar.length);
  let bar = $state();
  /** Kept right away, like in a browser. */
  function keep(toolbar, toolbar_off) {
    Object.assign(shared.inst, { toolbar, toolbar_off });
    call('save_settings', { updated: { toolbar, toolbar_off } });
  }
  const change = (list) => keep(list, takenOut(list, shared.inst.toolbar_off, extensions));
  const add = (id, before) => change(put(all, id, before));
  const remove = (id) => {
    if (!fixed.includes(id)) change(all.filter((x) => x !== id));
  };
  // Dragging. Not with the drag events of the browser: on Windows, Tauri keeps those for files.
  let drag = $state.raw(null);
  let dragged = false;
  function grab(e, id) {
    dragged = false;
    if (e.button === 0) drag = { id, x: e.clientX, y: e.clientY, on: false };
  }
  function moving(e) {
    if (!drag) return;
    if (!(e.buttons & 1)) {
      drag = null;
      return;
    }
    const [x, y] = [e.clientX, e.clientY];
    if (!drag.on && Math.hypot(x - drag.x, y - drag.y) < 7) return;
    const r = bar.getBoundingClientRect(),
      inside = y < r.bottom + 12;
    drag = { ...drag, x, y, on: true, inside, before: inside ? nextTo(x, y) : undefined };
  }
  /** The item that comes after this place in the bar. The bar can have more than one row. */
  function nextTo(x, y) {
    const rtl = document.documentElement.dir === 'rtl';
    return [...bar.querySelectorAll('[data-item]')].find((el) => {
      const r = el.getBoundingClientRect(),
        middle = r.left + r.width / 2;
      return y < r.bottom && (y < r.top || (rtl ? x > middle : x < middle));
    })?.dataset.item;
  }
  function drop() {
    const d = drag;
    drag = null;
    if (!d?.on) return;
    dragged = true;
    if (d.inside) add(d.id, d.before);
    else if (all.includes(d.id)) remove(d.id);
  }
  async function key(e, id) {
    const n = seen.indexOf(id),
      step = { ArrowLeft: -1, ArrowRight: 1 }[e.key] * (document.documentElement.dir === 'rtl' ? -1 : 1);
    let to = id;
    if (step) {
      if (!seen[n + step]) return;
      if (step < 0) add(id, seen[n - 1]);
      else add(id, seen[n + 2]);
    } else if (e.key === 'Delete' || e.key === 'Backspace') {
      if (fixed.includes(id)) return;
      to = seen[n + 1] ?? seen[n - 1];
      remove(id);
    } else return;
    e.preventDefault();
    e.stopPropagation();
    // The button is in another place now, and lost the keyboard.
    await tick();
    bar.querySelector(`[data-item="${CSS.escape(to ?? '')}"]`)?.focus();
  }
</script>

<svelte:window onpointermove={moving} onpointerup={drop} onpointercancel={() => (drag = null)} />

{#snippet face(id)}{#if buttons[id]}{#if buttons[id].icon}<img
        src={buttons[id].icon}
        alt=""
        width="18"
        height="18"
        draggable="false"
      />{/if}<span translate="no">{buttons[id].x.name}</span>{:else}{nameOf(id)}{/if}{/snippet}

<header bind:this={bar} class:over={drag?.on && drag.inside}>
  <h1 class="hidden">WikiManitas</h1>
  {#each seen as id (id)}
    <button
      data-item={id}
      class:room={isSpace(id)}
      class:dragged={drag?.on && drag.id === id}
      class:next={drag?.on && drag.inside && drag.before === id && drag.id !== id}
      onpointerdown={(e) => grab(e, id)}
      onkeydown={(e) => key(e, id)}
    >
      {@render face(id)}
    </button>
  {/each}
  {#if drag?.on && drag.inside && !drag.before}<span class="end"></span>{/if}
</header>
<section aria-labelledby="customize">
  <h2 id="customize">Customize toolbar</h2>
  <p>Drag a button to the place you want. Drag it out of the bar to remove it, or click a button below to add it.</p>
  <p class="muted">With the keyboard, the arrow keys move a button in the bar and Delete removes it.</p>
  <div class="spare">
    {#each spare as id (id)}<button
        class:room={id === 'space'}
        class:dragged={drag?.on && drag.id === id}
        onpointerdown={(e) => grab(e, id)}
        onclick={() => {
          if (!dragged) add(id);
        }}
      >
        {@render face(id)}
      </button>{/each}
  </div>
  <p class="row">
    <button class="main" onclick={done}>Close</button>
    <button disabled={asBefore} onclick={() => keep([], [])}>Restore defaults</button>
  </p>
</section>
{#if drag?.on}<span class="ghost" aria-hidden="true" style:left="{drag.x}px" style:top="{drag.y}px">
    {@render face(drag.id)}
  </span>{/if}

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    min-height: 50px;
    padding: 7px 12px;
    border-bottom: 1px solid var(--edge);
    font-size: 14px;
  }
  .over {
    background: var(--choose);
  }
  header button,
  .spare button {
    display: flex;
    gap: 7px;
    align-items: center;
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  header .room {
    flex: 1 1 110px;
    justify-content: center;
  }
  .room {
    border-style: dashed;
    color: var(--muted);
  }
  .dragged {
    opacity: 0.4;
  }
  /* A line at the place where the button will come. */
  .next {
    position: relative;
  }
  .next::before {
    content: '';
    position: absolute;
    inset-block: -4px;
    inset-inline-start: -7px;
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
  }
  .end {
    align-self: stretch;
    width: 3px;
    margin-inline-start: -4px;
    border-radius: 2px;
    background: var(--accent);
  }
  section {
    display: grid;
    gap: 8px;
    max-height: 60vh;
    overflow-y: auto;
    padding: 14px 16px 16px;
    border-bottom: 1px solid var(--edge);
    background: var(--calm);
    font-size: 14px;
  }
  h2 {
    font-size: 17px;
  }
  .spare {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-block: 6px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .ghost {
    position: fixed;
    z-index: 20;
    translate: -50% -50%;
    display: flex;
    gap: 7px;
    align-items: center;
    padding: 6px 13px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: var(--surface);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.25);
    font-size: 14px;
    pointer-events: none;
  }
</style>
