<script>
  import { asis, nl, tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { aiOn, askLogin, shared, say, call, runCommand, isSaveKey } from './shared.svelte.js';
  import { previewPage } from './preview.js';
  import Preview from './Preview.svelte';
  import LivePreview from './LivePreview.svelte';
  import Thinking from './Thinking.svelte';
  import { waiting } from './chats.svelte.js';
  import OpenUrl from './OpenUrl.svelte';
  import { open, alreadyOpen } from './tabs.svelte.js';
  import { pagediff } from './pagediff.js';
  import Toolbar from './Toolbar.svelte';
  import WikiText from './WikiText.svelte';
  import Diff from './Diff.svelte';
  import AiModel from './AiModel.svelte';
  import AiNote from './AiNote.svelte';
  import CategoryField from './CategoryField.svelte';
  import Confirm from './Confirm.svelte';
  import TrashLink from './TrashLink.svelte';
  import { undoRow } from './diff.js';
  import { tagged } from './summary.js';
  import Ideas from './Ideas.svelte';
  import LanguageChoice from './LanguageChoice.svelte';
  import TalkCredit from './TalkCredit.svelte';
  import { linksTo } from './newtask.js';
  import { exampleSource, isDutchWikipedia, projectOf, sourceLanguages } from './sourcelanguages.js';
  import { languageOf } from './wiki.js';
  let { tab: given } = $props();
  // The prop follows the visible tab, also while something here still runs. This screen keeps its own.
  const tab = untrack(() => given);
  // Another default wiki can be chosen while this is open; the tab then stays on its own wiki.
  const language = $derived(languageOf(tab.wiki));
  const dutch = $derived(isDutchWikipedia(tab.wiki));
  const QUICK = [
    'Find reliable sources on this subject.',
    'Write a first version based on the sources.',
    'What information is still missing?',
    'Make the text more factual and shorter.',
  ];
  let a = $state(null);
  // The title when it was loaded: only of that one it is known whether the article exists.
  let named = $state('');
  let list = $state([]);
  let title = $state('');
  let loading = $state(false);
  let part = $state(untrack(() => (!aiOn() && (tab.s.part ?? 'chat') === 'chat' ? 'sources' : (tab.s.part ?? 'chat'))));
  let question = $state(untrack(() => tab.s.question ?? ''));
  let viewed = $state(null);
  // The proposal you look at, without the changes that you took out of it.
  let offered = $state('');
  let example = $state('');
  let check = $state([]);
  // The text only leads to another page: no sources to check, no category, and the wiki writes the summary itself.
  let redirect = $state(false);
  let sourceUrl = $state('');
  let vert = $state(untrack(() => ({ input: '', language: sourceLanguages(tab.wiki)[0][0] })));
  // Where to publish: 'sandbox', 'article', or 'page' for the full title in `page`.
  let where = $state(untrack(() => tab.s.where ?? (tab.s.sandbox === false ? 'article' : 'sandbox')));
  let page = $state(untrack(() => tab.s.page ?? ''));
  let summary = $state(untrack(() => tab.s.summary ?? ''));
  let ownSummary = $state(untrack(() => tab.s.summary !== undefined));
  let busy = $state(false);
  let field = $state();
  let marks = $state.raw();
  // The table that is open as a grid.
  let table = $state.raw(null);
  let bar = $state();
  let conversation = $state();
  $effect(() => {
    const place = { part, question, where, page, summary: ownSummary ? summary : undefined };
    untrack(() => {
      if (tab.s.id) tab.s = { id: tab.s.id, ...place };
    });
  });

  async function load() {
    if (!tab.s.id) {
      a = null;
      list = (await call('articles', { wiki: tab.wiki })) ?? [];
      if (tab.s.title) {
        const t = tab.s.title;
        tab.s = {};
        await begin(t);
      }
      return;
    }
    try {
      a = await invoke('article', { id: tab.s.id });
      tab.name = a.title;
      named = a.title;
      saved = snapshot();
    } catch {
      tab.s = {};
      await load();
      return;
    }
    await tick();
    conversation?.scrollTo(0, conversation.scrollHeight);
  }
  onMount(() => {
    load();
  });
  async function begin(t, d = 'chat', idea = null) {
    loading = true;
    const id = await call('article_new', { wiki: tab.wiki, title: t });
    loading = false;
    if (!id || alreadyOpen(id, tab.id)) return;
    part = d;
    tab.s = { id, part: d, question: '' };
    if (d !== 'itself') showTools(true);
    await load();
    // An idea with an article in another language: that one is filled in.
    if (idea?.source)
      vert = {
        input: sourceLanguages(tab.wiki).some((x) => x[0] === idea.language)
          ? idea.source
          : asis(
              `https://${idea.language}.${projectOf(tab.wiki) || 'wikipedia'}.org/wiki/${encodeURIComponent(idea.source)}`,
            ),
        language: idea.language,
      };
    if (d === 'translation' && idea?.source && !a?.translations.length) await translation();
    if (d === 'itself') {
      part = 'sources';
      await tick();
      field?.focus();
    }
  }
  async function dropped({ id, title }) {
    const done = (await call('article_delete', { id })) !== undefined;
    await load();
    if (done) say(`${title} is in the trash for 30 days.`);
  }

  // Saving happens by itself; also when switching tabs.
  let saved = '';
  const snapshot = () => (a ? JSON.stringify([a.title, a.text, a.checked]) : '');
  async function save() {
    const now = snapshot();
    if (!a || now === saved) return;
    saved = now;
    return invoke('article_save', { id: a.id, title: a.title, text: a.text, checked: a.checked }).then(
      () => true,
      (e) => {
        say(e, true);
        if (saved === now) saved = '';
        return false;
      },
    );
  }
  $effect(() => {
    snapshot();
    const h = setTimeout(save, 400);
    return () => clearTimeout(h);
  });
  onDestroy(() => {
    save();
  });
  async function saveKey(e) {
    if (!isSaveKey(e) || !a) return;
    e.preventDefault();
    if ((await save()) !== false) say('Your changes are saved in the app. Nothing has been published.');
  }
  $effect(() => {
    if (!a) return;
    const [t, n] = [a.text, a.title];
    let old = false;
    const h = setTimeout(
      () =>
        invoke('article_check', { id: a.id, title: n, text: t }).then(
          (r) => {
            if (!old) {
              check = r.notes;
              redirect = r.redirect;
            }
          },
          () => {},
        ),
      350,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  // Every change undoes the check.
  const changed = () => {
    if (a.checked) a.checked = false;
  };
  let previousText = null;
  $effect(() => {
    const t = a?.text ?? null;
    untrack(() => {
      if (previousText !== null && t !== null && t !== previousText && a.checked) changed();
      previousText = t;
    });
  });

  const toEnd = async () => {
    await tick();
    conversation?.scrollTo(0, conversation.scrollHeight);
  };
  // The question goes into the conversation right away, and the field is empty for the next one.
  const asked = $derived(a ? waiting[a.id] : undefined);
  async function send(text = question) {
    text = text.trim();
    if (shared.busy || asked || !text) return;
    const { id } = a;
    waiting[id] = { question: text, since: Date.now(), state: 'busy' };
    if (question.trim() === text) question = '';
    toEnd();
    await save();
    const ok = await runCommand('article_chat', { id, question: text }, true);
    waiting[id].state = ok ? 'answered' : 'failed';
  }
  // Also when you were in another tab in the meantime: the screen that is there now takes the answer.
  $effect(() => {
    if (asked && asked.state !== 'busy') untrack(() => settle(a.id, asked));
  });
  async function settle(id, { question: text, state }) {
    if (state === 'failed') {
      delete waiting[id];
      // A question that fails goes back to the field, before what you typed since.
      question = [text, question].filter((x) => x.trim()).join('\n');
      return;
    }
    const n = await call('article', { id });
    delete waiting[id];
    if (!n || a?.id !== id) return;
    a.messages = n.messages;
    // The AI can add sources itself.
    a.sources = n.sources;
    const b = n.messages.at(-1);
    if (b?.proposal) look(b);
    toEnd();
  }
  function look(b) {
    if (viewed?.id !== b.id) offered = b.proposal;
    viewed = b;
    example = '';
  }
  async function decision(b, over) {
    const text = over && viewed?.id === b.id ? offered : null;
    await save();
    await call('article_proposal', { id: a.id, message: b.id, over, text });
    viewed = null;
    if (over) previousText = null;
    // Also behind a summary of your own.
    if (over && ownSummary && summary.trim()) summary = tagged(summary);
    await load();
  }
  /** Only the draft. What is on the wiki already keeps its title until you move it. */
  function retitle(t) {
    if (a.title && page.endsWith(a.title)) page = page.slice(0, -a.title.length) + t;
    a.title = t;
    tab.name = t;
    save();
  }
  async function movePlaced(from, to) {
    busy = true;
    await save();
    const r = await call('article_move', { id: a.id, from, to });
    busy = false;
    if (r) {
      say(r.message);
      a.placed = r.placed;
    }
  }
  async function source(url) {
    busy = true;
    const r = await call('article_source', { id: a.id, url });
    busy = false;
    if (!r) return false;
    say(r);
    const n = await call('article', { id: a.id });
    if (n) a.sources = n.sources;
    return true;
  }
  // The check says so in English; the screen translates it.
  const bare = $derived(!!a?.text.trim() && check.includes(asis('There is no category in it yet.')));
  async function categorise(name) {
    const r = await call('article_category', { wiki: tab.wiki, text: a.text, name });
    if (r) a.text = r;
    return !!r;
  }
  const has = (url) => a.sources.some((b) => b.url === url);
  async function deleteSource(nr) {
    await save();
    if (
      await invoke('article_source_delete', { id: a.id, nr }).then(
        () => true,
        (e) => say(e, true),
      )
    )
      a.sources = a.sources.filter((b) => b.nr !== nr);
  }
  async function footnote(nr) {
    viewed = null;
    example = '';
    await tick();
    const r = await call('article_footnote', { id: a.id, nr, text: a.text });
    if (r) bar.addIn(r);
  }
  async function translation(e) {
    e?.preventDefault();
    if (shared.busy) return;
    shared.busy = true;
    shared.progress = null;
    let id;
    try {
      id = await invoke('translate_new', { wiki: tab.wiki, input: vert.input, language: vert.language, article: a.id });
      say('');
    } catch (x) {
      say(x, true);
    }
    shared.busy = false;
    shared.progress = null;
    if (id) {
      await save();
      open('translation', { id });
    }
  }
  async function setIn(v) {
    await save();
    const r = await call('article_translation', { id: a.id, translation: v.id });
    if (r) {
      previousText = null;
      await load();
      say(r);
    }
  }
  async function outline() {
    const r = await call('article_outline', { id: a.id, title: a.title, text: a.text });
    if (r) a.text = r;
  }
  async function showExample() {
    if (example) {
      example = '';
      return;
    }
    viewed = null;
    busy = true;
    const r = await call('article_example', { id: a.id, title: a.title, text: a.text });
    busy = false;
    if (r) example = previewPage(r);
  }
  // The preview next to the text, as in the editor for one page; the choice is the same one. The tools make room for it if they have to.
  const TEXT = 900,
    SIDE = 380;
  let width = $state(0);
  let beside = $state(localStorage.getItem('beside') === '1');
  let tools = $state(localStorage.getItem('articletools') !== '0');
  const showTools = (on) => {
    tools = on;
    localStorage.setItem('articletools', on ? '1' : '0');
  };
  const showBeside = $derived(beside && width - (tools ? SIDE : 0) >= TEXT);
  const together = $derived(showBeside && !viewed && !example && !!a?.text.trim());
  function toggleBeside() {
    beside = !showBeside;
    localStorage.setItem('beside', beside ? '1' : '');
    if (width - SIDE < TEXT) showTools(!beside);
  }
  let live = $state('');
  let previewed = '';
  $effect(() => {
    if (!together) return;
    const now = { id: a.id, title: a.title, text: a.text },
      key = JSON.stringify(now);
    if (key === previewed) return;
    let late = false;
    const h = setTimeout(
      () =>
        invoke('article_example', now).then(
          (r) => {
            if (!late) {
              live = previewPage(r);
              previewed = key;
            }
          },
          () => {},
        ),
      untrack(() => live) ? 1200 : 0,
    );
    return () => {
      late = true;
      clearTimeout(h);
    };
  });
  const own = $derived(a ? nl(`${a.space}:${a.account}/`) : '');
  const inSandbox = $derived(a ? own + a.title : '');
  /** Published by this app under an earlier title: [from, to]. A page that you named yourself is not one of these. */
  const earlier = $derived(
    !a?.title.trim()
      ? []
      : Object.keys(a.placed)
          .filter(
            (x) => x !== a.title && x !== inSandbox && x !== page.trim() && (x.startsWith(own) || !x.includes(':')),
          )
          .map((x) => [x, x.startsWith(own) ? inSandbox : a.title])
          .filter(([, to]) => !a.placed[to]),
  );
  const target = $derived(!a ? '' : where === 'page' ? page.trim() : where === 'sandbox' ? inSandbox : a.title);
  // The page it was published as before, or else the sandbox as an example to change.
  function chosen() {
    if (where === 'page' && !page.trim())
      page = Object.keys(a.placed).find((x) => x !== a.title && x !== inSandbox) ?? inSandbox;
  }
  const outTranslation = $derived(
    a?.text.match(/\{\{Bronvermelding anderstalige Wikipedia\|taal=([^|}]+)\|titel=([^|}]+)/),
  );
  // Translations of which something is in the text. On the Dutch Wikipedia the text itself says so.
  const used = $derived(a?.translations.filter((v) => v.used) ?? []);
  const talk = $derived(used.map((v) => v.talk).filter(Boolean));
  // Summaries end up on the wiki and therefore stay in its language. Only the Dutch Wikipedia expects a remark about AI in them.
  $effect(() => {
    if (!a || ownSummary) return;
    const s = redirect
      ? ''
      : (dutch
          ? [
              a.new,
              outTranslation ? nl(`deels vertaald vanaf [[:${outTranslation[1]}:${outTranslation[2]}]]`) : '',
              a.ai ? nl(`met hulp van AI, ${a.checked ? 'volledig nagekeken' : 'nog niet volledig nagekeken'}`) : '',
            ]
          : [a.new, ...used.map((v) => v.credit)]
        )
          .filter(Boolean)
          .join('; ');
    summary = a.ai ? tagged(s) : s;
  });
  async function place() {
    if (table?.steps.length) {
      example = '';
      say('Put the table in the text or close it first.', true);
      return;
    }
    busy = true;
    await save();
    const r = await call('article_publish', {
      id: a.id,
      sandbox: where === 'sandbox',
      page: where === 'page' ? page : null,
      summary,
    });
    busy = false;
    if (r) {
      say(r.message);
      if (where === 'page') page = r.target;
      const n = await call('article', { id: a.id });
      if (n) {
        a.placed = n.placed;
        a.translations = n.translations;
      }
    }
  }
  const rows = $derived(viewed ? pagediff(a.text, offered) : []);
</script>

<svelte:window onkeydown={saveKey} />

{#snippet choice(b)}{#if b.base === a.text}<button
      class="main"
      disabled={viewed?.id === b.id && offered === a.text}
      onclick={() => decision(b, true)}
    >
      Accept
    </button>{:else}{#key b.id}<Confirm
        label="Accept"
        yes={'Accept anyway, my later changes are lost'}
        action={() => decision(b, true)}
      />{/key}{/if}<button onclick={() => decision(b, false)}>Do not accept</button>{/snippet}

{#if a}
  <div class="frame" bind:clientWidth={width}>
    <main class:alone={!tools}>
      <div class="links">
        <div class="heading">
          <input
            class="title"
            aria-label="Article title"
            bind:value={a.title}
            oninput={() => (tab.name = a.title || 'New article')}
          />
          <button onclick={outline}>Insert outline</button>
          <button aria-pressed={!!example} disabled={busy || !a.text.trim()} onclick={showExample}>
            {example ? 'Keep writing' : 'Preview'}
          </button>
          {#if width >= TEXT && !viewed && !example}<button
              aria-pressed={showBeside}
              disabled={!a.text.trim()}
              onclick={toggleBeside}
            >
              Preview beside the text
            </button>{/if}
          <button aria-pressed={tools} onclick={() => showTools(!tools)}>Tools</button>
        </div>
        {#if a.present && a.title === named && !a.placed[a.title]}<p class="block caution">
            An article with this title already exists. <button
              class="link"
              onclick={() => call('open_wiki', { wiki: tab.wiki, title: a.title, view: true })}
            >
              View
            </button>
          </p>{/if}
        {#each earlier as [from, to] (from)}<p class="block caution row">
            <span>Published as <strong dir="auto">{from}</strong>.</span>
            <Confirm
              label="Move to the new title"
              yes="Yes, move this page"
              disabled={busy}
              action={() => movePlaced(from, to)}
            />
          </p>{/each}
        {#if viewed}
          <div class="proposal">
            <p class="row">
              <strong>AI proposal</strong><span class="space"></span>
              {@render choice(viewed)}<button onclick={() => (viewed = null)}>Decide later</button>
            </p>
            {#if viewed.notes.length}<ul class="block caution">
                {#each viewed.notes as m}<li>{tm(m)}</li>{/each}
              </ul>{/if}
            {#if !tools || part !== 'chat'}<AiNote />{/if}
            <Diff {rows} undo={(r, n) => (offered = undoRow(offered, r, n))} />
          </div>
        {:else if example}<Preview html={example} title={a.title} look="in-article" />
        {:else}
          <Toolbar
            bind:this={bar}
            {field}
            bind:text={a.text}
            bind:summary
            bind:marks
            title={a.title}
            ai={false}
            parts={false}
            original={undefined}
            steps={undefined}
            bind:table
          />
          <div class="pair" class:together>
            <WikiText
              grow
              {marks}
              bind:field
              bind:value={a.text}
              aria-label="Article text"
              lang={language}
              dir={dutch ? undefined : 'auto'}
              spellcheck="true"
              placeholder="Write wikitext here, or ask for a proposal on the right."
            />
            {#if together}<LivePreview html={live} title={a.title} />{/if}
          </div>
        {/if}
        {#if a.placed[a.title] && talk.length}<TalkCredit title={a.title} lines={talk} />{/if}
        {#if !viewed && bare}<CategoryField wiki={tab.wiki} add={categorise} />{/if}
        {#if !viewed && check.length}<ul class="attention">
            {#each check as m}<li>{tm(m)}</li>{/each}
          </ul>{/if}
      </div>

      <aside hidden={!tools}>
        <div class="steps" role="group" aria-label="Tools">
          {#each [...(aiOn() ? [['chat', 'AI chat']] : []), ['sources', `Sources (${a.sources.length})`], ['translation', 'Translation']] as [k, n]}<button
              aria-current={part === k ? 'true' : undefined}
              onclick={() => (part = k)}
            >
              {n}
            </button>{/each}
        </div>
        {#if part === 'chat'}
          <div class="conversation" bind:this={conversation}>
            <p class="muted">
              {#if dutch}Dutch Wikipedia has no consensus on AI text: an article written with it may be deleted. The AI
                uses your sources, and can add sources itself.{:else}Many Wikipedias restrict AI text, and some forbid
                it: read the rules of this wiki first. The AI uses your sources, and can add sources itself.{/if}
            </p>
            {#each a.messages as b (b.id)}
              <div class="message" class:me={b.role === 'me'}>
                <p class="text">{b.text}</p>
                {#if b.sources.length}<ul>
                    {#each b.sources as x}<li>
                        <strong>{x.title || x.url}</strong>
                        {x.why}<br /><span class="muted address">{x.url}</span><br /><OpenUrl url={x.url} />
                        {#if has(x.url)}<span class="muted">Added</span>{:else}<button
                            class="minor"
                            disabled={busy}
                            onclick={() => source(x.url)}
                          >
                            Add as source
                          </button>{/if}
                      </li>{/each}
                  </ul>{/if}
                {#if b.title}<p class="row">
                    <span>New title: <strong dir="auto">{b.title}</strong></span>{#if b.title === a.title}<span
                        class="muted"
                      >
                        Applied
                      </span>{:else}<button class="minor" onclick={() => retitle(b.title)}>Use this title</button>{/if}
                  </p>{/if}
                {#if b.proposal}<p class="row">
                    {#if viewed?.id !== b.id}{@render choice(b)}{/if}<button
                      class="minor"
                      aria-pressed={viewed?.id === b.id}
                      onclick={() => look(b)}
                    >
                      View proposal
                    </button>
                  </p>
                {:else if b.status}<p class="muted">{b.status === 'accepted' ? 'Accepted' : 'Not accepted'}</p>{/if}
                {#if b.by}<AiModel by={b.by} />{/if}
              </div>
            {/each}
            {#if !a.messages.length && !asked}<div class="quick">
                {#each QUICK as t}<button disabled={shared.busy} onclick={() => send(t)}>{t}</button>{/each}
              </div>{/if}
            {#if asked}
              <div class="message me"><p class="text">{asked.question}</p></div>
              <div class="message" role="status">
                <Thinking
                  since={asked.since}
                  now={asked.now}
                  stop={() => {
                    shared.stopped = true;
                    invoke('stop');
                  }}
                />
              </div>
            {/if}
          </div>
          <AiModel /><AiNote />
          <form
            class="input"
            onsubmit={(e) => {
              e.preventDefault();
              send();
            }}
          >
            <textarea
              rows="3"
              aria-label="Message to the AI"
              placeholder="Ask something, or say what should change"
              bind:value={question}
              onkeydown={(e) => {
                if (e.key === 'Enter' && !e.shiftKey) {
                  e.preventDefault();
                  send();
                }
              }}></textarea>
            <button class="main" disabled={shared.busy || !question.trim()}>Send</button>
          </form>
        {:else if part === 'sources'}
          <div class="conversation">
            <form
              onsubmit={async (e) => {
                e.preventDefault();
                if (await source(sourceUrl)) sourceUrl = '';
              }}
            >
              <label>Address of a source<input bind:value={sourceUrl} required placeholder="https://" /></label>
              <p><button disabled={busy || !sourceUrl.trim()}>{busy ? 'Reading source' : 'Add'}</button></p>
            </form>
            <p class="muted">
              The app reads the page so the AI can work with it. Put the cursor in your text and choose "Refer to this".
            </p>
            {#each a.sources as b (b.nr)}
              <div class="source">
                <label>
                  Source {b.nr}<input
                    aria-label="Title of source {b.nr}"
                    bind:value={b.title}
                    onchange={() =>
                      call('article_source_set', { id: a.id, nr: b.nr, title: b.title, publisher: b.publisher })}
                  />
                </label>
                <label>
                  Publisher<input
                    aria-label="Publisher of source {b.nr}"
                    bind:value={b.publisher}
                    onchange={() =>
                      call('article_source_set', { id: a.id, nr: b.nr, title: b.title, publisher: b.publisher })}
                  />
                </label>
                <p class="muted address">
                  {b.url}{#if !b.text}<br />Not readable for the AI.{/if}
                </p>
                <p class="row">
                  <OpenUrl url={b.url} /><button class="minor" onclick={() => footnote(b.nr)}>
                    Refer to this
                  </button><button class="minor" onclick={() => deleteSource(b.nr)}>Remove</button>
                </p>
              </div>
            {/each}
          </div>
        {:else}
          <div class="conversation">
            <form onsubmit={translation}>
              <label>
                Address or title of an article in another language<input
                  bind:value={vert.input}
                  required
                  placeholder={exampleSource(tab.wiki)}
                />
              </label>
              <LanguageChoice label="Language, if you give a title" wiki={tab.wiki} bind:value={vert.language} />
              <p><button disabled={shared.busy || !vert.input.trim()}>Start translation</button></p>
            </form>
            <p class="muted">
              The translation opens in its own tab. You then add checked sections to your text here, with the required
              attribution.
            </p>
            {#each a.translations as v (v.id)}
              <div class="source">
                <button
                  class="link"
                  onclick={async () => {
                    await save();
                    open('translation', { id: v.id }, v.source);
                  }}
                >
                  {v.source}
                </button>
                ({v.language})
                <p class="muted">{v.total - v.open} of {v.total} sections checked, {v.ready} ready to insert.</p>
                <p><button class="minor" disabled={!v.ready} onclick={() => setIn(v)}>Put into the article</button></p>
              </div>
            {/each}
          </div>
        {/if}
      </aside>
    </main>
    <footer>
      {#if !redirect}<label class="checkrow">
          <input type="checkbox" bind:checked={a.checked} disabled={!a.text.trim()} /> Whole text checked against the sources
        </label>{/if}
      <label>
        Publish as<select bind:value={where} onchange={chosen}>
          <option value="sandbox">Sandbox</option><option value="article">
            Article{a.checked || redirect ? '' : ' (check everything first)'}
          </option><option value="page">Other page</option>
        </select>
      </label>
      {#if where === 'page'}<label class="sam">
          Page title<input dir="auto" bind:value={page} disabled={busy} />
        </label>{/if}
      <label class="sam">
        Edit summary<input
          placeholder="Optional"
          bind:value={summary}
          oninput={() => (ownSummary = true)}
          maxlength="480"
        />
      </label>
      {#if where === 'article' && bare && !a.placed[target]}<Confirm
          label="Publish"
          yes="Publish without a category"
          disabled={busy || !target || !a.checked}
          action={place}
        />
      {:else}<button
          class="main"
          disabled={busy || !a.text.trim() || !target || (where === 'article' && !a.checked && !redirect)}
          onclick={place}
        >
          {a.placed[target] ? 'Update' : 'Publish'}{shared.inst?.testmode ? ' (test)' : ''}
        </button>{/if}
      {#if a.placed[target]}<button onclick={() => call('open_wiki', { wiki: tab.wiki, title: target, view: true })}>
          View
        </button>{/if}
      {#if a.placed[a.title]}<button onclick={() => open('wikidata', { text: a.title, rows: [], show: 'all' })}>
          Link on Wikidata
        </button><button
          title="Finds articles that mention this title without a link, and makes a task to add those links"
          onclick={() => linksTo(tab.wiki, a.title)}
        >
          Link from other articles
        </button>{/if}
      <span class="muted">
        {#if where === 'sandbox' && !a.account}<button
            class="link"
            onclick={async () => {
              if (await askLogin()) a.account = shared.accounts.find((x) => x.hand)?.name ?? '';
            }}
          >
            Log in to publish this in your sandbox.
          </button>{:else if target}Becomes {target}{/if}
      </span>
    </footer>
  </div>
{:else if !tab.s.id}
  <section>
    <h2>New article</h2>
    <form
      onsubmit={(e) => {
        e.preventDefault();
        begin(title, aiOn() ? undefined : 'itself');
      }}
    >
      <!-- svelte-ignore a11y_autofocus -->
      <label>What is it about?<input bind:value={title} required autofocus placeholder="Article title" /></label>
      <p class="row">
        {#if aiOn()}<button class="main" disabled={loading || !title.trim()}>Start with AI chat</button>{/if}<button
          type="button"
          class:main={!aiOn()}
          disabled={loading || !title.trim()}
          onclick={() => begin(title, 'itself')}
        >
          Write it myself
        </button><button type="button" disabled={loading || !title.trim()} onclick={() => begin(title, 'translation')}>
          Translate
        </button>
      </p>
    </form>
    <p class="muted">You can combine everything afterwards: it comes together in one text.</p>
    {#if list.length}
      <h3>Your drafts</h3>
      <ul class="drafts">
        {#each list as x (x.id)}<li>
            <button
              class="link"
              onclick={() => {
                if (!alreadyOpen(x.id, tab.id)) {
                  tab.s = { id: x.id };
                  load();
                }
              }}
            >
              {x.title}
            </button><span class="space"></span>{#if x.placed}<span class="muted">published</span>{/if}
            <button onclick={() => dropped(x)}>Remove</button>
          </li>{/each}
      </ul>
    {/if}
    <Ideas wiki={tab.wiki} drafts={list} disabled={loading} start={begin} />
    <p><button class="link" onclick={() => open('translation')}>Separate translations</button></p>
    <p><TrashLink after={list} /></p>
  </section>
{/if}

<style>
  .drafts {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    max-width: 620px;
    border: 1px solid var(--edge);
    border-radius: 8px;
  }
  .drafts li {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding: 5px 8px 5px 14px;
  }
  .drafts li + li {
    border-top: 1px solid var(--edge);
  }
  .drafts .link {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .drafts .space {
    flex: 1;
  }
  .frame {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    container-type: inline-size;
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(290px, 380px);
    border-top: 1px solid var(--edge);
  }
  .links {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 12px 16px;
    overflow-y: auto;
  }
  .heading {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    font-size: 14px;
  }
  .title {
    flex: 1 1 240px;
    font-size: 18px;
    font-weight: 650;
    min-width: 0;
  }
  :global(iframe.in-article) {
    flex: 1;
    min-height: 300px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: #fff;
    margin-top: 10px;
  }
  .pair {
    flex: 1 1 0;
    min-height: 232px;
    display: flex;
    gap: 14px;
  }
  .together > :global(*) {
    flex: 1 1 0;
    min-width: 0;
  }
  .heading button[aria-pressed='true'] {
    border-color: var(--accent);
    font-weight: 600;
  }
  .proposal {
    margin-top: 10px;
  }
  .attention {
    margin: 8px 0 0;
    padding-inline-start: 20px;
    font-size: 13px;
    color: var(--muted);
  }
  .block {
    margin-top: 10px;
    font-size: 14px;
  }
  ul.block {
    padding-inline-start: 30px;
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
  aside {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-inline-start: 1px solid var(--edge);
    font-size: 14px;
  }
  aside[hidden] {
    display: none;
  }
  .steps {
    display: flex;
    gap: 4px;
    padding: 10px 12px;
    border-bottom: 1px solid var(--edge);
  }
  .steps button {
    padding: 5px 10px;
  }
  .steps button[aria-current='true'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  .conversation {
    flex: 1;
    overflow-y: auto;
    padding: 10px 12px;
  }
  .conversation p {
    margin-top: 7px;
  }
  .message > :global(.thinking) {
    margin: 0;
  }
  .conversation form label {
    display: block;
    margin-top: 6px;
  }
  .message {
    margin-top: 12px;
    padding: 8px 11px;
    border: 1px solid var(--edge);
    border-radius: 7px;
  }
  .message.me {
    background: var(--choose);
    margin-inline-start: 28px;
  }
  .message .text {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .message ul {
    margin: 6px 0 0;
    padding-inline-start: 18px;
  }
  .message li + li {
    margin-top: 7px;
  }
  .address {
    overflow-wrap: anywhere;
    font-size: 13px;
  }
  .quick {
    display: grid;
    gap: 6px;
    margin-top: 12px;
  }
  .quick button {
    text-align: start;
  }
  .input {
    padding: 10px 12px;
    border-top: 1px solid var(--edge);
    display: grid;
    gap: 7px;
  }
  .input textarea {
    resize: vertical;
  }
  .input button {
    justify-self: end;
  }
  .source {
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid var(--edge);
  }
  .source label {
    display: block;
    margin-top: 4px;
  }
  .minor {
    padding: 1px 9px;
    font-size: 13px;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: end;
    padding: 9px 16px 11px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
  footer .checkrow {
    padding-bottom: 7px;
  }
  .sam {
    flex: 1 1 260px;
  }
  section {
    overflow-y: auto;
    flex: 1;
    padding: 26px;
    border-top: 1px solid var(--edge);
  }
  section form {
    max-width: 560px;
  }
  section p {
    margin-top: 12px;
  }
  h2 {
    font-size: 21px;
    margin-bottom: 12px;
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
    margin-top: 5px;
  }
  li {
    font-size: 14px;
  }
  @container (max-width: 900px) {
    main {
      grid-template-columns: minmax(0, 1fr) 280px;
    }
  }
  /* Too narrow for two columns: the tools below the text. */
  @container (max-width: 580px) {
    main {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: 100% 100%;
      overflow-y: auto;
    }
    aside {
      border-inline-start: 0;
      border-top: 1px solid var(--edge);
    }
  }
  main.alone {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
  }
</style>
