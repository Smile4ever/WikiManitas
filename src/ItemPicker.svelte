<script>
  import { call } from './shared.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  // Searches an item or property on Wikidata; `chosen` is empty or { id, label, description }.
  let {
    label,
    chosen = $bindable(),
    begin = '',
    kind = 'item',
    placeholder = '',
    language = null,
    different = undefined,
  } = $props();
  const wiki = tabWiki();
  let text = $state('');
  let list = $state(null);
  let timer;
  async function find(t) {
    const r = t.trim() ? ((await call('wd_find', { wiki, text: t, kind, language })) ?? []) : null;
    if (t === text) list = r;
  }
  function ontype() {
    chosen = null;
    clearTimeout(timer);
    const t = text;
    timer = setTimeout(() => find(t), 300);
  }
  $effect(() => {
    if (begin && !chosen) {
      text = begin;
      find(begin);
    }
  });
  function choose(x) {
    chosen = x;
    list = null;
    text = '';
    different?.(x);
  }
</script>

{#if chosen}
  <p class="chosen">
    <span class="muted">{label}:</span> <strong>{chosen.label || chosen.id}</strong>
    <span class="muted">{chosen.description}</span>
    <button
      type="button"
      class="link"
      onclick={() => {
        chosen = null;
      }}
    >
      Change
    </button>
  </p>
{:else}
  <label>{label}<input bind:value={text} oninput={ontype} {placeholder} autocomplete="off" /></label>
  {#if list}<ul>
      {#each list as x}<li>
          <button type="button" onclick={() => choose(x)}>
            <strong>{x.label || x.id}</strong> <span class="muted">{x.description}</span>
          </button>
        </li>{:else}<li class="muted">Nothing found.</li>{/each}
    </ul>{/if}
{/if}

<style>
  .chosen {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 4px 0 0;
    padding: 0;
    max-height: 190px;
    overflow-y: auto;
    border: 1px solid var(--edge);
    border-radius: 6px;
    background: var(--surface);
  }
  li button {
    width: 100%;
    text-align: start;
    border: 0;
    border-radius: 0;
    padding: 4px 9px;
    font-size: 14px;
  }
  li button:hover {
    background: var(--choose);
  }
  li.muted {
    padding: 4px 9px;
  }
</style>
