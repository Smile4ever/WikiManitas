<script>
  // The last seconds before the computer sleeps or shuts down, because you chose that. Workbench.svelte counts them.
  // `after` is 'sleep' or 'shutdown', and `left` the number of seconds.
  let { after, left, cancel } = $props();
</script>

<section class="off">
  <h2 id="off">
    {after === 'sleep' ? `The computer goes to sleep in ${left} seconds` : `The computer shuts down in ${left} seconds`}
  </h2>
  <button class="main" aria-describedby="off" onclick={cancel} {@attach (el) => el.focus()}> Cancel </button>
</section>

<style>
  .off {
    display: flex;
    gap: 16px;
    align-items: center;
    padding: 10px 20px;
    background: var(--dropped);
  }
  .off h2 {
    font-size: 16px;
    font-variant-numeric: tabular-nums;
  }
</style>
