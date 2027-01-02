<script>
  import { invoke } from '@tauri-apps/api/core';
  import { LOCALE } from './i18n.js';
  import { call, shared, say } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import { PHONE } from './phone.js';
  import Confirm from './Confirm.svelte';
  let find = $state('');
  let kind = $state('');
  // null: still loading.
  let rows = $state(null);
  const KIND = {
    page: 'Edit',
    sentence: 'Outdated sentence',
    vandalism: 'Vandalism',
    translation: 'New article',
    wikidata: 'Wikidata',
  };
  let round = 0;
  async function load() {
    const own = ++round,
      r = await call('log', { find, kind });
    // A slow answer to an earlier search comes too late.
    if (own === round) rows = r ?? rows ?? [];
  }
  // What somebody else undid. The newest 200 are enough: each edit is asked about once.
  const name = (r) => `${r.wiki}|${r.rev}`;
  const asked = new Set();
  let undone = $state.raw(new Set());
  let only = $state(false);
  $effect(() => {
    const fresh = (rows ?? []).slice(0, 200).filter((r) => r.rev && !r.reverted && !isItem(r) && !asked.has(name(r)));
    if (!fresh.length) return;
    fresh.forEach((r) => asked.add(name(r)));
    invoke('log_undone', { rows: fresh.map((r) => [r.wiki, r.rev]) }).then(
      (x) => {
        undone = new Set([...undone, ...x.map((y) => y.join('|'))]);
      },
      () => {},
    );
  });
  const byOther = (r) => !r.reverted && undone.has(name(r));
  const others = $derived((rows ?? []).filter(byOther).length);
  const shown = $derived(only && others ? rows.filter(byOther) : rows);
  const isItem = (r) => /^Q\d+$/.test(r.title);
  $effect(() => {
    find;
    kind;
    const h = setTimeout(load, 150);
    return () => clearTimeout(h);
  });
  // Everything that matches, also what is not on the screen.
  let exporting = $state(false);
  async function exportlog() {
    exporting = true;
    const r = await call('log_export', { find, kind });
    exporting = false;
    if (r) say(r);
  }
  async function back(r) {
    const m =
      r.kind === 'vandalism'
        ? await call('vandal_undo', { wiki: r.wiki, rev: r.id })
        : await call(r.kind === 'wikidata' ? 'wd_revert' : r.kind === 'sentence' ? 'sentence_revert' : 'page_revert', {
            id: r.id,
          });
    if (m) say(m);
    await load();
  }
</script>

<section>
  <h2>Log</h2>
  <p class="muted">
    Everything you published from this app. Edits by IABot and messages on talk pages are not included. <button
      class="link"
      onclick={() => open('figures')}
    >
      Edits per week
    </button>
  </p>
  <div class="filter">
    <label>Search in title or summary<input type="search" bind:value={find} /></label>
    <label>
      Type<select bind:value={kind}>
        <option value="">All types</option>{#each Object.entries(KIND) as [k, n]}<option value={k}>{n}</option>{/each}
      </select>
    </label>
    {#if !PHONE && rows?.length}<button disabled={exporting} onclick={exportlog}>Export</button>{/if}
  </div>
  {#if others}<p class="block caution">
      Edits undone by somebody else: {others}
      <button class="link" onclick={() => (only = !only)}>{only ? 'Show everything' : 'Show only these'}</button>
    </p>{/if}
  {#if shared.inst?.testmode && rows?.length}<p class="muted">In test mode you cannot revert.</p>{/if}
  {#if !rows}<p class="muted">Busy</p>
  {:else if rows.length}
    <table>
      <thead>
        <tr>
          <th scope="col">Time</th><th scope="col">Page</th><th scope="col">Summary</th><th scope="col">Type</th><th
            scope="col"
          >
            <span class="hidden">Actions</span>
          </th>
        </tr>
      </thead><tbody>
        {#each shown as r (r.kind + r.wiki + r.id)}<tr>
            <td class="time">{new Date(r.time).toLocaleString(LOCALE, { dateStyle: 'short', timeStyle: 'short' })}</td>
            <td>
              <button
                class="link"
                data-page={isItem(r) ? undefined : r.title}
                data-wiki={r.wiki}
                onclick={() =>
                  isItem(r)
                    ? open('item', { id: r.title }, r.title)
                    : call('open_wiki', { wiki: r.wiki, title: r.title, view: true })}
              >
                {r.title}
              </button>{#if r.wiki}
                <span class="muted">{r.wiki}</span>{/if}
            </td><td>{r.summary}</td><td>{KIND[r.kind]}</td>
            <td class="actions">
              {#if r.rev && !isItem(r)}<button
                  class="link"
                  onclick={() => call('open_wiki', { wiki: r.wiki, title: r.title, diff: r.rev })}
                >
                  View change
                </button>{/if}
              {#if r.reverted}Reverted{:else if byOther(r)}<span class="error">Undone by somebody else</span>
                <button class="link" onclick={() => call('open_wiki', { wiki: r.wiki, title: r.title })}>
                  History
                </button>{:else if ['page', 'sentence', 'wikidata', 'vandalism'].includes(r.kind) && r.rev}<Confirm
                  label="Revert"
                  yes={'Yes, revert'}
                  disabled={shared.inst?.testmode}
                  action={() => back(r)}
                />{/if}
            </td>
          </tr>{/each}
      </tbody>
    </table>
    {#if rows.length === 500}<p class="muted">Only the latest 500. Search to find older ones.</p>{/if}
  {:else}<p>{find || kind ? 'Nothing found.' : 'You have not published anything yet.'}</p>{/if}
</section>

<style>
  section {
    overflow-y: auto;
    flex: 1;
    padding: 18px 26px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
  h2 {
    font-size: 21px;
  }
  .filter {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    margin: 12px 0;
  }
  .filter label:first-child {
    flex: 0 1 420px;
  }
  .filter button {
    align-self: end;
  }
  table {
    border-collapse: collapse;
    width: 100%;
  }
  th,
  td {
    text-align: start;
    vertical-align: top;
    padding-block: 6px;
    padding-inline: 0 12px;
    border-bottom: 1px solid var(--edge);
    overflow-wrap: anywhere;
  }
  th,
  td:nth-child(4) {
    white-space: nowrap;
  }
  td > .muted {
    margin-inline-start: 5px;
  }
  .time {
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  /* A phone: every edit is a block instead of a row. */
  @container screen (max-width: 600px) {
    section {
      padding-inline: 16px;
    }
    table,
    tbody {
      display: block;
    }
    thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
    tr {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      gap: 5px 12px;
      padding-block: 12px;
      border-bottom: 1px solid var(--edge);
    }
    td {
      padding: 0;
      border: 0;
    }
    td:nth-child(2) {
      order: -1;
      font-weight: 600;
    }
    td:nth-child(3) {
      order: 1;
      grid-column: 1 / -1;
    }
    td:nth-child(4) {
      order: 2;
      color: var(--muted);
    }
    .time {
      justify-self: end;
      color: var(--muted);
    }
    .actions {
      order: 3;
    }
  }
  .actions {
    text-align: end;
  }
  .actions :global(button) {
    margin-inline-start: 6px;
  }
</style>
