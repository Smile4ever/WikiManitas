<script>
  import { onMount, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { asis } from './i18n.js';
  import { call, say, shared } from './shared.svelte.js';
  import { languageOf } from './wiki.js';
  import { archiveNames, byYear } from './talk.js';
  // Archiving a user talk page by year. First you see which topics go where; nothing is saved before you click.
  let { wiki, title, below, own, busy = $bindable(false), close, done } = $props();
  const found = untrack(() => archiveNames(title, below, languageOf(wiki)));
  let name = $state(found.name);
  let d = $state.raw(null),
    error = $state(''),
    loading = $state(false);
  // The topics that you want to keep on the talk page, by their number.
  let kept = $state([]);
  let gone = false;
  const years = $derived(d ? byYear(d.topics, d.now) : []);
  const chosen = $derived(years.flatMap((y) => y.topics).filter((t) => !kept.includes(t.n)));
  const stay = $derived(d ? d.topics.length - chosen.length : 0);
  const pageOf = (year) => `${title}/${name.trim().replaceAll('%%year%%', year)}`;
  const user = $derived(title.slice(title.indexOf(':') + 1));

  async function load() {
    loading = true;
    error = '';
    try {
      const r = await invoke('talk_years', { wiki, page: title, overview: found.list });
      if (gone) return;
      // What you chose stays, as long as the page is the same.
      if (r.revision !== d?.revision) kept = r.topics.flatMap((t, n) => (t.open ? [n] : []));
      d = r;
    } catch (e) {
      error = String(e);
    }
    loading = false;
  }
  onMount(() => {
    load();
    return () => {
      gone = true;
    };
  });
  const keep = (numbers, on) => {
    kept = on ? [...new Set([...kept, ...numbers])] : kept.filter((n) => !numbers.includes(n));
  };
  async function archive() {
    if (busy || !chosen.length) return;
    busy = true;
    const m = await call('talk_archive', {
      wiki,
      page: title,
      revision: d.revision,
      topics: chosen.map((t) => t.n),
      name,
      overview: d.listed ? found.list : '',
    });
    busy = false;
    if (!m) {
      if (!gone) await load();
      return;
    }
    say(m);
    if (!shared.inst?.testmode && !gone) done();
  }
</script>

<div class="block archive">
  <h3>Archive by year</h3>
  {#if user !== own}<p class="caution note">This is the talk page of {user}. Only archive it if they want that.</p>{/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#if d && !years.length}<p>There is nothing to archive: no topic is from before {asis(String(d.now))}.</p>
  {:else if d}
    <p>
      Each topic goes to the archive of the year of its last comment. Topics from {asis(String(d.now))} and topics without
      a date stay.
    </p>
    <label>Name of the archives<input dir="auto" maxlength="120" bind:value={name} disabled={busy} /></label>
    <p class="muted">%%year%% becomes the year.</p>
    <ul>
      {#each years as y (y.year)}{@const numbers = y.topics.map((t) => t.n)}{@const left = numbers.filter(
          (n) => !kept.includes(n),
        ).length}
        <li>
          <label class="checkrow">
            <input
              type="checkbox"
              checked={left > 0}
              indeterminate={left > 0 && left < numbers.length}
              disabled={busy}
              onchange={(e) => keep(numbers, !e.currentTarget.checked)}
            />
            <span class="year">
              <b dir="auto" title={pageOf(y.year)}>{pageOf(y.year).slice(title.length + 1)}</b>
              <span class="muted">Topics: {left}</span>
              <span class="muted">{below.includes(pageOf(y.year)) ? 'Added at the end of this page' : 'New page'}</span>
            </span>
          </label>
          <details>
            <summary>Show topics</summary>
            {#each y.topics as t (t.n)}
              <label class="checkrow">
                <input
                  type="checkbox"
                  checked={!kept.includes(t.n)}
                  disabled={busy}
                  onchange={(e) => keep([t.n], !e.currentTarget.checked)}
                />
                <span>
                  <span dir="auto">{t.heading}</span>{#if t.open}
                    <span class="muted">
                      A box or table in this topic is not closed. Moving it can change how the pages look.
                    </span>{/if}
                </span>
              </label>
            {/each}
          </details>
        </li>
      {/each}
    </ul>
    <p>Topics that stay on the talk page: {stay}</p>
    <p>
      {#if d.listed}{found.list} gets a link to each new archive.{:else}You find the archives below this talk page,
        under "Archives and other pages below this one".{/if}
    </p>
  {:else if loading}<p class="muted">Loading</p>{/if}
  <p class="buttons">
    {#if years.length}<button
        class="main"
        disabled={busy || loading || !chosen.length || !name.includes('%%year%%')}
        onclick={archive}
      >
        {busy ? 'Archiving' : shared.inst?.testmode ? 'Archive (test)' : 'Archive'}
      </button>{/if}
    {#if error}<button disabled={loading} onclick={load}>Try again</button>{/if}
    <button disabled={busy} onclick={close}>Close</button>
  </p>
</div>

<style>
  .archive {
    display: grid;
    gap: 9px;
  }
  .archive > label {
    max-width: 380px;
  }
  h3 {
    font-size: 16px;
  }
  .note {
    padding: 6px 10px;
    border-radius: 6px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: 1px solid var(--edge);
  }
  li {
    padding-block: 7px;
    border-bottom: 1px solid var(--edge);
  }
  .year {
    display: flex;
    flex-wrap: wrap;
    gap: 0 14px;
  }
  li span,
  li b {
    overflow-wrap: anywhere;
  }
  details {
    margin-block-start: 3px;
    margin-inline-start: 24px;
  }
  summary {
    width: fit-content;
    cursor: pointer;
  }
  details .checkrow {
    padding-block: 2px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 12px;
  }
</style>
