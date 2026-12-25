<script>
  // Conversation with the AI, in the editor about one page or in a tab of its own (`full`). Later questions can refer to earlier ones.
  import { tick } from 'svelte';
  import { call } from './shared.svelte.js';
  import { blocks } from './markdown.js';
  import { diff } from './diff.js';
  import { stopChat } from './chats.svelte.js';
  import { addressOf } from './looked.js';
  import Note from './Note.svelte';
  import Proposal from './Proposal.svelte';
  // `examples` are questions to begin with.
  let { chat, wiki, disabled, ask, decide, full = false, examples = [], placeholder = 'Ask something, or say what should change' } = $props();
  const SEEN = { read_page: 'Page', page_history: 'History', compare_revisions: 'Changes', user_info: 'User', user_contributions: 'Contributions', search_pages: 'Search', page_links: 'Links', category_members: 'Category', wiki_log: 'Log', wikidata_item: 'Wikidata', archive: 'Archive link' };
  const openIn = (t) => t.edits.filter((e) => e.state === 'open');
  let box = $state();
  let field = $state();
  // Shows the newest question at the top, so that you read a long answer from its beginning.
  $effect(() => { chat.turns.length; chat.busy; tick().then(() => { const last = box?.lastElementChild; if (last) box.scrollTop = last.offsetTop - box.offsetTop; }); });
  const send = () => { if (!disabled && chat.draft.trim()) ask(chat.draft.trim()); };
</script>

{#snippet line(ps)}{#each ps as p}{#if p.kind === 'bold'}<strong>{@render line(p.parts)}</strong>{:else if p.kind === 'italic'}<em>{@render line(p.parts)}</em>{:else if p.kind === 'code'}<code>{p.text}</code>{:else if p.kind === 'link'}<button type="button" class="link" title={p.url} onclick={() => call('open_web', { url: p.url })}>{p.text}</button>{:else if p.kind === 'page'}<button type="button" class="link" data-page={p.title} data-wiki={wiki} onclick={() => call('open_wiki', { wiki, title: p.title, view: true })}>{p.text}</button>{:else}{p.text}{/if}{/each}{/snippet}

<section class:block={!full} class:full aria-label="AI chat">
  {#if chat.turns.length}
    <header><h3>AI chat</h3><button type="button" disabled={chat.busy} onclick={() => (chat.turns = [])}>New conversation</button>{#if !full}<button type="button" onclick={() => (chat.open = false)}>Close</button>{/if}</header>
    <div class="turns" bind:this={box} aria-live="polite">
      {#each chat.turns as t}
        <div class="turn">
          <p class="question" dir="auto">{t.question}</p>
          {#if t.answer}<div class="answer" dir="auto">
            {#each blocks(t.answer) as b}
              {#if b.kind === 'heading'}<h4>{@render line(b.parts)}</h4>
              {:else if b.kind === 'list'}<svelte:element this={b.ordered ? 'ol' : 'ul'} start={b.ordered ? b.start : undefined}>{#each b.items as i}<li style:margin-inline-start="{i.depth * 18}px">{@render line(i.parts)}</li>{/each}</svelte:element>
              {:else}<p>{@render line(b.parts)}</p>{/if}
            {/each}
          </div>{/if}
          {#if t.edits.length}
            <p class="row"><span class="muted">Choose per edit whether it goes into your text.</span>{#if openIn(t).length > 1}<button type="button" onclick={() => decide(t, openIn(t), 'apply')}>Apply all</button><button type="button" onclick={() => decide(t, openIn(t), 'refuse')}>Apply none</button>{/if}</p>
            <ol class="edits">{#each t.edits as e}
              {@const d = diff(e.old, e.updated)}
              <li class:decided={e.state !== 'open'}>
                <strong dir="auto">{e.reason}</strong>
                <div class="mono change" dir="auto"><p>{#each d.old as x}{#if x.w}<del>{x.t}</del>{:else}{x.t}{/if}{/each}</p>{#if e.updated}<p>{#each d.updated as x}{#if x.w}<ins>{x.t}</ins>{:else}{x.t}{/if}{/each}</p>{/if}</div>
                {#if e.notes.length}<ul class="block caution">{#each e.notes as n}<li><Note text={n} /></li>{/each}</ul>{/if}
                <p class="row">{#if e.state === 'applied'}<span class="muted">Applied</span>{:else}
                  {#if e.state === 'refused'}<span class="muted">Not applied</span>{/if}
                  <button type="button" onclick={() => decide(t, [e], 'apply')}>Apply</button>
                  {#if e.state === 'open'}<button type="button" onclick={() => decide(t, [e], 'refuse')}>Do not apply</button>{/if}
                  <button type="button" onclick={() => decide(t, [e], 'show')}>Show</button>{/if}</p>
              </li>
            {/each}</ol>
          {/if}
          {#if t.proposals.length}
            <p class="muted">Nothing happens until you click. You can change the text first.</p>
            <ul class="edits">{#each t.proposals as _, n}<Proposal bind:p={t.proposals[n]} {wiki} />{/each}</ul>
          {/if}
          {#if t.notes?.length}<ul class="block caution">{#each t.notes as n}<li><Note text={n} /></li>{/each}</ul>{/if}
          {#if t.message}<p class="muted">{t.message}</p>{/if}
          {#if t.seen.length}<details><summary class="muted">What the AI looked at: {t.seen.length}</summary>
            <ul>{#each t.seen as s}<li>{SEEN[s.kind] ?? s.kind}: <button type="button" class="link" dir="auto" onclick={() => call('open_web', { url: addressOf(s) })}>{s.what}</button></li>{/each}</ul></details>{/if}
          {#if t.waiting}<p class="row"><span class="muted">{#if t.now}{SEEN[t.now.kind] ?? t.now.kind}: <bdi>{t.now.what}</bdi>{:else}AI is thinking{/if}</span><button type="button" onclick={() => stopChat(chat)}>Stop</button></p>{/if}
        </div>
      {/each}
    </div>
  {:else if full}<div class="turns begin">
    <p>Ask about articles, talk pages, users, changes or guidelines. The AI reads the wiki itself, and can propose messages, edits and lists. Nothing is published until you click.</p>
    <div class="examples">{#each examples as x}<button type="button" onclick={() => { chat.draft = x.endsWith(':') ? `${x} ` : x; field?.focus(); }}>{x}</button>{/each}</div>
  </div>{/if}
  <form onsubmit={(e) => { e.preventDefault(); send(); }}>
    <textarea rows="2" aria-label="Message to the AI" {placeholder} bind:this={field} bind:value={chat.draft} onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.isComposing) { e.preventDefault(); send(); } }}></textarea>
    <button class="main" disabled={disabled || !chat.draft.trim()}>Send</button>
  </form>
</section>

<style>
  section { flex: none; margin-top: 10px; padding: 0; font-size: 14px; }
  header { display: flex; align-items: center; gap: 8px; padding: 7px 8px 7px 13px; border-bottom: 1px solid var(--edge); }
  header button { padding: 2px 10px; font-size: 13px; }
  h3 { flex: 1; font-size: 14px; }
  /* The question field stays in view below the conversation. */
  .turns { max-height: max(150px, min(38vh, 100vh - 490px)); overflow-y: auto; padding: 10px 13px 12px; overflow-wrap: anywhere; user-select: text; }
  .full { flex: 1; min-height: 0; margin: 0; display: flex; flex-direction: column; }
  .full .turns { flex: 1; max-height: none; padding: 14px 20px; }
  .full .turn { max-width: 860px; margin-inline: auto; }
  .full .begin > * { max-width: 860px; margin-inline: auto; }
  .full form { width: min(900px, 100%); margin-inline: auto; padding: 10px 20px 14px; border: 0; }
  .examples { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
  .turn + .turn { margin-top: 16px; }
  .turn > :global(* + *) { margin-top: 8px; }
  .question { width: fit-content; max-width: 80ch; padding: 6px 11px; border-radius: 7px; background: var(--choose); white-space: pre-wrap; }
  .answer > :global(*) { max-width: 80ch; }
  .answer > :global(* + *) { margin-top: 8px; }
  .answer p { white-space: pre-line; }
  h4 { font-size: 14px; margin: 0; }
  ul, ol { margin: 0; padding-inline-start: 22px; }
  li + li { margin-top: 5px; }
  code { font: 13px ui-monospace, Consolas, monospace; background: var(--calm); padding: 1px 4px; border-radius: 4px; }
  .row { display: flex; flex-wrap: wrap; gap: 6px 8px; align-items: center; }
  .row button { padding: 2px 10px; font-size: 13px; }
  .edits { list-style: none; padding: 0; border: 1px solid var(--edge); border-radius: 7px; }
  .edits > li { margin: 0; padding: 8px 11px; }
  .edits > li + li { border-top: 1px solid var(--edge); }
  .edits .row { margin-top: 6px; }
  .decided > :not(.row) { opacity: .5; }
  .change { margin-top: 4px; font-size: 13px; white-space: pre-wrap; }
  .change p + p { margin-top: 4px; padding-top: 4px; border-top: 1px dashed var(--edge); }
  .caution { margin-top: 6px; padding: 6px 11px 6px 28px; font-size: 13px; }
  del { background: var(--dropped); }
  ins { background: var(--at); }
  .link { display: inline; text-align: start; user-select: text; }
  form { display: flex; gap: 8px; align-items: end; padding: 8px; }
  header ~ form { border-top: 1px solid var(--edge); }
  textarea { flex: 1; resize: vertical; }
</style>
