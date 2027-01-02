<script>
  import { asis, tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, tick, untrack } from 'svelte';
  import { shared, say, call, isSaveKey } from './shared.svelte.js';
  import { pagediff } from './pagediff.js';
  import { anchor, began, memoOf, newMemo, recall, sectionOf, stepsFor } from './summary.js';
  import { fieldAt, inside, marksIn } from './section.js';
  import { phrase } from './phrases.js';
  import { hasCategory, languageOf } from './wiki.js';
  import { undoRow } from './diff.js';
  import { previewPage } from './preview.js';
  import { hasTemplate } from './templatelink.js';
  import Preview from './Preview.svelte';
  import { open as openTab } from './tabs.svelte.js';
  import { linksTo } from './newtask.js';
  import Dplinks from './Dplinks.svelte';
  import Diff from './Diff.svelte';
  import Note from './Note.svelte';
  import Toolbar from './Toolbar.svelte';
  import History from './History.svelte';
  import LivePreview from './LivePreview.svelte';
  import WikiText from './WikiText.svelte';
  import AiNote from './AiNote.svelte';
  import CategoryField from './CategoryField.svelte';
  import Confirm from './Confirm.svelte';
  import PageActions from './PageActions.svelte';
  import Remind from './Remind.svelte';
  let {
    p,
    approve,
    modify = undefined,
    reverting,
    single = false,
    againOpen = undefined,
    differs = undefined,
    typed = undefined,
    points = $bindable(),
    proposed = undefined,
  } = $props();
  const oldDraft = untrack(() => {
    try {
      return p.drafttext ? JSON.parse(p.drafttext) : null;
    } catch {
      return null;
    }
  });
  let reason = $state('');
  let earlier = $state([]);
  // Your last reasons for rejecting: the same mistake often comes back.
  const reasons = (localStorage.getItem('reasons') ?? '').split('\n').filter(Boolean);
  const keepReason = () => {
    const r = reason.trim();
    if (r) localStorage.setItem('reasons', [r, ...reasons.filter((x) => x !== r)].slice(0, 10).join('\n'));
  };
  if (untrack(() => single))
    invoke('summaries', { wiki: untrack(() => p.wiki) }).then(
      (r) => (earlier = [...new Set(r.map((e) => e.replace(/^\/\*.*?\*\/\s*/, '')).filter(Boolean))]),
      () => {},
    );

  const language = untrack(() => languageOf(p.wiki));
  const beginChoice = untrack(() => p.dp.map((l) => l.chosen ?? ''));
  let minor = $state(untrack(() => oldDraft?.minor ?? p.minor));
  let choice = $state(untrack(() => (oldDraft?.choice?.length === p.dp.length ? oldDraft.choice : [...beginChoice])));
  /** Puts the chosen targets in the computed text; each link is identified by its sequence number. */
  function alongChoices(ks) {
    const w = [];
    p.dp.forEach((l, i) => {
      if (!ks[i]) return;
      let pos = -1;
      for (let n = 0; n <= l.nr; n++) {
        pos = p.updated.indexOf(l.raw, pos + 1);
        if (pos < 0) return;
      }
      const label = l.label;
      w.push([pos, l.raw.length, ks[i] === '-' ? label : ks[i] === label ? `[[${label}]]` : `[[${ks[i]}|${label}]]`]);
    });
    return w.sort((a, b) => b[0] - a[0]).reduce((t, [b, n, s]) => t.slice(0, b) + s + t.slice(b + n), p.updated);
  }
  function summaryAlong(ks) {
    const d = [
      ...new Set(
        p.dp
          .map((l, i) =>
            !ks[i] ? null : ks[i] === '-' ? phrase(language, 'unlinked', l.target) : `[[${l.target}]] → [[${ks[i]}]]`,
          )
          .filter(Boolean),
      ),
    ];
    return [p.summary, d.length ? phrase(language, 'solved', d.join(', ')) : '']
      .filter(Boolean)
      .join('; ')
      .slice(0, 480);
  }
  let computed = $state(untrack(() => alongChoices(choice)));
  let ownSummary = untrack(() => summaryAlong(choice));
  let text = $state(untrack(() => oldDraft?.text ?? computed));
  let summary = $state(untrack(() => oldDraft?.summary ?? ownSummary));
  // The steps behind the summary, which the tools above the text fill in.
  // A proposal of a task has its own, because the same page can be open in the editor too.
  const own = untrack(() => (single ? null : newMemo(p.old)));
  const memo = () => own ?? memoOf(`${p.wiki}|${p.title}`, p.old);
  untrack(() => {
    if (own && p.updated) began(own, computed, ownSummary);
    recall(memo(), summary, oldDraft?.steps, !!own);
  });
  const manual = $derived(text !== computed);
  $effect(() => {
    const ks = $state.snapshot(choice);
    untrack(() => {
      const t = alongChoices(ks);
      if (t === computed || text !== computed) return;
      computed = t;
      text = t;
      // A summary you typed yourself stays.
      const s = summaryAlong(ks);
      if (summary === ownSummary) summary = s;
      ownSummary = s;
      if (own) began(own, t, s);
    });
  });
  // Once a single page is published, you see the article itself.
  let view = $state(
    untrack(() =>
      !single ? 'diff' : p.status === 'ready' ? 'editing' : p.status === 'published' && p.updated ? 'example' : 'diff',
    ),
  );
  let rows = $state.raw([]);
  // Proposals from an older version have this message without the address.
  const OLD_NOTE = asis('The AI added a URL. Open and check it.');
  const URLS = /https?:\/\/[^\s[\]<>"{}|]+/g;
  const addedUrls = () => {
    const was = new Set(p.old.match(URLS));
    return [...new Set(p.updated.match(URLS))].filter((u) => !was.has(u));
  };
  let extra = $state([]);
  // Messages that you dealt with here, and what came in their place.
  let settled = $state([]),
    instead = $state([]);
  const messages = $derived([...new Set([...p.notes, ...instead, ...extra])].filter((m) => !settled.includes(m)));
  async function settle(url, works, message) {
    if (!open) {
      if ((await call('page_link_settle', { id: p.id, url, works })) !== undefined) await proposed(p.id);
      return;
    }
    const before = text,
      r = await call('link_settle', { wiki: p.wiki, text, url, works });
    if (!r) return;
    if (text !== before) {
      say('Your text changed in the meantime, so this proposal was not applied. Try again.', true);
      return;
    }
    text = r.text;
    settled.push(message);
    if (r.note) instead.push(r.note);
    if (!summary.includes(r.summary))
      summary = [summary, r.summary]
        .filter((x) => x.trim())
        .join('; ')
        .slice(0, 480);
  }
  let html = $state('');
  let field = $state();
  const open = $derived(p.status === 'ready' || p.status === 'trial');
  const canSettle = $derived(open || (!!proposed && p.status === 'skipped'));
  // Without a proposal there is no text here to edit; then the page opens in the editor, as from the other screens.
  const elsewhere = $derived(!single && !open && !['waiting', 'saving'].includes(p.status));
  const toEditor = () => openTab('page', { title: p.title }, p.title, p.wiki);
  const trial = $derived(shared.inst?.testmode);
  const can = $derived(
    open &&
      text.trim() &&
      text !== p.old &&
      !(trial && p.status === 'trial' && text === p.updated && summary === p.summary && minor === p.minor),
  );
  /** A new article without a category; a redirect needs none. */
  const bare = $derived(
    single &&
      open &&
      !p.old &&
      !p.title.includes(':') &&
      !!text.trim() &&
      !/^\s*#/.test(text) &&
      !hasCategory(text, p.wiki),
  );
  async function categorise(name) {
    const r = await call('article_category', { wiki: p.wiki, text, name });
    if (r) text = r;
    return !!r;
  }
  const hasText = $derived(!!(p.old || p.updated || (single && text)));

  $effect(() => {
    const t = text;
    const h = setTimeout(
      () => {
        rows = hasText ? pagediff(p.old, t) : [];
        shown = t;
      },
      untrack(() => rows.length) ? 250 : 0,
    );
    return () => clearTimeout(h);
  });
  $effect(() => {
    const t = text;
    let old = false;
    const h = setTimeout(
      () => {
        if (t !== p.updated)
          invoke('page_notes', { id: p.id, text: t }).then((r) => {
            if (!old) extra = r;
          });
        else extra = [];
        // While you type, a link is half finished all the time; the notes would jump in and out above the text.
      },
      untrack(() => view) === 'editing' ? 1500 : 0,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  async function choose(w) {
    start = 0;
    // The same button again: back to where you were working.
    view = view === w ? (single && open && w !== 'editing' ? 'editing' : 'diff') : w;
    if (view === 'editing') {
      await tick();
      field?.focus();
    }
    if (view === 'example') await loadExample();
  }
  /** `own`: the app opens the preview by itself, for instance after publishing; a failure must not hide the message of that. */
  let asked = 0;
  async function loadExample(own = false) {
    html = '';
    const nr = ++asked;
    const r = await (own
      ? invoke('example', { id: p.id, text }).catch(() => undefined)
      : call('example', { id: p.id, text }));
    // You went on in the meantime, or asked for a newer one.
    if (nr !== asked || view !== 'example') return;
    if (r === undefined) {
      view = 'diff';
      return;
    }
    html = previewPage(r);
  }
  if (untrack(() => view) === 'example') loadExample(true);
  // The preview next to the text, on a screen that is wide enough. The choice is remembered.
  let width = $state(0);
  let beside = $state(localStorage.getItem('beside') === '1');
  // The conversation with the AI stands to the right of everything else here, if the text keeps enough room.
  let talking = $state(false);
  // Your own width, once you dragged the edge; it holds for every page, also after a restart.
  let ownWidth = $state(Number(localStorage.getItem('chatwidth')) || 0);
  const NARROW = 280,
    TEXT = 380;
  const fit = (w) => Math.round(Math.max(NARROW, Math.min(width - TEXT, w)));
  const chatWidth = $derived(
    open && talking && view === 'editing' && width >= 700
      ? fit(ownWidth || Math.min(440, Math.max(320, width * 0.34)))
      : 0,
  );
  /** Room for the conversation without losing the preview beside the text. */
  const wide = $derived(
    width >= 700 && (!beside || width - fit(ownWidth || Math.min(440, Math.max(320, width * 0.34))) >= 900),
  );
  let pulling = $state(false);
  const keepWidth = () =>
    ownWidth ? localStorage.setItem('chatwidth', String(ownWidth)) : localStorage.removeItem('chatwidth');
  /** Drag the edge of the conversation. The width counts from the side where the conversation stands. */
  function pull(e) {
    if (!pulling) return;
    const box = e.currentTarget.parentElement.getBoundingClientRect(),
      rtl = getComputedStyle(e.currentTarget).direction === 'rtl';
    ownWidth = fit(rtl ? e.clientX - box.left : box.right - e.clientX);
  }
  function pullKey(e) {
    const step = { ArrowLeft: 24, ArrowRight: -24 }[e.key];
    if (!step) return;
    e.preventDefault();
    ownWidth = fit(chatWidth + (getComputedStyle(e.currentTarget).direction === 'rtl' ? -step : step));
    keepWidth();
  }
  const room = $derived(width - chatWidth);
  const together = $derived(open && beside && view === 'editing' && room >= 900);
  let live = $state('');
  let previewed = null;
  $effect(() => {
    if (!together) return;
    const t = text;
    if (t === previewed) return;
    let late = false;
    const h = setTimeout(
      () =>
        invoke('example', { id: p.id, text: t }).then(
          (r) => {
            if (!late) {
              live = previewPage(r);
              previewed = t;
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
  // Unfinished work is kept, also when you switch pages or close the app.
  let last = untrack(() => p.drafttext);
  // On its way to the wiki, or given up: nothing here may change any more.
  let dropped = $state(false);
  function draft() {
    const different =
      text !== computed || summary !== ownSummary || minor !== p.minor || choice.some((k, i) => k !== beginChoice[i]);
    return different
      ? JSON.stringify({
          text: text === computed ? undefined : text,
          summary: summary === ownSummary ? undefined : summary,
          minor,
          choice,
          steps: stepsFor(memo(), summary),
        })
      : '';
  }
  function save(c) {
    if (!open || dropped || c === last) return;
    last = c;
    return invoke('page_draft', { id: p.id, draft: c }).then(
      () => true,
      (e) => {
        say(e, true);
        return false;
      },
    );
  }
  $effect(() => {
    const c = draft();
    const h = setTimeout(() => save(c), 400);
    return () => clearTimeout(h);
  });
  onDestroy(() => save(draft()));
  // The section in front of the summary, as on Wikipedia itself. The choice is remembered. A proposal that you did not change keeps its own summary.
  let named = $state(localStorage.getItem('section') === '1');
  let section = $state('');
  $effect(() => {
    const t = text,
      on = single || t !== computed;
    const h = setTimeout(() => (section = on ? changed(t) : ''), 300);
    return () => clearTimeout(h);
  });
  // One proposal of a task under your own name instead of the bot's, when those are two accounts.
  const me = $derived(single || trial ? null : shared.accounts.find((a) => a.hand && !a.bot)?.name);
  const ok = (byHand) => {
    if (!can || dropped) return;
    if (table?.steps.length) {
      view = 'editing';
      say('Put the table in the text or close it first.', true);
      return;
    }
    // If publishing is refused, the last letters you typed are there as well.
    save(draft());
    dropped = true;
    const k = (single || manual) && named && !summary.startsWith('/*') ? changed(text) : '';
    approve(p, text, k ? asis(`/* ${k} */ ${summary}`).slice(0, 500) : summary, minor, computed, byHand === true);
  };
  async function saveKey(e) {
    if (!isSaveKey(e) || !open || dropped) return;
    e.preventDefault();
    if (draft() && (await save(draft())) !== false)
      say('Your changes are saved in the app. Nothing has been published.');
  }
  // Ctrl+Enter is handled by the screen around this one.
  function summaryKey(e) {
    if (e.key !== 'Enter' || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey || e.repeat || e.isComposing) return;
    e.preventDefault();
    ok();
  }
  const reject = () => {
    keepReason();
    dropped = true;
    modify(p, 'rejected', reason);
  };
  const again = () => {
    dropped = true;
    modify(p, 'waiting');
  };
  let restored = $state(!!oldDraft);
  function begin() {
    restored = false;
    choice = [...beginChoice];
    minor = p.minor;
    computed = alongChoices(beginChoice);
    text = computed;
    ownSummary = summaryAlong(beginChoice);
    summary = ownSummary;
  }
  // The tab shows that there is something you did not publish.
  $effect(() => {
    const x = !!(open && text !== p.old);
    untrack(() => differs?.(x));
  });
  $effect(() => {
    const t = text;
    untrack(() => typed?.(t));
  });
  let start = $state(0);
  /** Opens the history at one edit and undoes it, if that is possible. */
  export function undoEdit(rev) {
    start = rev;
    view = 'history';
  }
  /** Puts a template above the text, and shows the difference. You publish it. */
  export function putOnTop(template) {
    if (!open || dropped) return;
    start = 0;
    if (hasTemplate(text, template)) {
      view = 'diff';
      say('Your text is already the same.');
      return;
    }
    const why = `+{{${template}}}`;
    summary = (manual && summary.trim() ? `${summary}; ${why}` : why).slice(0, 480);
    text = `{{${template}}}\n${text}`;
    view = 'diff';
  }
  /** An older version, or the text without one edit. */
  async function fromHistory(t, why, along = false) {
    if (t === text) {
      say('Your text is already the same.');
      return false;
    }
    summary = along && manual && summary.trim() ? `${summary}; ${why}`.slice(0, 480) : why;
    text = t;
    start = 0;
    await tick();
    view = 'diff';
  }
  let acting = $state(false),
    reminding = $state(false),
    watched = $state(false);
  $effect(() => {
    if (single && p.old)
      invoke('watch_state', { wiki: p.wiki, title: p.title }).then(
        (r) => (watched = r),
        () => {},
      );
  });
  async function watch() {
    const r = await call('page_action', {
      wiki: p.wiki,
      title: p.title,
      action: { what: watched ? 'unwatch' : 'watch' },
    });
    if (r) {
      watched = !watched;
      say(r);
    }
  }
  /** The rules once more, on what you made of the text. */
  async function rules() {
    const before = text;
    const r = await call('page_rules', { id: p.id, text });
    if (r === undefined || text !== before) return;
    if (r === text) say('No change needed.');
    else {
      text = r;
      say('The rules changed your text. Check the difference.');
    }
  }
  const link = (what) => call('open_page', { id: p.id, what });
  let bar = $state();
  let marks = $state.raw();
  // The table that is open as a grid, also while you look at the difference.
  let table = $state.raw(null);
  // One section: the field shows a part of the text, and everything else here goes on with the whole of it.
  let cut = $state.raw(null);
  const part = $derived(inside(cut, text));
  const tools = $derived(field && part ? fieldAt(field, part.from) : field);
  // As on the wiki, the summary of such an edit begins with the section. You can switch that off.
  $effect(() => {
    if (cut) named = true;
  });
  /** The section for the summary. */
  function changed(t) {
    const was = cut && inside(cut, t) && inside(cut, p.old),
      one = sectionOf(p.old, t);
    if (one || !was || t === p.old) return one;
    // More than one subsection of it.
    const line = (x) => x.slice(cut.head.length).split('\n', 1)[0];
    return line(p.old) === line(t) ? anchor(cut.name) : '';
  }
  /** Takes back one change. The rows follow after a moment, so a second click in between must not hit another line. */
  let shown = '';
  function undoChange(r, n) {
    if (text !== shown) return;
    text = undoRow(text, r, n);
    say(text === p.old ? 'Every change is undone.' : 'Change undone. Check whether the edit summary still fits.');
  }
  async function editLine(r) {
    view = 'editing';
    await tick();
    const lines = text.split('\n');
    const from = lines.slice(0, r.at).reduce((n, l) => n + l.length + 1, 0);
    bar?.show(Math.min(from, text.length), lines[r.at]?.length ?? 0);
  }
  /** Carries out a point in the editor. */
  export async function point(x, what) {
    if (view !== 'editing') {
      view = 'editing';
      await tick();
    }
    await bar?.point(x, what);
  }
  export function onkey(k) {
    if (k === 'g') ok();
    else if (k === 'a' && open && !single) reject();
    else if (k === 'b' && open) choose('editing');
    else if (k === 'b' && elsewhere) toEditor();
    else if (k === 'd' && single && open && text !== p.old) view = 'diff';
    else if (k === 'v' && hasText) choose('example');
    else if (k === 'h' && p.old) choose('history');
  }
</script>

<svelte:window onkeydown={saveKey} />

{#snippet finish()}
  <label class="checkrow"><input type="checkbox" bind:checked={minor} /> Minor edit</label>
  {#if section}<label class="checkrow">
      <input type="checkbox" bind:checked={named} onchange={() => localStorage.setItem('section', named ? '1' : '0')} />
      Name the section: {section}
    </label>{/if}
  <label class="sam">
    Edit summary<input
      placeholder="Optional"
      bind:value={summary}
      maxlength="500"
      list={earlier.length ? 'earlier' : undefined}
      onkeydown={summaryKey}
    />
  </label>
  {#if earlier.length}<datalist id="earlier">
      {#each earlier as e}<option value={e}></option>{/each}
    </datalist>{/if}
{/snippet}

<section aria-label={p.title} bind:clientWidth={width} style:--chat="{chatWidth}px">
  <div class="content" class:full={single && view !== 'diff'} inert={dropped}>
    <h2 dir="auto">{p.title}</h2>
    <p class="muted" class:links={single}>
      {p.actions.join('; ')}{p.actions.length ? '.' : ''}
      <button class="link" onclick={() => link('page')}>Page</button>
      {#if single}<button
          class="link"
          onclick={() =>
            openTab('talk', { title: p.title.includes(':') ? p.title : asis(`Talk:${p.title}`) }, p.title, p.wiki)}
        >
          Talk
        </button>{#if p.old && !p.title.includes(':')}{' '}<button
            class="link"
            title="Finds articles that mention this title without a link, and makes a task to add those links"
            onclick={() => linksTo(p.wiki, p.title)}
          >
            Link from other articles
          </button>{/if}{/if}
      {#if p.old}<button class="link" onclick={() => link('logs')}>Logs</button>
        <button class="link" onclick={() => link('links')}>What links here</button>
        <button class="link" onclick={watch}>{watched ? 'Unwatch' : 'Watch'}</button>
        <button class="link" aria-expanded={acting} onclick={() => (acting = !acting)}>
          Move, delete or protect
        </button>{/if}
      {#if single}<button class="link" aria-expanded={reminding} onclick={() => (reminding = !reminding)}>
          Remind me
        </button>{/if}
      {#if p.new_revision}<button class="link" onclick={() => link('edit')}>View change</button>{/if}
    </p>
    {#if acting}<PageActions title={p.title} wiki={p.wiki} close={() => (acting = false)} />{/if}
    {#if reminding}<Remind title={p.title} wiki={p.wiki} close={() => (reminding = false)} />{/if}
    {#if p.problem_note}<p class="block problem"><strong>Problem:</strong> {p.problem_note}</p>{/if}
    {#if restored && open}<p class="block">
        Your earlier edits have been restored. <button class="link" onclick={begin}>Discard</button>
        <button class="link" onclick={() => (restored = false)}>Close</button>
      </p>{/if}
    {#if p.reject_reason}<p class="block">Rejected: {p.reject_reason}</p>{/if}
    {#if p.reason && !p.notes.some((n) => p.reason === asis(`No change. ${n}`))}<p class="block">{tm(p.reason)}</p>{/if}
    {#if open && !single && p.causes?.includes(asis('AI instruction'))}<AiNote />{/if}
    {#if messages.length}<ul class="block caution">
        {#each messages as m (m)}<li>
            <Note
              text={m}
              settle={canSettle ? settle : null}
              urls={m === OLD_NOTE ? addedUrls() : []}
            />{#if open && m.endsWith('no longer balanced.')}<button class="link" onclick={() => point({}, 'check')}>
                Check text
              </button>{/if}
          </li>{/each}
      </ul>{/if}

    {#if p.dp.length && open}
      <Dplinks links={p.dp} bind:choice fixed={manual} />
      {#if manual}<p class="muted">
          You edited the text yourself. <button class="link" onclick={() => (text = computed)}>
            Back to the calculated text
          </button>
        </p>{/if}
    {/if}

    {#if view === 'editing'}
      {#if !single && text !== p.old}<p><button onclick={rules}>Apply the rules again</button></p>{/if}
      <Toolbar
        bind:this={bar}
        field={tools}
        bind:text
        bind:summary
        bind:marks
        title={p.title}
        original={p.old}
        steps={own ?? undefined}
        warnings={messages}
        old={p.old}
        bind:todo={points}
        side={chatWidth > 0}
        {wide}
        bind:talking
        bind:table
        bind:cut
      />
      <div class="pair" class:together>
        <!-- Another field for another section, so that Ctrl+Z never brings back a text that was somewhere else. -->
        {#key cut}<WikiText
            rows={single ? 24 : 18}
            grow={single}
            marks={part ? marksIn(cut, marks) : marks}
            bind:field
            bind:value={
              () => (part ? text.slice(part.from, part.until) : text),
              (t) => (text = part ? cut.head + t + cut.tail : t)
            }
            aria-label="New text of the page"
            lang={language}
            dir={language === 'nl' ? undefined : 'auto'}
            spellcheck="true"
          />{/key}
        {#if together}<LivePreview html={live} title={p.title} />{/if}
      </div>
    {:else if view === 'example'}
      {#if html}<Preview {html} title={p.title} look="in-page" />{:else}<p class="muted">Loading preview</p>{/if}
    {/if}
    {#if view === 'history'}<History
        title={p.title}
        {text}
        {start}
        use={open ? fromHistory : null}
        mine={text !== p.old}
      />{/if}
    {#if !['example', 'history'].includes(view) && hasText && !(single && view === 'editing')}
      <Diff {rows} undo={open && p.old ? undoChange : null} go={open ? editLine : null} />
      {#if open && !single && manual && !p.dp.length}<p class="muted">
          You edited the text yourself. <button class="link" onclick={() => (text = computed)}>
            Back to the calculated text
          </button>
        </p>{/if}
    {/if}
    {#if open}
      {#if !single}{@render finish()}{/if}
      {#if !single}<label class="sam">
          Reason for rejecting (optional)<input
            bind:value={reason}
            maxlength="300"
            list="reasons"
            onkeydown={(e) => {
              if (e.key === 'Enter' && reason.trim()) reject();
            }}
          />
        </label><datalist id="reasons">
          {#each reasons as r}<option value={r}></option>{/each}
        </datalist>{/if}
    {/if}
  </div>
  {#if bare}<div class="single" inert={dropped}><CategoryField wiki={p.wiki} add={categorise} /></div>{/if}
  {#if single && open}<div class="single" class:untouched={text === p.old} inert={dropped}>{@render finish()}</div>{/if}
  {#if chatWidth}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="edge"
      class:pulling
      role="separator"
      aria-orientation="vertical"
      aria-label="Width of the AI chat"
      title="Drag to change the width. Double-click for the normal width."
      tabindex="0"
      aria-valuenow={chatWidth}
      aria-valuemin={NARROW}
      aria-valuemax={width - TEXT}
      onpointerdown={(e) => {
        if (e.button) return;
        e.preventDefault();
        e.currentTarget.setPointerCapture(e.pointerId);
        pulling = true;
      }}
      onpointermove={pull}
      onlostpointercapture={() => {
        pulling = false;
        keepWidth();
      }}
      ondblclick={() => {
        ownWidth = 0;
        keepWidth();
      }}
      onkeydown={pullKey}
    ></div>
  {/if}
  <footer inert={dropped}>
    {#if open}
      <button class="main" disabled={!can || dropped} onclick={ok}>
        {dropped && single
          ? 'Publishing'
          : single
            ? trial
              ? 'Save (test)'
              : 'Publish'
            : trial
              ? 'Approve (test)'
              : 'Approve and publish'}
      </button>
      {#if me}<button title="Account for edits by hand" disabled={!can || dropped} onclick={() => ok(true)}>
          Publish as {me}
        </button>{/if}
      <button
        aria-pressed={view === 'editing'}
        onclick={() => {
          if (!single || view !== 'editing') choose('editing');
        }}
      >
        Edit
      </button>
      {#if single}<button aria-pressed={view === 'diff'} disabled={text === p.old} onclick={() => (view = 'diff')}>
          Difference
        </button>{/if}
      {#if !single}<button onclick={reject}>Reject</button>{:else if text !== p.old || p.updated !== p.old}<Confirm
          label="Start over"
          yes={'Yes, discard my changes'}
          action={async () => {
            dropped = true;
            if (!(await againOpen())) dropped = false;
          }}
        />{/if}
    {/if}
    {#if elsewhere}<button onclick={toEditor}>Edit</button>{/if}
    {#if hasText}<button aria-pressed={view === 'example'} onclick={() => choose('example')}>Preview</button>{/if}
    {#if p.old}<button aria-pressed={view === 'history'} onclick={() => choose('history')}>History</button>{/if}
    {#if open && view === 'editing' && room >= 900}<button
        aria-pressed={beside}
        onclick={() => {
          beside = !beside;
          localStorage.setItem('beside', beside ? '1' : '');
        }}
      >
        Preview beside the text
      </button>{/if}
    {#if single && !open}<button onclick={againOpen}>Edit latest version</button>{/if}
    {#if !single && !['waiting', 'published', 'saving', 'reverted'].includes(p.status)}<button onclick={again}>
        {p.is_list ? 'Discard proposal' : 'Recalculate'}
      </button>{/if}
    {#if p.status === 'published' && p.new_revision}
      <Confirm label="Revert" yes={'Yes, revert on Wikipedia'} action={() => reverting(p)} />
    {/if}
    {#if open}<span class="muted" class:untouched={text === p.old} class:keys={can && text !== p.old}>
        {text === p.old
          ? 'Nothing has changed yet.'
          : can || !text.trim()
            ? 'F1 shows shortcuts'
            : 'Already approved in test mode.'}
      </span>{/if}
  </footer>
</section>

<style>
  section {
    position: relative;
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    padding-inline-end: var(--chat);
  }
  .edge {
    position: absolute;
    inset-block: 0;
    inset-inline-end: calc(var(--chat) - 5px);
    width: 10px;
    z-index: 2;
    cursor: col-resize;
    touch-action: none;
  }
  .edge:is(:hover, :focus-visible, .pulling) {
    outline: 0;
    background: linear-gradient(var(--accent), var(--accent)) center / 3px 100% no-repeat;
  }
  .content {
    flex: 1;
    overflow-y: auto;
    padding: 14px 20px 22px;
  }
  .full {
    display: flex;
    flex-direction: column;
  }
  .full .pair {
    flex: 1 1 0;
    min-height: 232px;
    display: flex;
    gap: 14px;
  }
  .together {
    display: flex;
    gap: 14px;
  }
  .together > :global(*) {
    flex: 1 1 0;
    min-width: 0;
  }
  .full :global(iframe.in-page) {
    flex: 1;
    height: auto;
    min-height: 300px;
  }
  .single {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 18px;
    align-items: end;
    padding: 8px 20px 10px;
    border-top: 1px solid var(--edge);
  }
  .single .sam {
    flex: 1 1 340px;
    margin: 0;
  }
  .content .checkrow {
    margin-top: 16px;
    font-size: 14px;
  }
  .single .checkrow {
    padding-bottom: 7px;
    font-size: 14px;
  }
  h2 {
    font-size: 21px;
    line-height: 1.25;
  }
  .problem {
    background: var(--choose);
  }
  .block {
    margin: 10px 0 0;
    font-size: 14px;
  }
  ul.block {
    padding-inline-start: 30px;
  }
  :global(iframe.in-page) {
    width: 100%;
    height: 60vh;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: #fff;
    margin-top: 12px;
  }
  .sam {
    display: block;
    margin: 16px 0 8px;
    font-weight: 600;
    font-size: 14px;
  }
  .sam input {
    font-weight: 400;
    margin-top: 4px;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding: 10px 20px;
    border-top: 1px solid var(--edge);
    background: var(--surface);
  }
  footer span {
    font-size: 13px;
    margin-inline-start: 6px;
  }
  /* The keyboard of a phone leaves little room: then everything scrolls together. */
  @container screen (max-width: 600px) {
    .single,
    .content,
    footer {
      padding-inline: 16px;
    }
    .content {
      padding-block: 10px 12px;
    }
    /* One row that you can swipe, as with the tools: the room is for the text. */
    .links,
    footer {
      flex-wrap: nowrap;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .links {
      flex: none;
      padding-block: 4px;
      white-space: nowrap;
    }
    .links button {
      margin-inline-end: 12px;
    }
    footer {
      padding-block: 8px;
    }
    footer > :global(*) {
      flex: none;
    }
    /* Without a change there is nothing to summarize or publish. */
    .untouched {
      display: none;
    }
    .single .sam {
      order: -1;
      flex-basis: 100%;
    }
    .single .checkrow {
      padding-block: 0;
    }
    @media (max-height: 640px) {
      section {
        overflow-y: auto;
      }
      .content {
        flex: none;
        overflow: visible;
      }
    }
  }
  /* A phone on its side. */
  @media (max-height: 500px) {
    section {
      overflow-y: auto;
    }
    .content {
      flex: none;
      overflow: visible;
      padding-block: 8px 10px;
    }
    .links,
    footer {
      flex-wrap: nowrap;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .links {
      flex: none;
      padding-block: 4px;
      white-space: nowrap;
    }
    footer {
      flex: none;
      position: sticky;
      bottom: 0;
      z-index: 1;
      padding-block: 6px;
    }
    footer > :global(*) {
      flex: none;
    }
    .untouched {
      display: none;
    }
  }
  button[aria-pressed='true'] {
    border-color: var(--accent);
    font-weight: 600;
  }
</style>
