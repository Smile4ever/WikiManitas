<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';
  import list from '../CHANGELOG.md';
  import { LOCALE, language, tm } from './i18n.js';
  import { blocks } from './markdown.js';
  import { CHANGELOG, unseen } from './news.js';
  import { SUMMARY } from './newsummary.js';
  import { call } from './shared.svelte.js';
  // What changed in WikiManitas. The versions since the one you used before are open.
  // null: still loading.
  let open = $state.raw(null);
  let before = $state('');
  onMount(async () => {
    before = (await invoke('news').catch(() => null))?.before ?? '';
    const fresh = unseen(list, before);
    if (!fresh.length) before = '';
    open = fresh.length ? fresh : unseen(list, '');
    invoke('news_seen').catch(() => {});
  });
  const day = (d) => new Date(`${d}T12:00`).toLocaleDateString(LOCALE, { dateStyle: 'long' });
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
      </button>{:else}{p.text}{/if}{/each}{/snippet}

<section>
  <h2>What is new?</h2>
  {#if before}<p>Before this, you used version {before}.</p>{/if}
  <p><strong>{SUMMARY.version}</strong> {SUMMARY.lines.map((x) => tm(x)).join(' ')}</p>
  {#if language !== 'en'}<p class="muted">This list is only in English.</p>{/if}
  {#if open}
    {#each list as v (v.version)}<details open={open.includes(v.version)}>
        <summary>
          <strong>{v.version}</strong> <span class="muted">{v.date ? day(v.date) : 'Not released yet'}</span>
        </summary>
        <div lang="en" dir="ltr" translate="no">
          {#each blocks(v.text) as b}
            {#if b.kind === 'heading'}<h3>{@render line(b.parts)}</h3>
            {:else if b.kind === 'block'}<pre>{b.text}</pre>
            {:else if b.kind === 'list'}<ul>
                {#each b.items as i}<li style:margin-inline-start="{i.depth * 18}px">{@render line(i.parts)}</li>{/each}
              </ul>
            {:else}<p>{@render line(b.parts)}</p>{/if}
          {/each}
        </div>
      </details>{/each}
    <p>
      <button type="button" class="link" onclick={() => call('open_web', { url: CHANGELOG })}>View it on GitHub</button>
    </p>
  {/if}
</section>

<style>
  section {
    box-sizing: border-box;
    max-width: calc(80ch + 52px);
    padding: 20px 26px 24px;
    user-select: text;
    overflow-wrap: anywhere;
  }
  p {
    margin: 10px 0;
  }
  details {
    margin: 10px 0;
    padding: 8px 13px;
    border: 1px solid var(--edge);
    border-radius: 7px;
  }
  summary {
    cursor: pointer;
  }
  h3 {
    margin: 14px 0 6px;
    font-size: 15px;
  }
  ul {
    margin: 0;
    padding-inline-start: 22px;
  }
  li + li {
    margin-top: 7px;
  }
  pre {
    white-space: pre-wrap;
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
  .link {
    display: inline;
    text-align: start;
    user-select: text;
  }
</style>
