<script>
  // The button itself stays where it is and does nothing the second time, so a double click never confirms.
  let { label, yes, action, disabled = false } = $props();
  let sure = $state(false);
</script>

<button type="button" {disabled} aria-expanded={sure} onclick={() => (sure = true)}>{label}</button>
{#if sure}
  <button type="button" class="yes" {disabled} onclick={() => { sure = false; action(); }}>{yes}</button>
  <button type="button" onclick={() => (sure = false)}>Cancel</button>
{/if}

<style>
  .yes { background: var(--dropped); border-color: var(--error); font-weight: 600; }
</style>
