<script>
  // Somebody left a message on the talk page of the bot: nothing is saved until you have read it.
  import { invoke } from '@tauri-apps/api/core';
  import { tm } from './i18n.js';
  import { say, shared } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  let stopswitch = $state(null);
  const look = async () => (stopswitch = await invoke('stopswitch'));
  // Every failed save can be the stop switch.
  $effect(() => {
    shared.text;
    shared.failed.length;
    look();
  });
  async function clear() {
    try {
      await invoke('stopswitch_reset');
      say('Saving works again.');
    } catch (e) {
      say(e, true);
    }
    await look();
  }
</script>

{#if stopswitch}
  <div class="stopswitch" role="alert">
    <span>{tm(stopswitch.text)} Nothing will be saved until you have read the message.</span>
    <button onclick={() => open('talk', { title: stopswitch.page }, stopswitch.page, stopswitch.wiki)}>
      Open talk page
    </button>
    <button onclick={clear}>Read, continue</button>
  </div>
{/if}

<style>
  .stopswitch {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 12px;
    align-items: center;
    padding: 9px 16px;
    background: var(--dropped);
  }
</style>
