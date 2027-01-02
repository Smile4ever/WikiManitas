<script>
  import { onMount, tick, untrack } from 'svelte';
  import { call, shared, say } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import { language } from './i18n.js';
  import ClaimEditor from './ClaimEditor.svelte';
  import Confirm from './Confirm.svelte';
  // A whole item of Wikidata. Every change is an edit of its own, so that you can revert it by itself.
  let { tab: given } = $props();
  const tab = untrack(() => given);
  // What you typed belongs to the tab: names per language, one statement and one link to a wiki.
  untrack(() => {
    tab.s.names ??= {};
    tab.s.extra ??= [];
    tab.s.edit ??= null;
    tab.s.link ??= null;
  });
  let w = $state.raw(null);
  let loading = $state(true);
  let busy = $state(false);
  let filter = $state('');
  let every = $state(false);
  let code = $state('');
  let long = $state([]);
  let pages = $state(untrack(() => !!tab.s.link));
  const MOST = 10;
  async function load() {
    loading = true;
    const r = await call('wd_whole', { wiki: tab.wiki, id: tab.s.id, language });
    loading = false;
    if (!r) return;
    // A merged item goes on under another number.
    w = r;
    tab.s.id = r.id;
    tab.name = r.label || r.id;
  }
  onMount(load);

  const test = $derived(shared.inst?.testmode);
  /** Runs one change. In test mode nothing changed, so what you typed stays. */
  async function change(cmd, args, done) {
    busy = true;
    const m = await call(cmd, { id: tab.s.id, ...args });
    busy = false;
    if (!m) return;
    if (!test) {
      done?.();
      await load();
    }
    say(m);
  }

  const codes = $derived([
    ...new Set([
      ...(w ? [w.home] : []),
      language,
      'en',
      'mul',
      ...tab.s.extra,
      ...Object.keys(tab.s.names),
      ...(every ? (w?.names.map((n) => n.language) ?? []) : []),
    ]),
  ]);
  const had = (l) => w.names.find((n) => n.language === l) ?? { language: l, label: '', description: '', aliases: [] };
  const shown = (l) =>
    tab.s.names[l] ?? { label: had(l).label, description: had(l).description, aliases: had(l).aliases.join(' | ') };
  const type = (l, k, v) => (tab.s.names[l] = { ...shown(l), [k]: v });
  const list = (s) =>
    s
      .split('|')
      .map((x) => x.trim())
      .filter(Boolean);
  /** A name can have a | in it: names that you did not touch stay as they are. */
  const aliases = (l) =>
    tab.s.names[l].aliases === had(l).aliases.join(' | ') ? had(l).aliases : list(tab.s.names[l].aliases);
  function changed(l) {
    const n = tab.s.names[l],
      h = had(l);
    return (
      n &&
      (n.label.trim() !== h.label ||
        n.description.trim() !== h.description ||
        aliases(l).join('|') !== h.aliases.join('|'))
    );
  }
  const saveNames = (l) =>
    change(
      'wd_names',
      { was: had(l), now: { ...tab.s.names[l], aliases: aliases(l), language: l } },
      () => delete tab.s.names[l],
    );
  function addLanguage(e) {
    e.preventDefault();
    const l = code.trim().toLowerCase();
    if (l && !codes.includes(l)) tab.s.extra.push(l);
    code = '';
  }

  const words = (c) => [c.main, ...c.qualifiers].map((s) => `${s.name} ${s.text}`).join(' ');
  const fits = (g) =>
    !filter.trim() ||
    `${g.name} ${g.p} ${g.claims.map(words).join(' ')}`.toLowerCase().includes(filter.trim().toLowerCase());
  const groups = $derived((w?.groups ?? []).filter(fits));
  const facts = $derived(groups.filter((g) => g.datatype !== 'external-id')),
    identifiers = $derived(groups.filter((g) => g.datatype === 'external-id'));
  const input = (s) => ({ ...s, keep: s.hash });
  // A statement that you are typing is never replaced by another one.
  let began = $state(untrack(() => (tab.s.edit ? '' : null)));
  function free() {
    if (!tab.s.edit || JSON.stringify(tab.s.edit) === began) return true;
    say('First save or cancel the statement that you are editing.', true);
    return false;
  }
  function edit(c) {
    if (!free()) return;
    tab.s.edit = {
      claim: c.id,
      mark: c.mark,
      main: input(c.main),
      rank: c.rank,
      qualifiers: c.qualifiers.map(input),
      references: c.references.map((r) => r.map(input)),
    };
    began = JSON.stringify(tab.s.edit);
  }
  const visible = $derived(
    groups.some((g) =>
      (long.includes(g.p) ? g.claims : g.claims.slice(0, MOST)).some((c) => c.id === tab.s.edit?.claim),
    ),
  );
  let top = $state();
  async function add(g) {
    if (!free()) return;
    tab.s.edit = {
      claim: '',
      mark: '',
      main: g
        ? {
            p: g.p,
            name: g.name,
            datatype: g.datatype,
            kind: 'value',
            input: '',
            label: '',
            language: '',
            unit: '',
            unit_name: '',
            julian: null,
            editable: true,
            keep: '',
            text: '',
          }
        : null,
      rank: 'normal',
      qualifiers: [],
      references: [],
    };
    began = JSON.stringify(tab.s.edit);
    await tick();
    top?.scrollIntoView({ block: 'nearest' });
    top?.querySelector('input')?.focus();
  }
  const RANK = { preferred: 'Preferred', deprecated: 'Deprecated' };
  const EMPTY = { somevalue: 'Unknown value', novalue: 'No value' };
</script>

{#snippet value(s)}{#if s.kind !== 'value'}<em>
      {EMPTY[s.kind]}
    </em>{:else if s.datatype === 'wikibase-item' && s.input}<button
      class="link"
      onclick={() => open('item', { id: s.input }, s.text)}
    >
      {s.text}
    </button>{:else if s.datatype === 'url'}<button class="link" onclick={() => call('open_web', { url: s.input })}>
      {s.text}
    </button>{:else}<span>{s.text}</span>{/if}{#if s.datatype === 'monolingualtext' && s.language}
    <span class="muted small">({s.language})</span>{/if}{/snippet}

{#snippet group(g)}
  <dt title={g.p}>{g.name}</dt>
  <dd>
    {#each long.includes(g.p) ? g.claims : g.claims.slice(0, MOST) as c (c.id)}
      {#if tab.s.edit?.claim === c.id}<ClaimEditor
          id={tab.s.id}
          bind:edit={tab.s.edit}
          saved={() => {
            tab.s.edit = null;
            load();
          }}
          close={() => (tab.s.edit = null)}
        />
      {:else}<div class="claim" data-rank={c.rank}>
          <div class="what">
            {@render value(c.main)}{#if RANK[c.rank]}<span class="mark">{RANK[c.rank]}</span>{/if}
            {#each c.qualifiers as q}<div class="small">
                <span class="muted">{q.name}:</span>
                {@render value(q)}
              </div>{/each}
            {#if c.references.length}<details class="small">
                <summary>Sources ({c.references.length})</summary>{#each c.references as r}<div class="source">
                    {#each r as s}<div><span class="muted">{s.name}:</span> {@render value(s)}</div>{/each}
                  </div>{/each}
              </details>
            {:else if g.datatype !== 'external-id'}<div class="small muted">No source</div>{/if}
          </div>
          <div class="do">
            <button disabled={busy} aria-label="Edit {g.name}: {c.main.text}" onclick={() => edit(c)}>Edit</button>
            <Confirm
              label="Remove"
              yes="Yes, remove"
              disabled={busy}
              action={() => change('wd_claim_remove', { claim: c.id, seen: c.mark })}
            />
          </div>
        </div>{/if}
    {/each}
    <div class="under">
      {#if g.claims.length > MOST && !long.includes(g.p)}<button class="link small" onclick={() => long.push(g.p)}>
          Show all ({g.claims.length})
        </button>{/if}
      <button class="link small" onclick={() => add(g)}>Add value</button>
    </div>
  </dd>
{/snippet}

<section>
  {#if w}
    <header>
      <div>
        <h2>{w.label || w.id}</h2>
        <p class="muted">{w.id}{w.description ? `: ${w.description}` : ''}</p>
      </div>
      <div class="buttons">
        <button disabled={loading} onclick={load}>Load again</button><button
          onclick={() => call('open_source', { language: '', rev: 0, wikidata: w.id })}
        >
          Open on Wikidata
        </button>
      </div>
    </header>

    <h3>Names</h3>
    <table>
      <thead>
        <tr>
          <th scope="col">Language</th><th scope="col">Label</th><th scope="col">Description</th><th scope="col">
            Also known as
          </th><th scope="col"><span class="hidden">Actions</span></th>
        </tr>
      </thead><tbody>
        {#each codes as l (l)}<tr>
            <th scope="row" title={l === 'mul' ? 'For every language that has no label of its own' : ''}>
              {l === 'mul' ? 'All languages' : l}
            </th>
            <td>
              <input
                aria-label="Label ({l})"
                value={shown(l).label}
                oninput={(e) => type(l, 'label', e.currentTarget.value)}
                class:updated={changed(l)}
                maxlength="250"
                lang={l}
                dir="auto"
              />
            </td>
            <td>
              {#if l !== 'mul'}<input
                  aria-label="Description ({l})"
                  value={shown(l).description}
                  oninput={(e) => type(l, 'description', e.currentTarget.value)}
                  class:updated={changed(l)}
                  maxlength="250"
                  lang={l}
                  dir="auto"
                />{/if}
            </td>
            <td>
              <input
                aria-label="Also known as ({l})"
                value={shown(l).aliases}
                oninput={(e) => type(l, 'aliases', e.currentTarget.value)}
                class:updated={changed(l)}
                title="Put | between two names"
                lang={l}
                dir="auto"
              />
            </td>
            <td>
              {#if changed(l)}<button class="main" disabled={busy} onclick={() => saveNames(l)}>
                  {test ? 'Save (test)' : 'Save'}
                </button>{/if}
            </td>
          </tr>{/each}
      </tbody>
    </table>
    <form class="line" onsubmit={addLanguage}>
      <label>Language code<input bind:value={code} placeholder="fr" spellcheck="false" /></label><button
        disabled={!code.trim()}
      >
        Add language
      </button>
      {#if w.names.length > codes.length || every}<button type="button" onclick={() => (every = !every)}>
          {every ? 'Show fewer languages' : `Show all languages (${w.names.length})`}
        </button>{/if}
    </form>

    <h3>Statements</h3>
    <div class="line">
      <label>Filter<input bind:value={filter} /></label><button onclick={() => add()}>Add statement</button>
    </div>
    <div bind:this={top}>
      {#if tab.s.edit && !visible}<ClaimEditor
          id={tab.s.id}
          bind:edit={tab.s.edit}
          saved={() => {
            tab.s.edit = null;
            load();
          }}
          close={() => (tab.s.edit = null)}
        />{/if}
    </div>
    <dl>
      {#each facts as g (g.p)}{@render group(g)}{/each}
    </dl>
    {#if !facts.length}<p class="muted">Nothing found.</p>{/if}
    {#if identifiers.length}<details class="fold" open={!!filter.trim()}>
        <summary>Identifiers ({identifiers.length})</summary>
        <dl>
          {#each identifiers as g (g.p)}{@render group(g)}{/each}
        </dl>
      </details>{/if}

    <details class="fold" bind:open={pages}>
      <summary>Pages on wikis ({w.links.length})</summary>
      <table class="links">
        <tbody>
          {#each w.links as k (k.site)}<tr>
              <th scope="row">{k.site}</th><td>
                <button class="link" onclick={() => call('open_web', { url: k.url })}>{k.title}</button>
              </td>
              <td>
                <button
                  disabled={busy}
                  aria-label="Edit {k.site}"
                  onclick={() => (tab.s.link = { site: k.site, title: k.title, was: k.title })}
                >
                  Edit
                </button>
                <Confirm
                  label="Remove"
                  yes="Yes, remove"
                  disabled={busy}
                  action={() => change('wd_link', { site: k.site, title: '', was: k.title })}
                />
              </td>
            </tr>{/each}
        </tbody>
      </table>
      {#if tab.s.link}<form
          class="line"
          onsubmit={(e) => {
            e.preventDefault();
            change(
              'wd_link',
              { ...tab.s.link, was: w.links.find((k) => k.site === tab.s.link.site.trim())?.title ?? '' },
              () => (tab.s.link = null),
            );
          }}
        >
          <label>
            Wiki<input
              bind:value={tab.s.link.site}
              placeholder="enwiki"
              readonly={!!tab.s.link.was}
              spellcheck="false"
            />
          </label><label>Title of the page<input bind:value={tab.s.link.title} /></label>
          <button class="main" disabled={busy || !tab.s.link.site.trim() || !tab.s.link.title.trim()}>
            {test ? 'Save (test)' : 'Save'}
          </button><button type="button" onclick={() => (tab.s.link = null)}>Cancel</button>
        </form>
      {:else}<p><button onclick={() => (tab.s.link = { site: '', title: '', was: '' })}>Add page</button></p>{/if}
    </details>
  {:else if loading}<p class="muted">Loading Wikidata</p>
  {:else}<p><button onclick={load}>Try again</button></p>{/if}
</section>

<style>
  section {
    overflow-y: auto;
    flex: 1;
    padding: 14px 20px 24px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
    container-type: inline-size;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 8px 20px;
    align-items: start;
  }
  header p {
    margin: 2px 0 0;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  h2 {
    font-size: 21px;
  }
  h3 {
    font-size: 16px;
    margin: 18px 0 6px;
  }
  table {
    border-collapse: collapse;
    width: 100%;
  }
  th,
  td {
    text-align: start;
    vertical-align: middle;
    padding-block: 4px;
    padding-inline: 0 10px;
  }
  tbody th {
    font-weight: 400;
    color: var(--muted);
    white-space: nowrap;
  }
  .links {
    width: auto;
  }
  .links td:nth-child(2) {
    overflow-wrap: anywhere;
  }
  .updated {
    border-color: var(--accent);
    background: var(--choose);
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
    margin-block: 8px;
  }
  .line label {
    flex: 0 1 220px;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(110px, 210px) minmax(0, 1fr);
    margin: 10px 0 0;
  }
  dt,
  dd {
    border-top: 1px solid var(--edge);
    padding-block: 7px;
    margin: 0;
  }
  dt {
    padding-inline-end: 14px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  dd {
    display: grid;
    gap: 7px;
  }
  .claim {
    display: flex;
    gap: 12px;
    justify-content: space-between;
    align-items: start;
  }
  .what {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .claim[data-rank='deprecated'] .what {
    opacity: 0.65;
  }
  .mark {
    margin-inline-start: 8px;
    font-size: 12px;
    padding: 0 6px;
    border: 1px solid var(--edge);
    border-radius: 4px;
  }
  .do {
    flex: none;
    max-width: 45%;
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    justify-content: end;
  }
  .do :global(button),
  .links :global(td button:not(.link)) {
    padding: 1px 8px;
    font-size: 13px;
  }
  .small {
    font-size: 13px;
  }
  .source {
    margin: 4px 0 4px 14px;
  }
  .under {
    display: flex;
    gap: 14px;
  }
  button.link {
    text-align: start;
    overflow-wrap: anywhere;
  }
  .fold {
    margin-top: 16px;
  }
  .fold > summary {
    font-size: 16px;
    font-weight: 600;
    cursor: pointer;
  }
  @container (max-width: 640px) {
    dl {
      grid-template-columns: 1fr;
    }
    dd {
      border: 0;
      padding-top: 0;
    }
    table:not(.links) tr {
      display: grid;
      padding-block: 6px;
      border-top: 1px solid var(--edge);
    }
    table:not(.links) thead {
      display: none;
    }
  }
</style>
