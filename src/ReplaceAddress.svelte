<script>
  // Makes a task that replaces a web address on every article that has it. No AI: the core finds the pages and writes the rule.
  import { invoke } from '@tauri-apps/api/core';
  import { shared, say } from './shared.svelte.js';
  import AddressFields from './AddressFields.svelte';
  let { wiki, made, cancel } = $props();
  let change = $state({ old: '', new: '', variants: true, starts: false });
  async function make(e) {
    e.preventDefault();
    if (shared.busy) return;
    shared.busy = true;
    shared.stopped = false;
    shared.progress = null;
    say('');
    try {
      const { task, pages } = await invoke('address_task', { wiki, change: $state.snapshot(change) });
      await made(task, { change: $state.snapshot(change) });
      say(`Pages found: ${pages}. Click Start task for the proposals. Nothing is published until you approve it.`);
    } catch (x) {
      say(x, true);
    } finally {
      shared.busy = false;
      shared.progress = null;
    }
  }
</script>

<section>
  <h2>Replace a web address</h2>
  <p>
    Finds the articles with a link to the old address, and makes a task with the rule to replace it. You see every
    change before it is saved.
  </p>
  <form onsubmit={make}>
    <AddressFields bind:change disabled={shared.busy} focus />
    <p class="row">
      <button class="main" disabled={shared.busy || !change.old.trim() || !change.new.trim()}>
        Find pages and make the task
      </button><button type="button" disabled={shared.busy} onclick={cancel}>Cancel</button>
    </p>
  </form>
</section>

<style>
  section {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 26px;
    border-top: 1px solid var(--edge);
  }
  section > * {
    max-width: 640px;
  }
  h2 {
    font-size: 20px;
  }
  p {
    margin-top: 8px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 14px;
  }
</style>
