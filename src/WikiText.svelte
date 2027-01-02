<script module>
  // The marks of every open field together; the browser keeps them per name for the whole document.
  const all = new Map();
  function mark(name, key, found) {
    if (!globalThis.CSS?.highlights) return;
    all.set(`${name}|${key}`, found);
    CSS.highlights.set(name, new Highlight(...[...all].filter(([k]) => k.startsWith(`${name}|`)).flatMap((x) => x[1])));
  }
  let count = 0;
</script>

<script>
  import { onDestroy, untrack } from 'svelte';
  import { fillLines, highlight, ranges } from './highlight.js';
  import { invoke } from '@tauri-apps/api/core';
  import { shared } from './shared.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  // The text field for wikitext. The colours are in a layer under it that shows the same text.
  // `marks`: places of what you are searching for, and of mistakes, as [[from, long], ...] for the text `about`.
  /** @type {{ value?: string, field?: HTMLTextAreaElement, grow?: boolean, marks?: any } & import('svelte/elements').HTMLTextareaAttributes} */
  let { value = $bindable(''), field = $bindable(), grow = false, marks, ...rest } = $props();
  const key = ++count;
  // Above this size typing would become slow.
  const MOST = 300_000;
  const coloured = $derived((shared.inst?.colours ?? true) && (value ?? '').length <= MOST);
  let box = $state();
  let shape = $state('');
  let lines = [];
  let shown = $state.raw(null);
  $effect(() => {
    if (!box) {
      lines = [];
      shown = null;
      return;
    }
    const next = highlight(value);
    fillLines(box, lines, next);
    lines = next;
    shown = value;
    box.scrollTop = field.scrollTop;
  });
  $effect(() => {
    for (const name of ['found', 'mistake'])
      mark(name, key, box && marks && shown === marks.about ? ranges(box, shown, marks[name] ?? []) : []);
  });
  onDestroy(() => {
    mark('found', key, []);
    mark('mistake', key, []);
  });
  // Titles while you type a link or template.
  const wiki = tabWiki();
  let offer = $state.raw(null);
  let chosen = $state(0);
  let spot = $state('');
  let timer;
  const typed = () => {
    const at = field.selectionStart;
    return (
      at === field.selectionEnd &&
      /(\[\[|\{\{)(?:([^[\]{}|#:\n]{1,30}):)?([^[\]{}|#:\n]{2,60})$/.exec(value.slice(Math.max(0, at - 94), at))
    );
  };
  // The namespaces worth suggesting in a link; files are nearly always on Commons.
  const CATEGORY = [
    'category',
    'categorie',
    ...(shared.inst?.wikis?.find((w) => w.host === wiki)?.cat ?? []).map((c) => c.toLowerCase()),
  ];
  const space = (m) =>
    m[1] === '{{' ? (m[2] ? -1 : 10) : !m[2] ? 0 : CATEGORY.includes(m[2].trim().toLowerCase()) ? 14 : -1;
  function suggest() {
    clearTimeout(timer);
    const m = typed();
    if (!m || space(m) < 0 || rest.readonly) {
      offer = null;
      return;
    }
    timer = setTimeout(async () => {
      const titles = await invoke('title_find', { wiki, text: m[3], space: space(m) }).catch(() => []);
      // You typed on in the meantime.
      if (typed()?.[0] !== m[0] || document.activeElement !== field) return;
      offer = titles.length ? { titles: titles.slice(0, 8), open: m[1], part: m[3], category: space(m) === 14 } : null;
      chosen = 0;
      if (offer) place(field.selectionStart - m[3].length);
    }, 180);
  }
  /** Under the start of the title, or above it if there is no room. Without colours at the bottom of the field. */
  function place(at) {
    const f = field.getBoundingClientRect();
    const r = box && shown === value ? ranges(box, shown, [[at, 1]])[0]?.getBoundingClientRect() : null;
    if (!r) {
      spot = 'inset-inline-start:14px;bottom:8px';
      return;
    }
    const left = Math.min(r.left - f.left, Math.max(0, f.width - 340));
    spot =
      window.innerHeight - r.bottom > 270
        ? `left:${left}px;top:${r.bottom - f.top + 3}px`
        : `left:${left}px;bottom:${f.bottom - r.top + 3}px`;
  }
  /** The field moved under the list, for instance because a note appeared above it. */
  function moved() {
    if (!offer) return;
    const at = field.selectionStart - offer.part.length;
    const f = field.getBoundingClientRect(),
      r = box && shown === value ? ranges(box, shown, [[at, 1]])[0]?.getBoundingClientRect() : null;
    if (r && (r.bottom < f.top || r.top > f.bottom)) offer = null;
    else place(at);
  }
  function take(title) {
    const { open, part, category } = offer,
      at = field.selectionStart;
    const end = open === '[[' ? ']]' : '}}';
    // Within a sentence a link starts with a small letter, as you typed it.
    const name =
      !category && part[0] === part[0].toLowerCase() && title[0].toLowerCase() === part[0]
        ? part[0] + title.slice(1)
        : title;
    const closed = value.slice(at, at + 2) === end;
    offer = null;
    field.focus();
    field.setSelectionRange(at - part.length, at);
    document.execCommand('insertText', false, name + (closed ? '' : end));
    const cursor = at - part.length + name.length + (open === '[[' ? 2 : 0);
    field.setSelectionRange(cursor, cursor);
    offer = null;
    clearTimeout(timer);
  }
  function onkeydown(e) {
    if (!offer || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey || e.isComposing) return;
    const n = offer.titles.length;
    if (e.key === 'ArrowDown') chosen = (chosen + 1) % n;
    else if (e.key === 'ArrowUp') chosen = (chosen + n - 1) % n;
    else if (e.key === 'Enter' || e.key === 'Tab') take(offer.titles[chosen]);
    else if (e.key === 'Escape') offer = null;
    else {
      if (e.key.startsWith('Arrow') || /^(Home|End)$/.test(e.key)) offer = null;
      return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
  onDestroy(() => clearTimeout(timer));
  const measure = () => {
    shape = `left:${field.offsetLeft + field.clientLeft}px;top:${field.offsetTop + field.clientTop}px;width:${field.clientWidth}px;height:${field.clientHeight}px`;
  };
  $effect(() => {
    if (!field) return;
    const w = new ResizeObserver(() =>
      untrack(() => {
        measure();
        moved();
      }),
    );
    w.observe(field);
    return () => w.disconnect();
  });
</script>

<div class="wikitext" class:grow class:coloured>
  {#if coloured}<div
      class="mono under"
      aria-hidden="true"
      translate="no"
      style={shape}
      dir={rest.dir}
      bind:this={box}
    ></div>{/if}
  <textarea
    class="mono"
    {...rest}
    bind:this={field}
    bind:value
    aria-autocomplete="list"
    aria-controls={offer ? `titles${key}` : undefined}
    aria-activedescendant={offer ? `title${key}-${chosen}` : undefined}
    oninput={(e) => {
      rest.oninput?.(e);
      suggest();
    }}
    {onkeydown}
    onblur={() => (offer = null)}
    onpointerdown={() => (offer = null)}
    onscroll={() => {
      if (box) {
        box.scrollTop = field.scrollTop;
        box.scrollLeft = field.scrollLeft;
      }
      moved();
    }}></textarea>
  {#if offer}
    <ul id="titles{key}" class="offer" role="listbox" aria-label="Matching titles" translate="no" style={spot}>
      {#each offer.titles as t, n}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id="title{key}-{n}"
          role="option"
          aria-selected={n === chosen}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => take(t)}
        >
          {t}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .wikitext {
    position: relative;
    margin-top: 12px;
    background: var(--surface);
    border-radius: 6px;
  }
  textarea {
    display: block;
    padding: 10px 13px;
    resize: vertical;
    overflow-y: scroll;
  }
  .offer {
    position: absolute;
    z-index: 5;
    min-width: 200px;
    max-width: 340px;
    margin: 0;
    padding: 4px;
    list-style: none;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--surface);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.18);
    font-size: 14px;
  }
  .offer li {
    padding: 4px 9px;
    border-radius: 5px;
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  .offer li:hover {
    background: var(--calm);
  }
  .offer li[aria-selected='true'] {
    background: var(--choose);
  }
  .grow {
    flex: 1 1 0;
    display: flex;
    min-height: 220px;
  }
  .grow textarea {
    flex: 1;
    min-height: 0;
    resize: none;
  }
  .coloured textarea {
    position: relative;
    background: transparent;
    color: transparent;
    caret-color: var(--text);
  }
  .coloured textarea::placeholder {
    color: var(--muted);
  }
  .coloured textarea::selection {
    color: var(--text);
    background: light-dark(#bcd9ee, #2f5870);
  }
  .under {
    position: absolute;
    padding: 10px 13px;
    overflow: hidden;
    pointer-events: none;
    white-space: pre-wrap;
    overflow-wrap: break-word;
  }
  .under :global(div) {
    min-height: 1lh;
  }
  .under :global(i) {
    font-style: normal;
  }
  .under :global(.t) {
    color: light-dark(#7d4300, #e8bd80);
  }
  .under :global(.p) {
    color: light-dark(#7a5a2e, #cdb48d);
  }
  .under :global(:is(.l, .x)) {
    color: light-dark(#0a5583, #8ec8ee);
  }
  .under :global(:is(.r, .g, .b)) {
    color: var(--muted);
  }
  .under :global(.c) {
    color: light-dark(#41663a, #a0c48e);
  }
  .under :global(.h) {
    color: light-dark(#6a2c7c, #d9adea);
  }
  :global(::highlight(found)) {
    background: light-dark(#ffe27a, #6b5600);
  }
  :global(::highlight(mistake)) {
    text-decoration: underline wavy light-dark(#c0301f, #ff9d8f);
    background: light-dark(#fbdcd6, #5a2a24);
  }
  /* The system chooses the colours: then only the field itself. */
  @media (forced-colors: active) {
    .under {
      display: none;
    }
    .coloured textarea {
      color: FieldText;
      background: Field;
    }
  }
</style>
