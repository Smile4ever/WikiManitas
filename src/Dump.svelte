<script>
  import { tabWiki } from './tabs.svelte.js';
  import { invoke } from '@tauri-apps/api/core';
  import { shared, runCommand, call, loadInst, say } from './shared.svelte.js';
  // With a task id this looks for pages for the list; without one it looks for outdated sentences.
  let { task = null, spaces = [0], ready } = $props();
  let path = $state(shared.inst?.dump_path ?? '');
  let v = $state({ contains: '', not: '', title: '', regex: false, casesensitive: false, redirects: false, max: 1000 });
  async function choose() {
    try { const p = await invoke('choose_dump'); if (p) { path = p; await loadInst(); } } catch (e) { say(e, true); }
  }
  async function find(e) {
    e.preventDefault();
    const ok = await runCommand('dump_search', { task, question: { ...$state.snapshot(v), path, spaces: task === null ? [0] : $state.snapshot(spaces) } });
    await loadInst();
    // After an error the form stays, so that you can correct it.
    if (ok) ready();
  }
</script>

<form onsubmit={find}>
  <label>Dump file<input bind:value={path} placeholder="nlwiki-…-pages-articles.xml.bz2" required /></label>
  <p class="row"><button type="button" onclick={choose}>Choose file</button> <button type="button" class="link" onclick={() => call('open_address', { what: 'dumps', wiki: tabWiki() })}>View Dutch Wikipedia dumps</button></p>
  {#if task !== null}
    <label>Text contains<input class="mono" bind:value={v.contains} /></label>
    <label>Text does not contain<input class="mono" bind:value={v.not} /></label>
  {/if}
  <label>{task === null ? 'Only titles with' : 'Title contains'}<input class="mono" bind:value={v.title} /></label>
  <label class="checkrow"><input type="checkbox" bind:checked={v.regex} /> Regular expressions</label>
  <label class="checkrow"><input type="checkbox" bind:checked={v.casesensitive} /> Case sensitive</label>
  {#if task !== null}<label class="checkrow"><input type="checkbox" bind:checked={v.redirects} /> Include redirects</label>{/if}
  <label>Find at most this many pages<input type="number" min="1" max="100000" bind:value={v.max} required /></label>
  <p><button class="main" disabled={shared.busy}>Search dump</button></p>
  <p class="muted">Choose a file with "pages-articles" in its name. No need to unpack it.</p>
</form>

<style>
  label { display: block; margin-top: 9px; }
  .checkrow { display: flex; margin-top: 5px; }
  p { margin-top: 9px; font-size: 14px; }
  .row { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; }
</style>
