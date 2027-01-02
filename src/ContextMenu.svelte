<script>
  // The menu you get with a right-click: on a link, on selected text, on a tab, or on the toolbar. What is in it depends on `overlay.menu`.
  // Always there, also without a menu: it listens to the right-click and decides whether our menu or the ordinary one opens.
  import { isSpace } from './bar.js';
  import { beginChat } from './chats.svelte.js';
  import { switchExtension } from './extensions.svelte.js';
  import { fileIn, linkUnder, selectedUrl } from './linkat.js';
  import MenuIcon from './MenuIcon.svelte';
  import { replaceEverywhere } from './newtask.js';
  import { closePanel, overlay } from './overlay.svelte.js';
  import { PHONE } from './phone.js';
  import { findIn, projectOf, quoted, searchFor } from './selected.js';
  import { aiOn, call, say, shared } from './shared.svelte.js';
  import {
    NAMES,
    canMoveOut,
    canReopen,
    closeOthers,
    closetab,
    duplicate,
    isFavourite,
    moveOut,
    open,
    openInWindow,
    refresh,
    reopen,
    tabs,
    tabWiki,
    toggleFavourite,
  } from './tabs.svelte.js';
  import { menuClosed, screenMenu, showOptions } from './webext.svelte.js';
  import { hostOf } from './wiki.js';
  import { FIRST } from './window.js';
  // What is in the toolbar: `bar` has the names, `buttons` the buttons of extensions, and `fixed` the names that cannot go.
  // `turn` moves the tabs to the top or to the side, if `canTurn`.
  let { bar, buttons, fixed, wide, vertical, canTurn, turn } = $props();
  $effect(() => {
    if (!overlay.menu) menuClosed();
  });
  function customize() {
    overlay.menu = null;
    overlay.panel = '';
    shared.customizing = true;
  }
  /** The extension of the button that you right-clicked. */
  const clicked = $derived(overlay.menu?.bar?.startsWith('ext:') ? buttons[overlay.menu.bar]?.x : null);
  async function switchOff({ id, name }) {
    overlay.menu = null;
    try {
      await switchExtension(id, false);
      say(`${name} is switched off. You can switch it on again in Settings, under Extensions.`);
    } catch (e) {
      say(e, true);
    }
  }
  function takeOut() {
    const toolbar = bar.filter((id) => id !== overlay.menu.bar),
      toolbar_off = isSpace(overlay.menu.bar)
        ? shared.inst.toolbar_off
        : [...shared.inst.toolbar_off.filter((id) => id !== overlay.menu.bar), overlay.menu.bar];
    overlay.menu = null;
    Object.assign(shared.inst, { toolbar, toolbar_off });
    call('save_settings', { updated: { toolbar, toolbar_off } });
  }
  // With selected text, the ordinary menu (copy, paste) is more useful. Some systems select a word on a right click, so look before that.
  // A selected file name or address is the exception: then you can open it as well.
  let selected = '';
  function pointer(e) {
    if (overlay.menu && !e.target.closest?.('.menu')) overlay.menu = null;
    if (!e.target.closest?.('.panel, [aria-expanded], .mode')) closePanel();
    // A selection in a field only counts in that field.
    const f = e.target;
    selected = /^(TEXTAREA|INPUT)$/.test(f.tagName)
      ? f.value.slice(f.selectionStart ?? 0, f.selectionEnd ?? 0)
      : String(getSelection());
  }
  /** Right-click on a link in the text or on a page in a list, or where extensions have something. With Shift you get the ordinary menu. */
  function linkMenu(e) {
    if (e.defaultPrevented || e.shiftKey) return;
    const text = e.button === 2 ? selected : '',
      file = text && fileIn(text),
      link = file ? { ...file, copy: text } : text ? selectedUrl(text, linkUnder(e)) : linkUnder(e);
    const r = e.target.getBoundingClientRect(),
      at = {
        link,
        copy: '',
        from: e.target,
        ...(e.clientX || e.clientY ? { x: e.clientX, y: e.clientY } : { x: r.left, y: r.top }),
      };
    // What is in a field for a password is for nobody.
    const field = !!e.target.closest?.('textarea, input'),
      image = e.target.closest?.('img')?.src;
    // A right-click next to the selection takes it away in some systems; then there is nothing to copy.
    const chosen = String(getSelection());
    at.copy = e.target.type === 'password' ? '' : field ? text : e.button === 2 && !text ? '' : chosen;
    const more =
      shared.inst?.welcomed && e.target.closest?.('.screen') && e.target.type !== 'password'
        ? screenMenu({ link, text, field, image: /^https:/.test(image ?? '') ? image : '' }, at)
        : at;
    // In a field you may want to cut the address or paste over it.
    if (!more.items?.length && (field ? !link || (text && link.url) : !link && (PHONE || !at.copy))) {
      menuClosed();
      // The menu of the browser (back, save as, print) only helps where you can copy or paste.
      const typing = e.target.closest?.(
        'textarea, input:not([type=button], [type=submit], [type=checkbox], [type=radio]), [contenteditable]',
      );
      if (!typing && !image && !at.copy) e.preventDefault();
      return;
    }
    e.preventDefault();
    overlay.menu = more;
  }
  function copyText() {
    const { copy } = overlay.menu;
    overlay.menu = null;
    navigator.clipboard.writeText(copy).catch((e) => say(e, true));
  }
  /** The selected text itself, not the menu, goes to a search, a question or a rule. */
  function withText(what) {
    const { copy } = overlay.menu,
      wiki = tabWiki();
    overlay.menu = null;
    if (what === 'search') {
      overlay.asked = searchFor(copy);
      overlay.panel = 'tabs';
    } else if (what === 'ask') open('chat', { chat: beginChat(wiki, quoted(copy)) }, NAMES.chat, wiki);
    else replaceEverywhere(wiki, findIn(copy));
  }
  function follow(what) {
    const { link } = overlay.menu,
      wiki = link.wiki ?? tabWiki();
    overlay.menu = null;
    if (what === 'copy')
      navigator.clipboard.writeText(link.copy ?? link.file ?? link.url ?? `[[${link.title}]]`).then(
        () => say(link.file ? 'File name copied.' : 'Link copied.'),
        (e) => say(e, true),
      );
    else if (what === 'page') open('page', { title: link.title }, link.title, wiki);
    else if (what === 'window') openInWindow(link.title, wiki);
    else if (what === 'remind') {
      overlay.remembered = { title: link.title, wiki };
      overlay.panel = 'remind';
    } else if (link.url) call('open_web', { url: link.url });
    else call('open_wiki', { wiki, title: link.title, view: true });
  }
  /** Keeps the menu inside the window and puts the keyboard in it. */
  function place(el) {
    el.style.left = `${Math.max(4, Math.min(overlay.menu.x, innerWidth - el.offsetWidth - 4))}px`;
    el.style.top = `${Math.max(4, Math.min(overlay.menu.y, innerHeight - el.offsetHeight - 4))}px`;
    el.querySelector('button:enabled')?.focus();
  }
  function run(what) {
    const { id } = overlay.menu;
    overlay.menu = null;
    what(id);
  }
  function menuKey(e) {
    // Shortcuts keep working; other keys must not reach the screen behind the menu.
    if (e.ctrlKey || e.metaKey || e.altKey || /^F\d+$/.test(e.key)) {
      overlay.menu = null;
      return;
    }
    e.stopPropagation();
    const items = [...e.currentTarget.querySelectorAll('button:enabled')];
    const n = items.indexOf(document.activeElement);
    const to = { ArrowDown: n + 1, ArrowUp: n - 1, Home: 0, End: -1 }[e.key];
    if (to !== undefined) items.at(to % items.length).focus();
    else if (e.key === 'Escape' || e.key === 'Tab') {
      const { id, from } = overlay.menu;
      overlay.menu = null;
      (from ?? document.querySelector(`.tab[data-id="${id}"] .name`))?.focus();
    } else return;
    e.preventDefault();
  }
</script>

<svelte:window
  onpointerdown={pointer}
  oncontextmenu={linkMenu}
  onpreviewlink={(e) => (overlay.menu = e.detail)}
  onblur={() => (overlay.menu = null)}
  onresize={() => (overlay.menu = null)}
  onframepress={() => {
    overlay.menu = null;
    closePanel();
  }}
/>

{#if shared.inst?.welcomed && overlay.menu}
  {#key overlay.menu}<div
      class="menu"
      role="menu"
      tabindex="-1"
      aria-label={overlay.menu.link
        ? (overlay.menu.link.file ?? overlay.menu.link.url ?? overlay.menu.link.title)
        : (tabs.list.find((t) => t.id === overlay.menu.id)?.name ??
          overlay.menu.label ??
          overlay.menu.copy?.slice(0, 80))}
      onkeydown={menuKey}
      oncontextmenu={(e) => e.preventDefault()}
      {@attach place}
    >
      {#if overlay.menu.link}
        <span class="target" dir="auto">
          {overlay.menu.link.file ?? overlay.menu.link.url ?? overlay.menu.link.title}
        </span>
        {#if overlay.menu.link.title && !overlay.menu.link.other && !overlay.menu.link.file}<button
            role="menuitem"
            tabindex="-1"
            onclick={() => follow('page')}
          >
            Open link in new tab
          </button>
          {#if !PHONE}<button role="menuitem" tabindex="-1" onclick={() => follow('window')}>
              Open link in new window
            </button>{/if}
          <button role="menuitem" tabindex="-1" onclick={() => follow('remind')}>Remind me</button>{/if}
        <button role="menuitem" tabindex="-1" onclick={() => follow('browser')}>
          {overlay.menu.link.image
            ? 'Open image in my browser'
            : overlay.menu.link.file
              ? 'Open file in my browser'
              : 'Open link in web browser'}
        </button>
        <button role="menuitem" tabindex="-1" onclick={() => follow('copy')}>
          {overlay.menu.link.file ? 'Copy file name' : 'Copy link'}
        </button>
      {:else if overlay.menu.id}
        <button role="menuitem" tabindex="-1" onclick={() => run(refresh)}>Refresh</button>
        {#if overlay.menu.id !== tabs.list[0].id}<button role="menuitem" tabindex="-1" onclick={() => run(duplicate)}>
            Duplicate
          </button>
          {#if !PHONE && canMoveOut(tabs.list.find((t) => t.id === overlay.menu.id))}<button
              role="menuitem"
              tabindex="-1"
              onclick={() => run(moveOut)}
            >
              Move to new window
            </button>{/if}
          <button role="menuitem" tabindex="-1" onclick={() => run(toggleFavourite)}>
            {isFavourite(tabs.list.find((t) => t.id === overlay.menu.id))
              ? 'Remove from favourites'
              : 'Add to favourites'}
          </button>
          <button role="menuitem" tabindex="-1" onclick={() => run(closetab)}>Close</button>{/if}
        {#if tabs.list.some((t, n) => n && t.id !== overlay.menu.id)}<button
            role="menuitem"
            tabindex="-1"
            onclick={() => run(closeOthers)}
          >
            Close other tabs
          </button>{/if}
        {#if canReopen()}<button role="menuitem" tabindex="-1" onclick={() => run(reopen)}>
            Reopen closed tab
          </button>{/if}
        {#if wide}<button role="menuitem" tabindex="-1" class="apart" onclick={turn}>
            {vertical ? 'Tabs at the top' : 'Tabs at the side'}
          </button>{/if}
      {/if}
      {#if overlay.menu.copy && !overlay.menu.link?.file}<button role="menuitem" tabindex="-1" onclick={copyText}>
          Copy
        </button>
        {#if shared.inst?.welcomed && searchFor(overlay.menu.copy)}
          {#if !overlay.menu.link}<button role="menuitem" tabindex="-1" onclick={() => withText('search')}>
              Search {projectOf(hostOf(tabWiki()))}
            </button>{/if}
          {#if aiOn()}<button role="menuitem" tabindex="-1" onclick={() => withText('ask')}>
              Ask the AI about this
            </button>{/if}
          {#if findIn(overlay.menu.copy)}<button role="menuitem" tabindex="-1" onclick={() => withText('replace')}>
              Replace everywhere…
            </button>{/if}
        {/if}{/if}
      {#each overlay.menu.items ?? [] as item, n (n)}<button
          role="menuitem"
          tabindex="-1"
          class:apart={n ? item.apart : overlay.menu.link || overlay.menu.id || overlay.menu.copy}
          translate="no"
          dir="auto"
          title={item.from}
          onclick={(e) => {
            overlay.menu = null;
            item.run(e);
          }}
        >
          {#if item.icon}<img src={item.icon} alt="" width="16" height="16" />{/if}{item.title}
        </button>{/each}
      {#if overlay.menu.button?.page.options}<button
          role="menuitem"
          tabindex="-1"
          class:apart={overlay.menu.items.length > 0}
          onclick={() => {
            const x = overlay.menu.button;
            overlay.menu = null;
            showOptions(x);
          }}
        >
          <MenuIcon name="settings" />Settings
        </button>{/if}
      {#if overlay.menu.bar}
        {#if clicked}<button role="menuitem" tabindex="-1" onclick={() => switchOff(clicked)}>
            <MenuIcon name="off" />Switch off
          </button>{/if}
        {#if FIRST && overlay.menu.bar !== 'bar' && !fixed.includes(overlay.menu.bar)}<button
            role="menuitem"
            tabindex="-1"
            class:apart={overlay.menu.button}
            onclick={takeOut}
          >
            <MenuIcon name="remove" />Remove from toolbar
          </button>{/if}
        <!-- Another window does not know the buttons of extensions, and would lose their place. -->
        {#if FIRST}<button role="menuitem" tabindex="-1" onclick={customize}>
            <MenuIcon name="customize" />Customize toolbar
          </button>{/if}
        {#if canTurn}<button role="menuitem" tabindex="-1" class:apart={FIRST} onclick={turn}>
            <MenuIcon name={vertical ? 'top' : 'side'} />{vertical ? 'Tabs at the top' : 'Tabs at the side'}
          </button>{/if}
      {/if}
    </div>{/key}{/if}

<style>
  .menu {
    position: fixed;
    z-index: 10;
    display: grid;
    min-width: 150px;
    padding: 4px;
    background: var(--surface);
    border: 1px solid var(--edge);
    border-radius: 7px;
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.25);
    font-size: 14px;
  }
  .menu button {
    border: 0;
    background: none;
    text-align: start;
  }
  .menu button:has(> img, > :global(svg)) {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .menu img {
    flex: none;
  }
  .menu button:is(:hover, :focus) {
    background: var(--choose);
    outline: none;
  }
  .menu .apart {
    margin-top: 4px;
    border-top: 1px solid var(--edge);
    border-radius: 0;
  }
  .target {
    max-width: 340px;
    padding: 3px 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    font-size: 13px;
  }
</style>
