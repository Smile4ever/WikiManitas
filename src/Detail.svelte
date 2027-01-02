<script>
  import { LOCALE, nl, tm } from './i18n.js';
  import OpenUrl from './OpenUrl.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, tick, untrack } from 'svelte';
  import { diff } from './diff.js';
  import AiNote from './AiNote.svelte';
  import Confirm from './Confirm.svelte';
  import { sentencePoint, withPoints } from './pointed.js';
  import { open as openTab, tabs } from './tabs.svelte.js';
  import { isSaveKey } from './shared.svelte.js';
  let { item, wiki = '', language = 'nl', trial, ready, say, reload } = $props();

  const oldDraft = untrack(() => {
    try {
      return item.draft ? JSON.parse(item.draft) : null;
    } catch {
      return null;
    }
  });
  let restored = $state(!!oldDraft);
  let text = $state(untrack(() => oldDraft?.text ?? item.updated));
  let summary = $state(untrack(() => oldDraft?.summary ?? item.summary));
  let reason = $state('');
  let editing = $state(false);
  let busy = $state(false);
  let checks = $state([]);
  let field = $state();
  const open = $derived(['proposal', 'doubt', 'trial', 'conflict'].includes(item.status));
  const d = $derived(diff(item.sentence, text));
  const can = $derived(
    open &&
      !busy &&
      text.trim() &&
      text.trim() !== item.sentence &&
      !(trial && item.status === 'trial' && text.trim() === item.updated && summary.trim() === item.summary),
  );
  const date = $derived(
    item.added ? new Date(item.added).toLocaleDateString(LOCALE, { month: 'long', year: 'numeric' }) : null,
  );

  $effect(() => {
    const t = text;
    if (!open || !t.trim()) {
      checks = [];
      return;
    }
    let old = false;
    const h = setTimeout(
      () =>
        invoke('verify', { id: item.id, text: t }).then((r) => {
          if (!old) checks = r;
        }),
      150,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });

  // Unfinished work is kept, also when you switch sentences or close the app.
  let last = untrack(() => item.draft);
  let dropped = false;
  const draft = () => (text !== item.updated || summary !== item.summary ? JSON.stringify({ text, summary }) : '');
  function save(c) {
    if (!open || dropped || c === last) return;
    last = c;
    item.draft = c;
    return invoke('sentence_draft', { id: item.id, draft: c }).then(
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
  async function saveKey(e) {
    if (!isSaveKey(e) || !open || dropped) return;
    e.preventDefault();
    if (draft() && (await save(draft())) !== false)
      say('Your changes are saved in the app. Nothing has been published.');
  }

  async function call(f) {
    if (busy) return;
    busy = true;
    try {
      await f();
    } catch (e) {
      say(e, true);
    }
    busy = false;
  }
  const approve = () =>
    can &&
    call(async () => {
      const r = await invoke('approve', { id: item.id, text, summary });
      dropped = true;
      if (r.status === 'conflict') {
        await ready(`${r.title}: ${r.note} The proposal is under Conflict.`);
        return;
      }
      await ready(
        r.status === 'trial' ? `${r.title}: approved in test mode, not published.` : `${r.title}: published.`,
      );
    });
  const reject = () =>
    call(async () => {
      await invoke('reject_sentence', { id: item.id, reason });
      dropped = true;
      await ready(`${item.title}: rejected.`);
    });
  const back = () =>
    call(async () => {
      await invoke('requeue', { id: item.id });
      await ready(`${item.title}: put back.`);
    });
  const reverting = () =>
    call(async () => {
      const r = await invoke('sentence_revert', { id: item.id });
      await ready(r);
    });
  /** The whole article in the editor, with this proposal as a point next to it. */
  const edit = () =>
    open &&
    call(async () => {
      const id = await invoke('single_open', { wiki, title: item.title, fresh: false, create: false });
      const old = tabs.list.find((t) => t.kind === 'page' && t.s.id === id)?.s.points;
      openTab(
        'page',
        { id, points: withPoints([sentencePoint(item, text, summary)], $state.snapshot(old)), help: 'show' },
        item.title,
        wiki,
      );
    });
  async function editSentence() {
    if (!open) return;
    if (!text) text = item.sentence;
    // On another wiki the core filled in a summary in its language.
    if (!summary && language === 'nl') summary = nl('Verouderde informatie bijgewerkt');
    editing = !editing;
    if (editing) {
      await tick();
      field?.focus();
    }
  }
  const link = (what) => invoke('open_link', { id: item.id, what }).catch((e) => say(e, true));
  export function onkey(k) {
    if (k === 'g') approve();
    else if (k === 'a' && !['published', 'rejected', 'reverted'].includes(item.status)) reject();
    else if (k === 'b') edit();
  }
</script>

<svelte:window onkeydown={saveKey} />

<section aria-label={item.title}>
  <div class="content">
    <h2>{item.title}</h2>
    <p class="muted">
      {item.category}{date ? `, sentence added around ${date}` : ''}.
      <button class="link" onclick={() => link('article')}>Article</button>
      <button class="link" onclick={() => link('history')}>History</button>
      {#if item.revision}<button class="link" onclick={() => link('edit')}>View change</button>{/if}
    </p>
    {#if restored && open}<p class="block caution">
        Your earlier edits have been restored. <button
          class="link"
          onclick={() => {
            restored = false;
            text = item.updated;
            summary = item.summary;
          }}
        >
          Discard
        </button> <button class="link" onclick={() => (restored = false)}>Close</button>
      </p>{/if}
    {#if item.reject_reason}<p class="block caution">Rejected: {item.reject_reason}</p>{/if}
    {#if item.note}<p class="block caution">{tm(item.note)}</p>{/if}

    <h3>Now in the article</h3>
    <p class="block wiki" dir="auto">
      {#if text}{#each d.old as s}{#if s.w}<del>{s.t}</del>{:else}{s.t}{/if}{/each}{:else}{item.sentence}{/if}
    </p>

    {#if text || editing}
      <h3>Proposal</h3>
      {#if editing}
        <textarea
          bind:this={field}
          bind:value={text}
          rows="6"
          aria-label="New sentence in wikitext"
          spellcheck="true"
          lang={language}></textarea>
      {:else}
        <p class="block wiki" dir="auto">
          {#each d.updated as s}{#if s.w}<ins>{s.t}</ins>{:else}{s.t}{/if}{/each}
        </p>
      {/if}
      {#if checks.length}<ul class="block caution">
          {#each checks as c}<li>{tm(c)}</li>{/each}
        </ul>{/if}
    {/if}

    {#if open && item.origin && text}<AiNote />{/if}
    {#if item.reason}<h3>Explanation by the AI{item.origin ? ` (${item.origin})` : ''}</h3>
      <p>{item.reason}</p>{/if}

    {#if item.source_url}
      <h3>Source</h3>
      <p>
        <button class="link" onclick={() => link('source')}>{item.source_title || item.source_url}</button>
        <span class="muted url">{item.source_url}</span>
        <OpenUrl url={item.source_url} />
      </p>
      {#if item.source_quote}<blockquote>{item.source_quote}</blockquote>{/if}
      {#if item.source_error}<p class="block caution">
          Quote not confirmed: {tm(item.source_error)}. No footnote was added.
        </p>
      {:else if item.kind === 'refresh'}<p class="muted">The quote appears literally on this page.</p>{/if}
    {/if}

    {#if open && (text || editing)}
      <label class="sam">
        <h3>Edit summary</h3>
        <input placeholder="Optional" bind:value={summary} maxlength="400" />
      </label>
      <label class="sam">
        <h3>Reason for rejecting (optional)</h3>
        <input
          bind:value={reason}
          maxlength="300"
          onkeydown={(e) => {
            if (e.key === 'Enter' && reason.trim()) reject();
          }}
        />
      </label>
    {/if}
  </div>

  <footer>
    {#if open}
      <button class="main" disabled={!can} onclick={approve}>{trial ? 'Approve (test)' : 'Approve and publish'}</button>
      <button disabled={busy} title="Opens the whole article, with this proposal as a point to improve" onclick={edit}>
        Edit article
      </button>
      <button onclick={editSentence} aria-pressed={editing}>{editing ? 'Show preview' : 'Edit sentence'}</button>
    {/if}
    {#if item.status === 'published' && item.revision}
      <Confirm label="Revert" yes={'Yes, revert on Wikipedia'} disabled={busy} action={reverting} />
    {/if}
    {#if !['published', 'rejected', 'reverted'].includes(item.status)}<button disabled={busy} onclick={reject}>
        Reject
      </button>{/if}
    {#if ['rejected', 'trial', 'conflict', 'timeless'].includes(item.status)}<button disabled={busy} onclick={back}>
        Back to the queue
      </button>{/if}
    {#if open}<span class="muted keys">F1 shows shortcuts</span>{/if}
  </footer>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
  }
  .content {
    flex: 1;
    overflow-y: auto;
    padding: 18px 26px 26px;
  }
  .content > * {
    max-width: 820px;
  }
  h2 {
    font-size: 22px;
    line-height: 1.25;
  }
  h3 {
    font-size: 14px;
    margin: 20px 0 5px;
  }
  .block {
    background: var(--surface);
    border: 1px solid var(--edge);
    border-radius: 7px;
    padding: 10px 13px;
  }
  .wiki,
  textarea {
    font:
      14px/1.6 ui-monospace,
      Consolas,
      monospace;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
  textarea {
    padding: 10px 13px;
    resize: vertical;
  }
  del {
    background: var(--dropped);
  }
  ins {
    background: var(--at);
  }
  .caution {
    background: var(--warning);
    margin: 8px 0 0;
    font-size: 14px;
  }
  ul.caution {
    padding-inline-start: 30px;
  }
  blockquote {
    margin: 6px 0;
    padding-inline-start: 14px;
    border-inline-start: 2px solid var(--edge);
  }
  .url {
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  .sam {
    display: block;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding: 11px 26px;
    border-top: 1px solid var(--edge);
    background: var(--surface);
  }
  footer span {
    font-size: 13px;
    margin-inline-start: 8px;
  }
</style>
