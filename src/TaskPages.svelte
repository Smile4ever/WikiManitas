<script module>
  /** What can have happened to a page of a task, and what that is called. */
  export const FILTERS = [
    ['ready', 'To review'],
    ['trial', 'Approved (test)'],
    ['published', 'Published'],
    ['reverted', 'Reverted'],
    ['rejected', 'Rejected'],
    ['skipped', 'Skipped'],
    ['error', 'Error'],
  ];
  const nameOf = (status) => FILTERS.find(([k]) => k === status)?.[1] ?? '';
</script>

<script>
  // The pages of a task, beside the page that you review.
  import Confirm from './Confirm.svelte';
  import { tm } from './i18n.js';
  import { shared } from './shared.svelte.js';
  // `shown` are the statuses you ticked and `statuses` the same in a fixed order. `seen` are the pages that fit your search, of all `rows`.
  // `causes` are the parts of the task that changed something, and `cause` the one you chose. `redo` are the statuses that can be calculated once more.
  // `group` and `inGroups` are about identical changes. `rejected` is what you rejected last. The functions are in Workbench.svelte.
  let {
    taskId,
    tally,
    shown,
    statuses,
    rows,
    seen,
    chosen,
    find = $bindable(),
    long,
    inList,
    causes,
    cause,
    group,
    inGroups,
    auto,
    trial,
    redo,
    rejected,
    tickStatus,
    byCause,
    search,
    pick,
    toGroups,
    again,
    putBack,
    revertAll,
  } = $props();
</script>

<nav aria-label="Pages">
  {#if group}<p class="all"><button onclick={toGroups}>Back to the groups</button></p>{:else}
    <div class="show" role="group" aria-label="Show">
      <span class="muted">Show</span>
      {#each FILTERS.filter(([k]) => k === 'ready' || shown.includes(k) || tally[k]) as [k, n] (k)}<label
          class="checkrow"
        >
          <input
            type="checkbox"
            value={k}
            checked={shown.includes(k)}
            onchange={(e) => tickStatus(k, e.currentTarget.checked)}
          /> <span>{n} ({tally[k] ?? 0})</span>
        </label>{/each}
    </div>
    {#if causes.length > 1 || cause}<label class="by">
        <span class="muted">Changed by</span><select value={cause} onchange={(e) => byCause(e.currentTarget.value)}>
          <option value="">All rules and parts</option>{#each causes as [c, n] (c)}<option value={c}>
              {tm(c)} ({n})
            </option>{/each}
        </select>
      </label>{/if}
    {#if shown.includes('ready') && (tally.ready > 1 || inGroups) && !auto}<p class="all">
        <button aria-pressed={inGroups} onclick={() => (inGroups ? pick(chosen) : toGroups())}>
          Group identical changes
        </button>
      </p>{/if}
  {/if}
  {#if redo.length && !cause && !group}<p class="all">
      {#key redo.join()}<Confirm
          label={`Recalculate all (${redo.reduce((n, k) => n + tally[k], 0)})`}
          yes={'Yes, put them back in the queue'}
          disabled={shared.busy || !!shared.scheduled}
          action={again}
        />{/key}
    </p>{/if}
  {#if rows.length > 8 || find}<input
      class="find"
      aria-label="Search in these pages"
      placeholder="Search in these pages"
      bind:value={find}
      oninput={search}
    />{/if}
  {#if long && !find}<p class="all muted">{rows.length} of {inList}</p>{/if}
  <ul>
    {#each seen as r (r.id)}
      <li>
        <button class="row" data-page={r.title} aria-current={!inGroups && r.id === chosen} onclick={() => pick(r.id)}>
          <strong dir="auto">{r.title}</strong><span class="muted">
            {statuses.length > 1 ? nameOf(r.status) + '. ' : ''}{trial?.open.includes(r.id)
              ? 'Trial' + '. '
              : ''}{r.draft ? 'Draft. ' : ''}{r.warn ? 'Attention. ' : ''}{r.dp_count
              ? `${r.dp_count} ${r.dp_count === 1 ? 'disambiguation link' : 'disambiguation links'}. `
              : ''}{r.actions.join('; ') || tm(r.reason)}
          </span>
        </button>
      </li>
    {/each}
  </ul>
  {#if rejected}<p class="passed">
      <button title={rejected.title} onclick={putBack}>Put back: {rejected.title}</button>
    </p>{/if}
  <!-- Below the list, away from what you click all the time. One page has its own button; a search would hide what else is reverted. -->
  {#if shown.includes('published') && tally.published > 1 && !find && !cause && !group}<div class="all undo">
      {#key taskId}<Confirm
          danger
          label={`Revert everything (${tally.published})`}
          yes={`Yes: revert all ${tally.published} on Wikipedia`}
          typed={tally.published}
          disabled={shared.busy || !!shared.scheduled || shared.inst?.testmode}
          action={revertAll}
        />{/key}
    </div>{/if}
</nav>

<style>
  .find {
    margin: 0 9px 8px;
    width: auto;
    font-size: 13px;
    padding: 5px 9px;
  }
  .all {
    padding: 6px 9px;
    display: grid;
    gap: 6px;
    font-size: 14px;
  }
  .passed {
    padding: 6px;
    border-top: 1px solid var(--edge);
  }
  .passed button {
    width: 100%;
    text-align: start;
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  nav {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-inline-end: 1px solid var(--edge);
  }
  .show {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    padding: 9px 12px;
    font-size: 13px;
  }
  .show > .muted {
    flex-basis: 100%;
  }
  .show label {
    gap: 6px;
  }
  .all button[aria-pressed='true'] {
    border-color: var(--accent);
    font-weight: 600;
  }
  .by {
    display: grid;
    gap: 4px;
    padding: 0 9px 8px;
    font-size: 13px;
  }
  .by select {
    width: 100%;
    min-width: 0;
  }
  .undo {
    border-top: 1px solid var(--edge);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 6px 12px;
    overflow-y: auto;
    flex: 1;
  }
  .row {
    width: 100%;
    text-align: start;
    border-color: transparent;
    background: none;
    display: flex;
    flex-direction: column;
    padding: 6px 10px;
  }
  .row span {
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row[aria-current='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
</style>
