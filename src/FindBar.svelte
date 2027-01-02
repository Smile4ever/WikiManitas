<script>
  // Find and replace in the text field.
  import { tick } from 'svelte';
  import { instead } from './findreplace.js';
  import { asis } from './i18n.js';
  import { searchText, taskWith } from './newtask.js';
  import { say } from './shared.svelte.js';
  // `write` and `select` change and select a piece of the text, see Toolbar.svelte.
  let { finder, field, text, wiki, write, select } = $props();
  let input = $state();
  /** Puts the keyboard in the first field. */
  export function focus() {
    input.focus();
    input.select();
  }
  function next(back = false) {
    if (!finder.hits.length) return;
    select(
      ...(back
        ? (finder.hits.findLast(([i]) => i < field.selectionStart) ?? finder.hits.at(-1))
        : (finder.hits.find(([i]) => i >= field.selectionEnd) ?? finder.hits[0])),
    );
  }
  const replacement = (hit) => (finder.regex ? instead(text, hit, finder.pattern, finder.door) : finder.door);
  function replace() {
    const h = finder.hits.find(([i, n]) => i === field.selectionStart && i + n === field.selectionEnd);
    if (h) write(h[0], h[0] + h[1], replacement(h));
    tick().then(() => next());
  }
  function all() {
    const n = finder.hits.length;
    let [out, from] = ['', 0];
    for (const h of finder.hits) {
      out += text.slice(from, h[0]) + replacement(h);
      from = h[0] + h[1];
    }
    write(0, text.length, out + text.slice(from));
    say(`Replaced ${n} times.`);
  }
  /** Makes a task with this rule, and a search for the pages. */
  async function elsewhere() {
    finder.making = true;
    const name = asis(`${finder.find.trim()} → ${finder.door.trim()}`).slice(0, 80);
    const search = finder.regex ? asis(`insource:/${finder.find.replaceAll('/', '\\/')}/`) : searchText(finder.find);
    // In this bar ^ and $ stand for the start and end of a line.
    await taskWith(
      wiki,
      name,
      {
        find: finder.regex && /[$^]/.test(finder.find) ? asis(`(?m)${finder.find}`) : finder.find,
        door: finder.door,
        regex: finder.regex,
        casesensitive: finder.exact,
      },
      search,
    );
    finder.making = false;
  }
  /** Escape closes the search bar and goes back to the text. */
  function escape(e) {
    if (e.key !== 'Escape') return;
    e.preventDefault();
    e.stopPropagation();
    finder.open = false;
    field.focus();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form
  class="help"
  onkeydown={escape}
  onsubmit={(e) => {
    e.preventDefault();
    next();
  }}
>
  <input
    aria-label="Search in text"
    placeholder="Find"
    bind:value={finder.find}
    bind:this={input}
    onkeydown={(e) => {
      if (e.key === 'Enter' && e.shiftKey) {
        e.preventDefault();
        next(true);
      }
    }}
  />
  <input aria-label="Replace in text with" placeholder="Replace with" bind:value={finder.door} />
  <button disabled={!finder.hits.length}>Next</button>
  <button type="button" disabled={!finder.hits.length} onclick={replace}>Replace</button>
  <button type="button" disabled={!finder.hits.length} onclick={all}>Replace all</button>
  <button
    type="button"
    disabled={finder.making || !finder.find.trim() || !finder.pattern}
    title="Makes a task with this rule"
    onclick={elsewhere}
  >
    On other pages too
  </button>
  <label class="checkrow"><input type="checkbox" bind:checked={finder.exact} /> Case sensitive</label>
  <label class="checkrow"><input type="checkbox" bind:checked={finder.regex} /> Regex</label>
  {#if finder.find && finder.pattern === undefined}<span class="error" role="status">
      This regular expression is not valid.
    </span>{:else}<span class="muted">{finder.find ? `Found: ${finder.hits.length}` : ''}</span>{/if}
</form>

<style>
  .help {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin-top: 10px;
    font-size: 14px;
  }
  .help input:not([type='checkbox']) {
    width: 200px;
  }
</style>
