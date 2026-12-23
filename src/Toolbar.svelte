<script>
  import { tick } from 'svelte';
  import { call, say } from './shared.svelte.js';
  import { asis } from './i18n.js';
  import { tabWiki } from './tabs.svelte.js';
  import TemplateHelp from './TemplateHelp.svelte';
  import WikidataPanel from './WikidataPanel.svelte';
  let { field, text = $bindable(), summary = $bindable(), title, help, ai = true } = $props();
  // The tab cannot change wikis while this screen is open.
  const wiki = tabWiki();
  let panel = $state('');
  let comparing = false;
  let spot = $state(null);
  /** Inserts at the cursor, or replaces a piece of text. */
  export function addIn(updated, from = field.selectionStart, until = field.selectionEnd) { write(from, until, updated); }
  async function template() {
    if (panel === 'template') { panel = ''; return; }
    // If the cursor is in a template, you edit that one.
    spot = (await call('template_spot', { text, cursor: field.selectionStart })) ?? { begin: field.selectionStart, end: field.selectionStart, name: '', values: [] };
    panel = 'template';
  }
  let searching = $state(false);
  let find = $state('');
  let door = $state('');
  let instruction = $state(null);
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
  function show(i) {
    field.focus(); field.setSelectionRange(i, i + find.length);
    field.scrollTop = Math.max(0, (field.scrollHeight * i) / Math.max(1, text.length) - field.clientHeight / 2);
  }
  function next(back = false) {
    if (!hits.length) return;
    show(back ? hits.findLast((i) => i < field.selectionStart) ?? hits.at(-1) : hits.find((i) => i >= field.selectionEnd) ?? hits[0]);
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
  async function question(what) {
    const before = text;
    busy = what;
    const r = await call('single_help', { wiki, title, text, what, instruction: instruction ?? '' });
    busy = '';
    if (!r) return;
    if (!r.changed) { say(r.reason || 'No change needed.'); return; }
    // Whoever typed on in the meantime keeps their text.
    if (text !== before || !field?.isConnected) { say('Your text changed in the meantime, so this proposal was not applied. Try again.', true); return; }
    write(0, text.length, r.text);
    if (r.summary && !summary.includes(r.summary)) summary = [summary, r.summary].filter(Boolean).join('; ').slice(0, 480);
    say(['Applied to your text; view the difference. Ctrl+Z undoes it.', ...r.notes].join(' '));
    if (what === 'ai') instruction = null;
  }
  /** A point from the assessment: show the place, or open the tool that fits. */
  export async function point(x, what) {
    if (what === 'show') {
      const i = text.indexOf(x.quote);
      if (i < 0) { say('This passage is no longer like this in your text.', true); return; }
      field.focus(); field.setSelectionRange(i, i + x.quote.length);
      field.scrollTop = Math.max(0, (field.scrollHeight * i) / Math.max(1, text.length) - field.clientHeight / 2);
    } else if (what === 'ai') {
      if (busy) return;
      if (x.quote && !text.includes(x.quote)) { say('This passage is no longer like this in your text.', true); return; }
      instruction = x.quote ? asis(`${x.instruction} Only change this part: "${x.quote}"`) : x.instruction;
      await question('ai');
    } else if (what === 'links') await question('links');
    else if (what === 'template') { if (panel !== 'template') await template(); }
    else { comparing = what === 'compare'; panel = comparing ? 'wikidata' : what; }
  }
  async function onkey(e) {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'f') { e.preventDefault(); searching = true; await tick(); input.focus(); input.select(); }
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="help">
  <button aria-expanded={searching} onclick={() => (searching = !searching)}>Find and replace</button>
  <button aria-expanded={panel === 'template'} onclick={template}>Template</button>
  <button aria-expanded={panel === 'wikidata'} onclick={() => { comparing = false; panel = panel === 'wikidata' ? '' : 'wikidata'; }}>Wikidata</button>
  {#if help}
    <button disabled={!!busy} onclick={() => question('cleanup')}>{busy === 'cleanup' ? 'Busy' : 'Clean up markup'}</button>
    {#if !wiki}<button disabled={!!busy} onclick={() => question('links')}>{busy === 'links' ? 'Checking links' : 'Repair dead links'}</button>{/if}
    {#if ai}<button disabled={!!busy} aria-expanded={instruction !== null} onclick={() => (instruction = instruction === null ? '' : null)}>Ask AI</button>{/if}
  {/if}
</div>
{#if searching}
  <form class="help" onsubmit={(e) => { e.preventDefault(); next(); }}>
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
{#if instruction !== null}
  <form class="help" onsubmit={(e) => { e.preventDefault(); question('ai'); }}>
    <input class="lang" aria-label="Instruction for the AI" placeholder="For example: make the introduction shorter and more neutral" bind:value={instruction} />
    <button disabled={!!busy || !instruction.trim()}>{busy === 'ai' ? 'AI is thinking' : 'Apply proposal'}</button>
  </form>
{/if}

<style>
  .help { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 10px; font-size: 14px; }
  .help input { width: 200px; }
  .help .lang { flex: 1; min-width: 260px; }
</style>
