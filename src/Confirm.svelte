<script>
  import { tick } from 'svelte';
  // The button itself stays where it is and does nothing the second time, so a double click never confirms.
  // With `once` it only asks the first time: after you confirmed under that name, one click does it.
  let { label, yes, action, note = '', disabled = false, once = '' } = $props();
  let sure = $state(false);
  let first = $state();
  const known = () => once && localStorage.getItem(`confirmed-${once}`) === '1';
  function start(e) {
    if (!known()) sure = true;
    // The second click of a double click could be on the button of the next page.
    else if (e.detail < 2) action();
  }
  function confirm() {
    if (once) localStorage.setItem(`confirmed-${once}`, '1');
    back(); action();
  }
  /** The button you used is gone; the keyboard goes on from the first one, unless something else took over. */
  async function back() { sure = false; await tick(); if (document.activeElement === document.body && first?.isConnected) first.focus(); }
</script>

<button type="button" bind:this={first} {disabled} aria-expanded={sure} onclick={start}>{label}</button>
{#if sure}
  {#if note}<span class="note muted">{note}</span>{/if}
  <button type="button" class="yes" {disabled} onclick={confirm}>{yes}</button>
  <button type="button" onclick={back}>Cancel</button>
{/if}

<style>
  .note { flex-basis: 100%; order: 1; }
  .yes { background: var(--dropped); border-color: var(--error); font-weight: 600; }
</style>
