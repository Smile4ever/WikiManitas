<script module>
  /** What was found per page: adding a footnote closes this panel for a moment. */
  const kept = new Map();
</script>

<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { aiOn, call, shared } from './shared.svelte.js';
  import { language, LOCALE, tm } from './i18n.js';
  import { runLong } from './assess.js';
  import { languageOf } from './wiki.js';
  import { open, tabWiki } from './tabs.svelte.js';
  import OpenUrl from './OpenUrl.svelte';
  // What articles about the same subject in other languages have. You write yourself; nothing is copied.
  let { title, text, show, cite, close } = $props();
  const wiki = tabWiki();
  const MOST = 4,
    FIRST = 10;
  const VERDICT = {
    yes: 'Its source says this',
    partly: 'Its source says only a part of this',
    no: 'Its source does not say this. Do not take it over.',
    unclear: 'Its source could not be checked',
  };
  const key = untrack(() => `${wiki}|${title}`);
  /** @type {{ list: any[] | null, chosen: string[], found: any, facts: any, from: string, error: string }} */
  const s = $state(kept.get(key) ?? { list: null, chosen: [], found: null, facts: null, from: '', error: '' });
  kept.set(key, s);
  let may = $state(false);
  /** @type {{ subjects?: boolean, sources?: boolean }} */
  let more = $state({});
  const names = new Intl.DisplayNames([LOCALE], { type: 'language', fallback: 'code' });
  /** Some codes of wikis are no codes of languages. */
  const nameOf = (code) => {
    try {
      return names.of(code);
    } catch {
      return code;
    }
  };
  const number = (n) => n.toLocaleString(LOCALE);
  onMount(async () => {
    invoke('claims_judged').then(
      (r) => (may = r),
      () => {},
    );
    if (s.list) return;
    try {
      s.list = await invoke('abroad_languages', { wiki, title });
      s.chosen = s.list
        .filter((o) => o.sourced)
        .slice(0, 2)
        .map((o) => o.language);
    } catch (e) {
      s.error = String(e);
    }
  });
  const picked = $derived((s.list ?? []).filter((o) => s.chosen.includes(o.language)));
  async function compare() {
    const r = await runLong('abroad_compare', { wiki, title, text, others: $state.snapshot(picked) });
    if (r) {
      s.found = r;
      more = {};
    }
  }
  async function facts(o) {
    const r = await runLong('abroad_facts', { wiki, title, text, other: $state.snapshot(o) });
    if (r) {
      s.facts = r;
      s.from = o.language;
    }
  }
  /** The place in your own text. */
  function go(quote) {
    const i = text.indexOf(quote);
    if (i >= 0) show(i, quote.length);
  }
  const web = (lang, t) => {
    const o = s.list.find((x) => x.language === lang);
    if (o)
      call('open_web', {
        url: `https://${lang}.${host}/wiki/${encodeURIComponent((t ?? o.title).replaceAll(' ', '_'))}`,
      });
  };
  const host = $derived(
    (wiki || new URL(shared.inst.api_url).hostname).split('.').slice(1).join('.') || 'wikipedia.org',
  );
  const large = $derived((s.list ?? []).filter((o) => o.length));
  const others = $derived((s.list ?? []).filter((o) => !o.length));
  const where = (l) => l.map(nameOf).join(', ');
</script>

{#snippet choice(o)}<li>
    <label class="checkrow">
      <input
        type="checkbox"
        value={o.language}
        bind:group={s.chosen}
        disabled={!s.chosen.includes(o.language) && s.chosen.length >= MOST}
      />
      <span>
        <strong>{nameOf(o.language)}</strong> <bdi lang={o.language}>{o.title}</bdi>{#if o.length}{' '}<span
            class="muted"
          >
            {number(o.length)} characters, {number(o.sourced)} sentences with a source
          </span>{/if}
      </span>
    </label> <button class="link" onclick={() => web(o.language)}>Open</button>
  </li>{/snippet}

<section aria-label="Other languages">
  <div class="top">
    <h3>What do other languages have?</h3>
    <button onclick={close}>Close</button>
  </div>
  {#if s.error}<p role="alert">{tm(s.error)}</p>
  {:else if !s.list}<p role="status">Looking up the article in other languages</p>
  {:else if !s.list.length}<p>This article does not exist in another language, or it is not linked on Wikidata.</p>
  {:else}
    <ul class="languages">
      {#each large as o (o.language)}{@render choice(o)}{/each}
    </ul>
    {#if others.length}<details open={!large.length}>
        <summary>Other languages ({others.length})</summary>
        <ul class="languages">
          {#each others as o (o.language)}{@render choice(o)}{/each}
        </ul>
      </details>{/if}
    <p class="buttons">
      <button class="main" disabled={shared.busy || !picked.length} onclick={compare}>
        Compare
      </button>{#if aiOn() && may}{#each picked as o}<button disabled={shared.busy} onclick={() => facts(o)}>
            Facts with AI: {nameOf(o.language)}
          </button>{/each}{/if} <span class="muted">At most {MOST} languages at once.</span>
    </p>
    {#if s.found}
      <h4>Subjects your article does not mention</h4>
      {#if !s.found.subjects.length}<p>Nothing found.</p>
      {:else}<ul class="found">
          {#each s.found.subjects.slice(0, more.subjects ? undefined : FIRST) as x (x.title)}<li>
              <button class="link" onclick={() => open('page', { title: x.title }, x.title, wiki)}>
                <strong><bdi>{x.title}</bdi></strong>
              </button> <span class="muted">{where(x.languages)}</span>{#if x.sentence}<q
                  lang={x.languages[0]}
                  dir="auto"
                >
                  {x.sentence}
                </q>{/if}
            </li>{/each}
        </ul>
        {#if s.found.subjects.length > FIRST && !more.subjects}<p>
            <button class="link" onclick={() => (more.subjects = true)}>Show all ({s.found.subjects.length})</button>
          </p>{/if}{/if}
      <h4>Sources your article does not have</h4>
      {#if !s.found.sources.length}<p>Nothing found.</p>
      {:else}<ul class="found">
          {#each s.found.sources.slice(0, more.sources ? undefined : FIRST) as x}<li>
              <strong><bdi>{x.source.label || x.source.url || x.source.isbn}</bdi></strong>
              <span class="muted">{where(x.languages)}</span><q lang={x.languages[0]} dir="auto">{x.sentence}</q>
              <span class="buttons">
                <OpenUrl url={x.source.url} />{#if x.source.url || x.source.isbn}<button
                    class="small"
                    title="Puts it at the cursor in your text"
                    onclick={() => cite(x.source.url || x.source.isbn)}
                  >
                    Make a footnote
                  </button>{/if}
              </span>
            </li>{/each}
        </ul>
        {#if s.found.sources.length > FIRST && !more.sources}<p>
            <button class="link" onclick={() => (more.sources = true)}>Show all ({s.found.sources.length})</button>
          </p>{/if}{/if}
    {/if}
    {#if s.facts}
      <h4>Facts in {nameOf(s.from)}<span class="ai">AI</span></h4>
      {#if !s.facts.length}<p>Nothing found.</p>
      {:else}<ul class="found">
          {#each s.facts as f}<li>
              <strong lang={language} dir="auto">{f.fact}</strong>
              <q lang={s.from} dir="auto">{f.sentence}</q>
              {#if f.mine}<p>
                  Your article says something else: <q class="inline" lang={languageOf(wiki)} dir="auto">{f.mine}</q>
                  <button class="link" onclick={() => go(f.quote)}>Show in the text</button>
                </p>{/if}
              {#if !f.sources.length}<p class="muted">This sentence has no source.</p>
              {:else}<p class:error={f.verdict?.verdict === 'no'}>
                  {VERDICT[f.verdict?.verdict ?? 'unclear']}{#if f.verdict?.missing}{' '}({f.verdict.missing}){/if}
                </p>
                {#if f.verdict?.quote}<q dir="auto">{f.verdict.quote}</q>{/if}
                {#each f.sources as x}{#if x.url || x.isbn}<span class="buttons">
                      <bdi class="muted">{x.label || x.url || x.isbn}</bdi>
                      <OpenUrl url={x.url} />{#if x.url !== f.judged || f.verdict?.verdict !== 'no'}<button
                          class="small"
                          title="Puts it at the cursor in your text"
                          onclick={() => cite(x.url || x.isbn)}
                        >
                          Make a footnote
                        </button>{/if}
                    </span>{/if}{/each}{/if}
            </li>{/each}
        </ul>{/if}
    {/if}
    {#if s.found || s.facts}<p class="muted">
        Write it in your own words, with the source. If you translate a sentence, the licence asks you to name the
        article it comes from in the edit summary.
      </p>{/if}
  {/if}
</section>

<style>
  section {
    flex: none;
    max-height: 420px;
    overflow-y: auto;
    margin-top: 10px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
  }
  h3 {
    font-size: 15px;
    margin: 0;
  }
  h4 {
    font-size: 14px;
    margin: 14px 0 0;
  }
  p {
    margin: 8px 0 0;
  }
  ul {
    list-style: none;
    margin: 8px 0 0;
    padding: 0;
  }
  .languages li {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
    align-items: baseline;
  }
  .languages li + li {
    margin-top: 3px;
  }
  .found {
    border: 1px solid var(--edge);
    border-radius: 6px;
    background: var(--surface);
  }
  .found li {
    padding: 8px 11px;
    overflow-wrap: anywhere;
  }
  .found li + li {
    border-top: 1px solid var(--edge);
  }
  summary {
    margin-top: 8px;
    cursor: pointer;
  }
  q {
    display: block;
    margin-top: 3px;
    color: var(--muted);
  }
  q.inline {
    display: inline;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    align-items: center;
    margin-top: 7px;
  }
  .small {
    padding: 1px 9px;
    font-size: 13px;
  }
  .ai {
    font-size: 12px;
    font-weight: 650;
    margin-inline-start: 7px;
    padding: 0 5px;
    border-radius: 4px;
    background: var(--choose);
  }
</style>
