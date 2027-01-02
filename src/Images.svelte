<script>
  import { onMount, tick, untrack } from 'svelte';
  import { asis } from './i18n.js';
  import { call } from './shared.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  import { imageLink } from './phrases.js';
  import { languageOf } from './wiki.js';
  // Finds an image on Wikimedia Commons and puts it at the cursor.
  let { title, text, insert, close } = $props();
  const wiki = tabWiki();
  let search = $state(untrack(() => title.replace(/\s*\([^)]*\)$/, '')));
  let found = $state.raw(null);
  let next = $state(null);
  let busy = $state(false);
  let chosen = $state.raw(null);
  let caption = $state('');
  let input = $state();
  let captionField = $state();
  let box = $state();
  let height = 0;
  onMount(() => {
    input.focus();
    if (search.trim()) go();
  });
  async function go(from = 0) {
    if (!search.trim()) return;
    busy = true;
    if (!from) {
      found = null;
      chosen = null;
    }
    const r = await call('images_find', { wiki, text: search, from });
    busy = false;
    if (r) {
      const old = from ? found : [];
      found = [...old, ...r.images.filter((x) => !old.some((y) => y.name === x.name))];
      next = r.next;
    }
  }
  // One image takes the place of the results, so the caption is always in sight.
  async function choose(i) {
    height = box.scrollTop;
    chosen = i;
    caption = '';
    await tick();
    box.scrollTop = 0;
    captionField.focus();
  }
  async function back() {
    const n = found.indexOf(chosen);
    chosen = null;
    await tick();
    box.scrollTop = height;
    box.querySelectorAll('li button')[n]?.focus({ preventScroll: true });
  }
  const used = (i) => {
    const t = text.replaceAll('_', ' ');
    return t.includes(i.name);
  };
  function add(whole) {
    insert(whole ? imageLink(languageOf(wiki), chosen.name, caption.trim()) : asis(chosen.name));
    close();
  }
  const about = (i) => [i.year, i.author, i.license].filter(Boolean).join(' · ');
</script>

<section aria-label="Image" bind:this={box}>
  <form
    onsubmit={(e) => {
      e.preventDefault();
      go();
    }}
  >
    <label>Search on Wikimedia Commons<input type="search" bind:this={input} bind:value={search} /></label>
    <button disabled={busy || !search.trim()}>{busy ? 'Busy' : 'Find'}</button>
    <span class="space"></span><button type="button" onclick={close}>Close</button>
  </form>
  {#if chosen}
    <form
      class="chosen"
      onsubmit={(e) => {
        e.preventDefault();
        add(true);
      }}
    >
      <img src={chosen.thumb} alt="" />
      <div>
        <p>
          <strong translate="no">{chosen.name}</strong><br /><span translate="no">{chosen.description}</span><br /><span
            class="muted"
            translate="no"
          >
            {about(chosen)}
          </span>
        </p>
        <label>
          Caption<input bind:this={captionField} bind:value={caption} lang={languageOf(wiki)} spellcheck="true" />
        </label>
        <p class="row">
          <button class="main">Insert at the cursor</button><button type="button" onclick={() => add(false)}>
            Only the file name
          </button><button type="button" onclick={() => call('open_web', { url: chosen.page })}>
            View on Commons
          </button><button type="button" onclick={back}>Back to the results</button>
        </p>
      </div>
    </form>
  {:else if found}
    {#if !found.length}<p>Nothing found.</p>{/if}
    <ul>
      {#each found as i (i.name)}
        <li>
          <button onclick={() => choose(i)} title={asis(i.name)}>
            <img src={i.thumb} alt="" loading="lazy" /><span translate="no">
              {i.description || i.name}
            </span>{#if used(i)}<span class="muted">Already in the text</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
    {#if next && found.length}<p><button disabled={busy} onclick={() => go(next)}>Show more</button></p>{/if}
  {/if}
</section>

<style>
  section {
    flex: none;
    margin-top: 10px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
  }
  section {
    max-height: 38vh;
    overflow-y: auto;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  section label {
    width: 300px;
  }
  .space {
    flex: 1;
  }
  ul {
    list-style: none;
    margin: 10px 0 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
  }
  li button {
    width: 100%;
    height: 100%;
    padding: 5px;
    display: grid;
    align-content: start;
    gap: 4px;
    text-align: start;
    font-size: 12.5px;
    line-height: 1.35;
  }
  li span {
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    overflow: hidden;
  }
  img {
    width: 100%;
    height: 100px;
    object-fit: contain;
    background: light-dark(#fff, #2a3236);
    border-radius: 4px;
  }
  .chosen {
    margin-top: 10px;
    align-items: start;
    gap: 14px;
  }
  .chosen img {
    width: 200px;
    height: 150px;
  }
  .chosen > div {
    flex: 1 1 300px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .chosen label {
    width: auto;
    display: block;
    margin-top: 8px;
  }
  .chosen p:first-child {
    margin-top: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  p {
    margin-top: 8px;
  }
</style>
