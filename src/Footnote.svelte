<script>
  import { typingIn } from './section.js';
  import { onDestroy, onMount, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { call, say } from './shared.svelte.js';
  import { asis, tm } from './i18n.js';
  import { pagediff } from './pagediff.js';
  import Diff from './Diff.svelte';
  import { tabWiki } from './tabs.svelte.js';
  // Makes a footnote from an address or number, and completes footnotes that are only an address.
  let { field, text, write, added, close, merge, given = '' } = $props();
  const wiki = tabWiki();
  const NO_TITLE = 'The page could not be read. Enter the title yourself.';
  const selected = untrack(() => text.slice(field.selectionStart, field.selectionEnd).trim());
  let what = $state(untrack(() => given) || (/^(https?:\/\/|www\.)\S+$/.test(selected) ? selected : ''));
  let title = $state('');
  let untitled = $state(false);
  let busy = $state('');
  let error = $state('');
  let input = $state();
  let done = $state(0);
  let alive = true;
  onMount(() => input.focus());
  onDestroy(() => (alive = false));
  // The end of the text before the cursor, so that you see where the footnote goes.
  let end = $state(untrack(() => field.selectionEnd));
  const watch = () => {
    if (typingIn(field)) end = field.selectionEnd;
  };
  const before = $derived(
    text
      .slice(Math.max(0, end - 50), end)
      .split('\n')
      .at(-1),
  );
  const inside = (i) => /<ref\b[^>/]*(?:\/[^>/]+)*>(?:(?!<\/ref)[^])*$/i.test(text.slice(0, i));
  const BARE = /<ref\b([^>/]*(?:\/[^>/]+)*)>\s*\[?\s*(https?:\/\/[^\s\]|<>{}]+)\s*\]?\s*<\/ref\s*>/gi;
  const bare = $derived([
    ...new Map([...text.matchAll(BARE)].map((m) => [m[0], { old: m[0], named: m[1], url: m[2] }])).values(),
  ]);

  // Footnotes that say the same, as the text would be with one of each. It is only a proposal until you apply it.
  let same = $state.raw(null);
  let looking = $state(false);
  $effect(() => {
    const before = text;
    const h = setTimeout(
      () =>
        invoke('cite_merge', { wiki, text: before }).then(
          (r) => {
            if (alive && text === before) same = r.merged ? { ...r, before } : null;
          },
          () => {},
        ),
      350,
    );
    return () => clearTimeout(h);
  });
  const rows = $derived(looking && same ? pagediff(same.before, same.text) : []);

  async function insert() {
    if (busy || !what.trim()) return;
    error = '';
    if (inside(field.selectionEnd)) {
      error = 'The cursor is inside another footnote. Put it elsewhere first.';
      return;
    }
    busy = 'one';
    const asked = what.trim();
    let known = await call('cite_known', { text, what: [asked] }),
      made;
    if (!known) {
      try {
        made = await invoke('cite', { wiki, what: asked, title });
      } catch (e) {
        error = String(e);
      }
      if (made?.url) known = await call('cite_known', { text, what: [made.url] });
    }
    busy = '';
    if (!alive) return;
    if (!made && !known) {
      untitled = error === NO_TITLE;
      return;
    }
    // The address that was selected makes way; other selected text stays.
    const [from, until] = [field.selectionStart, field.selectionEnd];
    const start = text.slice(from, until).trim() === asked ? from : until;
    const note = known ? asis(`<ref name="${known.name}" />`) : `<ref>${made.cite}</ref>`;
    write(start, until, note);
    if (known?.at != null) {
      const name = ` name="${known.name}"`;
      const at = known.at <= start ? known.at : known.at + note.length - (until - start);
      write(at, at, name);
      const cursor = start + note.length + (at <= start ? name.length : 0);
      field.setSelectionRange(cursor, cursor);
    }
    close();
    say(
      known
        ? 'This source was already in the text, so the footnote refers to it.'
        : 'Footnote added. Check the details. Ctrl+Z undoes it.',
    );
    added();
  }
  async function complete() {
    const all = bare,
      made = [];
    busy = 'all';
    done = 0;
    error = '';
    for (const b of all) {
      try {
        made.push([b, await invoke('cite', { wiki, what: b.url, title: '' })]);
      } catch {
        /* This one stays as it is. */
      }
      done++;
      if (!alive || busy !== 'all') return;
    }
    busy = '';
    let out = text;
    for (const [b, r] of made) out = out.replaceAll(b.old, () => `<ref${b.named}>${r.cite}</ref>`);
    if (out !== text) write(0, text.length, out);
    if (made.length < all.length)
      error = `Footnotes that stay as they are, because the page cannot be read: ${all.length - made.length}`;
    if (made.length) say(`Footnotes completed: ${made.length}. Check the details. Ctrl+Z undoes it.`);
  }
</script>

<svelte:document onselectionchange={watch} />

<section aria-label="Footnote">
  <form
    onsubmit={(e) => {
      e.preventDefault();
      insert();
    }}
  >
    <label class="wide">
      Web address, DOI, ISBN or PMID of the source<input
        bind:this={input}
        bind:value={what}
        oninput={() => {
          untitled = false;
          title = '';
          error = '';
        }}
        disabled={!!busy}
        spellcheck="false"
      />
    </label>
    {#if untitled}<label class="wide">Title<input bind:value={title} disabled={!!busy} /></label>{/if}
    <button class="main" disabled={!!busy || !what.trim() || (untitled && !title.trim())}>
      {busy === 'one' ? 'Looking up' : 'Insert footnote'}
    </button>
    <button type="button" onclick={close}>Close</button>
  </form>
  {#if error}<p class="error" role="alert">{tm(error)}</p>{/if}
  <p class="muted">
    {#if before.trim()}Goes after: <q translate="no">{before}</q>{:else}Goes where the cursor is in the text.{/if}
  </p>
  {#if bare.length || busy === 'all'}
    <p>
      {#if busy === 'all'}Completing footnotes: {done} of {bare.length}{:else}Footnotes with only an address: {bare.length}{/if}
      {#if busy === 'all'}<button onclick={() => (busy = '')}>Stop</button>{:else}<button
          disabled={!!busy}
          onclick={complete}
        >
          Complete these
        </button>{/if}
    </p>
  {/if}
  {#if same}
    <p>
      Footnotes that repeat another one: {same.merged}
      <button aria-expanded={looking} disabled={!!busy} onclick={() => (looking = !looking)}>
        Merge identical footnotes
      </button>
    </p>
    {#if looking}
      <p class="muted">
        The first one gets a name, and the others refer to it. Some wikis want to keep the style of citing that an
        article has.
      </p>
      <div class="changes"><Diff {rows} /></div>
      <p>
        <button
          class="main"
          disabled={!!busy || same.before !== text}
          onclick={() => {
            if (merge(same, same.before)) looking = false;
          }}
        >
          Apply
        </button> <button onclick={() => (looking = false)}>Cancel</button>
      </p>
    {/if}
  {/if}
</section>

<style>
  section {
    flex: none;
    margin-top: 10px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  .wide {
    flex: 1;
    min-width: 240px;
  }
  p {
    margin: 8px 0 0;
  }
  .changes {
    max-height: 300px;
    overflow-y: auto;
  }
</style>
