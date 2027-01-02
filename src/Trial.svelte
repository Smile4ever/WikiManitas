<script>
  import Confirm from './Confirm.svelte';
  import { reviewed, verdict } from './trial.js';
  // A trial before saving automatically: asks for the number of pages, says how far you are, and what came of it.
  let {
    trial,
    dirty,
    rest,
    disabled,
    noneWaiting,
    asking = $bindable(),
    start,
    show,
    look,
    save,
    yes,
    note,
    close,
  } = $props();
  let size = $state(10);
  const says = $derived(verdict(trial, dirty));
  const count = $derived(trial && reviewed(trial));
</script>

<section class="trial" aria-label="Trial">
  {#if asking}
    <form
      onsubmit={(e) => {
        e.preventDefault();
        start(size || 10);
      }}
    >
      <label>
        Pages in the trial<input type="number" min="1" max="100" bind:value={size} {@attach (el) => el.focus()} />
      </label>
      <button class="main" disabled={disabled || noneWaiting}>Start trial</button><button
        type="button"
        onclick={() => (asking = false)}
      >
        Cancel
      </button>
    </form>
    <p class="muted">
      The app chooses these pages at random from the ones that wait. Review them as usual, then decide whether the rest
      can be saved automatically.
    </p>
  {:else if says === 'old'}
    <p>The edits have changed since the trial, so it no longer counts.</p>
    <p class="row">
      <button onclick={() => (asking = true)}>Start trial</button><button onclick={close}>Close</button>
    </p>
  {:else if says === 'open'}
    <p class="row">
      <strong>Trial: {count[0]} of {count[1]} reviewed</strong><button onclick={() => show(trial.open[0])}>
        Next page of the trial
      </button><button onclick={close}>End trial</button>
    </p>
  {:else if says}
    <p>
      <strong>Trial finished.</strong>
      <span>Right at once: {trial.right}. Changed: {trial.changed}. Rejected: {trial.wrong}.</span>
    </p>
    {#if says === 'look'}<p class="caution">
        Not everything was right. Look at the edits in step 2 first: the same mistake can be on the other pages.
      </p>{/if}
    <div class="row">
      {#if says === 'look'}<button class="main" onclick={look}>Look at the edits</button>{/if}
      {#if rest}<Confirm label="Save the rest automatically" {yes} {note} {disabled} action={save} />{/if}<button
        onclick={close}
      >
        Close
      </button>
    </div>
  {/if}
</section>

<style>
  .trial {
    display: grid;
    gap: 7px;
    padding: 9px 14px;
    border-top: 1px solid var(--accent);
    background: var(--choose);
    font-size: 14px;
  }
  form,
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  input {
    width: 84px;
  }
  .caution {
    padding: 4px 8px;
    border-radius: 6px;
  }
</style>
