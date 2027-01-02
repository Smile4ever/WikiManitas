<script>
  // Conversation with the AI, in the editor about one page or in a tab of its own (`full`). Later questions can refer to earlier ones.
  import { tick, untrack } from 'svelte';
  import { call, say } from './shared.svelte.js';
  import { blocks } from './markdown.js';
  import { diff } from './diff.js';
  import { stopChat } from './chats.svelte.js';
  import { allow, allowed } from './aitasks.svelte.js';
  import { PHONE } from './phone.js';
  import { addressOf } from './looked.js';
  import AiModel from './AiModel.svelte';
  import AiNote from './AiNote.svelte';
  import Note from './Note.svelte';
  import Proposal from './Proposal.svelte';
  import Thinking, { SEEN } from './Thinking.svelte';
  // `insert` puts a text of the AI in the editor; without it you can only copy that. `examples` are questions to begin with; in the editor a click asks them right away. `checks` are the same, for checking facts. `side`: a column of its own beside the text, as high as the page. `fresh` begins a new conversation; without it, this one is emptied.
  let {
    chat,
    wiki,
    disabled,
    ask,
    decide = undefined,
    insert = undefined,
    full = false,
    side = false,
    examples = [],
    checks = [],
    placeholder = 'Ask something, or say what should change',
    fresh = () => (chat.turns = []),
    children = undefined,
  } = $props();
  const openIn = (t) => t.edits.filter((e) => e.state === 'open');
  let box = $state();
  let field = $state();
  // Shows the newest question at the top, so that you read a long answer from its beginning.
  $effect(() => {
    chat.turns.length;
    chat.busy;
    tick().then(() => {
      const last = box?.lastElementChild;
      if (last) box.scrollTop = last.offsetTop - box.offsetTop;
    });
  });
  // A question that is there already, such as with a text you selected: the cursor goes behind it.
  const begun = (el) =>
    untrack(() => {
      if (full && chat.draft)
        tick().then(() => {
          el.focus();
          el.setSelectionRange(el.value.length, el.value.length);
          el.scrollTop = el.scrollHeight;
        });
    });
  async function copy(text) {
    try {
      await navigator.clipboard.writeText(text);
      say('Copied');
    } catch {
      say('Copying failed. Select the text yourself.', true);
    }
  }
  const send = () => {
    if (!disabled && chat.draft.trim()) ask(chat.draft.trim());
  };
</script>

{#snippet line(ps)}{#each ps as p}{#if p.kind === 'bold'}<strong>
        {@render line(p.parts)}
      </strong>{:else if p.kind === 'italic'}<em>{@render line(p.parts)}</em>{:else if p.kind === 'code'}<code>
        {p.text}
      </code>{:else if p.kind === 'link'}<button
        type="button"
        class="link"
        title={p.url}
        onclick={() => call('open_web', { url: p.url })}
      >
        {p.text}
      </button>{:else if p.kind === 'page'}<button
        type="button"
        class="link"
        data-page={p.title}
        data-wiki={wiki}
        onclick={() => call('open_wiki', { wiki, title: p.title, view: true })}
      >
        {p.text}
      </button>{:else}{p.text}{/if}{/each}{/snippet}

<section class:block={!full && !side} class:full class:side aria-label="AI chat">
  {#if chat.turns.length || side}
    <header>
      <h3>AI chat</h3>
      {#if !chat.turns.length}<!-- Nothing to clear yet. -->{:else}<button
          type="button"
          disabled={chat.busy}
          onclick={() => fresh()}
        >
          New conversation
        </button>{/if}{#if !full}<button type="button" onclick={() => (chat.open = false)}>Close</button>{/if}
    </header>
  {/if}
  {#if chat.turns.length}
    <div class="turns" bind:this={box} aria-live="polite">
      {#each chat.turns as t}
        <div class="turn">
          <p class="question" dir="auto">{t.question}</p>
          {#if t.answer}<div class="answer" dir="auto">
              {#each blocks(t.answer) as b}
                {#if b.kind === 'heading'}<h4>{@render line(b.parts)}</h4>
                {:else if b.kind === 'block'}<div class="proposed">
                    <pre class="mono" dir="auto">{b.text}</pre>
                    <p class="row">
                      {#if insert}<button
                          type="button"
                          title="At the cursor in your text, or in place of what you selected"
                          onclick={() => insert(b.text)}
                        >
                          Apply
                        </button>{/if}<button type="button" onclick={() => copy(b.text)}>Copy</button>
                    </p>
                  </div>
                {:else if b.kind === 'list'}<svelte:element
                    this={b.ordered ? 'ol' : 'ul'}
                    start={b.ordered ? b.start : undefined}
                  >
                    {#each b.items as i}<li style:margin-inline-start="{i.depth * 18}px">
                        {@render line(i.parts)}
                      </li>{/each}
                  </svelte:element>
                {:else}<p>{@render line(b.parts)}</p>{/if}
              {/each}
            </div>{/if}
          {#if t.edits.length}
            <p class="row">
              <span class="muted">
                Choose per edit whether it goes into your text.
              </span>{#if openIn(t).length > 1}<button type="button" onclick={() => decide(t, openIn(t), 'apply')}>
                  Apply all
                </button><button type="button" onclick={() => decide(t, openIn(t), 'refuse')}>Apply none</button>{/if}
            </p>
            <ol class="edits">
              {#each t.edits as e}
                {@const d = diff(e.old, e.updated)}
                <li class:decided={e.state !== 'open'}>
                  <strong dir="auto">{e.reason}</strong>
                  <div class="mono change" dir="auto">
                    <p>
                      {#each d.old as x}{#if x.w}<del>{x.t}</del>{:else}{x.t}{/if}{/each}
                    </p>
                    {#if e.updated}<p>
                        {#each d.updated as x}{#if x.w}<ins>{x.t}</ins>{:else}{x.t}{/if}{/each}
                      </p>{/if}
                  </div>
                  {#if e.notes.length}<ul class="block caution">
                      {#each e.notes as n}<li><Note text={n} /></li>{/each}
                    </ul>{/if}
                  <p class="row">
                    {#if e.state === 'applied'}<span class="muted">Applied</span>{:else}
                      {#if e.state === 'refused'}<span class="muted">Not applied</span>{/if}
                      <button type="button" onclick={() => decide(t, [e], 'apply')}>Apply</button>
                      {#if e.state === 'open'}<button type="button" onclick={() => decide(t, [e], 'refuse')}>
                          Do not apply
                        </button>{/if}
                      <button type="button" onclick={() => decide(t, [e], 'show')}>Show</button>{/if}
                  </p>
                </li>
              {/each}
            </ol>
          {/if}
          {#if t.proposals.length}
            {#if t.proposals.some((p) => p.auto)}<p class="muted">
                The app did this for the AI, because you allow that. The edits wait until you review them.
              </p>{/if}
            {#if t.proposals.some((p) => !p.auto)}<p class="muted">
                Nothing happens until you click. You can change the text first.
              </p>{/if}
            <ul class="edits">
              {#each t.proposals as _, n}<Proposal bind:p={t.proposals[n]} {wiki} />{/each}
            </ul>
          {/if}
          {#if t.notes?.length}<ul class="block caution">
              {#each t.notes as n}<li><Note text={n} /></li>{/each}
            </ul>{/if}
          {#if t.message}<p class="muted">{t.message}</p>{/if}
          {#if t.by}<AiModel by={t.by} />{/if}
          {#if t.seen.length}<details>
              <summary class="muted">What the AI looked at: {t.seen.length}</summary>
              <ul>
                {#each t.seen as s}<li>
                    {SEEN[s.kind] ?? s.kind}:
                    <button
                      type="button"
                      class="link"
                      dir="auto"
                      onclick={() => call('open_web', { url: addressOf(s) })}
                    >
                      {s.what}
                    </button>
                  </li>{/each}
              </ul>
            </details>{/if}
          {#if t.waiting}<Thinking since={chat.since} now={t.now} stop={() => stopChat(chat)} />{/if}
        </div>
      {/each}
    </div>
  {:else if full}<div class="turns begin">
      <p>
        Ask about articles, talk pages, users, changes or guidelines. The AI reads the wiki itself, and can propose
        messages, edits and lists. Nothing is published until you click.
      </p>
      <div class="examples">
        {#each examples as x}<button
            type="button"
            onclick={() => {
              chat.draft = x.endsWith(':') ? `${x} ` : x;
              field?.focus();
            }}
          >
            {x}
          </button>{/each}
      </div>
      {#if checks.length}<div class="examples" role="group" aria-label="Fact check and update">
          <span class="muted">Fact check and update</span>{#each checks as x}<button
              type="button"
              onclick={() => {
                chat.draft = x.endsWith(':') ? `${x} ` : x;
                field?.focus();
              }}
            >
              {x}
            </button>{/each}<small class="muted">
            How reliable this is depends on the AI model. Choose one of the most capable models for the best result.
            Even those make mistakes.
          </small>
        </div>{/if}
      {#if children}<div>{@render children()}</div>{/if}
    </div>{/if}
  {#if !full && examples.length && !chat.busy && !chat.draft.trim()}<div class="examples">
      {#each examples as x}<button type="button" {disabled} onclick={() => ask(x)}>{x}</button>{/each}
    </div>{/if}
  {#if !full && checks.length && !chat.busy && !chat.draft.trim()}<div
      class="examples"
      role="group"
      aria-label="Fact check and update"
    >
      <span class="muted">Fact check and update</span>{#each checks as x}<button
          type="button"
          {disabled}
          onclick={() => ask(x)}
        >
          {x}
        </button>{/each}<small class="muted">
        How reliable this is depends on the AI model. Choose one of the most capable models for the best result. Even
        those make mistakes.
      </small>
    </div>{/if}
  <div class="note">
    <AiModel /><AiNote />
    {#if !PHONE}<label class="checkrow" title="The AI cannot publish with this. All edits wait until you review them.">
        <input type="checkbox" checked={allowed.on} onchange={(e) => allow(e.currentTarget.checked)} /> The AI may make, open
        and start tasks when I ask for it
      </label>{/if}
  </div>
  <form
    onsubmit={(e) => {
      e.preventDefault();
      send();
    }}
  >
    <textarea
      rows={side ? 3 : 2}
      aria-label="Message to the AI"
      {placeholder}
      bind:this={field}
      bind:value={chat.draft}
      {@attach begun}
      onkeydown={(e) => {
        if (e.key === 'Enter' && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.isComposing) {
          e.preventDefault();
          send();
        }
      }}></textarea>
    <button class="main" disabled={disabled || !chat.draft.trim()}>Send</button>
  </form>
</section>

<style>
  section {
    flex: none;
    margin-top: 10px;
    padding: 0;
    font-size: 14px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 8px 7px 13px;
    border-bottom: 1px solid var(--edge);
  }
  header button {
    padding: 2px 10px;
    font-size: 13px;
  }
  h3 {
    flex: 1;
    font-size: 14px;
  }
  /* The question field stays in view below the conversation. */
  .turns {
    max-height: max(150px, min(38vh, 100vh - 490px));
    overflow-y: auto;
    padding: 10px 13px 12px;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .side {
    position: absolute;
    inset-block: 0;
    inset-inline-end: 0;
    width: var(--chat);
    margin: 0;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    background: var(--surface);
    border-inline-start: 1px solid var(--edge);
  }
  .side .turns {
    flex: 1;
    min-height: 150px;
    max-height: none;
  }
  .side .note {
    margin-top: auto;
  }
  .full .note {
    width: min(900px, 100%);
    margin-inline: auto;
    padding-inline: 8px;
  }
  .full {
    flex: 1;
    min-height: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
  }
  .full .turns {
    flex: 1;
    max-height: none;
    padding: 14px 20px;
  }
  .full .turn {
    max-width: 860px;
    margin-inline: auto;
  }
  .full .begin > * {
    max-width: 860px;
    margin-inline: auto;
  }
  .full form {
    width: min(900px, 100%);
    margin-inline: auto;
    padding: 10px 20px 14px;
    border: 0;
  }
  .examples {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-top: 14px;
  }
  .examples small {
    flex-basis: 100%;
    font-size: 13px;
  }
  section:not(.full) > .examples {
    margin: 0;
    padding: 10px 13px 0;
    gap: 6px;
  }
  section:not(.full) > .examples button {
    padding: 2px 10px;
    font-size: 13px;
  }
  .turn + .turn {
    margin-top: 16px;
  }
  .turn > :global(* + *) {
    margin-top: 8px;
  }
  .question {
    width: fit-content;
    max-width: 80ch;
    padding: 6px 11px;
    border-radius: 7px;
    background: var(--choose);
    white-space: pre-wrap;
  }
  .answer > :global(*) {
    max-width: 80ch;
  }
  .answer > :global(* + *) {
    margin-top: 8px;
  }
  .answer p {
    white-space: pre-line;
  }
  .proposed {
    padding: 8px 11px;
    border: 1px solid var(--edge);
    border-radius: 7px;
  }
  pre {
    margin: 0;
    font-size: 13px;
    white-space: pre-wrap;
  }
  .proposed .row {
    margin-top: 6px;
  }
  h4 {
    font-size: 14px;
    margin: 0;
  }
  ul,
  ol {
    margin: 0;
    padding-inline-start: 22px;
  }
  li + li {
    margin-top: 5px;
  }
  code {
    font:
      13px ui-monospace,
      Consolas,
      monospace;
    background: var(--calm);
    padding: 1px 4px;
    border-radius: 4px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    align-items: center;
  }
  .row button {
    padding: 2px 10px;
    font-size: 13px;
  }
  .edits {
    list-style: none;
    padding: 0;
    border: 1px solid var(--edge);
    border-radius: 7px;
  }
  .edits > li {
    margin: 0;
    padding: 8px 11px;
  }
  .edits > li + li {
    border-top: 1px solid var(--edge);
  }
  .edits .row {
    margin-top: 6px;
  }
  .decided > :not(.row) {
    opacity: 0.5;
  }
  .change {
    margin-top: 4px;
    font-size: 13px;
    white-space: pre-wrap;
  }
  .change p + p {
    margin-top: 4px;
    padding-top: 4px;
    border-top: 1px dashed var(--edge);
  }
  .caution {
    margin-top: 6px;
    padding: 6px 11px 6px 28px;
    font-size: 13px;
  }
  del {
    background: var(--dropped);
  }
  ins {
    background: var(--at);
  }
  .link {
    display: inline;
    text-align: start;
    user-select: text;
  }
  form {
    display: flex;
    gap: 8px;
    align-items: end;
    padding: 8px;
  }
  .note label {
    padding: 2px 13px 0;
    font-size: 13px;
  }
  header ~ form {
    border-top: 1px solid var(--edge);
  }
  textarea {
    flex: 1;
    resize: vertical;
  }
</style>
