<script>
  import { tick } from 'svelte';
  // The button itself stays where it is and does nothing the second time, so a double click never confirms.
  // With `once` it only asks the first time: after you confirmed under that name, one click does it.
  // With `typed` you first type that number, for what you cannot easily put right.
  let { label, yes, action, note = '', disabled = false, once = '', danger = false, typed = null } = $props();
  let answer = $state('');
  /** Also in the digits of Arabic, Persian, Urdu, Hindi and Bengali. */
  const digits = (s) =>
    s
      .normalize('NFKC')
      .trim()
      .replace(/[٠-٩۰-۹०-९০-৯]/g, (c) => (c.charCodeAt(0) - (c < '०' ? 0 : 6)) & 15);
  const wrong = $derived(typed !== null && digits(answer) !== String(typed));
  let sure = $state(false);
  let first = $state();
  /** In a row that you can swipe, the answer could be out of view. */
  const inView = (el) => el.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  const known = () => once && localStorage.getItem(`confirmed-${once}`) === '1';
  function start(e) {
    if (!known()) {
      if (!sure) answer = '';
      sure = true;
    }
    // The second click of a double click could be on the button of the next page.
    else if (e.detail < 2) action();
  }
  function confirm() {
    if (wrong) return;
    if (once) localStorage.setItem(`confirmed-${once}`, '1');
    back();
    action();
  }
  /** The button you used is gone; the keyboard goes on from the first one, unless something else took over. */
  async function back() {
    sure = false;
    await tick();
    if (document.activeElement === document.body && first?.isConnected) first.focus();
  }
</script>

<button type="button" class:danger bind:this={first} {disabled} aria-expanded={sure} onclick={start}>{label}</button>
{#if sure}
  {#if note}<span class="note muted">{note}</span>{/if}
  {#if typed !== null}<label>
      Type {typed} to confirm<input inputmode="numeric" autocomplete="off" bind:value={answer} {disabled} />
    </label>{/if}
  <button type="button" class="yes" disabled={disabled || wrong} onclick={confirm} {@attach inView}>{yes}</button>
  <button type="button" onclick={back}>Cancel</button>
{/if}

<style>
  .note {
    flex-basis: 100%;
    order: 1;
  }
  .danger {
    color: var(--error);
  }
  .yes {
    background: var(--dropped);
    border-color: var(--error);
    font-weight: 600;
  }
</style>
