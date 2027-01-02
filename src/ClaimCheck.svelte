<script>
  import { typingIn } from './section.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, tick, untrack } from 'svelte';
  import { aiOn, shared } from './shared.svelte.js';
  import { tm } from './i18n.js';
  import { runLong } from './assess.js';
  import { marked } from './marked.js';
  import { languageOf } from './wiki.js';
  import { tabWiki } from './tabs.svelte.js';
  import OpenUrl from './OpenUrl.svelte';
  // Puts the sentence at the cursor next to its source. It changes nothing in the text.
  let { field, text, title, show, find, close } = $props();
  const wiki = tabWiki();
  const VERDICT = {
    yes: 'The source says this',
    partly: 'The source says only a part of this',
    no: 'Not found in the source',
    unclear: 'Could not be checked',
  };
  const AROUND = 12;
  let claim = $state.raw(null);
  let chosen = $state(0);
  let source = $state.raw(null);
  let error = $state('');
  let reading = $state(false);
  let verdict = $state.raw(null);
  let may = $state(false);
  let from = $state(0);
  let until = $state(0);
  let box = $state();
  let nr = 0;
  let alive = true;
  /** The sentence at the cursor. A source is only fetched when you open this panel or ask for it. */
  async function look(fetch = false) {
    const r = await invoke('claim_at', { wiki, text, cursor: field.selectionStart }).catch(() => null);
    if (
      !alive ||
      (r && claim && r.sentence === claim.sentence && JSON.stringify(r.sources) === JSON.stringify(claim.sources))
    )
      return;
    nr++;
    [claim, source, verdict, error, reading] = [r, null, null, '', false];
    chosen = Math.max(0, r?.sources.findIndex((s) => s.url) ?? 0);
    if (fetch && r?.sources.length) read(chosen);
  }
  async function read(i) {
    const own = ++nr;
    chosen = i;
    [source, verdict, error, reading] = [null, null, '', true];
    try {
      const r = await invoke('claim_source', { sentence: claim.sentence, source: claim.sources[i] });
      if (own !== nr || !alive) return;
      source = r;
      from = Math.max(0, (r.best ?? 0) - AROUND);
      until = (r.best ?? 0) + 2 * AROUND;
      await tick();
      // Only inside its own box, so that the text stays where it is.
      const line = box?.querySelector('.best');
      if (line) box.scrollTop = line.offsetTop - box.clientHeight / 3;
    } catch (e) {
      if (own === nr) error = String(e);
    }
    if (own === nr) reading = false;
  }
  async function judge(again = false) {
    const own = nr,
      before = text.lastIndexOf('\n', claim.begin - 1) + 1;
    const r = await runLong('claim_check', {
      wiki,
      title,
      sentence: claim.sentence,
      paragraph: text.slice(before, claim.begin).slice(-1500),
      source: $state.snapshot(claim.sources[chosen]),
      again,
    });
    if (r && own === nr) verdict = r;
  }
  onMount(() => {
    look(true);
    invoke('claims_judged').then(
      (r) => (may = r),
      () => {},
    );
    return () => {
      alive = false;
    };
  });
  // Follows the cursor, once it stands still.
  let wait;
  function moved() {
    if (!typingIn(field)) return;
    clearTimeout(wait);
    wait = setTimeout(() => alive && look(), 350);
  }
  // What you change in the sentence counts too.
  $effect(() => {
    text;
    untrack(moved);
  });
  const words = $derived(new Set(source?.words ?? []));
  const missing = $derived(new Set(source?.missing ?? []));
  const lines = $derived(
    source?.lines.slice(from, until).map((t, i) => ({ nr: from + i, parts: marked(t, words) })) ?? [],
  );
</script>

<svelte:document onselectionchange={moved} />

<section aria-label="Check source">
  <div class="top">
    <h3>Does the source say this?</h3>
    <button onclick={close}>Close</button>
  </div>
  {#if !claim}<p class="muted">Put the cursor in a sentence with a footnote.</p>
  {:else}
    <blockquote lang={languageOf(wiki)} dir="auto">
      {#each marked(claim.sentence, missing) as p}{#if p.yes}<mark
            class="missing"
            title="This number is not in the source"
          >
            {p.t}
          </mark>{:else}{p.t}{/if}{/each}
    </blockquote>
    {#if !claim.sources.length}<p>
        This sentence has no source.{#if find}
          <button class="link" onclick={() => find(claim)}>Find sources with AI</button>{/if}
      </p>
    {:else}
      {#if claim.later}<p class="muted">
          The footnote is at the end of the paragraph, so it may be about this sentence too.
        </p>{/if}
      <div class="sources" role="group" aria-label="Sources">
        {#each claim.sources as s, i}<button
            aria-pressed={source || error || reading ? chosen === i : undefined}
            disabled={reading && chosen === i}
            onclick={() => read(i)}
          >
            <bdi>{s.label || s.url || s.isbn}</bdi>
          </button>{/each}
      </div>
      {#if reading}<p role="status">Reading the source</p>
      {:else if error}<p role="alert">{tm(error)}</p>
        {#if claim.sources[chosen].url}<p><OpenUrl url={claim.sources[chosen].url} archive /></p>{/if}
      {:else if source}
        <p>
          {#if source.title}<strong><bdi>{source.title}</bdi></strong>{/if}
          <OpenUrl url={source.url} />
        </p>
        {#if source.archived}<p class="muted">
            This is an archived copy, because the page itself could not be read.
          </p>{/if}
        {#if source.missing.length}<p class="error">
            Numbers that are not in the source: {source.missing.join(', ')}
          </p>{/if}
        {#if source.copied}<div class="copied">
            <p>
              <strong>This sentence looks like the text of the source.</strong> That can be fine: the source may have a free
              licence, or may have copied Wikipedia itself. If not, write it in your own words.
            </p>
            <div class="two">
              <div>
                <h4>In the article</h4>
                <blockquote lang={languageOf(wiki)} dir="auto">{source.copied.yours}</blockquote>
              </div>
              <div>
                <h4>In the source</h4>
                <blockquote lang={source.language || undefined} dir="auto">{source.copied.theirs}</blockquote>
              </div>
            </div>
          </div>{/if}
        {#if source.best === null}<p>
            No words of this sentence were found in the source. It may be in another language.
          </p>{/if}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <div
          class="lines"
          bind:this={box}
          tabindex="0"
          role="region"
          aria-label="Text of the source"
          lang={source.language || undefined}
          dir="auto"
        >
          {#if from > 0}<button class="link" onclick={() => (from = Math.max(0, from - 100))}>
              Show what comes before
            </button>{/if}
          {#each lines as l (l.nr)}<p class:best={l.nr === source.best}>
              {#each l.parts as p}{#if p.yes}<mark>{p.t}</mark>{:else}{p.t}{/if}{/each}
            </p>{/each}
          {#if until < source.lines.length}<button class="link" onclick={() => (until += 200)}>
              Show what comes after
            </button>{/if}
        </div>
        {#if verdict}<div class="verdict {verdict.verdict}" role="status">
            <strong>{VERDICT[verdict.verdict]}</strong><span class="ai">AI</span>
            {#if verdict.quote}<q lang={source.language || undefined} dir="auto">{verdict.quote}</q>{/if}
            {#if verdict.missing}<p>Missing: {verdict.missing}</p>{/if}
            {#if verdict.why}<p>{tm(verdict.why)}</p>{/if}
            <p class="muted">This only says what is in the source, not whether it is true.</p>
          </div>{/if}
      {/if}
      <p class="buttons">
        {#if source && aiOn() && may}<button
            class:main={!verdict}
            disabled={shared.busy}
            onclick={() => judge(!!verdict)}
          >
            {verdict ? 'Ask again' : 'Have the AI judge it'}
          </button>{/if}<button onclick={() => show(claim.begin, claim.end - claim.begin)}>
          Show in the text
        </button>{#if find && (error || source)}<button onclick={() => find(claim)}>
            Find another source with AI
          </button>{/if}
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
  p {
    margin: 8px 0 0;
  }
  blockquote {
    margin: 8px 0 0;
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--accent);
    overflow-wrap: anywhere;
  }
  .sources,
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    margin-top: 9px;
  }
  .sources button {
    max-width: 100%;
    padding: 3px 9px;
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sources [aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--choose);
  }
  .lines {
    position: relative;
    max-height: 260px;
    overflow-y: auto;
    margin-top: 8px;
    padding: 8px 11px;
    border: 1px solid var(--edge);
    border-radius: 6px;
    background: var(--surface);
    overflow-wrap: anywhere;
  }
  .lines p {
    margin: 0 0 6px;
  }
  .best {
    border-inline-start: 3px solid var(--accent);
    padding-inline-start: 8px;
  }
  mark {
    color: inherit;
    background: var(--choose);
    border-radius: 2px;
  }
  .copied {
    margin-top: 10px;
    padding: 2px 12px 10px;
    border: 1px solid var(--edge);
    border-radius: 6px;
    background: var(--warning);
  }
  .two {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 260px), 1fr));
    gap: 0 16px;
  }
  h4 {
    font-size: 13px;
    margin: 8px 0 0;
  }
  .two blockquote {
    margin-top: 3px;
  }
  .missing {
    background: var(--dropped);
  }
  .verdict {
    margin-top: 10px;
    padding: 9px 12px;
    border: 1px solid var(--edge);
    border-inline-start-width: 4px;
    border-radius: 6px;
    background: var(--surface);
  }
  .verdict.yes {
    border-inline-start-color: var(--accent);
  }
  .verdict:is(.partly, .no) {
    border-inline-start-color: var(--error);
  }
  .ai {
    font-size: 12px;
    font-weight: 650;
    margin-inline-start: 7px;
    padding: 0 5px;
    border-radius: 4px;
    background: var(--choose);
  }
  q {
    display: block;
    margin-top: 6px;
  }
</style>
