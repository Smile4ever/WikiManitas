<script>
  // What belongs to you: your pages on the wiki of the visible tab, and the tabs you keep as favourites.
  import { asis } from './i18n.js';
  import { call } from './shared.svelte.js';
  import { hostOf } from './wiki.js';
  import {
    tabs,
    NAMES,
    active,
    open,
    tabWiki,
    short,
    canFavour,
    isFavourite,
    favour,
    unfavour,
    openFavourite,
  } from './tabs.svelte.js';
  import { view } from './Settings.svelte';
  let { account, done } = $props();
  const wiki = $derived(tabWiki());
  function go(what) {
    done();
    what();
  }
  /** To read, so in the browser: the app itself only opens a page to edit it. */
  const read = (title) => go(() => call('open_wiki', { wiki, title, view: true }));
  function manage() {
    view.section = 'accounts';
    go(() => open('settings'));
  }
</script>

<p class="who"><strong dir="auto">{account.name}</strong> <span class="muted">{hostOf(wiki)}</span></p>
<ul>
  <li>
    <button onclick={() => read(asis(`User:${account.name}`))}>
      <span>User page</span><span class="muted">Opens in your browser</span>
    </button>
  </li>
  <li>
    <button
      onclick={() =>
        go(() => open('talk', { title: asis(`User talk:${account.name}`) }, asis(`User talk:${account.name}`), wiki))}
    >
      Talk page
    </button>
  </li>
  <li>
    <button onclick={() => read(asis(`Special:Contributions/${account.name}`))}>
      <span>Contributions</span><span class="muted">Opens in your browser</span>
    </button>
  </li>
  <li><button onclick={() => go(() => open('watchlist'))}>Watchlist</button></li>
</ul>
{#if tabs.favourites.length || canFavour(active())}
  <h2>Favourites</h2>
  <ul>
    {#each tabs.favourites as f (f.key)}{@const name = f.name ?? NAMES[f.kind]}
      <li>
        <button onclick={() => go(() => openFavourite(f))}>
          <span class="name" dir="auto" title={name}>{name}</span>{#if f.name}<span class="muted">
              {NAMES[f.kind]}
            </span>{/if}{#if f.host && f.host !== hostOf('')}<span class="muted">{short(f.host)}</span>{/if}
        </button><button
          class="remove"
          aria-label="Remove {name} from favourites"
          title="Remove from favourites"
          onclick={() => unfavour(f.key)}
        >
          ×
        </button>
      </li>
    {/each}
    {#if canFavour(active()) && !isFavourite(active())}<li>
        <button class="muted" onclick={() => favour(active())}>Add this tab to favourites</button>
      </li>{/if}
  </ul>
{/if}
<ul class="last"><li><button onclick={manage}>Switch accounts or log out</button></li></ul>

<style>
  .who {
    margin: 4px 10px 8px;
    overflow-wrap: anywhere;
  }
  h2 {
    margin: 0;
    padding: 10px 10px 2px;
    border-top: 1px solid var(--edge);
    font-size: 13px;
  }
  ul {
    list-style: none;
    margin: 0 0 6px;
    padding: 0;
    font-size: 14px;
  }
  .last {
    margin: 0;
    padding-top: 6px;
    border-top: 1px solid var(--edge);
  }
  li {
    display: flex;
    border-radius: 6px;
  }
  li:hover {
    background: var(--choose);
  }
  li button {
    border: 0;
    background: none;
  }
  li button:first-child {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 10px;
    align-items: baseline;
    padding-inline: 10px;
    text-align: start;
    overflow-wrap: anywhere;
  }
  /* A long name is cut off, so that the label next to it stays whole. */
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name ~ .muted {
    flex: none;
  }
  li span.muted {
    font-size: 13px;
    overflow-wrap: normal;
  }
</style>
