<script>
  import { onMount } from 'svelte';
  import OpenUrl from './OpenUrl.svelte';
  import { call } from './shared.svelte.js';
  import { open, tabWiki } from './tabs.svelte.js';
  import Statement from './Statement.svelte';
  const wiki = tabWiki();
  // `set(begin, end, updated)` replaces a piece of the text.
  let { comparing = false, title, text, choose, set, close } = $props();
  let item = $state(null);
  let loading = $state(true);
  let find = $state('');
  let found = $state(null);
  let filter = $state('');
  let part = $state('data');
  let v = $state(null);
  let all = $state(false);
  let updated = $state(null);
  async function fetch(id = '') {
    loading = true;
    found = null;
    item = (await call('wd_item', { wiki, title, id })) ?? null;
    loading = false;
    if (!item) {
      find = title;
      await locate();
    }
  }
  async function locate() {
    found = find.trim() ? ((await call('wd_find', { wiki, text: find })) ?? []) : null;
  }
  let base = '';
  async function compare() {
    part = 'compare';
    loading = true;
    base = text;
    v = (await call('wd_compare', { wiki, title, id: item.id, text })) ?? null;
    loading = false;
  }
  async function add(begin = {}) {
    if (!v) v = (await call('wd_compare', { wiki, title, id: item.id, text })) ?? null;
    updated = begin;
  }
  async function ready() {
    updated = null;
    v = null;
    await fetch(item.id);
    if (part === 'compare') await compare();
  }
  onMount(async () => {
    await fetch();
    if (comparing && item) await compare();
  });
  const rows = $derived(
    item?.statements.filter(
      (u) =>
        !filter ||
        `${u.name} ${u.p} ${u.values.map((w) => w.text).join(' ')}`.toLowerCase().includes(filter.toLowerCase()),
    ) ?? [],
  );
  const OUTCOME = {
    same: 'Same',
    different: 'Different',
    only_article: 'Only in the article',
    only_wikidata: 'Only on Wikidata',
    unreadable: 'Check yourself',
  };
  const ORDER = ['different', 'only_wikidata', 'only_article', 'unreadable', 'same'];
  const diffs = $derived(
    (v?.rows ?? [])
      .filter((r) => all || r.outcome !== 'same')
      .toSorted((a, b) => ORDER.indexOf(a.outcome) - ORDER.indexOf(b.outcome)),
  );
  const same = $derived((v?.rows ?? []).filter((r) => r.outcome === 'same').length);
  /** The address in the footnote of a value from Wikidata. */
  const urlOf = (w) => /(?:<ref>\[|=)(https?:[^\s|}\]]+)/.exec(w.footnote ?? '')?.[1];
  const now = (r) => (r.choice.length ? r.choice.map((k) => r.values[k]) : r.values);
  /** Puts one or more values from Wikidata in the infobox, with their footnote. */
  async function over(r, ws) {
    // The place of the infobox is only right for the text that was compared.
    if (text !== base) return compare();
    loading = true;
    const plain = ['commonsMedia', 'url', 'string'].includes(r.datatype);
    const w =
      ws.map((x) => (plain ? x.text : x.wiki)).join(', ') +
      (r.footnote ? (ws.map((x) => x.footnote).find(Boolean) ?? '') : '');
    const old = text.slice(v.begin, v.end);
    const n = await call('template_build', { old, name: v.template, values: [[r.param, w]], block: true });
    if (n === undefined || text !== base) {
      loading = false;
      return;
    }
    set(v.begin, v.end, n);
    setTimeout(compare, 50);
  }
</script>

{#snippet origin(w)}<span class="muted minor">
    {w.when ? `${w.when}. ` : ''}{w.sources ? `Source: ${w.source}` : 'No source'}
  </span>{#if w.ended}
    <span class="muted minor">No longer valid</span>{/if}{/snippet}

<section aria-label="Data from Wikidata">
  <form
    onsubmit={(e) => {
      e.preventDefault();
      locate();
    }}
  >
    {#if item}<strong>
        <button
          type="button"
          class="link"
          title="Open item"
          onclick={() => open('item', { id: item.id }, item.label || item.id)}
        >
          {item.label || item.label_and || item.id}
        </button>
      </strong><span class="muted">{item.description || item.description_and}</span>
    {:else if !loading}<label>Find item<input bind:value={find} /></label><button>Find</button>{/if}
    <span class="space"></span>
    {#if item}<button
        type="button"
        onclick={() => {
          item = null;
          v = null;
          updated = null;
          part = 'data';
          find = title;
          locate();
        }}
      >
        Other item
      </button>{/if}
    <button type="button" onclick={close}>Close</button>
  </form>
  {#if found}<ul>
      {#each found as g}<li>
          <button class="link" onclick={() => fetch(g.id)}>{g.label || g.id}</button>
          <span class="muted">{g.description}</span>
        </li>{:else}<li>Nothing found.</li>{/each}
    </ul>{/if}
  {#if item}
    <div class="parts" role="group" aria-label="Part">
      <button aria-pressed={part === 'data'} onclick={() => (part = 'data')}>Data</button>
      <button aria-pressed={part === 'compare'} onclick={compare}>Compare with the infobox</button>
      <button aria-expanded={!!updated} onclick={() => (updated ? (updated = null) : add())}>Add statement</button>
    </div>
    {#if updated}{#key updated}<Statement
          id={item.id}
          begin={updated}
          sources={v?.sources ?? []}
          {ready}
          close={() => (updated = null)}
        />{/key}{/if}
    {#if part === 'data'}
      <label class="filter">Filter<input bind:value={filter} /></label>
      <dl>
        {#each rows as u (u.p)}<dt title={u.p}>{u.name}</dt>
          <dd>
            {#if u.values.length > 1 && !u.choice.length}<span class="caution let">
                Several values: choose yourself.
              </span>{/if}
            {#each u.values as w, n}<span class="w" class:old={u.choice.length && !u.choice.includes(n)}>
                <button class="value" title="Insert at the cursor" onclick={() => choose(w.wiki)}>
                  {w.text}
                </button>{#if w.footnote}<button
                    class="value"
                    title="Insert with the source as a footnote"
                    onclick={() => choose(w.wiki + w.footnote)}
                  >
                    With footnote
                  </button>{/if}
                {@render origin(w)}
              </span>{/each}
          </dd>{/each}
      </dl>
    {:else if v}
      {#if !v.template}<p>This article has no infobox with fields the app recognises.</p>
      {:else}
        <p class="muted">
          {v.template}. Same: {same}. A difference does not mean Wikidata is right: check the source. {#if same}<button
              class="link"
              onclick={() => (all = !all)}
            >
              {all ? 'Differences only' : 'Show all'}
            </button>{/if}
        </p>
        {#if diffs.length}<table>
            <thead>
              <tr><th scope="col">Field</th><th scope="col">Article</th><th scope="col">Wikidata</th></tr>
            </thead><tbody>
              {#each diffs as r (r.param)}<tr data-outcome={r.outcome}>
                  <th scope="row">{r.label}<br /><span class="muted minor">{OUTCOME[r.outcome]}</span></th>
                  <td>
                    {r.article}{#if r.article}<br /><span class="muted minor">
                        {r.sources.length ? `Source: ${r.sources[0].title || r.sources[0].url}` : 'No source'}
                      </span>{#each r.sources as b}
                        <OpenUrl
                          url={b.url}
                        />{/each}{#if ['different', 'only_article', 'unreadable'].includes(r.outcome)}<br /><button
                          class="minor"
                          disabled={loading}
                          onclick={() => add(r)}
                        >
                          Add to Wikidata
                        </button>{/if}{/if}
                  </td>
                  <td>
                    {#each now(r) as w}<div>
                        {w.text}
                        {@render origin(w)}
                        <OpenUrl url={urlOf(w)} />{#if !r.choice.length && r.outcome !== 'same'}
                          <button class="minor" disabled={loading} onclick={() => over(r, [w])}>
                            Put into the article
                          </button>{/if}
                      </div>{/each}
                    {#if r.choice.length && r.outcome !== 'same'}<button
                        class="minor"
                        disabled={loading}
                        onclick={() => over(r, now(r))}
                      >
                        Put into the article
                      </button>{/if}
                  </td>
                </tr>{/each}
            </tbody>
          </table>{:else}<p>No differences found.</p>{/if}
      {/if}
    {/if}
  {/if}
  {#if loading}<p class="muted">Loading Wikidata</p>{/if}
</section>

<style>
  section {
    margin-top: 10px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
    max-height: 56vh;
    overflow-y: auto;
    flex: none;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  form:has(> strong) {
    align-items: center;
  }
  .space {
    flex: 1;
  }
  .parts {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 9px;
  }
  .parts button {
    padding: 3px 10px;
  }
  .parts [aria-pressed='true'] {
    border-color: var(--accent);
    font-weight: 600;
  }
  ul {
    margin: 8px 0 0;
    padding-inline-start: 20px;
  }
  p {
    margin-top: 7px;
  }
  .filter {
    display: block;
    max-width: 260px;
    margin-top: 8px;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(110px, 190px) 1fr;
    gap: 6px 14px;
    margin: 10px 0 0;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    display: grid;
    gap: 4px;
    justify-items: start;
  }
  .w {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: baseline;
  }
  .old {
    opacity: 0.65;
  }
  .let {
    padding: 0 7px;
    border-radius: 4px;
  }
  .value {
    padding: 0 8px;
    font-size: 14px;
    text-align: start;
    overflow-wrap: anywhere;
  }
  .minor {
    font-size: 13px;
  }
  button.minor {
    padding: 1px 8px;
    margin-top: 3px;
  }
  table {
    border-collapse: collapse;
    width: 100%;
    margin-top: 8px;
  }
  th,
  td {
    text-align: start;
    vertical-align: top;
    padding-block: 6px;
    padding-inline: 0 12px;
    border-top: 1px solid var(--edge);
    overflow-wrap: anywhere;
  }
  thead th {
    border: 0;
  }
  th:first-child {
    width: 24%;
  }
  td {
    width: 38%;
  }
  tr[data-outcome='different'] th {
    border-inline-start: 3px solid var(--error);
    padding-inline-start: 8px;
  }
</style>
