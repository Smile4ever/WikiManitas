<script>
  // The tools above the text field of an article. Everything that changes the text goes through `write`, so that Ctrl+Z undoes it.
  import { invoke } from '@tauri-apps/api/core';
  import { flushSync, tick, untrack } from 'svelte';
  import Abroad from './Abroad.svelte';
  import { chatOf } from './chats.svelte.js';
  import Check from './Check.svelte';
  import ClaimCheck from './ClaimCheck.svelte';
  import EditorChat from './EditorChat.svelte';
  import Extensions from './Extensions.svelte';
  import { offered, refresh } from './extensions.svelte.js';
  import FindBar from './FindBar.svelte';
  import { Finder } from './finder.svelte.js';
  import Footnote from './Footnote.svelte';
  import Images from './Images.svelte';
  import { linksTo } from './newtask.js';
  import Note from './Note.svelte';
  import { PHONE } from './phone.js';
  import { cutAt, fits, inside, narrow, sections, typingIn } from './section.js';
  import { aiOn, call, isKey, say, withKey } from './shared.svelte.js';
  import Signs from './Signs.svelte';
  import { projectOf } from './sourcelanguages.js';
  import { afterStep, atText, memoOf, tagged } from './summary.js';
  import TableInText from './TableInText.svelte';
  import { tabWiki } from './tabs.svelte.js';
  import TemplateHelp from './TemplateHelp.svelte';
  import { visual } from './visual.svelte.js';
  import VisualWork from './VisualWork.svelte';
  import WikidataPanel from './WikidataPanel.svelte';
  let {
    field,
    text = $bindable(),
    summary = $bindable(),
    title,
    original,
    steps,
    warnings = [],
    old = '',
    ai = true,
    todo = $bindable(),
    marks = $bindable(),
    side = false,
    wide = false,
    talking = $bindable(false),
    table = $bindable(null),
    cut = $bindable(),
    parts = true,
  } = $props();
  // The tab cannot change wikis while this screen is open.
  const wiki = tabWiki();
  // The conversation with the AI about this page. It is in EditorChat.svelte; `assistant` is that component.
  const chat = chatOf(
    wiki,
    untrack(() => title),
  );
  let assistant = $state();
  // Without the original text, the screen itself takes care of the summary. `steps`: what is known about it already, for a proposal of a task.
  const memo = $derived(steps ? steps : original === undefined ? null : memoOf(`${wiki}|${title}`, original));
  /** Keeps what was done to the text for the edit summary. */
  function remember(before, what, r) {
    if (memo) summary = afterStep(memo, summary, before, what, r);
  }
  $effect(() => {
    const [m, t] = [memo, text];
    if (m)
      untrack(() => {
        summary = atText(m, summary, t);
      });
  });
  // The AI wrote another edit summary because you asked. It waits here if you were looking at something else.
  // This comes after the effect above, which would otherwise put its own summary over it. So it cannot go to EditorChat.svelte.
  $effect(() => {
    const turn = chat.turns.findLast((t) => t.newSummary);
    if (!turn) return;
    untrack(() => {
      const { was, now } = turn.newSummary;
      turn.newSummary = null;
      // What you typed while the AI was thinking stays.
      if (summary !== was) {
        turn.message = `You changed the edit summary in the meantime, so it stays. The AI proposed: ${now}`;
        return;
      }
      summary = memo?.ai ? tagged(now) : now;
      turn.message = `The edit summary is now: ${now}`;
    });
  });
  let panel = $state('');
  // No $state: an open panel does not change, and a new one reads it.
  // svelte-ignore non_reactive_update
  let comparing = false;
  /** A source from another language that becomes a footnote. */
  let given = $state('');
  let spot = $state(null);
  /** Inserts at the cursor, or replaces a piece of text. */
  export function addIn(updated, from = field.selectionStart, until = field.selectionEnd) {
    write(from, until, updated);
  }
  let grid = $state();
  async function template() {
    if (panel === 'template') {
      panel = '';
      return;
    }
    say('');
    // If the cursor is in a template, you edit that one.
    spot = (await call('template_spot', { text, cursor: field.selectionStart })) ?? {
      begin: field.selectionStart,
      end: field.selectionStart,
      name: '',
      values: [],
    };
    panel = 'template';
  }
  let busy = $state('');
  /** What a tool wants you to look at. */
  let notes = $state([]);
  // `cut`: you edit one section, and the field shows only that. All places here are those in the whole text.
  const part = $derived(inside(cut, text));
  const finder = new Finder(() => ({ text, part }));
  let findbar = $state();
  /** Opens the search bar; a word selected in the text is filled in. */
  async function search() {
    const chosen = typingIn(field) ? text.slice(field.selectionStart, field.selectionEnd) : '';
    if (chosen.trim() && !chosen.includes('\n')) finder.find = chosen;
    finder.open = true;
    await tick();
    findbar.focus();
  }
  let outside = $state(false);
  $effect(() => {
    if (cut && !part)
      untrack(() => {
        cut = null;
        outside = true;
      });
  });
  /** Shows the whole page again. The field is another one from here on. */
  function whole() {
    cut = null;
    flushSync();
  }
  function section(e) {
    const s = pieces[e.currentTarget.value - 1],
      i = field.selectionStart;
    outside = false;
    cut = s ? cutAt(text, s) : null;
    flushSync();
    select(s ? inside(cut, text).from : i, 0);
  }
  /** Through the browser itself, so that Ctrl+Z undoes the change. */
  function write(from, until, updated) {
    // Deleting without a selection would take the character in front of the cursor.
    if (from === until && !updated) return;
    if (part && (from < part.from || until > part.until)) {
      const [a, b, s] = narrow(text.slice(from, until), updated);
      [from, until, updated] = [from + a, from + b, s];
      if (from === until && !updated) return;
      if (from < part.from || until > part.until) {
        whole();
        outside = true;
      }
    }
    field.focus();
    field.setSelectionRange(from, until);
    if (!document.execCommand(updated ? 'insertText' : 'delete', false, updated))
      text = text.slice(0, from) + updated + text.slice(until);
  }
  /** Puts a proposal in the editor. Returns false if that was not possible. */
  function apply(r, before, what) {
    // Whoever typed on in the meantime keeps their text.
    if (text !== before || !field?.isConnected) return false;
    remember(before, what, r);
    write(0, text.length, r.text);
    say('Applied to your text; view the difference. Ctrl+Z undoes it.');
    return true;
  }
  /** What is in the visual editor of the wiki for this page, see VisualWork.svelte. */
  const mine = $derived(visual.work?.key === `${wiki}|${title}` ? visual.work : null);
  let visualwork = $state();
  $effect(() => {
    if (mine && mine.text !== null && field && text !== undefined) untrack(() => visualwork.take());
  });
  const TOO_LATE = 'Your text changed in the meantime, so this proposal was not applied. Try again.';
  async function settle(url, works, message) {
    const before = text,
      r = await call('link_settle', { wiki, text, url, works });
    if (!r) return;
    if (text !== before) {
      say(TOO_LATE, true);
      return;
    }
    remember(before, 'links', { text: r.text, substantive: true, summary: r.summary });
    text = r.text;
    if (!memo && !summary.includes(r.summary))
      summary = [summary, r.summary]
        .filter((x) => x.trim())
        .join('; ')
        .slice(0, 480);
    notes = [...notes.filter((n) => n !== message), r.note].filter(Boolean);
  }
  /** What a tool gets to see: the section that you edit, or everything. `back` makes its answer fit in the page. */
  function ownPart() {
    const c = part && cut,
      mine = c ? text.slice(part.from, part.until) : text;
    return {
      text: mine,
      back: (r) => {
        if (!c || !r || r.text === mine) return c && r ? { ...r, text: c.head + mine + c.tail } : r;
        if (!fits(c, mine, r.text)) {
          say(
            'This would change footnotes that other sections use too, so nothing was applied. Do it for the whole page.',
            true,
          );
          return null;
        }
        return { ...r, text: c.head + r.text + c.tail };
      },
    };
  }
  async function question(what) {
    const before = text,
      own = ownPart();
    busy = what;
    notes = [];
    const r = own.back(
      await call('single_help', { wiki, title, text: own.text, original, what, instruction: '', conversation: [] }),
    );
    busy = '';
    if (!r) return;
    if (!r.changed) say(r.notes.length ? 'No change needed.' : r.reason || 'No change needed.');
    else if (!apply(r, before, what)) {
      say(TOO_LATE, true);
      return;
    }
    notes = [...new Set(r.notes)];
    if (what === 'cleanup') await outsideLinks();
  }
  /** An external link in a sentence does not belong there: it becomes a footnote with the details of that page. */
  async function outsideLinks() {
    const before = text,
      own = ownPart();
    const urls = await invoke('outside_links', { text: own.text }).catch(() => []);
    if (!urls.length) return;
    busy = 'cleanup';
    const found = await Promise.allSettled(urls.map((what) => invoke('cite', { wiki, what, title: '' })));
    const made = Object.fromEntries(
      found.flatMap((f, i) => (f.status === 'fulfilled' ? [[urls[i], f.value.cite]] : [])),
    );
    const n = Object.keys(made).length;
    const r = n && own.back(await call('outside_notes', { wiki, text: own.text, notes: made }));
    busy = '';
    if (n < urls.length)
      notes = [
        ...notes,
        `External links in a sentence that stay, because the page cannot be read: ${urls.length - n}. Make a footnote of them yourself.`,
      ];
    if (!r) return;
    if (!apply(r, before, 'cleanup')) {
      say(TOO_LATE, true);
      return;
    }
    say(`External links in a sentence that became a footnote: ${n}. Check the details. Ctrl+Z undoes it.`);
    await withList(false);
  }
  /** Asks a command of an extension. Its proposal comes in the text at once, like that of the other tools. */
  async function extension(c) {
    const before = text,
      [start, end] = [field.selectionStart, field.selectionEnd];
    const r = await call('extension_run', {
      id: c.id,
      command: c.item.id,
      page: { wiki, title, text, selection: { start, end, text: text.slice(start, end) } },
    });
    // One that keeps failing has been switched off.
    if (!r) {
      refresh().catch(() => {});
      return '';
    }
    const updated = r.text ?? (r.replace === null ? before : before.slice(0, start) + r.replace + before.slice(end));
    if (updated === before) say(r.message ? '' : 'No change needed.');
    else if (!apply({ text: updated, summary: r.summary, substantive: true }, before, 'extension')) {
      say(TOO_LATE, true);
      return '';
    }
    return r.message;
  }
  /** Whoever adds the first footnote also needs a list of footnotes, such as {{Appendix}} on the Dutch Wikipedia. */
  async function withList(tell = true) {
    const before = text;
    if (!/<ref[\s>]/i.test(before)) return;
    const r = await invoke('reference_list_for', { wiki, title, text: before }).catch(() => null);
    // Whoever typed on in the meantime keeps their text.
    if (!r || r === before || text !== before || !field?.isConnected) return;
    let [i, j] = [0, 0];
    while (i < before.length && before[i] === r[i]) i++;
    while (j < before.length - i && before.at(-1 - j) === r.at(-1 - j)) j++;
    const [from, until] = [field.selectionStart, field.selectionEnd];
    const box = field.closest('.content'),
      [top, own] = [box?.scrollTop, field.scrollTop];
    write(i, before.length - j, r.slice(i, r.length - j));
    if (until <= i) field.setSelectionRange(from, until);
    if (box) box.scrollTop = top;
    field.scrollTop = own;
    if (tell) say('Applied to your text, with a list of footnotes at the end. Ctrl+Z undoes it.');
  }
  const GONE = 'This passage is no longer like this in your text.';
  /** Selects a piece of the text and scrolls to it. */
  function select(i, n) {
    if (part && (i < part.from || i + n > part.until)) whole();
    field.focus();
    field.setSelectionRange(i, i + n);
    field.scrollTop = Math.max(0, heightOf(i) - field.clientHeight / 3);
    field.scrollIntoView({ block: 'nearest' });
  }
  /** How far down a place in the text is, measured with a hidden copy of the field, because long lines wrap. */
  function heightOf(i) {
    const copy = field.cloneNode();
    Object.assign(copy.style, {
      position: 'absolute',
      visibility: 'hidden',
      width: `${field.offsetWidth}px`,
      height: '0',
      minHeight: '0',
      overflowY: field.scrollHeight > field.clientHeight ? 'scroll' : 'hidden',
    });
    copy.value = text.slice(part?.from ?? 0, i);
    field.after(copy);
    const h = copy.scrollHeight;
    copy.remove();
    return h;
  }
  // The headings of the text, to jump to.
  const pieces = $derived(sections(text));
  const shownAs = (h) => '\u2003'.repeat(Math.max(0, h.level - 2)) + h.name;
  const headings = $derived(pieces.filter((h) => h.long && (!part || (h.at >= part.from && h.at < part.until))));
  function jump(e) {
    const h = headings[e.currentTarget.value];
    e.currentTarget.value = '';
    if (h) select(h.at, h.long);
  }
  export const show = (i, n) => select(i, n);
  /** What you are typing right now is not a mistake yet. */
  function finished(e) {
    const c = typingIn(field) ? field.selectionEnd : -1;
    return c < e.at || about.slice(e.at, c).includes('\n');
  }
  // What the text field marks: every place found, and the mistakes.
  $effect(() => {
    marks = finder.hits.length
      ? { about: text, found: finder.hits.slice(0, 2000) }
      : checked?.errors.length
        ? { about, mistake: checked.errors.filter(finished).map((e) => [e.at, Math.min(e.long, 200)]) }
        : undefined;
  });
  // The markup is checked while you type; the button says how many mistakes there are.
  let checked = $state.raw(null);
  let about = $state('');
  $effect(() => {
    const t = text;
    let late = false;
    const h = setTimeout(
      () =>
        invoke('check_text', { title, text: t, old, wiki }).then(
          (r) => {
            if (!late) [checked, about] = [r, t];
          },
          () => {},
        ),
      untrack(() => (!checked ? 0 : panel === 'check' ? 300 : 900)),
    );
    return () => {
      late = true;
      clearTimeout(h);
    };
  });
  /** On the Dutch Wikipedia: every month that should not have a capital, without AI. */
  async function months() {
    const before = text,
      own = ownPart(),
      r = own.back(await call('wikify_months', { text: own.text }));
    if (!r) return;
    if (r.text === before) say('No change needed.');
    else if (!apply(r, before, 'cleanup')) say(TOO_LATE, true);
  }
  /** A point from the assessment: show the place, or open the tool that fits. With 'all', `x` is a list of points to propose edits for. */
  export async function point(x, what) {
    if (what === 'show') {
      const i = text.indexOf(x.quote);
      if (i < 0) say(GONE, true);
      else select(i, x.quote.length);
    } else if (what === 'apply') {
      const before = text,
        i = text.indexOf(x.quote);
      if (i < 0) {
        say(GONE, true);
        return;
      }
      const after = before.slice(0, i) + x.replace + before.slice(i + x.quote.length);
      remember(before, x.own ? 'sentence' : 'edit', { text: after, substantive: true, summary: x.summary });
      write(i, i + x.quote.length, x.replace);
      say('Applied to your text; view the difference. Ctrl+Z undoes it.');
    } else if (['all', 'ai', 'sources'].includes(what)) await assistant.solve(x, what);
    else if (what === 'links') await question('links');
    else if (what === 'months') await months();
    else if (what === 'wikify') await assistant.wikify(true);
    else if (what === 'template') {
      if (panel !== 'template') await template();
    } else if (what === 'incoming') await linksTo(wiki, title);
    else if (what === 'claim') {
      const i = text.indexOf(x.quote);
      if (i < 0) {
        say(GONE, true);
        return;
      }
      select(i, x.quote.length);
      // Again from the start if it was open for another sentence.
      panel = '';
      await tick();
      panel = 'claim';
    } else {
      comparing = what === 'compare';
      panel = comparing ? 'wikidata' : what;
    }
  }
  // Around what is selected; the same keys again take it away.
  const MARKS = { bold: ["'''", "'''"], italic: ["''", "''"], link: ['[[', ']]'] };
  /** @param {string[]} signs */
  function mark([a, b]) {
    const [from, until] = [field.selectionStart, field.selectionEnd],
      chosen = text.slice(from, until);
    if (text.slice(from - a.length, from) === a && text.slice(until, until + b.length) === b) {
      write(from - a.length, until + b.length, chosen);
      field.setSelectionRange(from - a.length, until - a.length);
    } else {
      write(from, until, a + chosen + b);
      field.setSelectionRange(from + a.length, until + a.length);
    }
  }
  /** Puts a sign in front of every selected line, or of the line with the cursor, also when that is empty. */
  function lines(sign) {
    const start = field.selectionStart,
      from = start && text.lastIndexOf('\n', start - 1) + 1,
      until = field.selectionEnd,
      chosen = text.slice(from, until);
    write(
      from,
      until,
      chosen.trim()
        ? chosen
            .split('\n')
            .map((l) => (l.trim() ? `${sign} ${l}` : l))
            .join('\n')
        : `${sign} ${chosen}`,
    );
  }
  function onkey(e) {
    const m = typingIn(field) && MARKS[['bold', 'italic', 'link'].find((id) => isKey(e, id))];
    if (m) {
      e.preventDefault();
      mark(m);
      return;
    }
    if (!e.repeat && isKey(e, 'footnote') && field?.isConnected) {
      e.preventDefault();
      panel = panel === 'footnote' ? '' : 'footnote';
      return;
    }
    if (isKey(e, 'find')) {
      e.preventDefault();
      search();
    }
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="help tools">
  <span class="marks">
    <button aria-label="Bold" title={withKey('Bold', 'bold')} onclick={() => mark(MARKS.bold)}>
      <b translate="no">B</b>
    </button><button aria-label="Italic" title={withKey('Italic', 'italic')} onclick={() => mark(MARKS.italic)}>
      <i translate="no">I</i>
    </button><button
      aria-label="Link to a page"
      title={withKey('Link to a page', 'link')}
      onclick={() => mark(MARKS.link)}
    >
      <span translate="no">[[ ]]</span>
    </button><button
      aria-label="Special characters"
      title="Special characters"
      aria-expanded={panel === 'signs'}
      onclick={() => (panel = panel === 'signs' ? '' : 'signs')}
    >
      <span translate="no">Ω</span>
    </button>
  </span>
  <button aria-expanded={finder.open} onclick={() => (finder.open ? (finder.open = false) : search())}>
    Find and replace
  </button>
  {#if headings.length > 2}<select class="jump" aria-label="Go to section" onchange={jump}>
      <option value="">Go to section</option>{#each headings as h, n}<option value={n}>{shownAs(h)}</option>{/each}
    </select>{/if}
  {#if parts && (part || pieces.length > 1)}<select
      class="jump"
      aria-label="Edit one section"
      title="Shows only that section. The rest of the page stays as it is."
      value={part ? String(1 + pieces.findIndex((s) => s.at === part.from)) : '0'}
      onchange={section}
    >
      <option value="0">{part ? 'Whole page' : 'Edit one section'}</option>{#each pieces as s, n}<option
          value={String(n + 1)}
        >
          {s.long ? shownAs(s) : 'Introduction'}
        </option>{/each}
    </select>{/if}
  {#if !PHONE}<button
      aria-pressed={!!mine}
      disabled={!title.trim()}
      title="Opens the visual editor of the wiki with your text. You publish in the app."
      onclick={() => visualwork.open()}
    >
      Visual editor
    </button>{/if}
  <button aria-expanded={panel === 'template'} onclick={template}>Template</button>
  <button
    aria-expanded={!!table}
    title="Opens the table at the cursor as a grid, or makes a new one"
    onclick={() => grid.toggle()}
  >
    Table
  </button>
  <button
    aria-expanded={panel === 'footnote'}
    title={withKey('Footnote', 'footnote')}
    onclick={() => (panel = panel === 'footnote' ? '' : 'footnote')}
  >
    Footnote
  </button>
  <button
    aria-expanded={panel === 'claim'}
    title="Puts the sentence at the cursor next to its source"
    onclick={() => (panel = panel === 'claim' ? '' : 'claim')}
  >
    Check source
  </button>
  <button aria-expanded={panel === 'image'} onclick={() => (panel = panel === 'image' ? '' : 'image')}>Image</button>
  <button
    aria-expanded={panel === 'wikidata'}
    onclick={() => {
      comparing = false;
      panel = panel === 'wikidata' ? '' : 'wikidata';
    }}
  >
    Wikidata
  </button>
  <button aria-expanded={panel === 'check'} onclick={() => (panel = panel === 'check' ? '' : 'check')}>
    {checked?.errors.length ? `Check text (${checked.errors.length})` : 'Check text'}
  </button>
  {#if projectOf(wiki) && !title.includes(':')}<button
      aria-expanded={panel === 'abroad'}
      title="What articles about this subject in other languages have, and yours does not"
      onclick={() => (panel = panel === 'abroad' ? '' : 'abroad')}
    >
      Other languages
    </button>{/if}
  {#if offered('commands').length}<button
      aria-expanded={panel === 'extensions'}
      onclick={() => (panel = panel === 'extensions' ? '' : 'extensions')}
    >
      Extensions
    </button>{/if}
  <button disabled={!!busy || chat.busy} onclick={() => question('cleanup')}>
    {busy === 'cleanup' ? 'Busy' : 'Clean up markup'}
  </button>
  <button disabled={!!busy || chat.busy} onclick={() => question('links')}>
    {busy === 'links' ? 'Checking links' : 'Repair dead links'}
  </button>
  {#if ai && aiOn()}<button
      disabled={!!busy || chat.busy || !text.trim()}
      title="The AI proposes links to other pages, and wiki markup for plain text. Select a part to do only that."
      onclick={() => assistant.wikify()}
    >
      Wikify
    </button>{/if}
  {#if ai && aiOn()}<button aria-expanded={chat.open} onclick={() => assistant.toggle()}>Ask AI</button>{/if}
</div>
{#if finder.open}<FindBar bind:this={findbar} {finder} {field} {text} {wiki} {write} {select} />{/if}
<TableInText bind:this={grid} bind:table {field} {text} {write} late={TOO_LATE} />
{#if panel === 'template'}
  <TemplateHelp
    {spot}
    {title}
    {text}
    ready={(from, until, updated) => {
      addIn(updated, from, until);
      panel = '';
    }}
    close={() => (panel = '')}
  />
{:else if panel === 'footnote'}
  <Footnote
    {field}
    {text}
    {write}
    {given}
    added={withList}
    merge={(r, before) => apply(r, before, 'merge')}
    close={() => {
      panel = given ? 'abroad' : '';
      given = '';
    }}
  />
{:else if panel === 'claim'}
  <ClaimCheck
    {field}
    {text}
    {title}
    show={select}
    find={ai && aiOn() ? assistant.sourceFor : undefined}
    close={() => (panel = '')}
  />
{:else if panel === 'abroad'}
  <Abroad
    {title}
    {text}
    show={select}
    cite={(what) => {
      given = what;
      panel = 'footnote';
    }}
    close={() => (panel = '')}
  />
{:else if panel === 'signs'}
  <Signs
    put={(t) => addIn(t)}
    around={mark}
    {lines}
    chosen={() => text.slice(field.selectionStart, field.selectionEnd)}
    close={() => (panel = '')}
  />
{:else if panel === 'image'}
  <Images {title} {text} insert={(w) => addIn(w)} close={() => (panel = '')} />
{:else if panel === 'check'}
  <Check
    {title}
    article={!title.includes(':')}
    {text}
    {checked}
    {about}
    show={select}
    {write}
    close={() => (panel = '')}
  />
{:else if panel === 'extensions'}
  <Extensions run={extension} close={() => (panel = '')} />
{:else if panel === 'wikidata'}
  <WikidataPanel
    {comparing}
    {title}
    {text}
    set={(from, until, updated) => addIn(updated, from, until)}
    choose={(w) => addIn(w)}
    close={() => (panel = '')}
  />
{/if}
{#if part}<p class="block part">
    You edit only this section: {cut.name || 'Introduction'}.
    <button
      class="link"
      onclick={() => {
        const i = field.selectionStart;
        whole();
        select(i, 0);
      }}
    >
      Show the whole page
    </button>
  </p>
{:else if outside}<p class="block part">
    Something outside the section changed too, so you see the whole page again. <button
      class="link"
      onclick={() => (outside = false)}
    >
      Close
    </button>
  </p>{/if}
<VisualWork bind:this={visualwork} {mine} {field} {text} {title} {original} {wiki} {cut} {apply} />
{#if notes.length}<div class="block caution notes">
    <ul>
      {#each notes as n (n)}<li><Note text={n} {settle} /></li>{/each}
    </ul>
    <button onclick={() => (notes = [])}>Close</button>
  </div>{/if}
<EditorChat
  bind:this={assistant}
  {chat}
  {wiki}
  {field}
  {text}
  {title}
  {original}
  {summary}
  {steps}
  {warnings}
  {ai}
  {wide}
  {side}
  {part}
  {busy}
  bind:todo
  bind:talking
  {write}
  {select}
  {withList}
  {remember}
  gone={GONE}
/>

<style>
  .help {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin-top: 10px;
    font-size: 14px;
  }
  /* One row that you can swipe, so that the text keeps its room. */
  @media (max-height: 500px) {
    .tools {
      flex: none;
      flex-wrap: nowrap;
      overflow-x: auto;
      padding-block: 3px;
      scrollbar-width: none;
    }
    .tools > * {
      flex: none;
    }
  }
  @container screen (max-width: 600px) {
    .tools {
      flex: none;
      flex-wrap: nowrap;
      overflow-x: auto;
      padding-block: 3px;
    }
    .tools > * {
      flex: none;
    }
  }
  .marks {
    display: flex;
  }
  .marks button {
    border-radius: 0;
    padding-inline: 11px;
    margin-inline-start: -1px;
  }
  .marks button:first-child {
    border-start-start-radius: 6px;
    border-end-start-radius: 6px;
  }
  .marks button:last-child {
    border-start-end-radius: 6px;
    border-end-end-radius: 6px;
  }
  .part {
    margin-top: 10px;
    font-size: 14px;
    flex: none;
  }
  .jump {
    width: auto;
    max-width: 180px;
  }
  .notes {
    display: flex;
    gap: 12px;
    align-items: start;
    margin-top: 10px;
    font-size: 14px;
    flex: none;
    max-height: 30vh;
    overflow-y: auto;
  }
  .notes ul {
    flex: 1;
    min-width: 0;
    margin: 0;
    padding-inline-start: 18px;
  }
  .notes > button {
    padding: 2px 10px;
    font-size: 13px;
  }
</style>
