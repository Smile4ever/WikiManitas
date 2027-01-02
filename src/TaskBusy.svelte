<script>
  // How far a task is that is busy, with buttons to pause or stop it.
  import { invoke } from '@tauri-apps/api/core';
  import { percent } from './percent.js';
  import { shared } from './shared.svelte.js';
  // `live` is { text, ready, total }.
  let { live } = $props();
</script>

<section class="live" aria-label="This task is busy">
  <strong>{shared.paused ? 'Paused' : 'This task is busy'}</strong>
  <progress max={live.total || undefined} value={live.total ? live.ready : undefined} aria-label="This task is busy"
  ></progress>
  {#if live.total}<strong>{percent(live.ready, live.total)}</strong><span>{live.ready} of {live.total}</span>{/if}
  <span class="muted what">{live.text ?? ''}</span>
  <button onclick={() => invoke('pause', { on: !shared.paused })}>{shared.paused ? 'Go on' : 'Pause'}</button>
  <button
    onclick={() => {
      shared.stopped = true;
      invoke('stop');
    }}
  >
    Stop
  </button>
</section>

<style>
  .live {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding: 8px 14px;
    border-block: 1px solid var(--accent);
    background: var(--choose);
  }
  .live progress {
    flex: 1 1 140px;
    max-width: 320px;
    height: 12px;
    accent-color: var(--accent);
  }
  .live .what {
    flex: 1 1 160px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
