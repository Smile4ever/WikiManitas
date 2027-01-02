<script module>
  // What you found stays while the app is open, per wiki, so that you can start one article after another.
  const memory = $state({});
</script>

<script>
  import { onMount, untrack } from 'svelte';
  import { call } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import LanguageChoice from './LanguageChoice.svelte';
  import { sourceLanguages } from './sourcelanguages.js';
  import { hostOf } from './wiki.js';
  /** `start` gets the title, 'chat', 'itself' or 'translation', and the idea. */
  let { wiki, start, disabled, drafts = [] } = $props();
  const languages = $derived(sourceLanguages(wiki));
  const kept = untrack(
    () => (
      (memory[hostOf(wiki)] ??= {
        way: 'page',
        page: '',
        topics: [],
        language: languages[0][0],
        subject: '',
        ideas: null,
        from: '',
      }),
      memory[hostOf(wiki)]
    ),
  );
  const mine = $derived(new Map(drafts.map((x) => [x.title, x.placed])));
  const MOST = 60;
  let busy = $state(false);
  let find = $state('');
  let all = $state(false);
  onMount(async () => {
    if (kept.page) return;
    const r = await call('idea_places', { wiki });
    if (r) {
      kept.page ||= r.page;
      kept.topics = r.topics;
    }
  });
  async function look(e) {
    e.preventDefault();
    busy = true;
    find = '';
    all = false;
    const from = kept.way === 'page' ? kept.page : kept.way === 'linked' ? '' : kept.subject;
    const r = await (kept.way === 'page'
      ? call('ideas_page', { wiki, title: kept.page })
      : kept.way === 'linked'
        ? call('ideas_linked', { wiki })
        : call('ideas_abroad', { wiki, language: kept.language, subject: kept.subject }));
    busy = false;
    if (r) {
      kept.ideas = r;
      kept.from = from;
    }
  }
  const found = $derived(
    (kept.ideas ?? []).filter((x) => `${x.title} ${x.about}`.toLowerCase().includes(find.trim().toLowerCase())),
  );
  const ready = $derived(
    kept.way === 'linked' || (kept.way === 'page' ? kept.page : kept.language && kept.subject).trim(),
  );
  const nameOf = (k) => languages.find((x) => x[0] === k)?.[1] ?? k;
</script>

<h3>Looking for a subject?</h3>
<div class="ways" role="group" aria-label="Where to look for a subject">
  <button aria-pressed={kept.way === 'page'} onclick={() => (kept.way = 'page')}>On a wish list</button>
  <button aria-pressed={kept.way === 'abroad'} onclick={() => (kept.way = 'abroad')}>In another language</button>
  <button aria-pressed={kept.way === 'linked'} onclick={() => (kept.way = 'linked')}>Most linked</button>
</div>
<form onsubmit={look}>
  {#if kept.way === 'page'}
    <label>Page with wanted articles<input bind:value={kept.page} list="topics" required spellcheck="false" /></label>
    <datalist id="topics">
      {#each kept.topics as t}<option value={t}></option>{/each}
    </datalist>
    <p class="muted">
      For example your own list, a page of this wiki with requested articles, or any article: you see the links to
      articles that do not exist yet.
    </p>
  {:else if kept.way === 'linked'}
    <p class="muted">
      Articles that do not exist yet, with those that most pages link to first. Many of these links come from navigation
      boxes.
    </p>
  {:else}
    <div class="two">
      <label>Subject<input bind:value={kept.subject} required placeholder="For example linux software" /></label>
      <div><LanguageChoice label="Language" {wiki} bind:value={kept.language} /></div>
    </div>
    <p class="muted">
      Search in that language. You see the articles that do not exist on this wiki, with those in the most languages
      first.
    </p>
  {/if}
  <p><button disabled={busy || !ready}>{busy ? 'Searching' : 'Show subjects'}</button></p>
</form>
{#if kept.ideas}
  <div class="result">
    <p class="row" role="status">
      <strong>
        {kept.ideas.length ? `${kept.ideas.length} articles that do not exist yet` : 'No missing articles found.'}
      </strong> <span class="muted" dir="auto">{kept.from}</span>
      {#if kept.ideas.length > 12}<input
          class="find"
          aria-label="Filter the subjects"
          placeholder="Filter"
          bind:value={find}
        />{/if}
    </p>
    <ul>
      {#each all ? found : found.slice(0, MOST) as x (x.title)}
        <li>
          <span class="what">
            <button
              class="link"
              {disabled}
              title="Start an article about {x.title}"
              onclick={() => start(x.title, 'chat', x)}
            >
              {x.title}
            </button>
            <span class="muted">
              {#if mine.has(x.title)}<strong>{mine.get(x.title) ? 'published' : 'Draft'}</strong>{x.about ||
                x.languages > 1
                  ? ', '
                  : ''}{/if}{x.about}{#if x.languages > 1}{x.about
                  ? ', '
                  : ''}{`in ${x.languages} languages`}{/if}{#if x.links}{`${x.links} links`}{/if}
            </span>
            {#if x.taken}<button class="link small" onclick={() => open('page', { title: x.title }, x.title)}>
                A page with this title exists
              </button>{/if}
          </span>
          {#if x.source}<button
              class="minor"
              {disabled}
              title={x.source}
              onclick={() => start(x.title, 'translation', x)}
            >
              Translate from {nameOf(x.language)}
            </button>{/if}
        </li>
      {/each}
    </ul>
    {#if found.length > MOST && !all}<p>
        <button class="link" onclick={() => (all = true)}>Show all ({found.length})</button>
      </p>{/if}
  </div>
{/if}

<style>
  h3 {
    font-size: 16px;
    margin-top: 26px;
  }
  .ways {
    display: flex;
    gap: 6px;
    margin-top: 8px;
  }
  .ways button {
    padding: 5px 12px;
    font-size: 14px;
  }
  .ways button[aria-pressed='true'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  form {
    max-width: 620px;
  }
  .result {
    max-width: 1240px;
  }
  form :global(label) {
    display: block;
    margin-top: 10px;
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 180px;
    gap: 14px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: center;
    margin-top: 16px;
  }
  .find {
    width: 180px;
  }
  /* Next to each other when there is room; the gaps are the lines. */
  ul {
    list-style: none;
    margin: 8px 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 380px), 1fr));
    gap: 6px;
    font-size: 14px;
  }
  li {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 7px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
  }
  .what {
    flex: 1;
    min-width: 0;
    display: grid;
    justify-items: start;
  }
  .what .link {
    text-align: start;
  }
  .what :is(.muted, .small) {
    font-size: 13px;
  }
  .minor {
    flex: none;
    padding: 2px 10px;
    font-size: 13px;
  }
</style>
