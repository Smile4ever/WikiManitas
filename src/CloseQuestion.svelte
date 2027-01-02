<script>
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { PHONE } from './phone.js';
  import { shared } from './shared.svelte.js';
  import { taskName } from './tabs.svelte.js';
  // The core does not close a window when something would be lost (window.rs), and asks here first.
  const WHAT = {
    scheduled: 'A scheduled task',
    task: 'A task',
    sentences: 'The search for outdated sentences',
    five: 'The search for five small things',
    ai: 'A question to the AI',
    visual: 'The visual editor: what you change there is not in the app yet',
    saving: 'An edit that is being saved',
    other: 'Other work',
  };
  /** What stops: `work` with the kinds and names, and whether the app ends with this window. */
  let asking = $state.raw(null);
  /** The core must know which window waits for the long job. */
  $effect(() => {
    const busy = shared.busy;
    if (!PHONE) invoke('window_busy', { busy }).catch((e) => console.error(e));
  });
  async function ask() {
    const r = await invoke('window_work');
    // It ended just now, so nothing stands in the way of closing.
    if (r.work.length) asking = r;
    else await invoke('window_close');
  }
  $effect(() => {
    const l = listen('closing', () => ask().catch((e) => console.error(e)));
    return () => l.then((f) => f());
  });
  // When everything ended in the meantime, there is nothing left to ask. The window stays open: you may have changed your mind.
  const open = $derived(!!asking);
  $effect(() => {
    if (!open) return;
    const h = setInterval(
      () =>
        invoke('window_work').then(
          (r) => {
            if (asking) asking = r.work.length ? r : null;
          },
          () => {},
        ),
      1000,
    );
    return () => clearInterval(h);
  });
  const show = (d) => {
    d.showModal();
  };
  const name = (w) =>
    w.name ? taskName(w.name) : w.kind === 'other' && shared.busy ? (shared.progress?.text ?? '') : '';
</script>

{#if asking}
  <dialog aria-labelledby="closing" {@attach show} onclose={() => (asking = null)}>
    <h2 id="closing">Something is still running</h2>
    <ul>
      {#each asking.work as w}<li>
          {WHAT[w.kind]}{#if name(w)}<br /><strong><bdi>{name(w)}</bdi></strong>{/if}
        </li>{/each}
    </ul>
    <p>
      {asking.last
        ? 'If you close the app now, this stops before it is finished.'
        : 'If you close this window now, you lose the result.'}
    </p>
    <!-- The first button gets the focus, so Enter closes nothing. -->
    <p class="buttons">
      <button type="button" class="main" onclick={() => (asking = null)}>Cancel</button><button
        type="button"
        onclick={() => invoke('window_close')}
      >
        Close anyway
      </button>
    </p>
  </dialog>
{/if}

<style>
  dialog {
    width: min(460px, 92vw);
    padding: 18px 20px;
    border: 1px solid var(--edge);
    border-radius: 9px;
    background: var(--surface);
    color: inherit;
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 0.35);
  }
  h2 {
    margin: 0 0 8px;
    font-size: 18px;
  }
  p,
  ul {
    margin: 0 0 10px;
    overflow-wrap: anywhere;
  }
  ul {
    padding-inline-start: 20px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
    margin: 16px 0 0;
  }
</style>
