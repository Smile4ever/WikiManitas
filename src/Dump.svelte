<script>
  import { invoke } from '@tauri-apps/api/core';
  import { tabWiki } from './tabs.svelte.js';
  import { shared, runCommand, call, loadInst, say } from './shared.svelte.js';
  // With a task id this looks for pages for the list; without one it looks for outdated sentences.
  let { wiki = tabWiki(), task = null, spaces = [0], ready, edits = false, stored = undefined } = $props();
  let path = $state(shared.inst?.dump_path ?? '');
  let v = $state({
    contains: '',
    not: '',
    title: '',
    regex: false,
    casesensitive: false,
    redirects: false,
    max: 1000,
    title_not: '',
    from: '',
    until: '',
    min_chars: 0,
    max_chars: 0,
    min_links: 0,
    max_links: 0,
    min_words: 0,
    max_words: 0,
    no_comments: false,
    start: '',
    changed: false,
  });
  const SIZES = [
    ['min_chars', 'At least characters'],
    ['max_chars', 'At most characters'],
    ['min_words', 'At least words'],
    ['max_words', 'At most words'],
    ['min_links', 'At least links'],
    ['max_links', 'At most links'],
  ];
  async function choose() {
    try {
      const p = await invoke('choose_dump');
      if (p) {
        path = p;
        await loadInst();
      }
    } catch (e) {
      say(e, true);
    }
  }
  async function find(e) {
    e.preventDefault();
    // The search works with the edits as they are saved.
    if (v.changed && !(await stored())) return;
    const ok = await runCommand('dump_search', {
      wiki,
      task,
      question: { ...$state.snapshot(v), path, spaces: task === null ? [0] : $state.snapshot(spaces) },
    });
    await loadInst();
    // After an error the form stays, so that you can correct it.
    if (ok) ready();
  }
</script>

<form onsubmit={find}>
  <label>Dump file<input bind:value={path} placeholder="enwiki-…-pages-articles.xml.bz2" required /></label>
  <p class="row">
    <button type="button" onclick={choose}>Choose file</button>
    <button type="button" class="link" onclick={() => call('open_address', { what: 'dumps', wiki })}>
      View the dumps of this wiki
    </button>
  </p>
  {#if task !== null}
    <label>Text contains<input class="mono" bind:value={v.contains} /></label>
    <label>Text does not contain<input class="mono" bind:value={v.not} /></label>
  {/if}
  <label>{task === null ? 'Only titles with' : 'Title contains'}<input class="mono" bind:value={v.title} /></label>
  <label class="checkrow"><input type="checkbox" bind:checked={v.regex} /> Regular expressions</label>
  <label class="checkrow"><input type="checkbox" bind:checked={v.casesensitive} /> Case sensitive</label>
  {#if task !== null}<label class="checkrow">
      <input type="checkbox" bind:checked={v.redirects} /> Include redirects
    </label>
    <label class="checkrow"><input type="checkbox" bind:checked={v.no_comments} /> Ignore comments in the text</label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={v.changed} disabled={!edits} /> Only pages that this task would change
    </label>
    <details>
      <summary>More conditions</summary>
      <label>Title does not contain<input class="mono" bind:value={v.title_not} /></label>
      <label>Start at this title<input bind:value={v.start} /></label>
      <div class="two">
        <label>Last edited from<input type="date" bind:value={v.from} /></label><label>
          Last edited until<input type="date" bind:value={v.until} />
        </label>
        {#each SIZES as [k, name]}<label>{name}<input type="number" min="0" bind:value={v[k]} required /></label>{/each}
      </div>
      <p class="muted">Zero means no limit.</p>
    </details>
  {/if}
  <label>Find at most this many pages<input type="number" min="1" max="100000" bind:value={v.max} required /></label>
  <p><button class="main" disabled={shared.busy}>Search dump</button></p>
  <p class="muted">Choose a file with "pages-articles" in its name. No need to unpack it.</p>
</form>

<style>
  label {
    display: block;
    margin-top: 9px;
  }
  .checkrow {
    display: flex;
    margin-top: 5px;
  }
  details {
    margin-top: 10px;
  }
  summary {
    cursor: pointer;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0 14px;
  }
  p {
    margin-top: 9px;
    font-size: 14px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    align-items: center;
  }
</style>
