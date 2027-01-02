<script>
  // Something the AI proposes next to its answer: a message, a page to edit or a list. Only your click does it.
  import { call, say, shared } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import { makeList, openTask, startTask } from './aitasks.svelte.js';
  import { movePage } from './moving.js';
  import Confirm from './Confirm.svelte';
  import Note from './Note.svelte';
  import ReplaceProposal from './ReplaceProposal.svelte';
  import WikidataChange from './WikidataChange.svelte';
  let { p = $bindable(), wiki } = $props();
  let busy = $state(false);
  const KIND = {
    message: 'New subject on a talk page',
    reply: 'Reply on a talk page',
    open_page: 'Page to edit',
    list: 'List for a task',
    task: 'Your own task',
    replace: 'Find and replace',
    move: 'New title for a page',
    wikidata: 'Change on Wikidata',
  };
  const DONE = { posted: 'Posted', opened: 'Opened', started: 'Started', refused: 'Not used' };
  const talk = $derived(p.kind === 'message' || p.kind === 'reply');
  async function post() {
    busy = true;
    const m = await call('talk_post', {
      wiki,
      page: p.page,
      heading: p.heading,
      text: p.text,
      reply: p.kind === 'reply',
    });
    busy = false;
    if (!m) return;
    // In test mode nothing was placed, so you can still post it later.
    if (!shared.inst?.testmode) p.state = 'posted';
    say(m);
  }
  async function moveIt() {
    busy = true;
    // The conversation can go along to the new title, so what became of this comes first.
    const { state } = p;
    p.state = 'posted';
    const r = await movePage(wiki, p.page, {
      what: 'move',
      to: p.to,
      reason: p.reason,
      talk: p.talk,
      no_redirect: p.no_redirect,
    });
    if (!r || !r.title) p.state = state;
    busy = false;
  }
  /** `ask`: the AI works out its proposal right away. */
  async function openPage(ask) {
    busy = true;
    const id = await call('single_open', { wiki, title: p.page, fresh: false, create: false });
    busy = false;
    if (!id) return;
    const points = p.instruction
      ? [{ kind: 'chat', ai: true, text: p.instruction, quote: '', instruction: p.instruction, help: '' }]
      : undefined;
    p.state = 'opened';
    open('page', { id, ...(points && { points }), ...(ask && points && { help: 'ai' }) }, p.page, wiki);
  }
  async function makeTask() {
    busy = true;
    if (await makeList(wiki, p)) p.state = 'opened';
    busy = false;
  }
  async function startIt() {
    busy = true;
    if (await startTask(wiki, p)) {
      p.state = 'started';
      openTask(wiki, p);
    }
    busy = false;
  }
</script>

<li class:decided={p.state !== 'open'}>
  <p class="row">
    <strong>{KIND[p.kind]}</strong>{#if p.page}<button
        type="button"
        class="link"
        dir="auto"
        onclick={() => call('open_wiki', { wiki, title: p.page, view: true })}
      >
        {p.page}
      </button>{/if}
  </p>
  {#if p.kind === 'task'}<p dir="auto">{p.name}</p>{/if}
  {#if p.why}<p class="muted" dir="auto">{p.why}</p>{/if}
  {#if talk}
    <label>
      Subject<input
        dir="auto"
        bind:value={p.heading}
        maxlength="200"
        readonly={p.kind === 'reply'}
        disabled={p.state !== 'open'}
      />
    </label>
    <label>
      Message<textarea
        dir="auto"
        rows={Math.min(9, 2 + Math.ceil(p.text.length / 90))}
        bind:value={p.text}
        disabled={p.state !== 'open'}></textarea>
    </label>
  {:else if p.kind === 'open_page'}
    {#if p.instruction}<label>
        What should change<textarea dir="auto" rows="2" bind:value={p.instruction} disabled={p.state !== 'open'}
        ></textarea>
      </label>{/if}
  {:else if p.kind === 'move'}
    <label>New title<input dir="auto" bind:value={p.to} disabled={busy || p.state !== 'open'} /></label>
    <label>
      Reason for the log<input
        dir="auto"
        placeholder="Optional"
        bind:value={p.reason}
        maxlength="400"
        disabled={busy || p.state !== 'open'}
      />
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={p.talk} disabled={busy || p.state !== 'open'} /> Move the talk page too
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={p.no_redirect} disabled={busy || p.state !== 'open'} /> Leave no redirect behind
    </label>
  {:else if p.kind === 'wikidata'}<WikidataChange bind:p {wiki} />
  {:else if p.kind === 'replace'}<ReplaceProposal bind:p {wiki} bind:busy />
  {:else if p.kind === 'task'}{#if p.click && p.state === 'open'}<p class="muted">
        This task publishes by itself or runs a program, so only you can start it.
      </p>{/if}
  {:else}
    <details>
      <summary>{p.titles.length} pages</summary>
      <p dir="auto">{p.titles.join(' · ')}</p>
    </details>
  {/if}
  {#if p.notes.length}<ul class="block caution">
      {#each p.notes as n}<li><Note text={n} /></li>{/each}
    </ul>{/if}
  {#if p.kind !== 'replace'}<p class="row">
      {#if p.state !== 'open'}<span class="muted">
          {p.kind === 'wikidata' && p.state === 'posted'
            ? 'Saved on Wikidata'
            : p.kind === 'move' && p.state === 'posted'
              ? 'Moved'
              : DONE[p.state]}
        </span>{/if}
      {#if talk}{#if p.state !== 'posted'}<button
            type="button"
            class:main={p.state === 'open'}
            disabled={busy || !p.heading.trim() || !p.text.trim()}
            onclick={post}
          >
            {shared.inst?.testmode ? 'Post on talk page (test)' : 'Post on talk page'}
          </button>{/if}
      {:else if p.kind === 'open_page'}
        <button type="button" disabled={busy} onclick={() => openPage(false)}>Open page</button>
        {#if p.instruction.trim()}<button type="button" disabled={busy} onclick={() => openPage(true)}>
            Open and let the AI propose edits
          </button>{/if}
      {:else if p.kind === 'move'}{#if p.state !== 'posted'}<Confirm
            label="Move"
            yes="Yes, move this page"
            disabled={busy || !p.to.trim()}
            action={moveIt}
          />{/if}
      {:else if p.kind === 'list'}<button type="button" disabled={busy} onclick={makeTask}>
          Make a task with these pages
        </button>
      {:else if p.kind === 'task'}<button
          type="button"
          disabled={busy}
          onclick={() => {
            if (p.state === 'open') p.state = 'opened';
            openTask(wiki, p);
          }}
        >
          Open task
        </button>{#if p.state === 'open' || p.state === 'opened'}<button
            type="button"
            disabled={busy}
            onclick={startIt}
          >
            Start task
          </button>{/if}{/if}
      {#if p.state === 'open'}<button type="button" disabled={busy} onclick={() => (p.state = 'refused')}>
          Do not use
        </button>{/if}
    </p>{/if}
</li>

<style>
  li {
    padding: 9px 11px;
  }
  li > :global(* + *) {
    margin-top: 6px;
  }
  li + :global(li) {
    border-top: 1px solid var(--edge);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    align-items: center;
  }
  .row button:not(.link) {
    padding: 2px 10px;
    font-size: 13px;
  }
  .decided > :not(.row) {
    opacity: 0.6;
  }
  label {
    display: block;
    font-size: 13px;
  }
  details p {
    max-height: 130px;
    overflow-y: auto;
  }
  .caution {
    padding: 6px 11px 6px 28px;
    font-size: 13px;
  }
</style>
