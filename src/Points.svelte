<script>
  import { aiOn } from './shared.svelte.js';
  import Note from './Note.svelte';
  // Without `run` this is a reading list; in the editor each point gets buttons.
  let { points = $bindable(), language = 'nl', busy = false, run = undefined } = $props();
  const KIND = {
    sources: 'Sources',
    outdated: 'Outdated',
    maintenance: 'Maintenance',
    intro: 'Introduction',
    structure: 'Structure',
    addition: 'Missing',
    links: 'Dead links',
    markup: 'Markup',
    neutrality: 'Neutrality',
    readability: 'Readability',
    contradiction: 'Contradiction',
    missing: 'Missing',
    judgement: 'AI judgement',
    chat: 'From the AI chat',
    proof: 'Source',
    wikify: 'Wikify',
  };
  const HELP = {
    links: 'Repair dead links',
    template: 'Template',
    wikidata: 'Wikidata',
    image: 'Image',
    incoming: 'Link from other articles',
    claim: 'Check source',
    wikify: 'Wikify',
    months: 'Write in lower case',
  };
</script>

{#if points?.length}<ul class:narrow={run}>
    {#each points as p}
      <li class:ready={p.ready}>
        <strong>{KIND[p.kind] ?? p.kind}</strong>{#if p.ai}<span class="ai">AI</span>{/if}
        <p>
          {#if p.ai && p.kind !== 'proof'}{p.text}{:else}<Note text={p.text} />{/if}
        </p>
        {#if p.quote}<blockquote lang={language} dir="auto">
            {p.quote.length > 180 ? `${p.quote.slice(0, 180)}…` : p.quote}
          </blockquote>{/if}
        {#if p.replace}<p><strong>Proposal</strong></p>
          <blockquote class="new" lang={language} dir="auto">{p.replace}</blockquote>{/if}
        {#if run}<div class="buttons">
            {#if p.quote}<button onclick={() => run(p, 'show')}>Show</button>{/if}
            {#if p.replace}<button class="main" disabled={busy || p.ready} onclick={() => run(p, 'apply')}>
                Apply
              </button>{/if}
            {#if p.kind === 'sources' && aiOn()}<button disabled={busy} onclick={() => run(p, 'sources')}>
                Find sources with AI
              </button>{/if}
            {#if p.instruction && aiOn()}<button disabled={busy} onclick={() => run(p, 'ai')}>
                AI suggestion
              </button>{/if}
            {#if p.help && (p.help !== 'wikify' || aiOn())}<button disabled={busy} onclick={() => run(p, p.help)}>
                {HELP[p.help]}
              </button>{/if}
            <label class="checkrow"><input type="checkbox" bind:checked={p.ready} /> Done</label>
          </div>{/if}
      </li>
    {/each}
  </ul>{/if}

<style>
  ul {
    list-style: none;
    margin: 14px 0 0;
    padding: 0;
    max-width: 760px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    background: var(--surface);
  }
  li {
    padding: 10px 14px;
    font-size: 14px;
  }
  li + li {
    border-top: 1px solid var(--edge);
  }
  .narrow li {
    padding: 9px 11px;
  }
  .ready > :not(.buttons) {
    opacity: 0.5;
  }
  p {
    margin: 1px 0 0;
  }
  .ai {
    font-size: 12px;
    font-weight: 650;
    margin-inline-start: 7px;
    padding: 0 5px;
    border-radius: 4px;
    background: var(--choose);
  }
  blockquote {
    margin: 5px 0 0;
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--edge);
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .new {
    color: inherit;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    align-items: center;
    margin-top: 7px;
  }
  .buttons button {
    padding: 3px 9px;
    font-size: 13px;
  }
  .buttons .checkrow {
    font-size: 13px;
  }
</style>
