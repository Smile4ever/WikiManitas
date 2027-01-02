<script>
  import { onMount, tick, untrack } from 'svelte';
  import { aiOn, shared, say, call } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import { language } from './i18n.js';
  import { languageOf } from './wiki.js';
  import Confirm from './Confirm.svelte';
  import PageFinder from './PageFinder.svelte';
  import ItemPicker from './ItemPicker.svelte';
  import { invoke } from '@tauri-apps/api/core';
  let { tab: given } = $props();
  // The prop follows the visible tab, also while something here still runs. This screen keeps its own.
  const tab = untrack(() => given);
  // The list belongs to the tab, so that text you filled in stays when you switch.
  untrack(() => {
    if (!tab.s.rows) tab.s = { text: '', rows: [], show: 'work' };
  });
  const s = $derived(tab.s);
  const wiki = tab.wiki;
  // Language of the labels and descriptions here: that of the wiki.
  const home = $derived(languageOf(wiki));
  let tasks = $state([]);
  let task = $state(null);
  let busy = $state('');
  let item = $state(null);
  onMount(async () => (tasks = ((await call('tasks', { wiki })) ?? []).filter((t) => t.counts.waiting)));
  async function copyTitles() {
    const r = ((await call('pages', { id: task, statuses: ['waiting'] })) ?? []).map((x) => x.title);
    tab.s.text = [
      ...new Set([
        ...s.text
          .split('\n')
          .map((x) => x.trim())
          .filter(Boolean),
        ...r,
      ]),
    ].join('\n');
  }
  async function runLong(cmd, args) {
    if (shared.busy) return;
    shared.busy = true;
    shared.progress = null;
    try {
      return await invoke(cmd, args);
    } catch (e) {
      say(e, true);
    } finally {
      shared.busy = false;
      shared.progress = null;
    }
  }
  async function audit() {
    const r = await runLong('wd_check', { wiki, titles: s.text });
    if (!r) return;
    // What you typed and did not save yet stays.
    const typed = Object.fromEntries(
      s.rows.map((x) => [
        x.title,
        { nl: newLabel(x) ? x.nl : null, nb: newText(x) || (!x.id && x.nb) ? x.nb : null, ai: x.ai },
      ]),
    );
    tab.s.rows = r.map((x) => {
      const t = typed[x.title];
      return {
        ...x,
        nl: t?.nl ?? (x.label || (x.id ? x.title.split(' (')[0] : '')),
        nb: t?.nb ?? x.description,
        ai: !!t?.nb && t.ai,
      };
    });
    say(
      `${r.length} pages checked: ${r.filter((x) => !x.id).length} without item, ${r.filter((x) => x.id && !x.label).length} without a label, ${r.filter((x) => x.id && !x.description).length} without a description.`,
    );
  }
  const without = $derived(s.rows.filter((r) => r.id && !r.description && !r.nb.trim()));
  const work = $derived(s.show === 'all' ? s.rows : s.rows.filter((r) => !r.id || !r.label || !r.description));
  async function ai() {
    const r = await runLong('wd_ai', {
      wiki,
      rows: without.map(({ title, description_and }) => ({ title, description_and })),
    });
    if (!r) return;
    for (const x of tab.s.rows)
      if (r[x.title] && !x.nb.trim()) {
        x.nb = r[x.title];
        x.ai = true;
      }
    say(`${Object.keys(r).length} descriptions suggested. Check them and save per line.`);
  }
  const newLabel = (r) => r.id && r.nl.trim() && r.nl.trim() !== r.label;
  const newText = (r) => r.id && r.nb.trim() && r.nb.trim() !== r.description;
  async function save(r) {
    busy = r.title;
    let m;
    if (
      newLabel(r) &&
      (m = await call('wd_set', { wiki, id: r.id, what: 'label', value: r.nl, was: r.label })) &&
      !shared.inst?.testmode
    )
      r.label = r.nl.trim();
    if (
      newText(r) &&
      (m = await call('wd_set', { wiki, id: r.id, what: 'description', value: r.nb, was: r.description })) &&
      !shared.inst?.testmode
    ) {
      r.description = r.nb.trim();
      r.ai = false;
    }
    busy = '';
    if (m) say(m);
    return !!m;
  }
  /** Enter saves the line and goes to the same field of the next one. */
  async function enter(e, r) {
    if (e.key !== 'Enter' || e.isComposing || busy || !(newLabel(r) || newText(r))) return;
    const field = e.currentTarget,
      other = field.closest('tr').nextElementSibling?.querySelectorAll('td:not([colspan]) input')[
        field === field.closest('tr').querySelector('input') ? 0 : 1
      ];
    if ((await save(r)) && (document.activeElement === field || document.activeElement === document.body)) {
      await tick();
      other?.focus();
    }
  }
  async function find(r) {
    r.found = (await call('wd_candidates', { wiki, title: r.title })) ?? [];
  }
  async function connect(r, k) {
    busy = r.title;
    const m = await call('wd_set', { wiki, id: k.id, what: 'connection', value: r.title, was: '' });
    busy = '';
    if (m) {
      say(m);
      if (!shared.inst?.testmode) {
        r.id = k.id;
        r.nl = r.title.split(' (')[0];
        r.description_and = k.description;
      }
    }
  }
  async function infobox(r) {
    busy = r.title;
    const id = await call('single_open', { wiki, title: r.title, fresh: false, create: false });
    busy = '';
    if (id) open('page', { id, help: 'compare' }, r.title, wiki);
  }
  async function make(r) {
    busy = r.title;
    const m = await call('wd_new', { wiki, title: r.title, description: r.nb, instanceOf: r.kind?.id ?? '' });
    busy = '';
    if (m) {
      say(m);
      const q = /^(Q\d+)/.exec(m)?.[1];
      if (q) {
        r.id = q;
        r.label = r.nl = r.title.split(' (')[0];
        r.description = r.nb;
      }
    }
  }
</script>

<section>
  {#if !s.rows.length}<h2>Wikidata</h2>
    <p class="muted intro">
      Choose articles. The app shows which ones are not linked to Wikidata yet, or have no label or description there,
      and you fill in what is missing.
    </p>{/if}
  <div class="item">
    <ItemPicker
      label="Open an item"
      {language}
      placeholder="Name or number, for example Q84"
      bind:chosen={item}
      different={(x) => {
        item = null;
        open('item', { id: x.id }, x.label || x.id);
      }}
    />
    <p><button onclick={() => open('versions')}>Software versions</button></p>
  </div>
  <div class="heading">
    <label>Articles, one title per line<textarea rows="4" bind:value={tab.s.text}></textarea></label>
    <div>
      <PageFinder {wiki} bind:text={tab.s.text} />
      {#if tasks.length}<p class="row">
          <label>
            Or the waiting pages of a task<select bind:value={task}>
              <option value={null}>Choose a task</option>{#each tasks as t}<option value={t.id}>
                  {`${t.name} (${t.counts.waiting})`}
                </option>{/each}
            </select>
          </label><button disabled={!task} onclick={copyTitles}>Accept</button>
        </p>{/if}
      <p class="row">
        <button class="main" disabled={shared.busy || !s.text.trim()} onclick={audit}>Check on Wikidata</button>
        {#if aiOn()}<button disabled={shared.busy || !without.length} onclick={ai}>
            AI description for {without.length}
          </button>{/if}
      </p>
    </div>
  </div>
  {#if s.rows.length}
    <p>
      <label class="show">
        Show<select bind:value={tab.s.show}>
          <option value="work">Where something is missing</option><option value="all">All pages</option>
        </select>
      </label>
    </p>
    <table>
      <thead>
        <tr>
          <th scope="col">Article</th><th scope="col">Label ({home})</th><th scope="col">Description ({home})</th><th
            scope="col"
          >
            <span class="hidden">Actions</span>
          </th>
        </tr>
      </thead><tbody>
        {#each work as r (r.title)}<tr>
            <td>
              <button
                class="link"
                data-page={r.title}
                onclick={() => call('open_wiki', { wiki, title: r.title, view: true })}
              >
                {r.title}
              </button>{#if r.id}<br /><button
                  class="link minor"
                  title="Open item"
                  onclick={() => open('item', { id: r.id }, r.id)}
                >
                  {r.id}
                </button>{/if}
            </td>
            {#if r.id}
              <td>
                <input
                  lang={home}
                  dir="auto"
                  aria-label="Label of {r.title}"
                  bind:value={r.nl}
                  class:updated={newLabel(r)}
                  onkeydown={(e) => enter(e, r)}
                />
              </td>
              <td>
                <input
                  lang={home}
                  dir="auto"
                  aria-label="Description of {r.title}"
                  bind:value={r.nb}
                  class:updated={newText(r)}
                  maxlength="250"
                  onkeydown={(e) => enter(e, r)}
                />{#if r.description_and && home !== 'en'}<span class="muted">
                    en: {r.description_and}
                  </span>{/if}{#if r.ai}<span class="muted ai">AI suggestion</span>{/if}
              </td>
              <td>
                <button disabled={busy === r.title || !(newLabel(r) || newText(r))} onclick={() => save(r)}>
                  {shared.inst?.testmode ? 'Save (test)' : 'Save'}
                </button> <button disabled={busy === r.title} onclick={() => infobox(r)}>Compare infobox</button>
              </td>
            {:else}
              <td colspan="2">
                Not linked to Wikidata.
                {#if r.found}<ul>
                    {#each r.found as k}<li>
                        <button
                          class="link"
                          onclick={() => call('open_source', { language: '', rev: 0, wikidata: k.id })}
                        >
                          {k.label || k.id}
                        </button>
                        {k.description}
                        <button class="minor" disabled={busy === r.title} onclick={() => connect(r, k)}>Link</button>
                      </li>{:else}<li>No existing item found.</li>{/each}
                  </ul>
                  <div class="isa">
                    <ItemPicker
                      label="The new item is a"
                      placeholder="For example human, municipality or film"
                      bind:chosen={r.kind}
                    />
                  </div>
                  <p class="row">
                    <label>Description for a new item<input bind:value={r.nb} maxlength="250" /></label><Confirm
                      label="Create new item"
                      yes={'Yes, does not exist yet'}
                      disabled={busy === r.title || !r.kind}
                      action={() => make(r)}
                    />
                  </p>{/if}
              </td>
              <td><button onclick={() => find(r)}>Find item</button></td>
            {/if}
          </tr>{:else}<tr><td colspan="4">Every item already has a label and description.</td></tr>{/each}
      </tbody>
    </table>
  {/if}
</section>

<style>
  section {
    overflow-y: auto;
    flex: 1;
    padding: 14px 20px 24px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
  section {
    container-type: inline-size;
  }
  h2 {
    font-size: 21px;
  }
  .intro {
    margin: 6px 0 14px;
    max-width: 720px;
  }
  .item {
    max-width: 420px;
    margin-bottom: 14px;
  }
  .heading {
    display: grid;
    grid-template-columns: minmax(260px, 420px) 1fr;
    gap: 26px;
    align-items: start;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  p {
    margin-top: 9px;
  }
  .show {
    display: inline-flex;
    gap: 8px;
    align-items: center;
  }
  .show select {
    width: auto;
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
    border-bottom: 1px solid var(--edge);
  }
  td:first-child {
    width: 22%;
  }
  td:nth-child(2):not([colspan]) {
    width: 24%;
  }
  .isa {
    max-width: 420px;
    margin-top: 8px;
  }
  .updated {
    border-color: var(--accent);
    background: var(--choose);
  }
  .ai {
    margin-inline-start: 8px;
  }
  .minor {
    font-size: 13px;
    padding: 0 8px;
  }
  button.link.minor {
    padding: 0;
  }
  ul {
    margin: 5px 0;
    padding-inline-start: 20px;
  }
  @container (max-width: 760px) {
    .heading {
      grid-template-columns: 1fr;
      gap: 8px;
    }
  }
</style>
