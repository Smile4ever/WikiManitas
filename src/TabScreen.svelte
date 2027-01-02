<script>
  // The screen that belongs to the kind of a tab.
  import { overlay } from './overlay.svelte.js';
  import { say, shared } from './shared.svelte.js';
  import { shown } from './webext.svelte.js';
  import Article from './Article.svelte';
  import Assessment from './Assessment.svelte';
  import Chat from './Chat.svelte';
  import ExtensionPage from './ExtensionPage.svelte';
  import Figures from './Figures.svelte';
  import Five from './Five.svelte';
  import Iabot from './Iabot.svelte';
  import Item from './Item.svelte';
  import Links from './Links.svelte';
  import Log from './Log.svelte';
  import News from './News.svelte';
  import Sentences from './Sentences.svelte';
  import Settings from './Settings.svelte';
  import SinglePage from './SinglePage.svelte';
  import Start from './Start.svelte';
  import Talk from './Talk.svelte';
  import Translation from './Translation.svelte';
  import Trash from './Trash.svelte';
  import Vandalism from './Vandalism.svelte';
  import Versions from './Versions.svelte';
  import Watchlist from './Watchlist.svelte';
  import Wikidata from './Wikidata.svelte';
  import Workbench from './Workbench.svelte';
  // `stored` reads the settings again after you changed them.
  let { tab, stored } = $props();
</script>

{#if !tab || !shared.inst}<p></p>
{:else if tab.kind === 'start'}<Start {tab} />
{:else if tab.kind === 'workbench'}<Workbench {tab} />
{:else if tab.kind === 'vandalism'}<Vandalism {tab} />
{:else if tab.kind === 'watchlist'}<Watchlist {tab} />
{:else if tab.kind === 'talk'}<Talk {tab} />
{:else if tab.kind === 'five'}<Five {tab} />
{:else if tab.kind === 'links'}<Links {tab} />
{:else if tab.kind === 'page'}<SinglePage {tab} />
{:else if tab.kind === 'article'}<Article {tab} />
{:else if tab.kind === 'assessment'}<Assessment {tab} />
{:else if tab.kind === 'wikidata'}<Wikidata {tab} />
{:else if tab.kind === 'versions'}<Versions {tab} />
{:else if tab.kind === 'item'}<Item {tab} />
{:else if tab.kind === 'translation'}<Translation {tab} />
{:else if tab.kind === 'sentences'}<Sentences {tab} />
{:else if tab.kind === 'log'}<Log />
{:else if tab.kind === 'figures'}<Figures />
{:else if tab.kind === 'trash'}<Trash />
{:else if tab.kind === 'news'}<News />
{:else if tab.kind === 'iabot'}<Iabot
    {tab}
    covered={!!(overlay.menu || overlay.panel || shared.login || overlay.sizing || overlay.drag?.on || shown.page)}
  />
{:else if tab.kind === 'chat'}<Chat {tab} />
{:else if tab.kind === 'extension'}<ExtensionPage {tab} />
{:else}<Settings inst={shared.inst} {say} {stored} />{/if}
