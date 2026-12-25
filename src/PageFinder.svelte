<script>
  import { nl } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { untrack } from 'svelte';
  import { shared, say } from './shared.svelte.js';
  import TitleInput from './TitleInput.svelte';
  // Suggests pages for someone who has no titles at hand, and adds them to `text`, one per line.
  let { wiki = '', text = $bindable(''), deadLinks = false, category = true } = $props();
  const DEAD = { 'nl.wikipedia.org': nl('Template:Dode link'), 'en.wikipedia.org': nl('Template:Dead link'), 'de.wikipedia.org': nl('Template:Toter Link'), 'fr.wikipedia.org': nl('Template:Lien brisé'), 'es.wikipedia.org': nl('Template:Enlace roto'), 'pt.wikipedia.org': nl('Template:Ligação inativa'), 'ru.wikipedia.org': nl('Template:Недоступная ссылка'), 'it.wikipedia.org': nl('Template:Collegamento interrotto'), 'pl.wikipedia.org': nl('Template:Martwy link'), 'sv.wikipedia.org': nl('Template:Död länk'), 'ja.wikipedia.org': nl('Template:リンク切れ'), 'zh.wikipedia.org': nl('Template:Dead link'), 'ar.wikipedia.org': nl('Template:وصلة مكسورة'), 'id.wikipedia.org': nl('Template:Pranala mati') };
  const host = untrack(() => wiki || (URL.canParse(shared.inst?.api_url ?? '') ? new URL(shared.inst.api_url).host : ''));
  // Kind, name, label of the text field, example, and whether to draw at random from what is found.
  const WAYS = untrack(() => [
    ...(deadLinks && DEAD[host] ? [['template', 'Already marked with a dead link', '', '', true]] : []),
    ['random', 'Random articles', '', '', false],
    ['search', 'About a subject', 'Subject', 'For example bridges in London', false],
    ...(category ? [['category', 'From a category and its subcategories', 'Name of the category', '', true]] : []),
    ['contributions', 'Pages I edited recently', '', '', false],
    ['watchlist', 'My watchlist', '', '', true],
  ]);
  let kind = $state(untrack(() => WAYS[0][0]));
  let value = $state('');
  let count = $state(10);
  const way = $derived(WAYS.find((w) => w[0] === kind));
  function shuffle(a) {
    for (let i = a.length - 1; i > 0; i--) { const k = Math.floor(Math.random() * (i + 1)); [a[i], a[k]] = [a[k], a[i]]; }
    return a;
  }
  async function suggest(e) {
    e.preventDefault();
    if (shared.busy) return;
    shared.busy = true; shared.progress = null; say('');
    try {
      const found = await invoke('list_suggest', { wiki, kind, value: kind === 'template' ? DEAD[host] : value });
      const have = text.split('\n').map((t) => t.trim()).filter(Boolean);
      const fresh = found.filter((t) => !have.includes(t));
      const chosen = (way[4] ? shuffle(fresh) : fresh).slice(0, count);
      if (chosen.length) text = [...have, ...chosen].join('\n');
      say(chosen.length ? `${chosen.length} pages added to the list. Remove what you do not need.` : 'No new pages found. Try another way.');
    } catch (x) { say(x, true); }
    finally { shared.busy = false; shared.progress = null; }
  }
</script>

<form onsubmit={suggest}>
  <label class="wide">How do you want to choose?<select bind:value={kind}>{#each WAYS as [k, n]}<option value={k}>{n}</option>{/each}</select></label>
  {#if way[2]}<label class="wide">{way[2]}{#if kind === 'category'}<TitleInput bind:value {wiki} space={14} required />{:else}<input bind:value placeholder={way[3]} required />{/if}</label>{/if}
  <label class="number">How many pages?<input type="number" min="1" max="200" bind:value={count} required /></label>
  <button disabled={shared.busy}>Suggest pages</button>
</form>

<style>
  form { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
  .wide { flex: 1 1 200px; }
  .number { flex: 0 1 130px; }
</style>
