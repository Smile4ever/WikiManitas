<script>
  import { asis, tm } from './i18n.js';
  import { RECIPES } from './recipes.js';
  import { untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { aiOn, call } from './shared.svelte.js';
  import { wikiOrigin } from './preview.js';
  import { hostOf } from './wiki.js';
  import { isHandled, stored } from './handled.js';
  import { tabs, NAMES, choose, closetab, open, short, tabWiki } from './tabs.svelte.js';
  import { choices } from './Start.svelte';
  import { SECTIONS, view } from './Settings.svelte';
  import { itemIn } from './linkat.js';
  // Finds what is there: open tabs, parts of the app, unfinished work, settings and pages of the wiki. `done` closes the list.
  // `side`: the tabs are already in view at the side, so they only appear here when you search.
  // `asked`: a text to search for right away, from the menu for selected text. It can be more than a title, so then the search page of the wiki is there too.
  let { done, side = false, asked = '' } = $props();
  let text = $state(untrack(() => asked));
  let at = $state(0);
  let list = $state();
  const simple = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  const found = $derived(
    side && !text.trim()
      ? []
      : tabs.list.filter((t) => simple(`${t.name} ${NAMES[t.kind]} ${t.wiki}`).includes(simple(text.trim()))),
  );
  const title = $derived(text.trim());
  // Where you were, to go back there with Escape.
  const from = /** @type {HTMLElement | null} */ (document.activeElement);
  const wiki = tabWiki();
  let work = $state.raw([]);
  /** What you took off "Continue" on the start screen. It is not here either, until you search for it. */
  const handled = stored()[hostOf(wiki)] ?? {};
  /** How many proposals of the AI wait for each page: with a new one, the page comes back. The keys, `n` and `mark` are those of Start.svelte. */
  let proposals = $state.raw({});
  if (aiOn())
    invoke('chats', { wiki: hostOf(wiki) }).then(
      (r) => (proposals = Object.fromEntries(r.filter((x) => x.page).map((x) => [`p${x.name}`, x.open]))),
      () => {},
    );
  const isAway = (x) => isHandled(handled[x.key], { n: x.n ?? proposals[x.key], mark: x.mark });
  invoke('tasks', { wiki }).then(
    (r) =>
      (work = [
        ...work,
        ...r.map((t) => ({
          key: `t${t.id}`,
          n: t.counts.ready,
          name: t.name,
          what: NAMES.workbench,
          kind: 'workbench',
          s: { task: t.id },
        })),
      ]),
    () => {},
  );
  invoke('overview', { wiki }).then(
    (r) =>
      (work = [
        ...work,
        ...r.single.map((title, n) => ({
          key: `p${title}`,
          mark: r.marks[n],
          name: title,
          what: 'Unfinished',
          kind: 'page',
          s: { title },
        })),
      ]),
    () => {},
  );
  invoke('articles', { wiki }).then(
    (r) =>
      (work = [
        ...work,
        ...r
          .filter((x) => !x.placed)
          .map((x) => ({
            key: `a${x.id}`,
            mark: x.mark,
            name: x.title,
            what: NAMES.article,
            kind: 'article',
            s: { id: x.id },
          })),
      ]),
    () => {},
  );
  invoke('translations', { wiki }).then(
    (r) =>
      (work = [
        ...work,
        ...r
          .filter((x) => !x.placed)
          .map((x) => ({
            key: `v${x.id}`,
            mark: x.mark,
            name: x.title || x.source,
            what: NAMES.translation,
            kind: 'translation',
            s: { id: x.id },
          })),
      ]),
    () => {},
  );
  // These begin something new. That is for the start screen and the button for a new tab.
  const BEGIN = ['page', 'article', 'chat'];
  /** @type {{ name: string, what: string, kind: import('./tabs.svelte.js').Kind, section?: string, s?: Record<string, any> }[]} */
  const places = [
    ...choices()
      .filter(([kind]) => !BEGIN.includes(kind))
      .map(([kind, name, what]) => ({ name, what, kind })),
    { name: 'Ready-made tasks', what: NAMES.workbench, kind: 'workbench', s: { recipe: 'all' } },
    ...SECTIONS.map(([section, name]) => ({
      name,
      what: NAMES.settings,
      kind: /** @type {const} */ ('settings'),
      section,
    })),
  ];
  /** Only when you search for it. */
  const quiet = [
    ...choices()
      .filter(([kind]) => BEGIN.includes(kind))
      .map(([kind, name, what]) => ({ name, what, kind })),
    ...RECIPES.map((r) => ({ name: tm(r.name), what: NAMES.workbench, kind: 'workbench', s: { recipe: r.id } })),
    { name: NAMES.news, what: 'About WikiManitas', kind: 'news' },
    { name: NAMES.figures, what: NAMES.log, kind: 'figures' },
  ];
  // Pages of the wiki, while you type.
  let pages = $state.raw([]);
  $effect(() => {
    if (title.length < 2 || /^https?:/.test(title)) {
      pages = [];
      return;
    }
    let old = false;
    const h = setTimeout(
      () =>
        invoke('title_find', { wiki, text: title, space: 0 }).then(
          (r) => {
            if (!old) pages = r;
          },
          () => {},
        ),
      220,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  const isOpen = (x) =>
    tabs.list.some(
      (t) =>
        t.kind === x.kind &&
        (x.s
          ? x.s.task
            ? t.s.task === x.s.task
            : x.s.id
              ? t.s.id === x.s.id
              : t.name === x.name
          : !x.section && t.name === NAMES[t.kind]),
    );
  const rest = $derived.by(() => {
    if (!title)
      return side
        ? [...work.filter((x) => !isOpen(x) && !isAway(x)).slice(0, 5), ...places.filter((x) => !x.section)]
        : [];
    const q = simple(title),
      begins = (x) => (simple(x.name).startsWith(q) ? 0 : 1);
    const known = [...places, ...quiet, ...work]
      .filter((x) => simple(`${x.name} ${x.what}`).includes(q) && !isOpen(x))
      .sort((a, b) => begins(a) - begins(b))
      .slice(0, 8);
    const seen = [...found.map((t) => t.name), ...known.map((x) => x.name), title];
    return [
      ...known,
      itemIn(title)
        ? { name: itemIn(title), what: NAMES.item, kind: 'item', s: { id: itemIn(title) } }
        : { name: `Open page: ${title}`, what: '', kind: 'page', s: { title } },
      ...pages
        .filter((p) => !seen.includes(p))
        .slice(0, 8)
        .map((p) => ({ name: p, what: NAMES.page, kind: 'page', s: { title: p } })),
      ...(asked
        ? [
            {
              name: `Search in web browser: ${title}`,
              what: '',
              url: wikiOrigin(wiki) + asis('/w/index.php?title=Special:Search&search=') + encodeURIComponent(title),
            },
          ]
        : []),
    ];
  });
  const count = $derived(found.length + rest.length);
  const now = $derived(Math.min(at, count - 1));
  function pick(n) {
    const x = rest[n - found.length];
    if (!found[n] && !x) return;
    done();
    if (found[n]) {
      choose(found[n].id);
      return;
    }
    if (x.url) {
      call('open_web', { url: x.url });
      return;
    }
    if (x.section) view.section = x.section;
    // Only a page and your own work have a name of their own.
    if (x.s) open(x.kind, x.s, x.s.title ?? x.name);
    else open(x.kind);
  }
  function key(e) {
    if (!count && e.key !== 'Escape') return;
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      at = (now + (e.key === 'ArrowDown' ? 1 : -1) + count) % count;
      list.children[at]?.scrollIntoView({ block: 'nearest' });
    } else if (e.key === 'Enter') pick(now);
    else if (e.key === 'Escape') {
      done();
      from?.focus?.();
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<!-- With `autofocus`, Svelte leaves the keyboard with the button you clicked. -->
<input
  type="search"
  {@attach (el) => el.focus()}
  aria-label="Search tabs, tasks, settings and pages"
  placeholder="Search tabs, tasks, settings and pages"
  bind:value={text}
  oninput={() => (at = 0)}
  onkeydown={key}
/>
<ul bind:this={list}>
  {#each found as t, n (t.id)}
    <li class:now={n === now}>
      <button class="tabname" aria-current={t.id === tabs.active ? 'page' : undefined} onclick={() => pick(n)}>
        <span dir="auto">{t.name}</span>{#if t.name !== NAMES[t.kind]}<span class="muted">
            {NAMES[t.kind]}
          </span>{/if}{#if t.wiki}<span class="muted">{short(t.wiki)}</span>{/if}
      </button>{#if t.kind !== 'start'}<button class="close" aria-label="Close {t.name}" onclick={() => closetab(t.id)}>
          ×
        </button>{/if}
    </li>
  {/each}
  {#each rest as x, n}
    <li class:now={n + found.length === now}>
      <button class="tabname" onclick={() => pick(n + found.length)}>
        <span dir="auto">{x.name}</span><span class="muted">{x.what}</span>
      </button>
    </li>
  {/each}
</ul>
<!-- The arrow keys move through the list while the field keeps the keyboard. -->
<span class="hidden" role="status">
  {title || at ? (found[now]?.name ?? rest[now - found.length]?.name ?? '') : ''}
</span>

<style>
  input {
    width: 100%;
  }
  ul {
    margin: 6px 0 0;
    padding: 0;
    list-style: none;
    max-height: 44vh;
    overflow-y: auto;
  }
  li {
    display: flex;
    border-radius: 6px;
  }
  li:hover,
  .now {
    background: var(--choose);
  }
  li button {
    border: 0;
    background: none;
  }
  .tabname {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 10px;
    align-items: baseline;
    text-align: start;
  }
  .tabname[aria-current] span:first-child {
    font-weight: 600;
  }
  .tabname .muted {
    font-size: 13px;
  }
</style>
