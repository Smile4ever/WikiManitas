<script>
  // The start screen while you change it: what is on it, in order, and below that what is not.
  import { tick } from 'svelte';
  import { put } from './bar.js';
  import { ELSEWHERE, hidden, isBlock, step } from './startparts.js';
  import { call, shared } from './shared.svelte.js';
  // `all` is the list with what is out of view too, `nameOf` the name of an item or nothing if it is not there now.
  let { all, standard, nameOf, tasks, recipes, done } = $props();
  const groups = $derived([
    ['Sections', all.filter((id) => isBlock(id) && nameOf(id))],
    ['Start something new', all.filter((id) => !isBlock(id) && nameOf(id))],
  ]);
  const spare = $derived(
    [...standard, ...ELSEWHERE.filter((id) => id !== 'part:page')].filter((id) => !all.includes(id) && nameOf(id)),
  );
  const more = $derived(
    [
      ['Your tasks', tasks],
      ['Ready-made tasks', recipes],
    ]
      .map(([name, ids]) => [name, ids.filter((id) => !all.includes(id))])
      .filter(([, ids]) => ids.length),
  );
  const asBefore = $derived(!shared.inst.start_parts.length && !shared.inst.start_off.length);
  let root = $state();
  /** Kept right away, as with the bar at the top. */
  function keep(start_parts, start_off) {
    Object.assign(shared.inst, { start_parts, start_off });
    call('save_settings', { updated: { start_parts, start_off } });
  }
  const change = (list) => {
    if (list !== all) keep(list, hidden(list, standard));
  };
  const at = (id, what) => root.querySelector(`[data-item="${CSS.escape(id)}"] ${what}`);
  async function move(id, seen, by) {
    change(step(all, seen, id, by));
    // The row is in another place now, and lost the keyboard. At the end one of the arrows is off.
    await tick();
    const [same, other] = by < 0 ? ['.up', '.down'] : ['.down', '.up'];
    (at(id, `${same}:enabled`) ?? at(id, `${other}:enabled`))?.focus();
  }
  async function hide(id, seen) {
    const n = seen.indexOf(id),
      next = seen[n + 1] ?? seen[n - 1];
    change(all.filter((x) => x !== id));
    await tick();
    if (next) at(next, '.away')?.focus();
  }
  // Dragging. Not with the drag events of the browser: on Windows, Tauri keeps those for files.
  let drag = $state.raw(null);
  function grab(e, id, seen) {
    // A finger scrolls, unless it is on the handle.
    if (e.button !== 0 || e.target.closest('button') || (e.pointerType === 'touch' && !e.target.closest('.handle')))
      return;
    drag = { id, seen, x: e.clientX, y: e.clientY, on: false };
    if (e.pointerType !== 'touch') e.preventDefault();
  }
  function moving(e) {
    if (!drag) return;
    if (!(e.buttons & 1)) {
      drag = null;
      return;
    }
    if (!drag.on && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 5) return;
    const before = drag.seen.find((id) => {
      const r = at(id, '.handle').closest('li').getBoundingClientRect();
      return e.clientY < r.top + r.height / 2;
    });
    drag = { ...drag, on: true, before };
  }
  function drop() {
    const d = drag;
    drag = null;
    if (d?.on) change(put(all, d.id, d.before));
  }
</script>

<svelte:window
  onpointermove={moving}
  onpointerup={drop}
  onpointercancel={() => (drag = null)}
  onphoneback={(e) => {
    e.preventDefault();
    done();
  }}
/>

<div class="arrange" bind:this={root}>
  <h2>Customize start screen</h2>
  <p>Drag a part to the place you want, or use the arrows. × hides it.</p>
  <div class="groups">
    {#each groups as [name, seen] (name)}
      <div>
        <h3>{name}</h3>
        <ul class:over={drag?.on && drag.seen.includes(seen[0])}>
          {#each seen as id, n (id)}
            <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
            <li
              data-item={id}
              class:dragged={drag?.on && drag.id === id}
              class:next={drag?.on && drag.before === id && drag.id !== id}
              class:end={drag?.on && !drag.before && seen.includes(drag.id) && n === seen.length - 1 && drag.id !== id}
              onpointerdown={(e) => grab(e, id, seen)}
            >
              <span class="handle" aria-hidden="true">⠿</span><span class="name"><bdi>{nameOf(id)}</bdi></span>
              <button
                class="up"
                disabled={!n}
                aria-label="Move {nameOf(id)} up"
                title="Move {nameOf(id)} up"
                onclick={() => move(id, seen, -1)}
              >
                ↑
              </button><button
                class="down"
                disabled={n === seen.length - 1}
                aria-label="Move {nameOf(id)} down"
                title="Move {nameOf(id)} down"
                onclick={() => move(id, seen, 1)}
              >
                ↓
              </button><button
                class="away"
                aria-label="Hide {nameOf(id)}"
                title="Hide {nameOf(id)}"
                onclick={() => hide(id, seen)}
              >
                ×
              </button>
            </li>
          {/each}
        </ul>
      </div>
    {/each}
  </div>
  {#if spare.length}<h3>Not on the start screen</h3>
    <p class="muted">Click a part to put it back. You always find it with "Search" too.</p>
    <p class="spare">
      {#each spare as id (id)}<button data-spare={id} onclick={() => change(put(all, id))}>
          + {nameOf(id)}
        </button>{/each}
    </p>{/if}
  {#if more.length}<label class="add">
      Add a button for a task<select
        value=""
        onchange={(e) => {
          const id = e.currentTarget.value;
          e.currentTarget.value = '';
          if (id) change(put(all, id));
        }}
      >
        <option value="">Choose a task</option>{#each more as [name, ids] (name)}<optgroup label={name}>
            {#each ids as id (id)}<option value={id}>{nameOf(id)}</option>{/each}
          </optgroup>{/each}
      </select>
    </label>{/if}
  <p class="row">
    <button class="main" onclick={done}>Close</button>
    <button disabled={asBefore} onclick={() => keep([], [])}>Restore defaults</button>
  </p>
</div>

<style>
  h2 {
    font-size: 24px;
    margin-bottom: 6px;
  }
  h3 {
    font-size: 16px;
    margin: 18px 0 6px;
  }
  .groups {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr));
    gap: 0 24px;
    align-items: start;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--edge);
    border-radius: 8px;
  }
  ul:empty {
    display: none;
  }
  li {
    position: relative;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 5px 8px;
    cursor: grab;
    user-select: none;
  }
  li + li {
    border-top: 1px solid var(--edge);
  }
  .over {
    border-color: var(--accent);
  }
  .dragged {
    opacity: 0.4;
  }
  /* A line at the place where it will come. */
  .next::before,
  .end::after {
    content: '';
    position: absolute;
    inset-inline: 0;
    height: 3px;
    border-radius: 2px;
    background: var(--accent);
  }
  .next::before {
    top: -2px;
  }
  .end::after {
    bottom: -2px;
  }
  .handle {
    flex: none;
    padding: 6px 8px;
    color: var(--muted);
    touch-action: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  li button {
    flex: none;
    min-width: 34px;
    padding: 5px 8px;
    line-height: 1.2;
  }
  .spare {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-block: 8px;
  }
  .add {
    display: grid;
    gap: 4px;
    max-width: 420px;
    margin-top: 18px;
  }
  .row {
    display: flex;
    gap: 8px;
    margin-top: 22px;
  }
</style>
