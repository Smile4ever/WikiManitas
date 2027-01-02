<script>
  // How many pages one round takes, and how many wait for that.
  import ClaudeLimit from './ClaudeLimit.svelte';
  // `ai`: the task asks the AI, so a round has a price.
  let { target = $bindable(), ai, waiting } = $props();
</script>

<label class="target">
  {ai ? 'Pages per round' : 'Until this many are ready'}<input type="number" min="1" max="1000" bind:value={target} />
</label>
<span class="muted">Waiting: {waiting}</span>
{#if ai}<ClaudeLimit />{/if}

<style>
  .target {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .target input {
    width: 84px;
  }
</style>
