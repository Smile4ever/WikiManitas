<script>
  import { tick, untrack } from 'svelte';
  import { call, say } from './shared.svelte.js';
  import { asis, tm } from './i18n.js';
  import { tabWiki } from './tabs.svelte.js';
  import AiChat from './AiChat.svelte';
  import { chatOf, follow } from './chats.svelte.js';
  import { afterStep, atText, markerIn, memoOf } from './summary.js';
  import TemplateHelp from './TemplateHelp.svelte';
  import WikidataPanel from './WikidataPanel.svelte';
  let { field, text = $bindable(), summary = $bindable(), title, original, help, ai = true } = $props();
  // The tab cannot change wikis while this screen is open.
  const wiki = tabWiki();
  const chat = chatOf(wiki, untrack(() => title));
  // Without the original text, the screen itself takes care of the summary.
  const memo = $derived(original === undefined ? null : memoOf(`${wiki}|${title}`, original));
  $effect(() => { const [m, t] = [memo, text]; if (m) untrack(() => { summary = atText(m, summary, t); }); });
  $effect(() => { const t = text; untrack(() => follow(chat, t)); });
  let panel = $state('');
  let comparing = false;
  let spot = $state(null);
  /** Inserts at the cursor, or replaces a piece of text. */
  export function addIn(updated, from = field.selectionStart, until = field.selectionEnd) { write(from, until, updated); }
  async function template() {
    if (panel === 'template') { panel = ''; return; }
    say('');
    // If the cursor is in a template, you edit that one.
    spot = (await call('template_spot', { text, cursor: field.selectionStart })) ?? { begin: field.selectionStart, end: field.selectionStart, name: '', values: [] };
    panel = 'template';
  }
  let searching = $state(false);
  let find = $state('');
  let door = $state('');
  let busy = $state('');
  let input = $state();
  const hits = $derived.by(() => {
    if (!searching || !find) return [];
    const [t, z, out] = [text.toLowerCase(), find.toLowerCase(), []];
    // With rare characters, lowercase changes the length; then search exactly.
    const [a, b] = t.length === text.length && z.length === find.length ? [t, z] : [text, find];
    for (let i = a.indexOf(b); i >= 0; i = a.indexOf(b, i + b.length)) out.push(i);
    return out;
  });
  /** Through the browser itself, so that Ctrl+Z undoes the change. */
  function write(from, until, updated) {
    field.focus(); field.setSelectionRange(from, until);
    if (!document.execCommand(updated ? 'insertText' : 'delete', false, updated)) text = text.slice(0, from) + updated + text.slice(until);
  }
  function next(back = false) {
    if (!hits.length) return;
    select(back ? hits.findLast((i) => i < field.selectionStart) ?? hits.at(-1) : hits.find((i) => i >= field.selectionEnd) ?? hits[0], find.length);
  }
  function replace() {
    if (hits.includes(field.selectionStart) && field.selectionEnd - field.selectionStart === find.length) write(field.selectionStart, field.selectionEnd, door);
    tick().then(() => next());
  }
  function all() {
    const n = hits.length;
    let [out, from] = ['', 0];
    for (const i of hits) { out += text.slice(from, i) + door; from = i + find.length; }
    write(0, text.length, out + text.slice(from));
    say(`Replaced ${n} times.`);
  }
  /** Puts a proposal in the editor. Returns false if that was not possible. */
  function apply(r, before, what) {
    // Whoever typed on in the meantime keeps their text.
    if (text !== before || !field?.isConnected) return false;
    if (memo) summary = afterStep(memo, summary, before, what, r);
    write(0, text.length, r.text);
    say(['Applied to your text; view the difference. Ctrl+Z undoes it.', ...r.notes].join(' '));
    return true;
  }
  const TOO_LATE = 'Your text changed in the meantime, so this proposal was not applied. Try again.';
  async function question(what) {
    const before = text;
    busy = what;
    const r = await call('single_help', { wiki, title, text, original, what, instruction: '', conversation: [] });
    busy = '';
    if (!r) return;
    if (!r.changed) say(r.reason || 'No change needed.');
    else if (!apply(r, before, what)) say(TOO_LATE, true);
  }
  const GONE = 'This passage is no longer like this in your text.';
  /** Selects a piece of the text and scrolls to it. */
  function select(i, n) {
    field.focus(); field.setSelectionRange(i, i + n);
    field.scrollTop = Math.max(0, (field.scrollHeight * i) / Math.max(1, text.length) - field.clientHeight / 2);
  }
  const place = (e) => { const i = text.indexOf(e.old); return i >= 0 && text.indexOf(e.old, i + 1) < 0 ? i : -1; };
  /** Puts one edit of the AI in the text. Returns false if its place is gone or no longer unambiguous. */
  function applyEdit(turn, e) {
    const [before, i] = [text, place(e)];
    if (i < 0) return false;
    const after = before.slice(0, i) + e.updated + before.slice(i + e.old.length);
    // The phrase for the whole answer only fits if all of it is in the text, and nothing else changed.
    const whole = after === turn.result;
    if (memo) summary = afterStep(memo, summary, before, whole ? 'ai' : 'edit', { text: after, substantive: true, summary: whole ? turn.summary : [e.reason, markerIn(turn.summary)].filter(Boolean).join(' ') });
    write(i, i + e.old.length, e.updated);
    Object.assign(e, { state: 'applied', before, after, step: (chat.step = (chat.step ?? 0) + 1) });
    return true;
  }
  /** What you decide about the edits of one answer: 'apply', 'refuse' or 'show'. */
  function decide(turn, edits, what) {
    if (what === 'refuse') { edits.forEach((e) => (e.state = 'refused')); return; }
    if (what === 'show') { const i = place(edits[0]); if (i < 0) say(GONE, true); else select(i, edits[0].old.length); return; }
    // Typing in the text scrolls to it; stay at the list, so that you can go on with the next edit.
    const box = field.closest('.content'), top = box?.scrollTop;
    const missed = edits.filter((e) => !applyEdit(turn, e)).length;
    if (box) box.scrollTop = top;
    if (missed) say(edits.length > 1 ? `${missed} edits no longer fit your text and were not applied.` : GONE, true);
    else say('Applied to your text; view the difference. Ctrl+Z undoes it.');
  }
  /** A question or instruction for the AI, together with what was said before. Its edits wait for your decision. */
  async function ask(instruction) {
    if (busy || chat.busy) return;
    const conversation = chat.turns.map((t) => ({ editor: t.question, you: t.answer, your_edits: t.edits.map((e) => ({ old: e.old, updated: e.updated, decision: e.state === 'open' ? 'undecided' : e.state })) }));
    chat.turns.push({ question: instruction, answer: '', message: '', edits: [], result: '', summary: '', waiting: true });
    // Through the list, so that the screen sees the changes.
    const turn = chat.turns.at(-1);
    if (chat.draft.trim() === instruction) chat.draft = '';
    chat.open = chat.busy = true;
    say('');
    const r = await call('single_help', { wiki, title, text, original, what: 'ai', instruction, conversation });
    chat.busy = turn.waiting = false;
    // The status line says what went wrong; the question goes back to the input.
    if (!r) { chat.turns.pop(); chat.draft ||= instruction; return; }
    Object.assign(turn, { answer: r.answer, result: r.text, summary: r.summary, edits: r.edits.map((e) => ({ ...e, state: 'open' })) });
    // Warnings about one edit are shown with that edit.
    const own = r.edits.flatMap((e) => e.notes);
    turn.message = r.answer || r.edits.length ? r.notes.filter((x) => !own.includes(x)).map((x) => tm(x)).join(' ') : tm(r.reason);
  }
  /** A point from the assessment: show the place, or open the tool that fits. */
  export async function point(x, what) {
    if (what === 'show') {
      const i = text.indexOf(x.quote);
      if (i < 0) say(GONE, true); else select(i, x.quote.length);
    } else if (what === 'ai') {
      if (busy || chat.busy) return;
      if (x.quote && !text.includes(x.quote)) { say(GONE, true); return; }
      await ask(x.quote ? asis(`${x.instruction} Only change this part: "${x.quote}"`) : x.instruction);
    } else if (what === 'links') await question('links');
    else if (what === 'template') { if (panel !== 'template') await template(); }
    else { comparing = what === 'compare'; panel = comparing ? 'wikidata' : what; }
  }
  /** Opens the search bar; a word selected in the text is filled in. */
  async function search() {
    const chosen = document.activeElement === field ? text.slice(field.selectionStart, field.selectionEnd) : '';
    if (chosen.trim() && !chosen.includes('\n')) find = chosen;
    searching = true;
    await tick(); input.focus(); input.select();
  }
  function onkey(e) {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'f') { e.preventDefault(); search(); }
  }
  /** Escape closes the search bar and goes back to the text. */
  function escape(e) {
    if (e.key !== 'Escape') return;
    e.preventDefault(); e.stopPropagation();
    searching = false; field.focus();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="help">
  <button aria-expanded={searching} onclick={() => (searching ? (searching = false) : search())}>Find and replace</button>
  <button aria-expanded={panel === 'template'} onclick={template}>Template</button>
  <button aria-expanded={panel === 'wikidata'} onclick={() => { comparing = false; panel = panel === 'wikidata' ? '' : 'wikidata'; }}>Wikidata</button>
  {#if help}
    <button disabled={!!busy || chat.busy} onclick={() => question('cleanup')}>{busy === 'cleanup' ? 'Busy' : 'Clean up markup'}</button>
    {#if !wiki}<button disabled={!!busy || chat.busy} onclick={() => question('links')}>{busy === 'links' ? 'Checking links' : 'Repair dead links'}</button>{/if}
    {#if ai}<button aria-expanded={chat.open} onclick={() => (chat.open = !chat.open)}>Ask AI</button>{/if}
  {/if}
</div>
{#if searching}
  <form class="help" onkeydown={escape} onsubmit={(e) => { e.preventDefault(); next(); }}>
    <input aria-label="Search in text" placeholder="Find" bind:value={find} bind:this={input} onkeydown={(e) => { if (e.key === 'Enter' && e.shiftKey) { e.preventDefault(); next(true); } }} />
    <input aria-label="Replace in text with" placeholder="Replace with" bind:value={door} />
    <button disabled={!hits.length}>Next</button>
    <button type="button" disabled={!hits.length} onclick={replace}>Replace</button>
    <button type="button" disabled={!hits.length} onclick={all}>Replace all</button>
    <span class="muted">{find ? `Found: ${hits.length}` : ''}</span>
  </form>
{/if}
{#if panel === 'template'}
  <TemplateHelp {spot} {title} {text} ready={(from, until, updated) => { addIn(updated, from, until); panel = ''; }} close={() => (panel = '')} />
{:else if panel === 'wikidata'}
  <WikidataPanel {comparing} {title} {text} set={(from, until, updated) => addIn(updated, from, until)} choose={(w) => addIn(w)} close={() => (panel = '')} />
{/if}
{#if help && ai && chat.open}<AiChat {chat} disabled={!!busy || chat.busy} {ask} {decide} />{/if}

<style>
  .help { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 10px; font-size: 14px; }
  .help input { width: 200px; }
</style>
