<script>
  import { invoke } from '@tauri-apps/api/core';
  import { untrack } from 'svelte';
  import { loadInst, say } from './shared.svelte.js';
  // Where to look for outdated sentences on one wiki, and by which words. Settings has the same fields for the default wiki.
  let { wiki, choice, ready } = $props();
  let cats = $state(untrack(() => choice.categories.join('\n')));
  let words = $state(untrack(() => choice.words.join('\n')));
  let depth = $state(untrack(() => choice.depth));
  let busy = $state(false);
  const rows = (s) =>
    s
      .split('\n')
      .map((x) => x.trim())
      .filter(Boolean);
  async function save(e) {
    e.preventDefault();
    busy = true;
    try {
      await invoke('sentence_choice_save', { wiki, choice: { categories: rows(cats), depth, words: rows(words) } });
      await loadInst();
      say('Settings saved.');
      await ready();
    } catch (x) {
      say(x, true);
    }
    busy = false;
  }
</script>

<form onsubmit={save}>
  <label>Categories, one per line<textarea rows="3" dir="auto" bind:value={cats}></textarea></label>
  <label>Subcategory levels<input type="number" min="0" max="5" bind:value={depth} required /></label>
  <label>Signal words, one per line<textarea rows="6" dir="auto" bind:value={words}></textarea></label>
  <p><button class="main" disabled={busy}>Save</button></p>
</form>

<style>
  label {
    display: block;
    margin-top: 9px;
  }
  p {
    margin-top: 9px;
  }
</style>
