<script>
  import { tm } from './i18n.js';
  import { call } from './shared.svelte.js';
  import { pagediff } from './pagediff.js';
  import Diff from './Diff.svelte';
  // The AI writes a rule from a description. The app tries it; you take it over, or not.
  let { id, config, take } = $props();
  const chat = `rule-${crypto.randomUUID()}`;
  let wish = $state('');
  let asking = $state(false);
  let told = $state.raw(null);
  const r = $derived(told?.rule);
  const failed = $derived(new Map((told?.failing ?? []).map((f) => [f.example, f])));
  async function write(e) {
    e.preventDefault();
    if (asking) return;
    asking = true;
    told = null;
    told = (await call('rule_write', { id, config: $state.snapshot(config), wish, chat })) ?? null;
    asking = false;
  }
</script>

{#snippet piece(x)}<code dir="auto">{x || '∅'}</code>{/snippet}
<!-- What you type here is no change of the task. -->
<section class="block" aria-label="Have the AI write a rule" oninput={(e) => e.stopPropagation()}>
  <form onsubmit={write}>
    <label>
      Describe what should change<textarea
        rows="2"
        bind:value={wish}
        placeholder="For example: write 12km as 12 km, but not in web addresses"
        required></textarea>
    </label>
    <p class="row">
      {#if asking}<span role="status">The AI is writing the rule, and the app tries it…</span><button
          type="button"
          onclick={() => call('chat_stop', { chat })}
        >
          Stop
        </button>{:else}<button class:main={!r} disabled={!wish.trim()}>Write rule</button>{/if}
    </p>
  </form>
  <div role="status">
    {#if told}
      {#if told.explanation}<p dir="auto">{told.explanation}</p>{/if}
      {#if r}
        <p class="rule">{@render piece(r.find)} → {@render piece(r.door)}{r.regex ? ' (regex)' : ''}</p>
        <ul>
          {#if !r.casesensitive}<li>Upper and lower case do not matter.</li>{/if}
          {#if r.once}<li>Only the first hit</li>{/if}
          {#if r.in_template}<li>Only within template: {r.in_template}</li>{/if}
          {#if r.protect === 'no'}<li class="caution">
              This rule also changes templates, footnotes, link targets, files, quotes and URLs.
            </li>{/if}
        </ul>
        {#each told.errors as x}<p class="error">{tm(x)}</p>{/each}
        {#if !told.errors.length}
          <h4>Examples</h4>
          <ul>
            {#each r.examples as e, i}{@const f = failed.get(i)}
              <li>
                {#if e.stays}<span class="muted">This text must stay as it is</span>
                  {@render piece(e.text)}{:else}{@render piece(e.text)}{' → '}{@render piece(e.becomes)}{/if}
                {#if f}<span class="error">Wrong, this is the result:</span>
                  {@render piece(f.got)}
                  {#each f.why as w}<span class="muted">{tm(w)}</span>
                  {/each}{:else}<span class="muted">✓</span>{/if}
              </li>{/each}
          </ul>
          {#if told.looked}
            <p>
              <span>{`Tried on ${told.looked} pages from your list.`}</span>
              <span>{told.pages ? `Changed ${told.pages} of these pages.` : 'Changed none of these pages.'}</span>
            </p>
            {#each told.changes as [title, a, b]}<div class="change">
                <strong dir="auto">{title}</strong><Diff rows={pagediff(a, b)} />
              </div>{/each}
          {:else if !told.notes.length}<p class="muted">There were no pages in your list to try the rule on.</p>{/if}
          {#each told.notes as x}<p class="error">{tm(x)}</p>{/each}
          <p class="row">
            <button
              type="button"
              class="main"
              onclick={() => {
                take(r);
                told = null;
                wish = '';
              }}
            >
              Use this rule
            </button><button type="button" onclick={() => (told = null)}>Cancel</button>
          </p>
        {/if}
      {/if}
      <p class="muted">Usage: {told.usage}.</p>
    {/if}
  </div>
</section>

<style>
  section {
    margin-top: 10px;
    font-size: 14px;
  }
  p,
  ul {
    margin-top: 8px;
  }
  ul {
    padding-inline-start: 20px;
  }
  li {
    overflow-wrap: anywhere;
  }
  .caution {
    padding: 2px 6px;
    border-radius: 6px;
  }
  h4 {
    margin: 10px 0 0;
    font-size: 14px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
  }
  .rule {
    overflow-wrap: anywhere;
  }
  code {
    white-space: pre-wrap;
  }
  .change {
    margin-top: 8px;
    font-size: 13px;
  }
</style>
