<script>
  import { offered } from './extensions.svelte.js';
  // The buttons of extensions. `run` asks one, and gives its message.
  let { run, close } = $props();
  let busy = $state('');
  let answer = $state(null);
  async function start(c) {
    busy = `${c.id} ${c.item.id}`;
    answer = null;
    const message = await run(c);
    answer = message ? { name: c.name, message } : null;
    busy = '';
  }
</script>

<section aria-label="Extensions">
  {#each offered('commands') as c (`${c.id} ${c.item.id}`)}<button
      disabled={!!busy}
      title={c.name}
      translate="no"
      onclick={() => start(c)}
    >
      {c.item.title}
    </button>{:else}<span class="muted">Your extensions have no buttons.</span>{/each}
  {#if busy}<span class="muted" role="status">Busy</span>{/if}
  <span class="space"></span><button onclick={close}>Close</button>
  {#if answer}<p role="status" dir="auto" translate="no"><strong>{answer.name}</strong> {answer.message}</p>{/if}
</section>

<style>
  section {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin-top: 10px;
    padding: 10px 13px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
  }
  .space {
    flex: 1;
  }
  p {
    flex-basis: 100%;
    margin: 0;
    max-height: 20vh;
    overflow-y: auto;
  }
</style>
