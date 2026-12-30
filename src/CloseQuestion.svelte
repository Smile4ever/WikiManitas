<script>
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { shared } from './shared.svelte.js';
  // The core does not close the last window while a scheduled task runs (window.rs), and asks here first.
  let asking = $state(false);
  $effect(() => { const l = listen('closing', () => (asking = true)); return () => l.then((f) => f()); });
  // The task ended in the meantime: there is nothing left to ask.
  $effect(() => { if (!shared.scheduled) asking = false; });
  const open = (d) => { d.showModal(); };
</script>

{#if asking && shared.scheduled}
  <dialog aria-labelledby="closing" {@attach open} onclose={() => (asking = false)}>
    <h2 id="closing">A scheduled task is still running</h2>
    <p><strong><bdi>{shared.scheduled.name}</bdi></strong></p>
    <p>If you close the app now, this run stops before it is finished.</p>
    <!-- The first button gets the focus, so Enter closes nothing. -->
    <p class="buttons"><button type="button" class="main" onclick={() => (asking = false)}>Cancel</button><button type="button" onclick={() => invoke('window_close')}>Close anyway</button></p>
  </dialog>
{/if}

<style>
  dialog { width: min(460px, 92vw); padding: 18px 20px; border: 1px solid var(--edge); border-radius: 9px; background: var(--surface); color: inherit; }
  dialog::backdrop { background: rgb(0 0 0 / .35); }
  h2 { margin: 0 0 8px; font-size: 18px; }
  p { margin: 0 0 10px; overflow-wrap: anywhere; }
  .buttons { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; margin: 16px 0 0; }
</style>
