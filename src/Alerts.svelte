<script>
  // What went wrong and stays in view until you close it: edits that were not saved, and trouble with the database.
  import { tm } from './i18n.js';
  import Report from './Report.svelte';
  import { shared } from './shared.svelte.js';
  // The database was damaged, or comes from a newer version: { text, fatal }.
  let { trouble = $bindable() } = $props();
</script>

{#if shared.failed.length}
  <div class="failed" role="alert">
    <strong>Not saved: {shared.failed.length}</strong>
    <ul>
      {#each shared.failed as x (x.id)}<li>{tm(x.text)}</li>{/each}
    </ul>
    <button onclick={() => (shared.failed = [])}>Close</button>
    <Report text={shared.failed.map((x) => tm(x.text)).join('\n')} />
  </div>
{/if}
{#if trouble}
  <div class="failed" class:fatal={trouble.fatal} role="alert">
    <span>{tm(trouble.text)}</span>
    {#if !trouble.fatal}<button
        onclick={() => {
          trouble = null;
          sessionStorage.setItem('trouble', '1');
        }}
      >
        Close
      </button>{/if}
    <Report text={tm(trouble.text)} />
  </div>
{/if}

<style>
  .failed {
    display: flex;
    gap: 12px;
    align-items: start;
    padding: 9px 16px;
    background: var(--dropped);
    font-size: 14px;
  }
  .failed strong {
    flex: none;
  }
  .failed button {
    flex: none;
  }
  .failed ul {
    flex: 1;
    min-width: 0;
    max-height: 110px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    overflow-wrap: anywhere;
    list-style: none;
  }
</style>
