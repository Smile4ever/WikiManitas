<script>
  // The line at the bottom: what the app is doing, with buttons to pause or stop it, and the last message.
  import { invoke } from '@tauri-apps/api/core';
  import ClaudeLimit from './ClaudeLimit.svelte';
  import Report from './Report.svelte';
  import { shared } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  // `far` says how far the running task is.
  let { far } = $props();
</script>

<div class="status" class:empty={!shared.busy && !shared.text && !shared.saving && !shared.scheduled}>
  {#if shared.busy}
    {#if shared.progress?.total}<progress max={shared.progress.total} value={shared.progress.ready}></progress>{/if}
    <span class="clip">
      {shared.progress?.text ?? 'Busy'}{!shared.progress?.total
        ? ''
        : shared.progress.text.endsWith('%')
          ? ''
          : ` (${shared.progress.ready} of ${shared.progress.total})`}
    </span>
    {#if shared.working}<button class="minor" onclick={() => invoke('pause', { on: !shared.paused })}>
        {shared.paused ? 'Go on' : 'Pause'}
      </button>{/if}
    <button
      class="minor"
      onclick={() => {
        shared.stopped = true;
        invoke('stop');
      }}
    >
      Stop
    </button>
  {:else if shared.scheduled}
    <span class="clip">
      <strong><bdi>{shared.scheduled.name}</bdi></strong>
      {shared.scheduled.progress?.text ?? 'Busy'}{far && shared.scheduled.total ? ` (${far})` : ''}
    </span>
    <button class="minor" onclick={() => open('workbench')}>Tasks</button>
    <button class="minor" onclick={() => invoke('pause', { on: !shared.paused })}>
      {shared.paused ? 'Go on' : 'Pause'}
    </button>
    <button class="minor" onclick={() => invoke('stop')}>Stop</button>
  {/if}
  <!-- Only messages: progress changes too often to read out. -->
  <span role="status" class={shared.error && !shared.busy ? 'error' : ''}>{shared.busy ? '' : shared.text}</span>
  {#if shared.error && !shared.busy && shared.text}<Report text={shared.text} />{/if}
  {#if shared.saving}<span class="muted">{shared.saving} still to save</span>{/if}
  <ClaudeLimit warn />
</div>

<style>
  /* Below the screen, close to the buttons. In the page order it comes first, for screen readers. */
  .status {
    order: 1;
    margin-top: auto;
    border-top: 1px solid var(--edge);
    min-height: 34px;
    padding: 4px 16px;
    display: flex;
    gap: 10px;
    align-items: center;
    font-size: 14px;
  }
  /* Keeps its room, so that the buttons above it stay in place when a message appears. */
  .status.empty {
    border-color: transparent;
  }
  /* Unless the keyboard of a phone leaves hardly any. */
  @media (max-width: 600px) and (max-height: 500px) {
    .status.empty {
      min-height: 0;
      padding-block: 0;
      border: 0;
    }
  }
  .status:has(> .error) {
    background: var(--dropped);
  }
  .clip {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .minor {
    padding: 1px 9px;
    font-size: 13px;
  }
  progress {
    width: 160px;
    accent-color: var(--accent);
  }
</style>
