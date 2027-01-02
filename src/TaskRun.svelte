<script>
  // Step 3 of a task: start it yourself, or give it a schedule.
  import Confirm from './Confirm.svelte';
  import PagesPerRound from './PagesPerRound.svelte';
  import { PHONE } from './phone.js';
  import { shared } from './shared.svelte.js';
  // `alone`: this task may save without review. `busy`: this task is at work now. `repeat` is the number of pages that can be checked once more.
  // `againButton`, `trialForm` and `plan` are pieces of the screen from Workbench.svelte, which step 4 partly has too.
  let {
    taskId,
    edits,
    total,
    tally,
    ai,
    alone,
    busy,
    calculating,
    repeat,
    autoNote,
    target = $bindable(),
    trying = $bindable(),
    step = $bindable(),
    preparing,
    autosave,
    againButton,
    trialForm,
    plan,
  } = $props();
</script>

<div class="role run">
  {#if !edits}
    <h3>No edits chosen yet</h3>
    <p class="muted">Choose in step 2 what should happen on these pages.</p>
    <p><button class="main" onclick={() => (step = 'rules')}>Choose edits</button></p>
  {:else}
    <section class="self">
      <h3>Start it yourself</h3>
      {#if !total}<p class="muted">This task has no pages yet.</p>
        <p><button class="main" onclick={() => (step = 'list')}>Get pages</button></p>
      {:else}
        <p class="muted">First you get proposals. Nothing is published until you approve it.</p>
        <p class="row-of">
          {#if repeat && !busy}{@render againButton()}{:else}<button
              class="main"
              disabled={shared.busy || !!shared.scheduled || !tally.waiting}
              onclick={() => preparing()}
            >
              Calculate proposals
            </button>{/if}
          <PagesPerRound bind:target {ai} waiting={tally.waiting ?? 0} />
        </p>
        {#if alone}<div class="row-of">
            {#key taskId}<Confirm
                label="Save automatically"
                yes={shared.inst?.testmode
                  ? `Yes: approve up to ${target} pages in test mode`
                  : `Yes: save up to ${target} pages without review`}
                note={autoNote}
                disabled={shared.busy || !!shared.scheduled || !(tally.waiting || tally.ready)}
                action={() => autosave()}
              />{/key}
            <button
              aria-expanded={trying}
              disabled={shared.busy || !!shared.scheduled || !tally.waiting}
              onclick={() => (trying = !trying)}
            >
              Trial first
            </button>
          </div>
          {#if trying && !busy && !calculating}{@render trialForm()}{/if}{/if}
      {/if}
    </section>
    {#if !PHONE}{@render plan()}{/if}
  {/if}
</div>

<style>
  .role {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border-top: 1px solid var(--edge);
  }
  .run {
    padding: 18px 26px 28px;
  }
  .run > :global(*) {
    max-width: 860px;
  }
  .run h3 {
    font-size: 16px;
  }
  .run p {
    margin-top: 6px;
  }
  .self {
    display: grid;
    gap: 8px;
    margin-bottom: 26px;
    padding-bottom: 22px;
    border-bottom: 1px solid var(--edge);
  }
  .row-of {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
  }
  @container screen (max-width: 600px) {
    .run {
      padding: 20px 16px;
    }
  }
</style>
