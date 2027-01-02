<script>
  // What you see in step 4 when there is no page to review: why not, and what you can do. Also while pages are saved without review.
  import { PHONE } from './phone.js';
  import { FILTERS } from './TaskPages.svelte';
  // `auto`: pages are being saved without review. `after` is what the computer does when that is finished.
  // `busy`: proposals are being calculated. `repeat` is the number of pages that can be checked once more.
  let { auto, after = $bindable(), step = $bindable(), shown, tally, total, edits, busy, repeat, view } = $props();
</script>

{#if auto}
  <section class="empty">
    <h2>Saving automatically</h2>
    <p class="muted">You can stop at any time. What was saved is under Published, where you can also revert it.</p>
    {#if !PHONE}<label>
        When this is finished<select bind:value={after}>
          <option value="">Do nothing</option><option value="sleep">Put the computer to sleep</option><option
            value="shutdown"
          >
            Shut down the computer
          </option>
        </select>
      </label>{/if}{#if after}<p class="muted">Keep this tab open, otherwise the computer stays on.</p>{/if}
  </section>
{:else}
  <section class="empty">
    {#if !shown.includes('ready')}<p class="muted">This list is empty.</p>
    {:else if busy}<h2>Calculating proposals</h2>
      <p class="muted">The first one appears here as soon as it is ready.</p>
    {:else if !total}<h2>Nothing to review</h2>
      <p class="muted">Add pages in step 1 and choose in step 2 what should happen.</p>
      <p><button class="main" onclick={() => (step = 'list')}>Get pages</button></p>
    {:else if tally.waiting && !edits}<h2>No edits chosen yet</h2>
      <p class="muted">Choose in step 2 what should happen on these pages.</p>
      <p><button class="main" onclick={() => (step = 'rules')}>Choose edits</button></p>
    {:else if tally.waiting}
      {#if tally.waiting === total}<h2>Nothing calculated yet</h2>{:else}<h2>Everything reviewed so far</h2>{/if}
      <p class="muted">Click Calculate proposals to process the next pages.</p>
    {:else if tally.skipped === total}<h2>No page was changed</h2>
      <p class="muted">All pages were skipped. See why, or change the edits in step 2.</p>
      <p><button class="main" onclick={() => (step = 'rules')}>Choose edits</button></p>
    {:else}<h2>This task is finished</h2>
      <p class="muted">Every page in the list has been handled.</p>{/if}
    {#if repeat && tally.skipped && edits && shown.includes('ready') && !busy}<p class="muted">
        Nothing was changed on the skipped pages. Click Skipped to see why, or Start again to check them once more.
      </p>{/if}
    {#if shown.includes('ready') && !busy && total > (tally.waiting ?? 0)}
      <p class="outcome">
        {#each FILTERS.filter(([k]) => k !== 'ready' && tally[k]) as [k, n]}<button onclick={() => view(k)}>
            {n} ({tally[k]})
          </button>{/each}
      </p>
    {/if}
  </section>
{/if}

<style>
  .outcome {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .empty {
    padding: 44px;
    max-width: 560px;
  }
  .empty h2 {
    font-size: 20px;
    margin-bottom: 6px;
  }
  .empty p {
    margin-top: 8px;
  }
  @container screen (max-width: 600px) {
    .empty {
      padding: 20px 16px;
    }
  }
</style>
