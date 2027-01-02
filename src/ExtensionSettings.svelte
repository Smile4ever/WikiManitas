<script>
  import { invoke } from '@tauri-apps/api/core';
  import { asis, tm } from './i18n.js';
  import Confirm from './Confirm.svelte';
  import ExtensionCatalog from './ExtensionCatalog.svelte';
  import {
    extensionsChanged,
    installed,
    refresh,
    switchExtension,
    updateExtensions,
    WIKI_ACCOUNT,
  } from './extensions.svelte.js';
  import { loadInst, shared } from './shared.svelte.js';
  import { forget, forScreens, onlyWikis, showOptions } from './webext.svelte.js';
  import WikiScripts from './WikiScripts.svelte';
  // `call` runs something, and says what comes back or what went wrong.
  // Two pages of the settings: what is installed, and the catalog. `catalog` goes from the first to the second.
  let { part = 'installed', call, busy, open = false, catalog = undefined } = $props();
  const fromCatalog = $derived(part === 'catalog');
  const mine = $derived(installed.list.filter((x) => x.id !== WIKI_ACCOUNT));
  /** What you chose, from a file or from the catalog; nothing of it is installed yet. */
  let chosen = $state(null);
  // All those pictures are only drawn once you come here.
  let seen = $state(false);
  $effect(() => {
    if (open) seen = true;
  });
  const before = $derived(installed.list.find((x) => x.id === chosen?.id));
  /** The names of the websites that an extension may use, or nothing when that is every one. */
  const sites = (x) => {
    const all = x.page.net.map((p) => (p === '<all_urls>' ? '*' : p.split('/')[2]));
    return all.includes('*') ? '' : asis([...new Set(all.map((h) => h.replace(/^\*\./, '')))].join(', '));
  };
  const act = (f, again) =>
    call(async () => {
      try {
        return await f();
      } finally {
        await refresh();
        await extensionsChanged(again);
      }
    });
  const choose = () =>
    call(async () => {
      const x = await invoke('extension_choose');
      if (x) chosen = x;
      return '';
    });
  const download = (id) =>
    call(async () => {
      chosen = await invoke('extension_download', { id });
      return '';
    });
  const install = () =>
    act(async () => {
      const { id } = chosen;
      chosen = null;
      await invoke('extension_install', { id });
      return 'The extension is installed.';
    }, true);
  const change = (x, on) =>
    call(async () => {
      await switchExtension(x.id, on);
      return '';
    });
  const screens = (x, on) =>
    act(async () => {
      await invoke('extension_places', { id: x.id, screens: on });
      return '';
    });
  const keepUpdated = (on) =>
    call(async () => {
      await invoke('save_settings', { updated: { extensions_update: on } });
      await loadInst();
      await updateExtensions();
      return 'Settings saved.';
    });
  /** The newer version that waits for you, because it may do more. */
  const waiting = (x) => installed.waiting.find((w) => w.id === x.id && w.version !== x.version)?.version;
  const remove = (x) =>
    act(async () => {
      await invoke('extension_remove', { id: x.id });
      await refresh();
      await forget(x);
      return 'Deleted.';
    });
</script>

{#snippet about(x)}
  {#if x.description}<p dir="auto" translate="no">{x.description}</p>{/if}
  <!-- What matters most: where the text of a page can go. -->
  <p class="sends">
    {#if !x.page?.net.length}It does not use the internet itself.{:else if onlyWikis(x)}It only gets data from Wikipedia
      and its sister projects.{:else if sites(x)}It can send the text of the page to: {sites(x)}{:else}It can send the
      text of the page to every website.{/if}
  </p>
  {#if x.page?.userscript}<p class="sends">
      On your watchlist it can mark a change as patrolled or thank its author, when you press a key. Everybody can see
      that.
    </p>{/if}
  <details>
    <summary>What else it may do</summary>
    <ul>
      {#if x.page}<li>Works in previews: it sees the page, and what you click and type there</li>
        {#if x.permissions.includes('contextMenus') && !x.page.userscript}<li>
            In a text field, it gets the selected text when you choose something of it in the menu of a right-click
          </li>{/if}{#if x.permissions.includes('tabs')}<li>
            Opens and closes tabs, and opens links in your browser
          </li>{/if}{#if x.page.sidebar}<li>
            Shows a panel beside the page
          </li>{/if}{#if x.permissions.includes('cookies')}<li>
            Lets you log in at a website, in a window of WikiManitas, and uses that login. It never gets your login at
            Wikipedia.
          </li>{/if}{#if x.page.sources.length}<li>
            Contains files that were downloaded from: {asis(x.page.sources.join(', '))}
          </li>{/if}{#if x.permissions.includes('userScripts')}<li>
            Can run scripts on the page that are not in its package, such as user scripts that you add to it
          </li>{/if}{#if x.page.action || x.permissions.includes('contextMenus')}<li>
            Adds a button at the top, or items to the menu of a right-click
          </li>{/if}
      {:else if x.permissions.includes('page.read')}<li>Reads the page you use it on</li>{:else}<li>
          Reads only what you select
        </li>{/if}
      {#if x.permissions.includes('page.propose')}<li>Proposes changes, which you see before you publish</li>{/if}
      {#if x.permissions.includes('storage')}<li>Remembers its own data on this computer</li>{/if}
    </ul>
  </details>
{/snippet}

{#snippet review()}
  {@render about(chosen)}
  {#if chosen.ignored.length}<p class="muted">
      WikiManitas does not use this part of it: <span translate="no">{chosen.ignored.join(', ')}</span>
    </p>{/if}
  {#if !fromCatalog}<p>
      WikiManitas does not check who made it. Only install an extension from somebody you trust.
    </p>{/if}
  <p class="row">
    <button type="button" class="main" disabled={busy} onclick={install}>Install and allow</button>
    <button type="button" onclick={() => (chosen = null)}>Cancel</button>
  </p>
{/snippet}

{#if fromCatalog}
  {#if seen}<ExtensionCatalog choose={download} {chosen} {review} {busy} />{/if}
{:else}
  <p class="muted">
    An extension adds buttons and checks to the editor, or works in previews. It cannot publish, log in or open your
    files. Some extensions for Firefox and some user scripts work too.
  </p>
  {#if mine.length}<label class="checkrow">
      <input
        type="checkbox"
        checked={shared.inst?.extensions_update}
        disabled={busy}
        onchange={(e) => keepUpdated(e.currentTarget.checked)}
      />
      <span>
        Update extensions from the catalog by itself <span class="muted">
          Once a day. If a new version may do more than the one you have, the app asks you first.
        </span>
      </span>
    </label>{/if}
  {#each mine as x (x.id)}
    <section aria-label={x.name ?? x.id}>
      <p class="top">
        {#if x.icon}<img src={x.icon} alt="" width="32" height="32" />{/if}<strong translate="no">
          {x.name ?? x.id}
        </strong> <span class="muted" translate="no">{x.version ?? ''}</span><span class="space"></span>
        <label class="checkrow">
          <input
            type="checkbox"
            checked={x.on}
            disabled={busy}
            onchange={(e) => change(x, e.currentTarget.checked)}
            aria-label="Use {x.name ?? x.id}"
          /> In use
        </label>
        <Confirm
          label="Remove"
          yes="Yes, remove it"
          note="What it remembered is deleted too."
          disabled={busy}
          action={() => remove(x)}
        />
      </p>
      {#if waiting(x) && chosen?.id !== x.id}<p class="newer" role="status">
          <span>Version {waiting(x)} may do more than the one you have. Read what it may do before you update.</span>
          <button type="button" disabled={busy} aria-label="Update {x.name}" onclick={() => download(x.id)}>
            Update
          </button>
        </p>{/if}
      {#if x.problem}<p class="error">{tm(x.problem)}</p>{:else}{@render about(x)}{#if x.on && x.page?.options}<p>
            <button type="button" onclick={() => showOptions(x)}>Settings</button>
          </p>{/if}
        {#if x.page && forScreens(x)}<label class="checkrow screens">
            <input
              type="checkbox"
              checked={x.places.includes('screens')}
              disabled={busy}
              onchange={(e) => screens(x, e.currentTarget.checked)}
            />
            <span>
              Also on other screens of the app <span class="muted">
                It notices what you click and press there, but does not see the screen or what you type.
              </span>
            </span>
          </label>{/if}{/if}
      {#if x.log}<details>
          <summary>What it wrote the last time</summary>
          <pre translate="no" dir="ltr">{x.log}</pre>
        </details>{/if}
    </section>
  {/each}
  {#if chosen}
    <section class="chosen" aria-label={chosen.name}>
      <p class="top">
        {#if chosen.icon}<img src={chosen.icon} alt="" width="32" height="32" />{/if}<strong translate="no">
          {chosen.name}
        </strong>
        <span class="muted" translate="no">
          {asis(
            [before && !before.problem ? `${before.version} → ${chosen.version}` : chosen.version, chosen.author]
              .filter(Boolean)
              .join(' · '),
          )}
        </span>
      </p>
      {@render review()}
    </section>
  {:else}<p class="file">
      <button type="button" class="main" onclick={catalog}>Catalog</button>
      <button type="button" disabled={busy} onclick={choose}>Install from a file</button>
    </p>{/if}
  <WikiScripts {call} {busy} />
{/if}

<style>
  section {
    margin-top: 12px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
  }
  .chosen {
    background: var(--calm);
  }
  .top {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    align-items: center;
    margin: 0;
  }
  img {
    object-fit: contain;
  }
  .space {
    flex: 1;
  }
  .checkrow {
    display: flex;
    gap: 7px;
    align-items: center;
  }
  .newer {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    align-items: center;
    padding: 6px 11px;
    border-radius: 6px;
    background: var(--warning);
  }
  .newer span {
    flex: 1 1 240px;
  }
  .screens {
    align-items: start;
    margin-top: 10px;
    font-size: 14px;
  }
  .sends {
    font-weight: 600;
  }
  p {
    margin: 6px 0 0;
    font-size: 14px;
  }
  ul {
    margin: 6px 0 0;
    padding-inline-start: 20px;
    font-size: 14px;
  }
  details {
    margin-top: 8px;
    font-size: 14px;
  }
  pre {
    max-height: 200px;
    overflow: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: 12.5px;
  }
  .file {
    margin-top: 16px;
  }
</style>
