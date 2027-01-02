<script>
  import { LOCALE } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import { call, say } from './shared.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  import { pagediff } from './pagediff.js';
  import { undoEdit } from './undo.js';
  import { plain } from './summary.js';
  import { momentIn, phrase } from './phrases.js';
  import { languageOf } from './wiki.js';
  import Confirm from './Confirm.svelte';
  import Diff from './Diff.svelte';
  // Earlier versions of a page: what each edit changed, and a way back. `use` puts a text in the editor; nothing is saved here.
  // `mine`: you changed the text, so another version would replace your work.
  let { title, text, use = null, mine = false, start = 0 } = $props();
  const wiki = tabWiki();
  let edits = $state.raw(null);
  let next = $state(null);
  let busy = $state(false);
  let chosen = $state.raw(null);
  let now = $state(false);
  let rows = $state.raw(null);
  // The text of a version never changes.
  const texts = new Map();
  const read = async (rev) => {
    if (!texts.has(rev)) texts.set(rev, await invoke('revision_text', { wiki, rev }));
    return texts.get(rev);
  };
  onMount(() => more());
  async function more() {
    busy = true;
    const r = await call('page_history', { wiki, title, from: next ?? 0 });
    busy = false;
    if (!r) {
      edits ??= [];
      return;
    }
    const first = !edits;
    edits = [...(edits ?? []), ...r.edits];
    next = r.next;
    if (!first || !edits.length) return;
    // Asked for by another screen: this edit has to go.
    const e = start && edits.find((x) => x.rev === start);
    await choose(e || edits[0]);
    if (e && use) await undo(e);
    else if (start && !e && next) say('This edit is further back in the history. Click Show more to find it.');
  }
  /** The version before this one; the first version of a page has none. */
  const before = (e) => edits[edits.indexOf(e) + 1]?.rev ?? next;
  async function choose(e, withNow = now) {
    chosen = e;
    now = withNow;
    rows = null;
    try {
      const b = before(e);
      const [was, is] = await Promise.all([withNow || !b ? '' : read(b), read(e.rev)]);
      if (chosen === e && now === withNow) rows = withNow ? pagediff(is, text) : pagediff(was, is);
    } catch (x) {
      if (chosen === e) {
        rows = [];
        say(x, true);
      }
    }
  }
  const time = (e) => new Date(e.time).toLocaleString(LOCALE, { dateStyle: 'short', timeStyle: 'short' });
  /** The edit summary, in the language of the wiki. */
  const why = (what, e) => phrase(languageOf(wiki), what, momentIn(languageOf(wiki), e.time), e.user);
  /** The text of a version, or nothing after telling what went wrong. */
  const attempt = (rev) => read(rev).catch((x) => say(x, true));
  async function restore() {
    const e = chosen,
      t = await attempt(e.rev);
    if (t === undefined) return;
    if ((await use(t, why('restored', e))) !== false)
      say('The older version is in the editor. Check the difference before you publish.');
  }
  async function undo(e = chosen) {
    const b = before(e);
    const was = b ? await attempt(b) : '',
      is = was === undefined ? was : await attempt(e.rev);
    if (is === undefined) return;
    const t = undoEdit(text, was, is);
    if (t === null) return say('This edit cannot be undone by itself, because the same lines changed later on.', true);
    if ((await use(t, why('undid', e), true)) !== false)
      say('The edit is undone in the editor. Check the difference before you publish.');
  }
</script>

{#if !edits}<p class="muted">Busy</p>
{:else if !edits.length}<p>Nothing found.</p>
{:else}
  <div class="history">
    <nav aria-label="History">
      <ul>
        {#each edits as e (e.rev)}<li>
            <button aria-current={e === chosen} onclick={() => choose(e)}>
              <span class="top">
                <strong>{time(e)}</strong><span class={['size', e.diff < -500 && 'error']}>
                  {e.diff > 0 ? '+' : ''}{e.diff.toLocaleString(LOCALE)}
                </span>
              </span>
              <span dir="auto">{e.user || 'Hidden user'}</span>
              {#if plain(e.summary)}<span class="muted" dir="auto">{plain(e.summary)}</span>{/if}
            </button>
          </li>{/each}
      </ul>
      {#if next}<p><button disabled={busy} onclick={more}>Show more</button></p>{/if}
    </nav>
    <section aria-label="Version">
      {#if chosen}
        <p class="row">
          <button aria-pressed={!now} onclick={() => choose(chosen, false)}>This edit</button><button
            aria-pressed={now}
            onclick={() => choose(chosen, true)}
          >
            Compared with your text
          </button>
          <span class="space"></span>
          {#if use}<button onclick={() => undo()}>Undo this edit</button>{#if chosen !== edits[0]}{#if mine}<Confirm
                  label="Restore this version"
                  yes={'Yes, replace my text'}
                  action={restore}
                />{:else}<button onclick={restore}>Restore this version</button>{/if}{/if}{/if}
          <button class="link" onclick={() => call('open_wiki', { wiki, title, diff: chosen.rev })}>
            On Wikipedia
          </button>
        </p>
        {#if !rows}<p class="muted">Busy</p>{:else if !rows.length}<p class="muted">No difference.</p>{:else}<Diff
            {rows}
            headings={now ? ['This version', 'Your text'] : ['Before', 'After the change']}
          />{/if}
      {/if}
    </section>
  </div>
{/if}

<style>
  .history {
    flex: 1 1 0;
    min-height: 300px;
    margin-top: 12px;
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr);
    gap: 16px;
  }
  nav,
  section {
    overflow-y: auto;
    min-width: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li button {
    width: 100%;
    display: grid;
    gap: 1px;
    text-align: start;
    padding: 6px 9px;
    border-color: transparent;
    background: none;
    font-size: 13px;
    line-height: 1.4;
  }
  li button[aria-current='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
  li span {
    overflow-wrap: anywhere;
  }
  li .muted {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    overflow: hidden;
  }
  .top {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .size {
    font-variant-numeric: tabular-nums;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    font-size: 14px;
  }
  .space {
    flex: 1;
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  section > p:first-child {
    margin-top: 0;
  }
  button[aria-pressed='true'] {
    border-color: var(--accent);
    font-weight: 600;
    background: var(--choose);
  }
  @container screen (max-width: 760px) {
    .history {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: 170px auto;
    }
  }
</style>
