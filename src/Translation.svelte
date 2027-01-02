<script>
  import { nl } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onDestroy, onMount, untrack } from 'svelte';
  import { aiOn, askLogin, shared, say, call, runCommand, isSaveKey } from './shared.svelte.js';
  import { previewPage } from './preview.js';
  import Preview from './Preview.svelte';
  import { alreadyOpen, open } from './tabs.svelte.js';
  import AiNote from './AiNote.svelte';
  import CategoryField from './CategoryField.svelte';
  import Confirm from './Confirm.svelte';
  import TrashLink from './TrashLink.svelte';
  import { tagged } from './summary.js';
  import TranslatePart from './TranslatePart.svelte';
  import LanguageChoice from './LanguageChoice.svelte';
  import TalkCredit from './TalkCredit.svelte';
  import { exampleSource, IMPORTS, isDutchWikipedia, projectOf, sourceLanguages } from './sourcelanguages.js';
  import { languageOf } from './wiki.js';
  import ImportHistory from './ImportHistory.svelte';
  let { tab: given } = $props();
  // The prop follows the visible tab, also while something here still runs. This screen keeps its own.
  const tab = untrack(() => given);
  const dutch = $derived(isDutchWikipedia(tab.wiki));
  let list = $state([]);
  let v = $state(null);
  let updated = $state(untrack(() => ({ input: '', language: sourceLanguages(tab.wiki)[0][0] })));
  let sandbox = $state(untrack(() => tab.s.sandbox ?? true));
  let summary = $state(untrack(() => tab.s.summary ?? ''));
  let ownSummary = $state(untrack(() => tab.s.summary !== undefined));
  $effect(() => {
    const place = { sandbox, summary: ownSummary ? summary : undefined };
    untrack(() => {
      if (tab.s.id) tab.s = { id: tab.s.id, ...place };
    });
  });
  let example = $state('');
  let busy = $state(false);

  async function load() {
    if (!tab.s.id) {
      v = null;
      list = (await call('translations', { wiki: tab.wiki })) ?? [];
      return;
    }
    try {
      const r = await invoke('translation', { id: tab.s.id });
      v = r;
      tab.name = r.article ? r.source : r.title;
    } catch {
      tab.s = {};
      await load();
    }
  }
  onMount(() => {
    load();
    // Update one section, so that text you type elsewhere stays.
    const u = listen('translated', async (e) => {
      if (!v?.parts.some((d) => d.id === e.payload)) return;
      const r = await invoke('translation', { id: v.id }).catch(() => null);
      const d = r?.parts.find((x) => x.id === e.payload);
      const n = v?.parts.findIndex((x) => x.id === e.payload) ?? -1;
      if (d && n >= 0 && !v.parts[n].text.trim()) v.parts[n] = d;
    });
    return () => u.then((f) => f());
  });
  function choose(id) {
    if (!alreadyOpen(id, tab.id)) {
      tab.s = { id };
      load();
    }
  }
  async function begin(e) {
    e.preventDefault();
    if (shared.busy) return;
    shared.busy = true;
    shared.progress = null;
    let id;
    try {
      id = await invoke('translate_new', {
        wiki: tab.wiki,
        input: updated.input,
        language: updated.language,
        article: null,
      });
      say('');
    } catch (x) {
      say(x, true);
    }
    shared.busy = false;
    shared.progress = null;
    if (id) choose(id);
  }
  async function dropped({ id, title, source }) {
    const done = (await call('translate_delete', { id })) !== undefined;
    await load();
    if (done) say(`${title || source} is in the trash for 30 days.`);
  }
  const empty = $derived(v?.parts.filter((d) => !d.text.trim()) ?? []);
  const ready = $derived(v?.parts.filter((d) => d.checked && d.text.trim()).length ?? 0);
  const all = $derived(!!v && ready === v.parts.length);
  const target = $derived(
    !v
      ? ''
      : sandbox && v.history?.ready
        ? v.history.page
        : sandbox
          ? nl(`${v.space}:${v.account}/${v.title}`)
          : v.title,
  );
  const ai = $derived(v?.parts.some((d) => d.ai && d.text.trim()));
  // Also behind a summary of your own.
  $effect(() => {
    if (ai)
      untrack(() => {
        if (ownSummary && summary.trim()) summary = tagged(summary);
      });
  });
  $effect(() => {
    if (!v || ownSummary) return;
    // Only the Dutch Wikipedia expects a remark about AI; the hashtag goes everywhere.
    const s = nl(
      `${v.credit}${ai && dutch ? `; AI-ontwerp, ${all ? 'volledig nagekeken' : 'nog niet volledig nagekeken'}` : ''}`,
    );
    summary = ai ? tagged(s) : s;
  });
  const lost = $derived(
    !v
      ? []
      : [
          ['Links without an article on this wiki, now plain text', v.losses.links],
          ['Templates that this wiki does not have', v.losses.templates],
          ['Categories without an equivalent on this wiki', v.losses.categories],
          ['Images that are not on Commons', v.losses.files],
        ].filter((x) => x[1].length),
  );
  let titleTimer;
  function saveTitle() {
    clearTimeout(titleTimer);
    titleTimer = null;
    call('translate_title', { id: v.id, title: v.title });
  }
  function title() {
    tab.name = v.title || 'Translation';
    clearTimeout(titleTimer);
    titleTimer = setTimeout(saveTitle, 300);
  }
  onDestroy(() => {
    if (titleTimer) saveTitle();
  });
  // The sections save themselves on the same key; if that fails, their error comes after this message.
  function saveKey(e) {
    if (!isSaveKey(e) || !v) return;
    e.preventDefault();
    if (titleTimer) saveTitle();
    say('Your changes are saved in the app. Nothing has been published.');
  }
  // The sections save themselves after a short delay.
  const settle = () => new Promise((r) => setTimeout(r, 450));
  async function translateAi(parts) {
    await runCommand('translate_ai', { id: v.id, parts });
  }
  async function showExample() {
    if (example) {
      example = '';
      return;
    }
    busy = true;
    await settle();
    const r = await call('translate_example', { id: v.id, title: v.title });
    busy = false;
    if (r) example = previewPage(r);
  }
  /** The names come back without their namespace. */
  async function categories(names) {
    const r = await call('translate_categories', { id: v.id, categories: names });
    if (r) v.categories = r;
    return !!r;
  }
  async function toArticle() {
    busy = true;
    await settle();
    const r = await call('article_translation', { id: v.article, translation: v.id });
    busy = false;
    if (r) {
      open('article', { id: v.article });
      say(r);
    }
  }
  async function place() {
    busy = true;
    await settle();
    await invoke('translate_title', { id: v.id, title: v.title }).catch(() => {});
    const r = await call('translate_publish', { id: v.id, sandbox, summary });
    busy = false;
    if (r) {
      say(r);
      await fresh();
    }
  }
  /** What changed on the wiki; the sections stay as they are on the screen. */
  async function fresh() {
    const n = await call('translation', { id: v.id });
    if (n) {
      v.placed = n.placed;
      v.talk = n.talk;
      v.history = n.history;
    }
  }
</script>

<svelte:window onkeydown={saveKey} />

{#if v}
  <div class="role">
    <div class="heading">
      {#if !v.article}<label class="title">Title on this wiki<input bind:value={v.title} oninput={title} /></label>{/if}
      <p>
        Source: <button
          class="link"
          onclick={() => call('open_source', { wiki: tab.wiki, language: v.language, rev: v.rev, wikidata: '' })}
        >
          {v.source}
        </button>
        ({v.language}). {ready} of {v.parts.length} sections checked.
      </p>
      {#if v.existing}<p class="block caution">
          There is already an article about this on this wiki: <button
            class="link"
            onclick={() => call('open_wiki', { wiki: tab.wiki, title: v.existing, view: true })}
          >
            {v.existing}
          </button>. Better to expand that one.
        </p>{/if}
      {#if v.history && !v.article}<ImportHistory
          id={v.id}
          wiki={tab.wiki}
          history={v.history}
          changed={fresh}
        />{:else if v.history}<p class="block">
          German Wikipedia wants the history of the source imported before you publish a translation. Ask for it on <button
            class="link"
            onclick={() => call('open_wiki', { wiki: tab.wiki, title: IMPORTS, view: true })}
          >
            {IMPORTS}
          </button>.
        </p>{/if}
      <p class="block">
        {#if dutch}Dutch Wikipedia has no consensus on AI text: an article written with it may be deleted. Use an AI
          draft as a rough version, check the sources and rewrite where needed.{:else}Many Wikipedias restrict AI text,
          and some forbid it: read the rules of this wiki first. Use an AI draft as a rough version, check the sources
          and rewrite where needed.{/if}
      </p>
      {#if ai}<AiNote />{/if}
      {#if !v.article}{#if v.categories.length}<p>
            Categories: {#each v.categories as c, n}{n ? ' · ' : ''}<span dir="auto">{c}</span>
              <button
                class="link"
                aria-label="Remove {c}"
                onclick={() => categories(v.categories.filter((x) => x !== c))}
              >
                Remove
              </button>{/each}
          </p>
        {:else}<CategoryField wiki={tab.wiki} add={(name) => categories([...v.categories, name])} />{/if}{/if}
      {#if v.talk && v.placed[v.title]}<TalkCredit title={v.title} lines={[v.talk]} />{/if}
      {#if lost.length}<details>
          <summary>Not carried over</summary>{#each lost as [n, xs]}<p><strong>{n}:</strong> {xs.join(', ')}</p>{/each}
        </details>{/if}
      <p class="row">
        {#if empty.length && aiOn()}<button
            class="main"
            disabled={shared.busy}
            onclick={() => translateAi(empty.map((d) => d.id))}
          >
            AI draft for {empty.length} empty {empty.length === 1 ? 'section' : 'sections'}
          </button>{/if}<button
          disabled={busy || empty.length === v.parts.length}
          aria-pressed={!!example}
          onclick={showExample}
        >
          {example ? 'Close preview' : 'Preview'}
        </button>
      </p>
    </div>
    {#if example}<Preview html={example} title={v.title} look="in-translation" />
    {:else}{#each v.parts as d, n (d.id + (d.ai ? 'a' : ''))}<TranslatePart
          lang={languageOf(tab.wiki)}
          bind:d={v.parts[n]}
          ai={() => translateAi([d.id])}
        />{/each}{/if}
  </div>
  {#if v.article}
    <footer>
      <button class="main" disabled={busy || !ready} onclick={toArticle}>
        Put checked sections into the article
      </button><span class="muted">
        {#if dutch}The article gets the required attribution right away.{:else}The required attribution is added for
          you, in the article or in the summary.{/if}
      </span>
    </footer>
  {:else}
    <footer>
      <label>
        Publish as<select bind:value={sandbox}>
          <option value={true}>Sandbox under my user page</option><option value={false} disabled={!all}>
            Article{all ? '' : ' (check everything first)'}
          </option>
        </select>
      </label>
      <label class="sam">
        Edit summary<input
          placeholder="Optional"
          bind:value={summary}
          oninput={() => (ownSummary = true)}
          maxlength="480"
        />
      </label>
      {#if !sandbox && !v.categories.length && !v.placed[target]}<Confirm
          label="Publish"
          yes="Publish without a category"
          disabled={busy || !v.title.trim() || !all}
          action={place}
        />
      {:else}<button
          class="main"
          disabled={busy || !v.title.trim() || empty.length === v.parts.length || (!sandbox && !all)}
          onclick={place}
        >
          {v.placed[target] ? 'Update' : 'Publish'}{shared.inst?.testmode ? ' (test)' : ''}
        </button>{/if}
      {#if v.placed[target]}<button onclick={() => call('open_wiki', { wiki: tab.wiki, title: target, view: true })}>
          View
        </button>{/if}
      {#if v.placed[v.title] && v.wikidata}<button
          onclick={() => call('open_source', { language: '', rev: 0, wikidata: v.wikidata })}
        >
          Link on Wikidata
        </button>{/if}
      <span class="muted">
        {#if sandbox && !v.account}<button
            class="link"
            onclick={async () => {
              if (await askLogin()) v.account = shared.accounts.find((x) => x.hand)?.name ?? '';
            }}
          >
            Log in to publish this in your sandbox.
          </button>{:else}Becomes {target}{/if}
      </span>
    </footer>{/if}
{:else if !tab.s.id}
  <section>
    <h2>Translate article</h2>
    {#if !projectOf(tab.wiki)}<p>This wiki has no versions in other languages to translate from.</p>{:else}<form
        onsubmit={begin}
      >
        <label>
          Address or title of the source article<input
            bind:value={updated.input}
            required
            placeholder={exampleSource(tab.wiki)}
          />
        </label>
        <LanguageChoice label="Language, if you give a title" wiki={tab.wiki} bind:value={updated.language} />
        <p><button class="main" disabled={shared.busy || !updated.input.trim()}>Get source</button></p>
      </form>{/if}
    <p class="muted">
      The app converts links, categories, images and citation templates. After that you translate yourself, or ask for
      an AI draft per section.
    </p>
    {#if list.length}
      <h3>Your translations</h3>
      <ul>
        {#each list as x (x.id)}<li>
            <button class="link" onclick={() => choose(x.id)}>{x.title}</button>
            <span class="muted">from {x.language}: {x.source}, {x.ready} of {x.total} checked</span>
            <button onclick={() => dropped(x)}>Remove</button>
          </li>{/each}
      </ul>
    {/if}
    <p><TrashLink after={list} /></p>
  </section>
{/if}

<style>
  .role {
    container-type: inline-size;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border-top: 1px solid var(--edge);
    padding: 14px 20px 24px;
  }
  .heading {
    max-width: 900px;
    font-size: 14px;
  }
  .heading p,
  details {
    margin-top: 9px;
  }
  .title input {
    font-size: 18px;
    font-weight: 600;
    margin-top: 3px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  :global(iframe.in-translation) {
    width: 100%;
    height: 62vh;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: #fff;
    margin-top: 14px;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: end;
    padding: 9px 20px 11px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
  .sam {
    flex: 1 1 320px;
  }
  section {
    overflow-y: auto;
    flex: 1;
    padding: 26px;
    border-top: 1px solid var(--edge);
  }
  section form,
  section > p {
    max-width: 520px;
  }
  section :global(label) {
    display: block;
    margin-top: 10px;
  }
  section p {
    margin-top: 12px;
  }
  h2 {
    font-size: 21px;
  }
  h3 {
    font-size: 16px;
    margin-top: 24px;
  }
  ul {
    margin: 6px 0;
    padding-inline-start: 20px;
  }
  li {
    margin-top: 6px;
  }
</style>
