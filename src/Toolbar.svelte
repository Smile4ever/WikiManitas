<script>
  import { invoke } from '@tauri-apps/api/core';
  import { tick, untrack } from 'svelte';
  import { call, say, shared } from './shared.svelte.js';
  import { asis, tm } from './i18n.js';
  import { linksTo, taskWith } from './newtask.js';
  import { open, tabWiki } from './tabs.svelte.js';
  import AiChat from './AiChat.svelte';
  import { chatOf, follow } from './chats.svelte.js';
  import { afterStep, atText, memoOf } from './summary.js';
  import TemplateHelp from './TemplateHelp.svelte';
  import Check from './Check.svelte';
  import Extensions from './Extensions.svelte';
  import { offered, refresh } from './extensions.svelte.js';
  import Signs from './Signs.svelte';
  import Images from './Images.svelte';
  import Footnote from './Footnote.svelte';
  import WikidataPanel from './WikidataPanel.svelte';
  import Note from './Note.svelte';
  let { field, text = $bindable(), summary = $bindable(), title, original, old = '', help, ai = true, marks = $bindable() } = $props();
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
    for (const f of [`${flags}u`, flags]) try { return new RegExp(source, f); } catch { /* next */ }
    return undefined;
  });
  /** Every place found: [from, long]. */
  const hits = $derived(pattern ? [...text.matchAll(pattern)].filter((m) => m[0]).map((m) => [m.index, m[0].length]) : []);
  /** Through the browser itself, so that Ctrl+Z undoes the change. */
  function write(from, until, updated) {
    field.focus(); field.setSelectionRange(from, until);
    if (!document.execCommand(updated ? 'insertText' : 'delete', false, updated)) text = text.slice(0, from) + updated + text.slice(until);
  }
  function next(back = false) {
    if (!hits.length) return;
    select(...(back ? hits.findLast(([i]) => i < field.selectionStart) ?? hits.at(-1) : hits.find(([i]) => i >= field.selectionEnd) ?? hits[0]));
  }
  /** What takes the place of something found. It is searched again at its own place, so that ^, $ and groups still fit. */
  function instead([i, n]) {
    if (!regex) return door;
    const one = new RegExp(pattern.source, pattern.flags.replace('g', 'y'));
    one.lastIndex = i;
    const m = one.exec(text);
    return door.replace(/\$(?:(\$)|(\d)|<([^>]+)>|\{([^}]+)\})/g, (all, dollar, nr, name, name2) => dollar ?? (nr !== undefined ? (nr === '0' ? text.slice(i, i + n) : m?.[nr] ?? '') : m?.groups?.[name ?? name2] ?? ''));
  }
  function replace() {
    const h = hits.find(([i, n]) => i === field.selectionStart && i + n === field.selectionEnd);
    if (h) write(h[0], h[0] + h[1], instead(h));
    tick().then(() => next());
  }
  function all() {
    const n = hits.length;
    let [out, from] = ['', 0];
    for (const h of hits) { out += text.slice(from, h[0]) + instead(h); from = h[0] + h[1]; }
    write(0, text.length, out + text.slice(from));
    say(`Replaced ${n} times.`);
  }
  let making = $state(false);
  /** Makes a task for bot edits with this rule, and a search for the pages. */
  async function elsewhere() {
    making = true;
    const name = asis(`${find.trim()} → ${door.trim()}`).slice(0, 80);
    const search = regex ? asis(`insource:/${find.replaceAll('/', '\\/')}/`) : asis(`insource:"${find.replaceAll('"', ' ').trim()}"`);
    // In this bar ^ and $ stand for the start and end of a line.
    await taskWith(wiki, name, { find: regex && /[$^]/.test(find) ? asis(`(?m)${find}`) : find, door, regex, casesensitive: exact }, search);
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
  const TOO_LATE = 'Your text changed in the meantime, so this proposal was not applied. Try again.';
  async function question(what) {
    const before = text;
    busy = what; notes = [];
    const r = await call('single_help', { wiki, title, text, original, what, instruction: '', conversation: [] });
    busy = '';
    if (!r) return;
    if (!r.changed) say(r.notes.length ? 'No change needed.' : r.reason || 'No change needed.');
    else if (!apply(r, before, what)) { say(TOO_LATE, true); return; }
    notes = [...new Set(r.notes)];
  }
  /** Asks a command of an extension. Its proposal comes in the text at once, like that of the other tools. */
  async function extension(c) {
    const before = text, [start, end] = [field.selectionStart, field.selectionEnd];
    const r = await call('extension_run', { id: c.id, command: c.item.id, page: { wiki, title, text, selection: { start, end, text: text.slice(start, end) } } });
    // One that keeps failing has been switched off.
    if (!r) { refresh().catch(() => {}); return ''; }
    const updated = r.text ?? (r.replace === null ? before : before.slice(0, start) + r.replace + before.slice(end));
    if (updated === before) say(r.message ? '' : 'No change needed.');
    else if (!apply({ text: updated, summary: r.summary, substantive: true }, before, 'extension')) { say(TOO_LATE, true); return ''; }
    return r.message;
  }
  const GONE = 'This passage is no longer like this in your text.';
  /** Selects a piece of the text and scrolls to it. */
  function select(i, n) {
    field.focus(); field.setSelectionRange(i, i + n);
    field.scrollTop = Math.max(0, heightOf(i) - field.clientHeight / 3);
    field.scrollIntoView({ block: 'nearest' });
  }
  /** How far down a place in the text is, measured with a hidden copy of the field, because long lines wrap. */
  function heightOf(i) {
    const copy = field.cloneNode();
    Object.assign(copy.style, { position: 'absolute', visibility: 'hidden', width: `${field.offsetWidth}px`, height: '0', minHeight: '0', overflowY: field.scrollHeight > field.clientHeight ? 'scroll' : 'hidden' });
    copy.value = text.slice(0, i);
    field.after(copy);
    const h = copy.scrollHeight;
    copy.remove();
    return h;
  }
  // The headings of the text, to jump to.
  const headings = $derived([...text.matchAll(/^(={2,6})[ \t]*(.+?)[ \t]*\1[ \t]*$/gm)].map((m) => ({ at: m.index, long: m[0].length, name: '\u2003'.repeat(m[1].length - 2) + m[2] })));
  function jump(e) {
    const h = headings[e.currentTarget.value];
    e.currentTarget.value = '';
    if (h) select(h.at, h.long);
  }
  export const show = (i, n) => select(i, n);
  /** What you are typing right now is not a mistake yet. */
  function finished(e) {
    const c = document.activeElement === field ? field.selectionEnd : -1;
    return c < e.at || about.slice(e.at, c).includes('\n');
  }
  // What the text field marks: every place found, and the mistakes.
  $effect(() => { marks = hits.length ? { about: text, found: hits.slice(0, 2000) } : checked?.errors.length ? { about, mistake: checked.errors.filter(finished).map((e) => [e.at, Math.min(e.long, 200)]) } : undefined; });
  // The markup is checked while you type; the button says how many mistakes there are.
  let checked = $state.raw(null);
  let about = $state('');
  $effect(() => {
    const t = text;
    let late = false;
    const h = setTimeout(() => invoke('check_text', { text: t, old, wiki }).then((r) => { if (!late) [checked, about] = [r, t]; }, () => {}), untrack(() => (!checked ? 0 : panel === 'check' ? 300 : 900)));
    return () => { late = true; clearTimeout(h); };
  });
  const place = (e) => { const i = text.indexOf(e.old); return i >= 0 && text.indexOf(e.old, i + 1) < 0 ? i : -1; };
  /** Puts one edit of the AI in the text. Returns false if its place is gone or no longer unambiguous. */
  function applyEdit(turn, e) {
    const [before, i] = [text, place(e)];
    if (i < 0) return false;
    const after = before.slice(0, i) + e.updated + before.slice(i + e.old.length);
    // The phrase for the whole answer only fits if all of it is in the text, and nothing else changed.
    const whole = after === turn.result;
    if (memo) summary = afterStep(memo, summary, before, whole ? 'ai' : 'edit', { text: after, substantive: true, summary: whole ? turn.summary : e.reason });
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
    turn.notes = [...new Set(r.notes.filter((x) => !own.includes(x)))];
    turn.message = r.answer || r.edits.length || turn.notes.length ? '' : tm(r.reason);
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
    } else if (what === 'sources') {
      if (busy || chat.busy) return;
      if (shared.inst?.searches === 0) { say('The AI may not search the web. In Settings, set the number of searches higher than zero.', true); return; }
      if (x.quote && !text.includes(x.quote)) { say(GONE, true); return; }
      await ask(x.quote ? asis(`Find reliable sources on the web for the paragraph that begins with "${x.quote}", and add them there as footnotes.`) : asis('Find reliable sources on the web for the most important claims without a footnote, for at most five sentences, and add them there as footnotes.'));
    } else if (what === 'links') await question('links');
    else if (what === 'template') { if (panel !== 'template') await template(); }
    else if (what === 'incoming') await linksTo(wiki, title);
    else { comparing = what === 'compare'; panel = comparing ? 'wikidata' : what; }
  }
  /** Opens the search bar; a word selected in the text is filled in. */
  async function search() {
    const chosen = document.activeElement === field ? text.slice(field.selectionStart, field.selectionEnd) : '';
    if (chosen.trim() && !chosen.includes('\n')) find = chosen;
    searching = true;
    await tick(); input.focus(); input.select();
  }
  // Around what is selected; the same keys again take it away.
  const MARKS = { b: ["'''", "'''"], i: ["''", "''"], k: ['[[', ']]'] };
  function mark([a, b]) {
    const [from, until] = [field.selectionStart, field.selectionEnd], chosen = text.slice(from, until);
    if (text.slice(from - a.length, from) === a && text.slice(until, until + b.length) === b) { write(from - a.length, until + b.length, chosen); field.setSelectionRange(from - a.length, until - a.length); }
    else { write(from, until, a + chosen + b); field.setSelectionRange(from + a.length, until + a.length); }
  }
  /** Puts a sign in front of every selected line. */
  function lines(sign) {
    const from = text.lastIndexOf('\n', field.selectionStart - 1) + 1, until = field.selectionEnd;
    write(from, until, text.slice(from, until).split('\n').map((l) => (l.trim() ? `${sign} ${l}` : l)).join('\n'));
  }
  function onkey(e) {
    const m = (e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && document.activeElement === field && MARKS[e.key.toLowerCase()];
    if (m) { e.preventDefault(); mark(m); return; }
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && !e.altKey && !e.repeat && e.key.toLowerCase() === 'k' && field?.isConnected) { e.preventDefault(); panel = panel === 'footnote' ? '' : 'footnote'; return; }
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

<div class="help tools">
  <span class="marks">
    <button aria-label="Bold" title={asis('Ctrl+B')} onclick={() => mark(MARKS.b)}><b translate="no">B</b></button><button aria-label="Italic" title={asis('Ctrl+I')} onclick={() => mark(MARKS.i)}><i translate="no">I</i></button><button aria-label="Link to a page" title={asis('Ctrl+K')} onclick={() => mark(MARKS.k)}><span translate="no">[[ ]]</span></button><button aria-label="Special characters" title="Special characters" aria-expanded={panel === 'signs'} onclick={() => (panel = panel === 'signs' ? '' : 'signs')}><span translate="no">Ω</span></button>
  </span>
  <button aria-expanded={searching} onclick={() => (searching ? (searching = false) : search())}>Find and replace</button>
  {#if headings.length > 2}<select class="jump" aria-label="Go to section" onchange={jump}><option value="">Go to section</option>{#each headings as h, n}<option value={n}>{h.name}</option>{/each}</select>{/if}
  <button aria-expanded={panel === 'template'} onclick={template}>Template</button>
  <button aria-expanded={panel === 'footnote'} title={asis('Ctrl+Shift+K')} onclick={() => (panel = panel === 'footnote' ? '' : 'footnote')}>Footnote</button>
  <button aria-expanded={panel === 'image'} onclick={() => (panel = panel === 'image' ? '' : 'image')}>Image</button>
  <button aria-expanded={panel === 'wikidata'} onclick={() => { comparing = false; panel = panel === 'wikidata' ? '' : 'wikidata'; }}>Wikidata</button>
  <button aria-expanded={panel === 'check'} onclick={() => (panel = panel === 'check' ? '' : 'check')}>{checked?.errors.length ? `Check text (${checked.errors.length})` : 'Check text'}</button>
  {#if offered('commands').length}<button aria-expanded={panel === 'extensions'} onclick={() => (panel = panel === 'extensions' ? '' : 'extensions')}>Extensions</button>{/if}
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
    <button type="button" disabled={making || !find.trim() || !pattern} title="Makes a task for bot edits with this rule" onclick={elsewhere}>On other pages too</button>
    <label class="checkrow"><input type="checkbox" bind:checked={exact} /> Case sensitive</label>
    <label class="checkrow"><input type="checkbox" bind:checked={regex} /> Regex</label>
    {#if find && pattern === undefined}<span class="error" role="status">This regular expression is not valid.</span>{:else}<span class="muted">{find ? `Found: ${hits.length}` : ''}</span>{/if}
  </form>
{/if}
{#if panel === 'template'}
  <TemplateHelp {spot} {title} {text} ready={(from, until, updated) => { addIn(updated, from, until); panel = ''; }} close={() => (panel = '')} />
{:else if panel === 'footnote'}
  <Footnote {field} {text} {write} close={() => (panel = '')} />
{:else if panel === 'signs'}
  <Signs put={(t) => addIn(t)} around={mark} {lines} chosen={() => text.slice(field.selectionStart, field.selectionEnd)} close={() => (panel = '')} />
{:else if panel === 'image'}
  <Images {title} {text} insert={(w) => addIn(w)} close={() => (panel = '')} />
{:else if panel === 'check'}
  <Check {title} article={!title.includes(':')} {text} {checked} {about} show={select} {write} close={() => (panel = '')} />
{:else if panel === 'extensions'}
  <Extensions run={extension} close={() => (panel = '')} />
{:else if panel === 'wikidata'}
  <WikidataPanel {comparing} {title} {text} set={(from, until, updated) => addIn(updated, from, until)} choose={(w) => addIn(w)} close={() => (panel = '')} />
{/if}
{#if notes.length}<div class="block caution notes"><ul>{#each notes as n}<li><Note text={n} /></li>{/each}</ul><button onclick={() => (notes = [])}>Close</button></div>{/if}
{#if help && ai && chat.open}<AiChat {chat} disabled={!!busy || chat.busy} {ask} {decide} />{/if}

<style>
  .help { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 10px; font-size: 14px; }
  .help input:not([type=checkbox]) { width: 200px; }
  /* One row that you can swipe, so that the text keeps its room. */
  @container screen (max-width: 600px) { .tools { flex: none; flex-wrap: nowrap; overflow-x: auto; padding-block: 3px; } .tools > * { flex: none; } }
  .marks { display: flex; }
  .marks button { border-radius: 0; padding-inline: 11px; margin-inline-start: -1px; }
  .marks button:first-child { border-start-start-radius: 6px; border-end-start-radius: 6px; }
  .marks button:last-child { border-start-end-radius: 6px; border-end-end-radius: 6px; }
  .jump { width: auto; max-width: 180px; }
  .notes { display: flex; gap: 12px; align-items: start; margin-top: 10px; font-size: 14px; flex: none; max-height: 30vh; overflow-y: auto; }
  .notes ul { flex: 1; min-width: 0; margin: 0; padding-inline-start: 18px; }
  .notes > button { padding: 2px 10px; font-size: 13px; }
</style>
