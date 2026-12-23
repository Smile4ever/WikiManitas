<script>
  import { nl, tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, tick, untrack } from 'svelte';
  import { shared, say, call, isSaveKey } from './shared.svelte.js';
  import { pagediff } from './pagediff.js';
  import { previewPage } from './preview.js';
  import Dplinks from './Dplinks.svelte';
  import Diff from './Diff.svelte';
  import Toolbar from './Toolbar.svelte';
  import Confirm from './Confirm.svelte';
  let { p, approve, modify, reverting, single = false, againOpen } = $props();
  const oldDraft = untrack(() => { try { return p.drafttext ? JSON.parse(p.drafttext) : null; } catch { return null; } });
  let reason = $state('');
  let earlier = $state([]);
  if (untrack(() => single)) invoke('summaries', { wiki: p.wiki }).then((r) => (earlier = r), () => {});

  const beginChoice = untrack(() => p.dp.map((l) => l.chosen ?? ''));
  let minor = $state(untrack(() => oldDraft?.minor ?? p.minor));
  let choice = $state(untrack(() => (oldDraft?.choice?.length === p.dp.length ? oldDraft.choice : [...beginChoice])));
  /** Puts the chosen targets in the computed text; each link is identified by its sequence number. */
  function alongChoices(ks) {
    const w = [];
    p.dp.forEach((l, i) => {
      if (!ks[i]) return;
      let pos = -1;
      for (let n = 0; n <= l.nr; n++) { pos = p.updated.indexOf(l.raw, pos + 1); if (pos < 0) return; }
      const label = l.label;
      w.push([pos, l.raw.length, ks[i] === '-' ? label : ks[i] === label ? `[[${label}]]` : `[[${ks[i]}|${label}]]`]);
    });
    return w.sort((a, b) => b[0] - a[0]).reduce((t, [b, n, s]) => t.slice(0, b) + s + t.slice(b + n), p.updated);
  }
  function summaryAlong(ks) {
    const d = [...new Set(p.dp.map((l, i) => (!ks[i] ? null : ks[i] === '-' ? nl(p.wiki ? `unlinked ${l.target}` : `link ${l.target} weg`) : `[[${l.target}]] → [[${ks[i]}]]`)).filter(Boolean))];
    const marker = p.wiki ? nl('(AI-assisted, reviewed by a human)') : nl('(AI-voorstel, nagekeken door mens)');
    const ai = p.summary.includes(marker) || p.dp.some((l, i) => l.chosen && l.chosen === ks[i]);
    const s = [p.summary.replace(marker, '').trim(), d.length ? nl(p.wiki ? `disambiguated: ${d.join(', ')}` : `doorverwijslinks: ${d.join(', ')}`) : ''].filter(Boolean).join('; ').slice(0, 450);
    return ai && s ? `${s} ${marker}` : s;
  }
  let computed = $state(untrack(() => alongChoices(choice)));
  let ownSummary = untrack(() => summaryAlong(choice));
  let text = $state(untrack(() => oldDraft?.text ?? computed));
  let summary = $state(untrack(() => oldDraft?.summary ?? ownSummary));
  const manual = $derived(text !== computed);
  $effect(() => {
    const ks = $state.snapshot(choice);
    untrack(() => {
      const t = alongChoices(ks);
      if (t === computed || text !== computed) return;
      computed = t; text = t;
      // A summary you typed yourself stays.
      const s = summaryAlong(ks);
      if (summary === ownSummary) summary = s;
      ownSummary = s;
    });
  });
  // Once a single page is published, you see the article itself.
  let view = $state(untrack(() => (!single ? 'diff' : p.status === 'ready' ? 'editing' : p.status === 'published' && p.updated ? 'example' : 'diff')));
  let rows = $state.raw([]);
  let extra = $state([]);
  let html = $state('');
  let field = $state();
  const open = $derived(p.status === 'ready' || p.status === 'trial');
  const trial = $derived(shared.inst?.testmode);
  const can = $derived(open && text.trim() && text !== p.old && summary.trim() && !(trial && p.status === 'trial' && text === p.updated && summary === p.summary && minor === p.minor));
  const hasText = $derived(!!(p.old || p.updated || (single && text)));

  $effect(() => {
    const t = text;
    let old = false;
    const h = setTimeout(() => {
      rows = hasText ? pagediff(p.old, t) : [];
      if (t !== p.updated) invoke('page_notes', { id: p.id, text: t }).then((r) => { if (!old) extra = r; });
      else extra = [];
    }, untrack(() => rows.length) ? 250 : 0);
    return () => { old = true; clearTimeout(h); };
  });
  async function choose(w) {
    view = view === w ? 'diff' : w;
    if (view === 'editing') { await tick(); field?.focus(); }
    if (view === 'example') await loadExample();
  }
  /** `own`: the app opens the preview by itself, for instance after publishing; a failure must not hide the message of that. */
  async function loadExample(own = false) {
    html = '';
    const r = await (own ? invoke('example', { id: p.id, text }).catch(() => undefined) : call('example', { id: p.id, text }));
    if (r === undefined) { view = 'diff'; return; }
    html = previewPage(r);
  }
  if (untrack(() => view) === 'example') loadExample(true);
  // Unfinished work is kept, also when you switch pages or close the app.
  let last = untrack(() => p.drafttext);
  let dropped = false;
  function draft() {
    const different = text !== computed || summary !== ownSummary || minor !== p.minor || choice.some((k, i) => k !== beginChoice[i]);
    return different ? JSON.stringify({ text: text === computed ? undefined : text, summary: summary === ownSummary ? undefined : summary, minor, choice }) : '';
  }
  function save(c) {
    if (!open || dropped || c === last) return;
    last = c;
    return invoke('page_draft', { id: p.id, draft: c }).then(() => true, (e) => { say(e, true); return false; });
  }
  $effect(() => { const c = draft(); const h = setTimeout(() => save(c), 400); return () => clearTimeout(h); });
  onDestroy(() => save(draft()));
  const ok = () => { if (can && !dropped) { dropped = true; approve(p, text, summary, minor, computed); } };
  async function saveKey(e) {
    if (!isSaveKey(e) || !open || dropped) return;
    e.preventDefault();
    if (draft() && (await save(draft())) !== false) say('Your changes are saved in the app. Nothing has been published.');
  }
  // Ctrl+Enter is handled by the screen around this one.
  function summaryKey(e) {
    if (e.key !== 'Enter' || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey || e.repeat || e.isComposing) return;
    e.preventDefault();
    ok();
  }
  const reject = () => { dropped = true; modify(p, 'rejected', reason); };
  const again = () => { dropped = true; modify(p, 'waiting'); };
  function begin() { choice = [...beginChoice]; minor = p.minor; computed = alongChoices(beginChoice); text = computed; ownSummary = summaryAlong(beginChoice); summary = ownSummary; }
  const link = (what) => call('open_page', { id: p.id, what });
  let bar = $state();
  /** Carries out a point in the editor. */
  export async function point(x, what) {
    if (view !== 'editing') { view = 'editing'; await tick(); }
    await bar?.point(x, what);
  }
  export function onkey(k) {
    if (k === 'g') ok();
    else if (k === 'a' && open && !single) reject();
    else if (k === 'b' && open) choose('editing');
    else if (k === 'd' && single && open && text !== p.old) view = 'diff';
    else if (k === 'v' && hasText) choose('example');
  }
</script>

<svelte:window onkeydown={saveKey} />

{#snippet finish()}
  <label class="checkrow"><input type="checkbox" bind:checked={minor} /> Minor edit</label>
  <label class="sam">Edit summary<input bind:value={summary} maxlength="500" list={earlier.length ? 'earlier' : undefined} onkeydown={summaryKey} /></label>
  {#if earlier.length}<datalist id="earlier">{#each earlier as e}<option value={e}></option>{/each}</datalist>{/if}
{/snippet}

<section aria-label={p.title}>
  <div class="content" class:full={single && view !== 'diff'}>
    <h2>{p.title}</h2>
    <p class="muted">
      {p.actions.join('; ')}{p.actions.length ? '.' : ''}
      <button class="link" onclick={() => link('page')}>Page</button>
      <button class="link" onclick={() => link('history')}>History</button>
      {#if p.new_revision}<button class="link" onclick={() => link('edit')}>View change</button>{/if}
    </p>
    {#if p.problem_note}<p class="block problem"><strong>Problem:</strong> {p.problem_note}</p>{/if}
    {#if oldDraft && open}<p class="block">Your earlier edits have been restored. <button class="link" onclick={begin}>Discard</button></p>{/if}
    {#if p.reject_reason}<p class="block">Rejected: {p.reject_reason}</p>{/if}
    {#if p.reason}<p class="block">{tm(p.reason)}</p>{/if}
    {#if p.notes.length || extra.length}<ul class="block caution">{#each [...new Set([...p.notes, ...extra])] as m}<li>{tm(m)}</li>{/each}</ul>{/if}

    {#if p.dp.length && open}
      <Dplinks links={p.dp} bind:choice fixed={manual} />
      {#if manual}<p class="muted">You edited the text yourself. <button class="link" onclick={() => (text = computed)}>Back to the calculated text</button></p>{/if}
    {/if}

    {#if view === 'editing'}
      <Toolbar bind:this={bar} {field} bind:text bind:summary title={p.title} original={single ? p.old : undefined} help={single} />
      <textarea class="mono" rows={single ? 24 : 18} bind:this={field} bind:value={text} aria-label="New text of the page" lang={p.wiki ? undefined : 'nl'} dir={p.wiki ? 'auto' : undefined} spellcheck="true"></textarea>
    {:else if view === 'example'}
      {#if html}<iframe title="Preview of {p.title}" sandbox="" srcdoc={html}></iframe>{:else}<p class="muted">Loading preview</p>{/if}
    {/if}
    {#if view !== 'example' && hasText && !(single && view === 'editing')}
      <Diff {rows} />
    {/if}
    {#if open}
      {#if !single}{@render finish()}{/if}
      {#if !single}<label class="sam">Reason for rejecting (optional)<input bind:value={reason} maxlength="300" onkeydown={(e) => { if (e.key === 'Enter' && reason.trim()) reject(); }} /></label>{/if}
    {/if}
  </div>
  {#if single && open}<div class="single">{@render finish()}</div>{/if}
  <footer>
    {#if open}
      <button class="main" disabled={!can} onclick={ok}>{single ? (trial ? 'Save (test)' : 'Publish') : trial ? 'Approve (test)' : 'Approve and publish'}</button>
      <button aria-pressed={view === 'editing'} onclick={() => { if (!single || view !== 'editing') choose('editing'); }}>Edit</button>
      {#if single}<button aria-pressed={view === 'diff'} disabled={text === p.old} onclick={() => (view = 'diff')}>Difference</button>{/if}
      {#if !single}<button onclick={reject}>Reject</button>{:else if text !== p.old || p.updated !== p.old}<Confirm label="Start over" yes={'Yes, discard my changes'} action={() => { dropped = true; againOpen(); }} />{/if}
    {/if}
    {#if hasText}<button aria-pressed={view === 'example'} onclick={() => choose('example')}>Preview</button>{/if}
    {#if single && !open}<button onclick={againOpen}>Edit latest version</button>{/if}
    {#if !single && !['waiting', 'published', 'saving', 'reverted'].includes(p.status)}<button onclick={again}>{p.is_list ? 'Discard proposal' : 'Recalculate'}</button>{/if}
    {#if p.status === 'published' && p.new_revision}
      <Confirm label="Revert" yes={'Yes, revert on Wikipedia'} action={() => reverting(p)} />
    {/if}
    {#if open}<span class="muted">F1 shows shortcuts</span>{/if}
  </footer>
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .content { flex: 1; overflow-y: auto; padding: 14px 20px 22px; }
  .full { display: flex; flex-direction: column; }
  .full textarea { flex: 1; min-height: 220px; resize: none; }
  .full iframe { flex: 1; height: auto; min-height: 300px; }
  .single { display: flex; flex-wrap: wrap; gap: 6px 18px; align-items: end; padding: 8px 20px 10px; border-top: 1px solid var(--edge); }
  .single .sam { flex: 1 1 340px; margin: 0; }
  .content .checkrow { margin-top: 16px; font-size: 14px; }
  .single .checkrow { padding-bottom: 7px; font-size: 14px; }
  h2 { font-size: 21px; line-height: 1.25; }
  .problem { background: var(--choose); }
  .block { margin: 10px 0 0; font-size: 14px; }
  ul.block { padding-inline-start: 30px; }
  textarea { margin-top: 12px; padding: 10px 13px; resize: vertical; }
  iframe { width: 100%; height: 60vh; border: 1px solid var(--edge); border-radius: 7px; background: #fff; margin-top: 12px; }
  .sam { display: block; margin: 16px 0 8px; font-weight: 600; font-size: 14px; }
  .sam input { font-weight: 400; margin-top: 4px; }
  footer { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 10px 20px; border-top: 1px solid var(--edge); background: var(--surface); }
  footer span { font-size: 13px; margin-inline-start: 6px; }
  button[aria-pressed='true'] { border-color: var(--accent); font-weight: 600; }
</style>
