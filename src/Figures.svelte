<script>
  import { LOCALE } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { call, runCommand, shared } from './shared.svelte.js';
  import { open, short } from './tabs.svelte.js';
  import { dateOf } from './remind.js';
  import { arrange, ticks, weeksUntil } from './figures.js';
  // What you did per week, from what the app keeps itself, and what the wikis say if you ask. Only numbers: no goals and no comparison with others.
  const KIND = {
    hand: 'Edits by hand',
    task: 'Tasks',
    five: 'Five small things',
    sentence: 'Outdated sentences',
    vandalism: 'Vandalism',
    translation: 'New article',
    wikidata: 'Wikidata',
    other: 'Other edits',
  };
  const STATE = { there: 'Still there', others: 'Undone by others', own: 'Undone by you', open: 'Not known' };
  let f = $state.raw(null),
    by = $state('kind'),
    many = $state(12),
    at = $state(-1),
    others = $state(true);
  const load = async () => {
    f = (await call('figures')) ?? f;
  };
  /** Once you asked for your other edits, they are brought up to date here. Without an answer you still see until when they are. */
  async function begin() {
    await load();
    if (!f?.fetched || Date.now() - Date.parse(utc(f.fetched)) < 36e5) return;
    try {
      await invoke('figures_fetch', { quiet: true });
      await load();
    } catch {
      /* The button says what is wrong. */
    }
  }
  const utc = (t) => `${t.replace(' ', 'T')}Z`;
  begin();
  async function fetchOthers() {
    await runCommand('figures_fetch', { quiet: false });
    await load();
  }
  async function look() {
    await runCommand('figures_look');
    await load();
  }
  const cells = $derived(f?.cells.filter((c) => others || c.kind !== 'other'));
  const view = $derived(f && arrange(cells, by, weeksUntil(f.week, many)));
  const fate = $derived(
    f && Object.fromEntries(arrange(cells, 'state', weeksUntil(f.week, many)).parts.map((p) => [p.key, p.n])),
  );
  const scale = $derived(view ? ticks(Math.max(...view.rows.map((r) => r.total))) : [0, 1]);
  const top = $derived(scale.at(-1));
  const name = (key) =>
    by === 'kind' ? KIND[key] : by === 'state' ? STATE[key] : key === 'other' ? 'Other wikis' : short(key);
  const number = (n) => n.toLocaleString(LOCALE);
  const day = (d, year) =>
    dateOf(d).toLocaleDateString(LOCALE, { day: 'numeric', month: 'short', ...(year && { year: 'numeric' }) });
  /** Not under every week: they have to fit. */
  const labelled = (i) => (many - 1 - i) % Math.ceil(many / 6) === 0;
  const moment = (t) => new Date(utc(t)).toLocaleString(LOCALE, { dateStyle: 'medium', timeStyle: 'short' });
  const pointed = $derived(view?.rows[at]);
  const said = $derived(
    pointed
      ? [
          `Week of ${day(pointed.week, true)}: ${number(pointed.total)}`,
          ...view.parts.map((p, i) => pointed.parts[i] && `${name(p.key)} ${number(pointed.parts[i])}`).filter(Boolean),
        ].join(' · ')
      : '',
  );
</script>

{#snippet fetching()}<button
    disabled={shared.busy}
    title="Gets the edits you made outside this app, with all your accounts that are in the app, on every Wikimedia wiki. Nothing changes there."
    onclick={fetchOthers}
  >
    Get my other edits
  </button>{/snippet}

<section>
  <h2>Edits per week</h2>
  {#if !f}<p class="muted">Busy</p>
  {:else if !f.cells.length}
    <p>You have not published anything yet.</p>
    <div class="filter">{@render fetching()}</div>
  {:else}
    {#if f.first}<p class="muted">
        What you published from this app since {day(f.first, true)}, counted on this computer. Edits in test mode are
        not included.
      </p>{/if}
    {#if f.fetched}<p class="muted">Your other edits come from the wikis themselves, until {moment(f.fetched)}.</p>{/if}
    {#if f.first && f.first < f.whole}<p class="muted">
        Before {day(f.whole, true)} the app kept only the last edit by hand of each page, so those weeks can show too few.
      </p>{/if}
    <div class="filter">
      <label>
        Period<select bind:value={many} onchange={() => (at = -1)}>
          {#each [12, 26, 52] as n}<option value={n}>{`Last ${n} weeks`}</option>{/each}
        </select>
      </label>
      <label>
        Show<select bind:value={by}>
          <option value="kind">Kind of edit</option><option value="wiki">Per wiki</option><option value="state">
            Still there or undone
          </option>
        </select>
      </label>
      <button
        disabled={shared.busy}
        title="Asks the wikis which of your edits were undone. Nothing changes there."
        onclick={look}
      >
        Look up what was undone
      </button>
      {@render fetching()}
      <button onclick={() => open('log')}>Log</button>
      {#if f.cells.some((c) => c.kind === 'other')}<label class="tick">
          <input type="checkbox" bind:checked={others} onchange={() => (at = -1)} /> Include other edits
        </label>{/if}
    </div>
    <p>
      {'Total'}: {number(view.total)}{#each Object.entries(STATE) as [k, n] (k)}{' · '}{n}: {number(
          fate[k] ?? 0,
        )}{/each}
    </p>
    {#if view.total}
      <figure>
        <figcaption class="hidden">The same numbers are in the table below.</figcaption>
        {#if view.parts.length > 1}<ul class="legend">
            {#each view.parts as p (p.key)}<li><span class="swatch c{p.colour}"></span>{name(p.key)}</li>{/each}
          </ul>{/if}
        <div class="chart" aria-hidden="true" onpointerleave={() => (at = -1)}>
          <div class="scale">
            {#each scale as t}<span style:bottom="{(t / top) * 100}%">{number(t)}</span>{/each}
          </div>
          <div class="plot">
            {#each scale as t}<span class="line" class:base={!t} style:bottom="{(t / top) * 100}%"></span>{/each}
            {#each view.rows as r, i (r.week)}<div
                class="week"
                class:on={at === i}
                onpointerenter={() => (at = i)}
                onpointerdown={() => (at = i)}
              >
                <div class="stack" style:height="{(r.total / top) * 100}%">
                  {#each view.parts as p, k (p.key)}{#if r.parts[k]}<span
                        class="c{p.colour}"
                        style:flex-grow={r.parts[k]}
                      ></span>{/if}{/each}
                </div>
                {#if labelled(i)}<span class="day">{day(r.week)}</span>{/if}
              </div>{/each}
          </div>
        </div>
        <p class="said muted" aria-hidden="true">{said || 'Point at a week to see its numbers.'}</p>
      </figure>
    {:else}<p>No edits in this period.</p>{/if}
    <div class="wide">
      <table>
        <thead>
          <tr>
            <th scope="col">Week of</th>{#each view.parts as p (p.key)}<th scope="col">{name(p.key)}</th>{/each}<th
              scope="col"
            >
              Total
            </th>
          </tr>
        </thead>
        <tbody>
          {#each view.rows.toReversed() as r (r.week)}<tr>
              <th scope="row">{day(r.week, true)}</th>{#each r.parts as n}<td>{number(n)}</td>{/each}<td>
                {number(r.total)}
              </td>
            </tr>{/each}
        </tbody>
        <tfoot>
          <tr>
            <th scope="row">Total</th>{#each view.parts as p (p.key)}<td>{number(p.n)}</td>{/each}<td>
              {number(view.total)}
            </td>
          </tr>
        </tfoot>
      </table>
    </div>
  {/if}
</section>

<style>
  section {
    overflow-y: auto;
    flex: 1;
    padding: 18px 26px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
    --c0: light-dark(#257de0, #338ced);
    --c1: light-dark(#f47230, #e76624);
    --c2: light-dark(#00b894, #00a888);
    --c3: light-dark(#f2a600, #d28e05);
    --c4: light-dark(#ee7fac, #e24d8b);
    --c5: light-dark(#008a17, #0aac23);
    --c6: light-dark(#6a4ce2, #9887ef);
    --rest: light-dark(#9aa4a9, #6b767b);
  }
  section > :global(*) {
    max-width: 900px;
  }
  h2 {
    font-size: 21px;
  }
  p {
    margin-top: 6px;
  }
  .filter {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    align-items: end;
    margin: 12px 0;
  }
  .tick {
    align-self: center;
  }
  .filter select {
    width: auto;
    display: block;
  }
  figure {
    margin: 14px 0 0;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    list-style: none;
    margin: 0 0 12px;
    padding: 0;
  }
  .swatch {
    display: inline-block;
    width: 11px;
    height: 11px;
    border-radius: 3px;
    margin-inline-end: 6px;
  }
  .c0 {
    background: var(--c0);
  }
  .c1 {
    background: var(--c1);
  }
  .c2 {
    background: var(--c2);
  }
  .c3 {
    background: var(--c3);
  }
  .c4 {
    background: var(--c4);
  }
  .c5 {
    background: var(--c5);
  }
  .c6 {
    background: var(--c6);
  }
  .crest {
    background: var(--rest);
  }
  .swatch,
  .stack span {
    forced-color-adjust: none;
  }
  .chart {
    display: flex;
    gap: 8px;
    height: 220px;
    padding: 8px 0 24px;
  }
  .scale {
    position: relative;
    flex: none;
    width: 46px;
    color: var(--muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
  .scale span {
    position: absolute;
    inset-inline-end: 0;
    transform: translateY(50%);
  }
  .plot {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
  }
  .line {
    position: absolute;
    inset-inline: 0;
    height: 1px;
    background: var(--edge);
  }
  .base {
    background: var(--muted);
  }
  .week {
    position: relative;
    flex: 1 1 0;
    min-width: 0;
    display: flex;
    justify-content: center;
    align-items: flex-end;
    padding-inline: 1px;
  }
  .week.on {
    background: var(--choose);
  }
  /* The first part is at the bottom, with a little space between the parts. */
  .stack {
    position: relative;
    width: 100%;
    max-width: 24px;
    display: flex;
    flex-direction: column-reverse;
    gap: 2px;
    border-radius: 4px 4px 0 0;
    overflow: hidden;
  }
  .stack span {
    flex-basis: 0;
    min-height: 1px;
  }
  .day {
    position: absolute;
    top: 100%;
    margin-top: 4px;
    white-space: nowrap;
    color: var(--muted);
    font-size: 12px;
  }
  .said {
    min-height: 1.5em;
  }
  .wide {
    overflow-x: auto;
    margin-top: 12px;
  }
  table {
    border-collapse: collapse;
  }
  th,
  td {
    padding-block: 5px;
    padding-inline: 0 18px;
    border-bottom: 1px solid var(--edge);
    text-align: end;
    font-variant-numeric: tabular-nums;
  }
  th:first-child {
    text-align: start;
    white-space: nowrap;
    font-weight: inherit;
  }
  tfoot {
    font-weight: 600;
  }
  @container screen (max-width: 600px) {
    section {
      padding-inline: 16px;
    }
  }
</style>
