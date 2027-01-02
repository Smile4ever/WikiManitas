<script>
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, untrack } from 'svelte';
  import { aiOn, shared, say, isSaveKey } from './shared.svelte.js';
  import WikiText from './WikiText.svelte';
  import Confirm from './Confirm.svelte';
  let { d = $bindable(), lang, ai } = $props();
  let check = $state([]);
  let open = $state(untrack(() => !d.checked));
  let saved = untrack(() => JSON.stringify([d.text, d.checked]));
  function save() {
    const now = JSON.stringify([d.text, d.checked]);
    if (now === saved) return;
    saved = now;
    invoke('translate_save', { part: d.id, text: d.text, checked: d.checked }).catch((e) => say(e, true));
  }
  $effect(() => {
    d.text;
    d.checked;
    const h = setTimeout(save, 400);
    return () => clearTimeout(h);
  });
  onDestroy(save);
  $effect(() => {
    const t = d.text;
    if (!t.trim() || !open) {
      check = [];
      return;
    }
    let old = false;
    const h = setTimeout(
      () =>
        invoke('translate_check', { source: d.source, text: t }).then((r) => {
          if (!old) check = r;
        }),
      350,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  function empty() {
    d.text = '';
    d.checked = false;
    d.notes = [];
    d.ai = false;
  }
  const rows = $derived(Math.min(26, Math.max(6, Math.round(d.source.length / 60))));
</script>

<svelte:window
  onkeydown={(e) => {
    if (isSaveKey(e)) save();
  }}
/>

<article>
  <header>
    <button class="headbutton" aria-expanded={open} onclick={() => (open = !open)}>
      <span aria-hidden="true">{open ? '▾' : '▸'}</span>
      {d.heading}
    </button>
    {#if d.ai}<span class="muted">AI draft</span>{/if}
    <span class="space"></span>
    <label class="checkrow">
      <input
        type="checkbox"
        bind:checked={d.checked}
        disabled={!d.text.trim()}
        onchange={() => {
          if (d.checked) open = false;
        }}
      /> Checked against the source
    </label>
  </header>
  {#if open}
    <div class="two">
      <div>
        <span class="muted">Source, with links to this wiki</span><WikiText
          readonly
          {rows}
          aria-label="Source of {d.heading}"
          value={d.source}
        />
      </div>
      <div>
        <span class="muted">Translation</span><WikiText
          {rows}
          aria-label="Translation of {d.heading}"
          {lang}
          dir={lang === 'nl' ? undefined : 'auto'}
          spellcheck="true"
          bind:value={d.text}
          oninput={() => (d.checked = false)}
        />
      </div>
    </div>
    <p class="row">
      {#if d.text.trim()}<Confirm label="Clear" yes={'Yes, clear'} action={empty} />
      {:else}{#if aiOn()}<button disabled={shared.busy} onclick={ai}>AI draft</button>{/if}<button
          onclick={() => (d.text = d.source)}
        >
          Copy the source and translate it myself
        </button>{/if}
    </p>
    {#if d.text.trim() && (check.length || d.notes.length)}<ul class="block caution">
        {#each [...check, ...d.notes] as m}<li>{tm(m)}</li>{/each}
      </ul>{/if}
  {/if}
</article>

<style>
  article {
    border-top: 1px solid var(--edge);
    margin-top: 16px;
    padding-top: 8px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: center;
    font-size: 14px;
  }
  .headbutton {
    border: 0;
    background: none;
    padding: 2px 0;
    font-weight: 650;
    font-size: 17px;
  }
  .space {
    flex: 1;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
    margin-top: 6px;
    font-size: 13px;
  }
  .two :global(.wikitext) {
    margin-top: 3px;
  }
  .two :global(.wikitext:has([readonly])) {
    background: var(--calm);
  }
  .row {
    display: flex;
    gap: 8px;
    margin-top: 8px;
    font-size: 14px;
  }
  ul {
    margin: 8px 0 0;
    padding-inline-start: 30px;
    font-size: 14px;
  }
  @container (max-width: 760px) {
    .two {
      grid-template-columns: 1fr;
    }
  }
</style>
