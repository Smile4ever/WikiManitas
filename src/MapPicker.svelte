<script module>
  // The pieces that were fetched, so moving back and forth asks nothing again.
  const kept = new Map();
</script>

<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, untrack } from 'svelte';
  import { nl, tm } from './i18n.js';
  import { call } from './shared.svelte.js';
  import { MOST_ZOOM, pieces, project, rounded, unproject } from './map.js';
  import TitleInput from './TitleInput.svelte';
  // A map to click a place on. `begin` is { lat, lon, zoom } or null; `choose` gets [latitude, longitude] as text, as exact as the map was.
  let { begin = null, wiki = '', choose, close } = $props();
  const OWNER = nl('© OpenStreetMap contributors');
  let zoom = $state(untrack(() => begin?.zoom ?? 2));
  let middle = $state.raw(untrack(() => (begin ? { lat: begin.lat, lon: begin.lon } : { lat: 25, lon: 10 })));
  // A place keeps the zoom level at which it was clicked. The one that was there already needs no "Use this place".
  let mark = $state.raw(untrack(() => begin && { lat: begin.lat, lon: begin.lon }));
  let text = $state.raw(null);
  let width = $state(0),
    height = $state(0);
  let title = $state(''),
    note = $state(''),
    searching = $state(false);
  const parts = $derived(width ? pieces(middle, zoom, width, height) : []);
  const pin = $derived.by(() => {
    if (!mark) return null;
    const m = project(mark, zoom),
      c = project(middle, zoom),
      world = 256 * 2 ** zoom;
    return { x: m.x - c.x - Math.round((m.x - c.x) / world) * world + width / 2, y: m.y - c.y + height / 2 };
  });
  let images = $state.raw(new Map(kept));
  let trouble = $state('');
  let gone = false,
    wait;
  onDestroy(() => {
    gone = true;
    clearTimeout(wait);
  });
  const asked = new Set();
  async function load(p) {
    const key = `${p.z}/${p.x}/${p.y}`;
    if (kept.has(key) || asked.has(key)) return;
    asked.add(key);
    try {
      kept.set(key, await invoke('map_tile', { z: p.z, x: p.x, y: p.y }));
      if (kept.size > 400) kept.delete(kept.keys().next().value);
      trouble = '';
      if (!gone) images = new Map(kept);
    } catch (e) {
      trouble = String(e);
    }
    asked.delete(key);
  }
  // Only what stays in view for a moment: while you zoom, the levels in between are not fetched.
  $effect(() => {
    const now = parts;
    clearTimeout(wait);
    wait = setTimeout(() => now.forEach(load), 150);
  });

  function move(dx, dy) {
    const c = project(middle, zoom),
      world = 256 * 2 ** zoom;
    middle = unproject({ x: c.x + dx, y: Math.min(Math.max(c.y + dy, 0), world) }, zoom);
  }
  /** Zooms in or out; the place at x, y of the window stays where it is. */
  function scale(by, x = width / 2, y = height / 2) {
    const to = Math.min(Math.max(zoom + by, 1), MOST_ZOOM);
    if (to === zoom) return;
    const c = project(middle, zoom),
      dx = x - width / 2,
      dy = y - height / 2,
      p = project(unproject({ x: c.x + dx, y: c.y + dy }, zoom), to);
    middle = unproject({ x: p.x - dx, y: p.y - dy }, to);
    zoom = to;
  }
  function put(x, y) {
    const c = project(middle, zoom);
    mark = unproject({ x: c.x + x - width / 2, y: c.y + y - height / 2 }, zoom);
    text = rounded(mark, zoom);
    note = '';
  }

  const fingers = new Map();
  let far = 0,
    moved = false,
    apart = 0;
  const spread = () => {
    const [a, b] = [...fingers.values()];
    return Math.hypot(a.x - b.x, a.y - b.y);
  };
  const spot = (e, n) => {
    const r = n.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };
  function down(e) {
    if (e.button) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    fingers.set(e.pointerId, spot(e, e.currentTarget));
    if (fingers.size === 1) {
      far = 0;
      moved = false;
    } else {
      moved = true;
      apart = spread();
    }
  }
  function drag(e) {
    const was = fingers.get(e.pointerId);
    if (!was) return;
    const now = spot(e, e.currentTarget);
    fingers.set(e.pointerId, now);
    if (fingers.size === 2) {
      const d = spread(),
        [a, b] = [...fingers.values()];
      if (d > apart * 1.5 || d < apart / 1.5) {
        scale(d > apart ? 1 : -1, (a.x + b.x) / 2, (a.y + b.y) / 2);
        apart = d;
      }
      return;
    }
    far += Math.hypot(now.x - was.x, now.y - was.y);
    // A click with an unsteady hand is still a click.
    if (far > 5) moved = true;
    if (moved) move(was.x - now.x, was.y - now.y);
  }
  function up(e) {
    if (!fingers.delete(e.pointerId) || fingers.size) return;
    if (!moved && e.type === 'pointerup') {
      const p = spot(e, e.currentTarget);
      put(p.x, p.y);
    }
  }
  let turned = 0;
  // Svelte's own wheel listener cannot stop the page from scrolling along.
  const wheel = (n) => {
    const turn = (e) => {
      e.preventDefault();
      turned += e.deltaMode ? e.deltaY * 30 : e.deltaY;
      if (Math.abs(turned) < 60) return;
      const p = spot(e, n);
      scale(turned < 0 ? 1 : -1, p.x, p.y);
      turned = 0;
    };
    n.addEventListener('wheel', turn, { passive: false });
    return () => n.removeEventListener('wheel', turn);
  };
  const KEYS = {
    ArrowLeft: () => move(-60, 0),
    ArrowRight: () => move(60, 0),
    ArrowUp: () => move(0, -60),
    ArrowDown: () => move(0, 60),
    '+': () => scale(1),
    '=': () => scale(1),
    '-': () => scale(-1),
    Enter: () => put(width / 2, height / 2),
    ' ': () => put(width / 2, height / 2),
  };
  function key(e) {
    if (e.ctrlKey || e.altKey || e.metaKey || !KEYS[e.key]) return;
    e.preventDefault();
    e.stopPropagation();
    KEYS[e.key]();
  }
  async function go() {
    if (!title.trim() || searching) return;
    searching = true;
    note = '';
    const r = await call('map_place', { wiki, title });
    searching = false;
    if (r) {
      middle = { lat: r[0], lon: r[1] };
      zoom = 13;
    } else if (r === null) note = 'This article has no coordinates.';
  }
</script>

<div class="picker">
  <div class="row">
    <div class="title">
      <TitleInput
        {wiki}
        bind:value={title}
        aria-label="Article about a place"
        placeholder="Article about a place"
        onkeydown={(e) => {
          if (e.key === 'Enter') {
            e.preventDefault();
            go();
          }
        }}
      />
    </div>
    <button type="button" disabled={searching || !title.trim()} onclick={go}>Go there</button>
  </div>
  <div class="frame">
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="map"
      dir="ltr"
      role="application"
      tabindex="0"
      aria-label="Map. Arrow keys move it, plus and minus zoom, and Enter chooses the place in the middle."
      bind:clientWidth={width}
      bind:clientHeight={height}
      onpointerdown={down}
      onpointermove={drag}
      onpointerup={up}
      onpointercancel={up}
      onkeydown={key}
      {@attach wheel}
    >
      <div class="parts">
        {#each parts as p (p.key)}{@const src = images.get(`${p.z}/${p.x}/${p.y}`)}{#if src}<img
              {src}
              alt=""
              draggable="false"
              style:left="{p.left}px"
              style:top="{p.top}px"
            />{/if}{/each}
      </div>
      <span class="cross" aria-hidden="true"></span>
      {#if pin}<svg class="pin" viewBox="0 0 24 34" aria-hidden="true" style:left="{pin.x}px" style:top="{pin.y}px">
          <path d="M12 33C12 33 23 20 23 12A11 11 0 0 0 1 12C1 20 12 33 12 33Z" /><circle cx="12" cy="12" r="4" />
        </svg>{/if}
    </div>
    <button
      type="button"
      class="link owner"
      onclick={() => call('open_web', { url: 'https://www.openstreetmap.org/copyright' })}
    >
      {OWNER}
    </button>
  </div>
  <div class="row under">
    <button type="button" aria-label="Zoom in" title="Zoom in" disabled={zoom >= MOST_ZOOM} onclick={() => scale(1)}>
      +
    </button><button
      type="button"
      aria-label="Zoom out"
      title="Zoom out"
      disabled={zoom <= 1}
      onclick={() => scale(-1)}
    >
      −
    </button>
  </div>
  <p class="muted" role="status">
    {#if trouble}<span class="error">{tm(trouble)}</span>{:else if note}{note}{:else if text}<bdi dir="ltr">
        {text.join(', ')}
      </bdi>{:else}Click the place on the map. The more you zoom in, the more exact it is.{/if}
  </p>
  <div class="row">
    <button type="button" class="main" disabled={!text} onclick={() => choose(text)}>Use this place</button><button
      type="button"
      onclick={close}
    >
      Cancel
    </button>
  </div>
</div>

<style>
  .picker {
    display: grid;
    gap: 8px;
    max-width: 720px;
    min-width: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
  .title {
    flex: 1 1 200px;
    max-width: 360px;
  }
  .map {
    position: relative;
    overflow: hidden;
    height: min(340px, 50vh);
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    touch-action: none;
    cursor: crosshair;
    user-select: none;
  }
  .parts {
    position: absolute;
    inset: 0;
  }
  .parts img {
    position: absolute;
    width: 256px;
    height: 256px;
    max-width: none;
    pointer-events: none;
  }
  .cross {
    display: none;
    position: absolute;
    left: 50%;
    top: 50%;
    width: 15px;
    height: 15px;
    translate: -50% -50%;
    background:
      linear-gradient(#000, #000) 50% / 1px 100% no-repeat,
      linear-gradient(#000, #000) 50% / 100% 1px no-repeat;
  }
  .map:focus-visible .cross {
    display: block;
  }
  .pin {
    position: absolute;
    width: 24px;
    height: 34px;
    translate: -50% -100%;
    pointer-events: none;
    fill: #c0271a;
    stroke: #fff;
    stroke-width: 1.5;
  }
  .pin circle {
    fill: #fff;
    stroke: none;
  }
  .under button {
    min-width: 40px;
  }
  .frame {
    position: relative;
  }
  .owner.owner {
    position: absolute;
    right: 1px;
    bottom: 1px;
    padding: 1px 7px;
    background: var(--surface);
    border-radius: 6px 0 6px 0;
    font-size: 12px;
  }
  p {
    margin: 0;
  }
  @media (prefers-color-scheme: dark) {
    .parts {
      filter: invert(1) hue-rotate(180deg) brightness(0.9) contrast(0.9);
    }
    .cross {
      filter: invert(1);
    }
  }
</style>
