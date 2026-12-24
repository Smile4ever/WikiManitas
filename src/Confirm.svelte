<script>
  import { tick } from 'svelte';
  // The button itself stays where it is and does nothing the second time, so a double click never confirms.
  let { label, yes, action, note = '', disabled = false } = $props();
  let sure = $state(false);
  let first = $state();
  /** The button you used is gone; the keyboard goes on from the first one, unless something else took over. */
  async function back() { sure = false; await tick(); if (document.activeElement === document.body && first?.isConnected) first.focus(); }
</script>

<button type="button" bind:this={first} {disabled} aria-expanded={sure} onclick={() => (sure = true)}>{label}</button>
{#if sure}
  {#if note}<span class="note muted">{note}</span>{/if}
  <button type="button" class="yes" {disabled} onclick={() => { back(); action(); }}>{yes}</button>
  <button type="button" onclick={back}>Cancel</button>
{/if}

<style>
  .note { flex-basis: 100%; order: 1; }
  .yes { background: var(--dropped); border-color: var(--error); font-weight: 600; }
</style>
