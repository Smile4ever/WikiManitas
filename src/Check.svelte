<script module>
  // What the wiki said about a title, per wiki. It stays while the app is open.
  const known = {};
</script>

<script>
  import { onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { asis, LOCALE, tm } from './i18n.js';
  import { meaning } from './diff.js';
  import { shared } from './shared.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  import ExtensionRemarks from './ExtensionRemarks.svelte';
  // What the app noticed about the text. `checked` is the answer of check_text about `about`.
  let { text, title, checked, about, show, write, close, article = false } = $props();
  const wiki = tabWiki();
  const named = shared.inst?.wikis?.find((w) => w.host === wiki);
  const starts = (names) => new RegExp(asis(`\\[\\[\\s*(?:${names.join('|')})\\s*:`), 'gi');
  const CATEGORY = starts(['category', 'categorie', ...(named?.cat ?? [])]),
    FILE = starts(['file', 'image', 'bestand', 'afbeelding', ...(named?.file ?? [])]);
  // A page that did not exist may have been written since.
  let states = $state.raw(
    (known[wiki] = Object.fromEntries(Object.entries(known[wiki] ?? {}).filter(([, s]) => !s?.missing))),
  );
  /** Did an extension notice something? */
  let others = $state(false);
  let asking = $state(false);
  let failed = $state('');
  let alive = true;
  onDestroy(() => (alive = false));

  async function ask() {
    asking = true;
    for (;;) {
      const titles = [...new Set((checked?.references ?? []).map((r) => r.title))]
        .filter((t) => !(t in states))
        .slice(0, 100);
      if (!alive || !titles.length) break;
      try {
        const r = await invoke('check_titles', { wiki, titles });
        // Titles of other wikis are not in the answer; those need no second question.
        states = known[wiki] = { ...known[wiki], ...Object.fromEntries(titles.map((t) => [t, r[t] ?? null])) };
        failed = '';
      } catch (e) {
        failed = String(e);
        break;
      }
    }
    asking = false;
  }
  $effect(() => {
    if (checked && !asking && !failed && checked.references.some((r) => !(r.title in states))) ask();
  });

  const refs = $derived(checked?.references ?? []);
  const dp = $derived(
    refs.filter(
      (r) =>
        r.label &&
        states[r.title]?.disambiguation &&
        !/\((?:doorverwijspagina|disambiguation|begriffsklärung|homonymie|desambiguación|disambigua|desambiguação|ujednoznacznienie|olika betydelser|значения|disambiguasi|消歧[义義]|曖昧さ回避)\)/i.test(
          r.title,
        ),
    ),
  );
  const missing = $derived(refs.filter((r) => states[r.title]?.missing));
  const special = $derived(missing.filter((r) => [6, 10, 14].includes(states[r.title].space)));
  const red = $derived(missing.filter((r) => !special.includes(r)));
  const errors = $derived(checked?.errors ?? []);
  // This component knows what a category is called on this wiki.
  const hints = $derived(
    article
      ? (checked?.hints ?? []).filter((h) => !counts.categories || h.text !== asis('There is no category in the text.'))
      : [],
  );
  const again = $derived(checked?.again ?? []);
  const fresh = $derived(text === about);
  // Roughly what a reader sees: without templates, tables, footnotes, comments and files.
  const counts = $derived.by(() => {
    const n = (r) => (about.match(r) ?? []).length;
    let t = about
      .replace(/<!--[^]*?-->|<ref\b[^>]*\/>|<ref\b[^>]*>[^]*?<\/ref>/gi, ' ')
      .replace(/^\{\|[^]*?^\|\}/gm, ' ');
    for (let i = 0; i < 6; i++) t = t.replace(/\{\{[^{}]*\}\}/g, ' ');
    t = t
      .replace(/\[\[[^[\]|:]+:[^[\]]*(?:\[\[[^[\]]*\]\][^[\]]*)*\]\]/g, ' ')
      .replace(/\[\[(?:[^[\]|]*\|)?([^[\]]*)\]\]/g, '$1')
      .replace(/\[?https?:\/\/\S+|<[^>]*>/g, ' ');
    return {
      words: (t.match(/[\p{L}\p{N}][\p{L}\p{N}'’.-]*/gu) ?? []).length,
      links: n(/\[\[(?!:?[^[\]|:]+:\S)/g),
      notes: n(/<ref\b(?:[^>]*[^>/])?>/gi),
      images: n(FILE),
      categories: n(CATEGORY),
    };
  });
  const nothing = $derived(
    checked && !asking && !failed && !errors.length && !hints.length && !dp.length && !missing.length && !again.length,
  );
  /** The start of the place, to recognize it by. */
  const piece = (e) => {
    const t = about.slice(e.at, e.at + 60).split('\n')[0];
    return t.length > 45 ? `${t.slice(0, 44)}…` : t;
  };
  const plain = (t) => t.replace(/^Template:/, '');
  /** A place from before your last keystrokes would be the wrong place. */
  const replace = (r, updated) => {
    if (fresh) write(r.at, r.at + r.long, updated);
  };
  const choose = (r, title) => replace(r, title === r.label ? asis(`[[${title}]]`) : asis(`[[${title}|${r.label}]]`));
</script>

<section aria-label="Check text">
  <header>
    <h3>Check text</h3>
    {#if asking}<span class="muted" role="status">Checking links</span>{/if}<span class="space"></span><button
      onclick={close}
    >
      Close
    </button>
  </header>
  <p class="muted">
    {counts.words.toLocaleString(LOCALE)} words, {counts.links} links, {counts.notes} footnotes, {counts.images} images, {counts.categories}
    categories
  </p>
  {#if failed}<p class="error">{tm(failed)} <button onclick={() => (failed = '')}>Try again</button></p>{/if}
  {#if nothing && !others}<p>Nothing found.</p>{/if}
  {#if errors.length}
    <h4>Mistakes in the markup</h4>
    <ul>
      {#each errors as e}<li>
          <span>{tm(e.text)} <span class="muted piece" dir="ltr" translate="no">{piece(e)}</span></span><button
            disabled={!fresh}
            onclick={() => show(e.at, e.long)}
          >
            Show
          </button>
        </li>{/each}
    </ul>
  {/if}
  {#if hints.length}
    <h4>Worth a look</h4>
    <ul>
      {#each hints as e}<li>
          <span>
            {tm(e.text)}
            {#if e.long}<span class="muted piece" dir="ltr" translate="no">{piece(e)}</span>{/if}
          </span>{#if e.long}<button disabled={!fresh} onclick={() => show(e.at, e.long)}>Show</button>{/if}
        </li>{/each}
    </ul>
  {/if}
  {#if special.length}
    <h4>Does not exist</h4>
    <ul>
      {#each special as r}<li>
          <span translate="no">{plain(r.title)}</span><button disabled={!fresh} onclick={() => show(r.at, r.long)}>
            Show
          </button>
        </li>{/each}
    </ul>
  {/if}
  {#if dp.length}
    <h4>Links to disambiguation pages</h4>
    <ul>
      {#each dp as r}<li>
          <span translate="no">{r.label}{r.label === r.title ? '' : ` (${r.title})`}</span>
          <select
            aria-label="Intended page for {r.title}"
            disabled={!fresh}
            onchange={(e) => {
              const v = e.currentTarget.value;
              e.currentTarget.value = '';
              if (v === '-') replace(r, r.label);
              else if (v) choose(r, v);
            }}
          >
            <option value="">Choose the page that is meant</option>
            {#each states[r.title].choices as c}<option value={c.title}>{meaning(c)}</option>{/each}
            <option value="-">Remove link</option>
          </select>
          <button disabled={!fresh} onclick={() => show(r.at, r.long)}>Show</button>
        </li>{/each}
    </ul>
  {/if}
  {#if red.length}
    <details>
      <summary>Links to pages that do not exist yet: {red.length}</summary>
      <ul>
        {#each red as r}<li>
            <span translate="no">{r.title}</span>{#if r.label}<button
                disabled={!fresh}
                onclick={() => replace(r, r.label)}
              >
                Remove link
              </button>{/if}<button disabled={!fresh} onclick={() => show(r.at, r.long)}>Show</button>
          </li>{/each}
      </ul>
    </details>
  {/if}
  {#if again.length}
    <details>
      <summary>Linked more than once: {again.length}</summary>
      <ul>
        {#each again as r}<li>
            <span>{tm(r.text)}</span><button disabled={!fresh} onclick={() => replace(r, r.instead)}>
              Remove link
            </button><button disabled={!fresh} onclick={() => show(r.at, r.long)}>Show</button>
          </li>{/each}
      </ul>
    </details>
  {/if}
  <ExtensionRemarks bind:any={others} {text} {title} {show} {write} />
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
    max-height: 28vh;
    overflow-y: auto;
  }
  .piece {
    font:
      12.5px ui-monospace,
      Consolas,
      monospace;
    margin-inline-start: 6px;
  }
  header {
    display: flex;
    gap: 12px;
    align-items: center;
  }
  .space {
    flex: 1;
  }
  h3 {
    font-size: 15px;
    margin: 0;
  }
  h4 {
    font-size: 14px;
    margin: 10px 0 2px;
  }
  p {
    margin: 7px 0 0;
  }
  details {
    margin-top: 9px;
  }
  summary {
    cursor: pointer;
    font-weight: 600;
  }
  ul {
    list-style: none;
    margin: 2px 0 0;
    padding: 0;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 8px;
    align-items: center;
    padding: 3px 0;
  }
  li > span {
    flex: 1;
    min-width: 160px;
    overflow-wrap: anywhere;
  }
  li select {
    width: auto;
    max-width: 340px;
    padding: 2px 6px;
  }
  li button,
  header button {
    padding: 2px 9px;
    font-size: 13px;
  }
</style>
