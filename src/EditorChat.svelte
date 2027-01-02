<script>
  // The AI beside the text field: the conversation, its proposals, and the questions that are ready to ask.
  import { invoke } from '@tauri-apps/api/core';
  import { untrack } from 'svelte';
  import AiChat from './AiChat.svelte';
  import { allowed, carryOut } from './aitasks.svelte.js';
  import { askIn, follow } from './chats.svelte.js';
  import { ARTICLE, ITSELF, NUMBERS, OUTDATED, PEOPLE, QUOTES, selection } from './factcheck.js';
  import { asis, tm } from './i18n.js';
  import { changedPoints, pointKey } from './pointed.js';
  import { aiOn, call, say, shared } from './shared.svelte.js';
  import { hostOf } from './wiki.js';
  // From Toolbar.svelte: `write` and `select` change and select a piece of the text, `withList` adds a list of footnotes if it is missing,
  // `remember` keeps what you did for the edit summary, and `gone` says that a passage is no longer there.
  // `part` is the section that you edit, and `busy` says whether another tool is at work. The rest is as in Toolbar.svelte.
  let {
    chat,
    wiki,
    field,
    text,
    title,
    original,
    summary,
    steps,
    warnings,
    ai,
    wide,
    side,
    part,
    busy,
    todo = $bindable(),
    talking = $bindable(),
    write,
    select,
    withList,
    remember,
    gone,
  } = $props();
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
  export function toggle() {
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
    remember(before, whole ? 'ai' : 'edit', {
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
      if (i < 0) say(gone, true);
      else select(i, edits[0].old.length);
      return;
    }
    // Typing in the text scrolls to it; stay at the list, so that you can go on with the next edit.
    const box = field.closest('.content'),
      top = box?.scrollTop;
    const missed = edits.filter((e) => !applyEdit(turn, e)).length;
    if (box) box.scrollTop = top;
    if (missed) say(edits.length > 1 ? `${missed} edits no longer fit your text and were not applied.` : gone, true);
    else say('Applied to your text; view the difference. Ctrl+Z undoes it.');
    if (missed < edits.length) withList();
  }
  /** Text from an answer of the AI: at the cursor, or in place of what is selected. */
  function insert(t) {
    const [before, from, until] = [text, field.selectionStart, field.selectionEnd];
    // You write what changed yourself; the hashtag is there already.
    remember(before, 'insert', {
      text: before.slice(0, from) + t + before.slice(until),
      substantive: true,
      summary: '',
    });
    write(from, until, t);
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
  export async function ask(instruction, whole = instructionFor(instruction), points = []) {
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
  export async function wikify(whole = false) {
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
  /** For points from the assessment. With 'all', `x` is a list of points to propose edits for. */
  export async function solve(x, what) {
    if (busy || chat.busy) return;
    if (what === 'all') {
      await ask(
        'Propose improvements for the points you found.',
        asis(
          `Propose edits for the points below, that came up when this article was checked. Give at least one edit for each point that you can solve without new facts, and leave the rest of the text alone. If a point needs a source or a choice by the editor, give no edit for it and say so in comment.\n${x.map((p, i) => `${1 + (todo ?? []).findIndex((y) => pointKey(y) === pointKey(p)) || i + 1}. ${p.text} ${p.instruction}${p.quote ? ` It is about this part: "${p.quote}"` : ''}`).join('\n')}`,
        ),
        x,
      );
      return;
    }
    if (what === 'sources' && shared.inst?.searches === 0) {
      say('The AI may not search the web. In Settings, set the number of searches higher than zero.', true);
      return;
    }
    if (x.quote && !text.includes(x.quote)) {
      say(gone, true);
      return;
    }
    if (what === 'ai') {
      await ask(x.quote ? asis(`${x.instruction} Only change this part: "${x.quote}"`) : x.instruction, undefined, [x]);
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
  }
  /** Asks the AI for a source for one sentence, in the chat beside the text. */
  export function sourceFor(claim) {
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
</script>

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
