<script>
  import { invoke } from '@tauri-apps/api/core';
  import { flushSync, tick, untrack } from 'svelte';
  import { aiOn, call, isKey, say, shared, withKey } from './shared.svelte.js';
  import { ARTICLE, ITSELF, NUMBERS, OUTDATED, PEOPLE, QUOTES, selection } from './factcheck.js';
  import { asis, language, tm } from './i18n.js';
  import { PHONE } from './phone.js';
  import { editVisually, visual } from './visual.svelte.js';
  import { hostOf } from './wiki.js';
  import { projectOf } from './sourcelanguages.js';
  import { changedPoints, pointKey } from './pointed.js';
  import { linksTo, searchText, taskWith } from './newtask.js';
  import { open, tabWiki } from './tabs.svelte.js';
  import AiChat from './AiChat.svelte';
  import { askIn, chatOf, follow } from './chats.svelte.js';
  import { allowed, carryOut } from './aitasks.svelte.js';
  import { afterStep, atText, memoOf, tagged } from './summary.js';
  import TemplateHelp from './TemplateHelp.svelte';
  import Check from './Check.svelte';
  import Extensions from './Extensions.svelte';
  import { offered, refresh } from './extensions.svelte.js';
  import Signs from './Signs.svelte';
  import Images from './Images.svelte';
  import Footnote from './Footnote.svelte';
  import ClaimCheck from './ClaimCheck.svelte';
  import Abroad from './Abroad.svelte';
  import WikidataPanel from './WikidataPanel.svelte';
  import Note from './Note.svelte';
  import TableGrid from './TableGrid.svelte';
  import { blankTable, onOwnLine, placeFor, tableAt } from './wikitable.js';
  import { cutAt, fits, inside, narrow, sections, typingIn } from './section.js';
  import { placeNow } from './place.js';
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
  const chat = chatOf(
    wiki,
    untrack(() => title),
  );
  // Without the original text, the screen itself takes care of the summary. `steps`: what is known about it already, for a proposal of a task.
  const memo = $derived(steps ? steps : original === undefined ? null : memoOf(`${wiki}|${title}`, original));
  $effect(() => {
    const [m, t] = [memo, text];
    if (m)
      untrack(() => {
        summary = atText(m, summary, t);
      });
  });
  // The conversation is there from the start if it fits beside the text. If you close it, that is remembered for the next pages.
  $effect(() => {
    if (wide && ai && aiOn()) {
      const c = chat;
      untrack(() => {
        if (!c.begun) {
          c.begun = true;
          if (localStorage.getItem('chatopen') !== '0') c.open = true;
        }
      });
    }
  });
  function toggleChat() {
    chat.open = !chat.open;
    if (wide) localStorage.setItem('chatopen', chat.open ? '1' : '0');
  }
  $effect(() => {
    talking = !!(ai && aiOn() && chat.open);
  });
  $effect(() => {
    const t = text;
    if (chat.loaded) untrack(() => follow(chat, t));
  });
  // The AI wrote another edit summary because you asked. It waits here if you were looking at something else.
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
  let comparing = false;
  /** A source from another language that becomes a footnote. */
  let given = $state('');
  let spot = $state(null);
  /** Inserts at the cursor, or replaces a piece of text. */
  export function addIn(updated, from = field.selectionStart, until = field.selectionEnd) {
    write(from, until, updated);
  }
  const REFUSED = {
    nested:
      'There is another table in this table, so it cannot be edited as a grid. Put the cursor in the inner table to edit that one.',
    template: 'Templates make a part of this table, so it cannot be edited safely as a grid. Edit it in the text.',
    broken: 'The markup of this table is not right, so it cannot be edited safely as a grid. Edit it in the text.',
  };
  /** The table at the cursor as a grid, or a new one. It stays open while you use other tools. */
  function openTable() {
    if (table) {
      if (table.steps.length) say('Put the table in the text or close it first.', true);
      else table = null;
      return;
    }
    say('');
    const t = tableAt(text, field.selectionStart);
    if (t?.error) {
      say(REFUSED[t.error], true);
      return;
    }
    const at = t ?? placeFor(text, field.selectionStart);
    table = {
      base: text,
      from: at.from ?? at,
      until: at.until ?? at,
      table: t?.table ?? blankTable(),
      steps: [],
      fresh: !t,
    };
  }
  function putTable(updated) {
    const line = placeFor(text, field.selectionStart);
    const at = placeNow(table.base, text, table.from, table.until) ?? (table.fresh ? [line, line] : null);
    if (!at) {
      say(TOO_LATE, true);
      return;
    }
    if (text.slice(...at) === updated) {
      table = null;
      say('No change needed.');
      return;
    }
    const { fresh } = table;
    table = null;
    write(...at, fresh ? onOwnLine(text, at[0], updated) : updated);
    say('Applied to your text; view the difference. Ctrl+Z undoes it.');
  }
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
  let searching = $state(false);
  let find = $state('');
  let door = $state('');
  let busy = $state('');
  /** What a tool wants you to look at. */
  let notes = $state([]);
  let input = $state();
  // With `regex` $1 in the replacement is what the first group found.
  let regex = $state(false);
  let exact = $state(false);
  const pattern = $derived.by(() => {
    if (!searching || !find) return null;
    const [source, flags] = [regex ? find : find.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), exact ? 'gm' : 'gim'];
    // Strict first, for \p{L}; the other way also takes a superfluous \ such as in \-.
    for (const f of [`${flags}u`, flags])
      try {
        return new RegExp(source, f);
      } catch {
        /* next */
      }
    return undefined;
  });
  /** Every place found: [from, long]. */
  const hits = $derived(
    pattern
      ? [...text.matchAll(pattern)]
          .filter((m) => m[0] && (!part || (m.index >= part.from && m.index + m[0].length <= part.until)))
          .map((m) => [m.index, m[0].length])
      : [],
  );
  // `cut`: you edit one section, and the field shows only that. All places here are those in the whole text.
  const part = $derived(inside(cut, text));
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
  function next(back = false) {
    if (!hits.length) return;
    select(
      ...(back
        ? (hits.findLast(([i]) => i < field.selectionStart) ?? hits.at(-1))
        : (hits.find(([i]) => i >= field.selectionEnd) ?? hits[0])),
    );
  }
  /** What takes the place of something found. It is searched again at its own place, so that ^, $ and groups still fit. */
  function instead([i, n]) {
    if (!regex) return door;
    const one = new RegExp(pattern.source, pattern.flags.replace('g', 'y'));
    one.lastIndex = i;
    const m = one.exec(text);
    return door.replace(
      /\$(?:(\$)|(\d)|<([^>]+)>|\{([^}]+)\})/g,
      (all, dollar, nr, name, name2) =>
        dollar ??
        (nr !== undefined ? (nr === '0' ? text.slice(i, i + n) : (m?.[nr] ?? '')) : (m?.groups?.[name ?? name2] ?? '')),
    );
  }
  function replace() {
    const h = hits.find(([i, n]) => i === field.selectionStart && i + n === field.selectionEnd);
    if (h) write(h[0], h[0] + h[1], instead(h));
    tick().then(() => next());
  }
  function all() {
    const n = hits.length;
    let [out, from] = ['', 0];
    for (const h of hits) {
      out += text.slice(from, h[0]) + instead(h);
      from = h[0] + h[1];
    }
    write(0, text.length, out + text.slice(from));
    say(`Replaced ${n} times.`);
  }
  let making = $state(false);
  /** Makes a task with this rule, and a search for the pages. */
  async function elsewhere() {
    making = true;
    const name = asis(`${find.trim()} → ${door.trim()}`).slice(0, 80);
    const search = regex ? asis(`insource:/${find.replaceAll('/', '\\/')}/`) : searchText(find);
    // In this bar ^ and $ stand for the start and end of a line.
    await taskWith(
      wiki,
      name,
      { find: regex && /[$^]/.test(find) ? asis(`(?m)${find}`) : find, door, regex, casesensitive: exact },
      search,
    );
    making = false;
  }
  /** Puts a proposal in the editor. Returns false if that was not possible. */
  function apply(r, before, what) {
    // Whoever typed on in the meantime keeps their text.
    if (text !== before || !field?.isConnected) return false;
    if (memo) summary = afterStep(memo, summary, before, what, r);
    write(0, text.length, r.text);
    say('Applied to your text; view the difference. Ctrl+Z undoes it.');
    return true;
  }
  // What you did in the visual editor of the wiki. Its window can stay open while you look at something else in the app.
  const mine = $derived(visual.work?.key === `${wiki}|${title}` ? visual.work : null);
  let clash = $state(false);
  /** You want to begin here, while the text for another page is still waiting. */
  let waiting = $state(false);
  // A new article can get another title in the meantime.
  let called = untrack(() => title);
  $effect(() => {
    const now = title;
    untrack(() => {
      if (original === undefined && visual.work?.key === `${wiki}|${called}`)
        Object.assign(visual.work, { key: `${wiki}|${now}`, title: now });
      called = now;
    });
  });
  async function visually() {
    if (visual.work) {
      if (visual.work.text === null) invoke('visual_show');
      if (!mine && visual.work.text === null)
        say(`The visual editor is still open for ${visual.work.title}. Finish there first.`, true);
      else if (!mine) waiting = true;
      return;
    }
    say('');
    try {
      if (!(await editVisually(wiki, title, text, language, 'Back to WikiManitas')))
        say('Nothing changed in the visual editor.');
      else if (!field?.isConnected)
        say(`Your text from the visual editor is ready. Open ${title} in the editor to use it.`);
    } catch (e) {
      say(e, true);
    }
  }
  /** Puts the text from the visual editor in yours, with what you typed here in the meantime. */
  async function takeVisual(over = false) {
    const work = mine,
      now = text;
    const both =
      over || now === work.before
        ? work.text
        : await invoke('visual_merge', { before: work.before, now, visual: work.text });
    // Not while the screen is being updated, because this can show the whole page again.
    if (cut) await tick();
    // This runs again after the next change.
    if (visual.work !== work || text !== now || !field?.isConnected) return;
    if (both === null) {
      clash = true;
      return;
    }
    clash = false;
    visual.work = null;
    if (both !== now) apply({ text: both, summary: '', substantive: true }, now, 'visual');
  }
  $effect(() => {
    if (mine && mine.text !== null && field && text !== undefined)
      untrack(() => {
        if (!clash) takeVisual();
      });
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
    if (memo)
      summary = afterStep(memo, summary, before, 'links', { text: r.text, substantive: true, summary: r.summary });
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
    marks = hits.length
      ? { about: text, found: hits.slice(0, 2000) }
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
  const place = (e) => {
    const i = text.indexOf(e.old);
    return i >= 0 && text.indexOf(e.old, i + 1) < 0 ? i : -1;
  };
  /** Puts one edit of the AI in the text. Returns false if its place is gone or no longer unambiguous. */
  function applyEdit(turn, e) {
    const [before, i] = [text, place(e)];
    if (i < 0) return false;
    const after = before.slice(0, i) + e.updated + before.slice(i + e.old.length);
    // The phrase for the whole answer only fits if all of it is in the text, and nothing else changed.
    const whole = after === turn.result;
    if (memo)
      summary = afterStep(memo, summary, before, whole ? 'ai' : 'edit', {
        text: after,
        substantive: true,
        summary: whole ? turn.summary : e.reason,
      });
    write(i, i + e.old.length, e.updated);
    Object.assign(e, { state: 'applied', before, after, step: (chat.step = (chat.step ?? 0) + 1) });
    return true;
  }
  /** What you decide about the edits of one answer: 'apply', 'refuse' or 'show'. */
  function decide(turn, edits, what) {
    if (what === 'refuse') {
      edits.forEach((e) => (e.state = 'refused'));
      return;
    }
    if (what === 'show') {
      const i = place(edits[0]);
      if (i < 0) say(GONE, true);
      else select(i, edits[0].old.length);
      return;
    }
    // Typing in the text scrolls to it; stay at the list, so that you can go on with the next edit.
    const box = field.closest('.content'),
      top = box?.scrollTop;
    const missed = edits.filter((e) => !applyEdit(turn, e)).length;
    if (box) box.scrollTop = top;
    if (missed) say(edits.length > 1 ? `${missed} edits no longer fit your text and were not applied.` : GONE, true);
    else say('Applied to your text; view the difference. Ctrl+Z undoes it.');
    if (missed < edits.length) withList();
  }
  /** Text from an answer of the AI: at the cursor, or in place of what is selected. */
  function insert(t) {
    const [before, from, until] = [text, field.selectionStart, field.selectionEnd];
    // You write what changed yourself; the hashtag is there already.
    if (memo)
      summary = afterStep(memo, summary, before, 'insert', {
        text: before.slice(0, from) + t + before.slice(until),
        substantive: true,
        summary: '',
      });
    addIn(t, from, until);
    say('Applied to your text; view the difference. Ctrl+Z undoes it.');
    withList();
  }
  /** The ready-made fact checks: what the button says, and what the AI gets. Only the last one needs no web. */
  const SELECTED = 'Fact check the selected text.';
  const CHECKS = [
    ['Fact check this article.', ARTICLE],
    [SELECTED, ''],
    ['Check names, dates and numbers.', NUMBERS],
    ['Check what is said about living people.', PEOPLE],
    ['Check the quotations at their source.', QUOTES],
    ['Which sentences are outdated? Update them with a source.', OUTDATED],
    ['Look for contradictions in the article.', ITSELF],
  ];
  const SUPPORT = 'Check whether the sources support the text.';
  const checks = $derived(
    !text.trim() ? [] : shared.inst?.searches === 0 ? [CHECKS.at(-1)[0]] : [...CHECKS.map((x) => x[0]), SUPPORT],
  );
  /** The whole instruction behind a button; anything else goes to the AI as it is. */
  const instructionFor = (x) =>
    (x === SELECTED
      ? selection(text.slice(field.selectionStart, field.selectionEnd).trim())
      : CHECKS.find((c) => c[0] === x)?.[1]) || x;
  /** What you can ask with one click. Without searches on the web, the AI finds no sources. */
  const examples = $derived(
    !text.trim()
      ? []
      : [
          ...(shared.inst?.searches === 0 ? [] : ['Find sources for claims without a footnote, and add them.']),
          'Improve the language and style, without changing the facts.',
          'Improve the introduction with what is already in the article.',
          'What is missing from this article?',
          ...(todo?.some((p) => !p.ready) ? ['Which points to improve are left, and where do I begin?'] : []),
        ],
  );
  /** A question or instruction for the AI, together with what was said before. Its edits wait for your decision. */
  async function ask(instruction, whole = instructionFor(instruction), points = []) {
    if (busy || chat.busy) return;
    if (instruction === SELECTED && !text.slice(field.selectionStart, field.selectionEnd).trim()) {
      say('First select the text to check.', true);
      return;
    }
    // The points beside the text; a proposal of a task has no such list.
    const given = steps ? null : $state.snapshot(todo ?? []);
    const known = warnings.length
      ? asis(
          `${whole}\n\nFor your information, the app shows the editor these warnings about the text:\n${warnings.map((x) => `- ${x}`).join('\n')}`,
        )
      : whole;
    const was = summary ?? '',
      tasks = allowed.on;
    say('');
    await askIn(
      chat,
      instruction,
      (conversation) =>
        call('single_help', {
          wiki,
          title,
          text,
          original,
          what: 'ai',
          instruction: known,
          conversation,
          chat: chat.key,
          points: given,
          summary: was,
          tasks,
        }),
      (turn, r) => {
        const edits = r.edits.map((e) => ({
          ...e,
          state: 'open',
          point: given?.[e.point - 1] && pointKey(given[e.point - 1]),
        }));
        const meant = [
          ...points,
          ...(given ?? []).filter(
            (p) => edits.some((e) => e.point === pointKey(p)) && !points.some((x) => pointKey(x) === pointKey(p)),
          ),
        ];
        Object.assign(turn, {
          points: meant.map(({ kind, text, quote }) => ({ kind, text, quote })),
          result: r.text,
          summary: r.summary,
          edits,
        });
        const c = r.points;
        if (given && c && c.done.length + c.reopen.length + c.add.length)
          todo = changedPoints($state.snapshot(todo ?? []), given, c);
        // Warnings about one edit are shown with that edit.
        const own = r.edits.flatMap((e) => e.notes);
        turn.notes = [...new Set(r.notes.filter((x) => !own.includes(x)))];
        turn.message =
          r.answer || r.edits.length || r.proposals.length || turn.notes.length || r.new_summary ? '' : tm(r.reason);
        if (r.new_summary) turn.newSummary = { was, now: r.new_summary };
        if (tasks) carryOut(wiki, turn.proposals);
      },
    );
  }
  const WIKIFY =
    asis(`Wikify this text: turn it into good wikitext, without changing the words, facts, footnotes or their order.
- Add links to other pages of this wiki, only where they help the reader: subjects that are needed to understand the text, such as people, places, organisations and technical terms. No links for everyday words, years or dates, nothing that is linked already, no link of the page to itself, only the first time a subject is mentioned, and none in headings, quotes, footnotes or titles of works. Take the most specific page.
- Look up with search_pages, if you have that tool, whether a page exists and what it is called when you are not sure. Never link to a disambiguation page or to a page that does not exist. Use [[Page|words in the text]] when the title differs from the words.
- Turn plain text, HTML and Markdown into wiki markup: headings, lists, bold for the subject the first time in the introduction, and italics for titles of works.
- Do not add templates, categories, sources or new text.
Give a separate edit for each sentence or heading, so that the editor can judge each one. If nothing is left to improve, say so.`);
  // The Dutch Wikipedia writes months without a capital; people who write there often take over the English habit.
  const MONTHS = asis(
    '\n- Write the names of months in lower case, also in tables and dates: 24 februari 2014, not 24 Februari 2014. Only the first word of a sentence keeps its capital, and so do months in quotes, titles, names and links. In a template, only change a parameter that is a date itself, such as in an infobox. This is the one change to words that is allowed.',
  );
  /** Links and wiki markup, for the whole page or only for what is selected. */
  async function wikify(whole = false) {
    const chosen = whole
      ? ''
      : text.slice(field.selectionStart, field.selectionEnd).trim() || (part ? text.slice(part.from, part.until) : '');
    let rules = WIKIFY;
    if (hostOf(wiki) === 'nl.wikipedia.org') {
      rules += MONTHS;
      // The app finds these for certain, so the AI cannot overlook them.
      const { dates } = await invoke('wikify_months', { text: chosen || text }).catch(() => ({ dates: [] }));
      if (dates.length) rules += asis(`\n- These dates need a month in lower case: ${[...new Set(dates)].join('; ')}.`);
    }
    chat.open = true;
    if (chosen) await ask('Wikify the selected text.', asis(`${rules}\n\nOnly change this part:\n"""\n${chosen}\n"""`));
    else await ask('Wikify this page.', rules);
  }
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
      if (memo)
        summary = afterStep(memo, summary, before, x.own ? 'sentence' : 'edit', {
          text: after,
          substantive: true,
          summary: x.summary,
        });
      write(i, i + x.quote.length, x.replace);
      say('Applied to your text; view the difference. Ctrl+Z undoes it.');
    } else if (what === 'all') {
      if (busy || chat.busy) return;
      await ask(
        'Propose improvements for the points you found.',
        asis(
          `Propose edits for the points below, that came up when this article was checked. Give at least one edit for each point that you can solve without new facts, and leave the rest of the text alone. If a point needs a source or a choice by the editor, give no edit for it and say so in comment.\n${x.map((p, i) => `${1 + (todo ?? []).findIndex((y) => pointKey(y) === pointKey(p)) || i + 1}. ${p.text} ${p.instruction}${p.quote ? ` It is about this part: "${p.quote}"` : ''}`).join('\n')}`,
        ),
        x,
      );
    } else if (what === 'ai') {
      if (busy || chat.busy) return;
      if (x.quote && !text.includes(x.quote)) {
        say(GONE, true);
        return;
      }
      await ask(x.quote ? asis(`${x.instruction} Only change this part: "${x.quote}"`) : x.instruction, undefined, [x]);
    } else if (what === 'sources') {
      if (busy || chat.busy) return;
      if (shared.inst?.searches === 0) {
        say('The AI may not search the web. In Settings, set the number of searches higher than zero.', true);
        return;
      }
      if (x.quote && !text.includes(x.quote)) {
        say(GONE, true);
        return;
      }
      await ask(
        x.quote
          ? asis(
              `Find reliable sources on the web for the paragraph that begins with "${x.quote}", and add them there as footnotes.`,
            )
          : asis(
              'Find reliable sources on the web for the most important claims without a footnote, for at most five sentences, and add them there as footnotes.',
            ),
        undefined,
        [x],
      );
    } else if (what === 'links') await question('links');
    else if (what === 'months') await months();
    else if (what === 'wikify') await wikify(true);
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
  /** Asks the AI for a source for one sentence, in the chat beside the text. */
  function sourceFor(claim) {
    if (shared.inst?.searches === 0) {
      say('The AI may not search the web. In Settings, set the number of searches higher than zero.', true);
      return;
    }
    chat.open = true;
    ask(
      'Find a source for this sentence.',
      asis(
        `Find a reliable source on the web that supports this sentence, and add it there as a footnote. If no source says exactly this, propose no edit and tell what the sources do say. The sentence: "${claim.sentence}" In the wikitext it begins with: "${claim.quote}"`,
      ),
    );
  }
  /** Opens the search bar; a word selected in the text is filled in. */
  async function search() {
    const chosen = typingIn(field) ? text.slice(field.selectionStart, field.selectionEnd) : '';
    if (chosen.trim() && !chosen.includes('\n')) find = chosen;
    searching = true;
    await tick();
    input.focus();
    input.select();
  }
  // Around what is selected; the same keys again take it away.
  const MARKS = { bold: ["'''", "'''"], italic: ["''", "''"], link: ['[[', ']]'] };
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
  /** Escape closes the search bar and goes back to the text. */
  function escape(e) {
    if (e.key !== 'Escape') return;
    e.preventDefault();
    e.stopPropagation();
    searching = false;
    field.focus();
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
  <button aria-expanded={searching} onclick={() => (searching ? (searching = false) : search())}>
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
      onclick={visually}
    >
      Visual editor
    </button>{/if}
  <button aria-expanded={panel === 'template'} onclick={template}>Template</button>
  <button
    aria-expanded={!!table}
    title="Opens the table at the cursor as a grid, or makes a new one"
    onclick={openTable}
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
      onclick={() => wikify()}
    >
      Wikify
    </button>{/if}
  {#if ai && aiOn()}<button aria-expanded={chat.open} onclick={toggleChat}>Ask AI</button>{/if}
</div>
{#if searching}
  <form
    class="help"
    onkeydown={escape}
    onsubmit={(e) => {
      e.preventDefault();
      next();
    }}
  >
    <input
      aria-label="Search in text"
      placeholder="Find"
      bind:value={find}
      bind:this={input}
      onkeydown={(e) => {
        if (e.key === 'Enter' && e.shiftKey) {
          e.preventDefault();
          next(true);
        }
      }}
    />
    <input aria-label="Replace in text with" placeholder="Replace with" bind:value={door} />
    <button disabled={!hits.length}>Next</button>
    <button type="button" disabled={!hits.length} onclick={replace}>Replace</button>
    <button type="button" disabled={!hits.length} onclick={all}>Replace all</button>
    <button
      type="button"
      disabled={making || !find.trim() || !pattern}
      title="Makes a task with this rule"
      onclick={elsewhere}
    >
      On other pages too
    </button>
    <label class="checkrow"><input type="checkbox" bind:checked={exact} /> Case sensitive</label>
    <label class="checkrow"><input type="checkbox" bind:checked={regex} /> Regex</label>
    {#if find && pattern === undefined}<span class="error" role="status">
        This regular expression is not valid.
      </span>{:else}<span class="muted">{find ? `Found: ${hits.length}` : ''}</span>{/if}
  </form>
{/if}
{#if table}<TableGrid bind:grid={table} put={putTable} close={() => (table = null)} />{/if}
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
    find={ai && aiOn() ? sourceFor : undefined}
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
{#if mine?.text === null}<p class="block">
    This page is open in the visual editor. <button class="link" onclick={() => invoke('visual_show')}>
      Show the window
    </button>
  </p>
{:else if mine && clash}<p class="block caution">
    You changed the same place here and in the visual editor. <button onclick={() => takeVisual(true)}>
      Use the text from the visual editor
    </button>
    <button
      onclick={() => {
        visual.work = null;
        clash = false;
      }}
    >
      Keep the text here
    </button>
  </p>
{:else if waiting && visual.work && !mine}<p class="block caution">
    Your text from the visual editor is waiting. Open {visual.work.title} first.
    <button
      onclick={() => {
        visual.work = null;
        waiting = false;
      }}
    >
      Discard
    </button>
  </p>{/if}
{#if notes.length}<div class="block caution notes">
    <ul>
      {#each notes as n (n)}<li><Note text={n} {settle} /></li>{/each}
    </ul>
    <button onclick={() => (notes = [])}>Close</button>
  </div>{/if}
{#if ai && aiOn() && chat.open}<AiChat
    {chat}
    {wiki}
    fresh={() => {
      chat.turns = [];
      say('The previous conversation stays in the trash for 30 days.');
    }}
    disabled={!!busy || chat.busy}
    {ask}
    {decide}
    {insert}
    {examples}
    {checks}
    {side}
  />{/if}

<style>
  .help {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin-top: 10px;
    font-size: 14px;
  }
  .help input:not([type='checkbox']) {
    width: 200px;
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
