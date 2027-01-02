<script>
  import { listen } from '@tauri-apps/api/event';
  import { onMount, untrack } from 'svelte';
  import { call, countVersions, loadInst, say, shared } from './shared.svelte.js';
  import { LOCALE } from './i18n.js';
  import { runLong } from './assess.js';
  import { open } from './tabs.svelte.js';
  import ItemPicker from './ItemPicker.svelte';
  import OpenUrl from './OpenUrl.svelte';
  // New versions of software from Tweakers Downloads, next to what Wikidata has. Each one is saved after a click.
  let { tab } = $props();
  const wiki = untrack(() => tab.wiki);
  /** The core keeps the list, also for the next time. */
  let rows = $state(null);
  let looked = $state(0);
  /** In seconds, as in versions.rs: once a day, a little earlier so that it can be at the same hour. */
  const AGAIN = 20 * 3600;
  const moment = (s) => new Date(s * 1000).toLocaleString(LOCALE, { dateStyle: 'medium', timeStyle: 'short' });
  const WHY = {
    there: 'Already on Wikidata',
    older: 'Wikidata has a newer version',
    several: 'Several current versions: add it in the item itself',
    trial: 'Not a finished version',
    unclear: 'More than one version in the title',
  };
  let busy = $state('');
  const test = $derived(!!shared.inst?.testmode);
  const fresh = $derived((rows ?? []).filter((r) => r.state === 'new'));
  const unknown = $derived((rows ?? []).filter((r) => r.state === 'unknown'));
  const rest = $derived((rows ?? []).filter((r) => WHY[r.state]));
  const now = new Date(),
    today = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`;
  const day = (d) => (d ? new Date(`${d}T12:00`).toLocaleDateString(LOCALE, { dateStyle: 'medium' }) : '');
  async function load() {
    const r = await runLong('versions_list', { wiki });
    if (r) {
      rows = r;
      looked = Date.now() / 1000;
      countVersions();
    }
  }
  async function saved() {
    const s = await call('versions_saved');
    if (!s?.looked || s.looked <= looked) return;
    // What you typed stays, unless the version was saved by now.
    const old = rows ?? [];
    rows = s.rows.map(
      (r) => old.find((o) => o.article.url === r.article.url && o.state === r.state && o.item?.id === r.item?.id) ?? r,
    );
    looked = s.looked;
  }
  onMount(() => {
    saved();
    // A scheduled task looked again.
    const over = listen('schedule-over', () => {
      looked = 0;
      saved();
    });
    return () => over.then((f) => f());
  });
  async function daily(e) {
    const on = e.currentTarget.checked;
    await call('save_settings', { updated: { versions_daily: on } });
    await loadInst();
    if (on && !rows) load();
  }
  const undated = $derived(fresh.filter((r) => !r.released && !r.looked));
  // The app looks for each day once by itself, as soon as nothing else is running.
  const waiting = $derived(undated.filter((r) => !r.tried));
  $effect(() => {
    if (waiting.length && !shared.busy) untrack(() => days(waiting, true));
  });
  async function days(list, quiet = false) {
    for (const r of list) r.tried = true;
    const found = await runLong(
      'versions_released',
      {
        asks: list.map((r) => ({
          article: r.article.url,
          written: r.article.day,
          version: r.version.trim(),
          repo: r.item.repo,
        })),
      },
      quiet,
    );
    if (!found) {
      if (quiet) setTimeout(() => again(list), 30_000);
      return;
    }
    list.forEach((r, i) => {
      // What you typed in the meantime stays.
      if (found[i]) {
        r.maker = found[i];
        r.released ||= found[i].day;
      }
      r.looked = !!found[i];
    });
    if (!quiet && found.every((x) => !x?.day)) say('No day of release found.');
  }
  /** Another window was busy, maybe with the same list: take over what it found, and look for the rest. */
  async function again(list) {
    const s = await call('versions_saved');
    for (const r of list) {
      const o = s?.rows.find((x) => x.article.url === r.article.url);
      if (o) {
        r.maker ??= o.maker;
        r.released ||= o.released;
        r.tried = o.tried;
      }
    }
  }
  async function pick(r, id) {
    busy = r.article.url;
    const l = await call('versions_item', { wiki, name: r.name, version: r.version, id, article: r.article.url });
    busy = '';
    if (l) {
      Object.assign(r, l, { other: false, looked: false, maker: null, released: '' });
      countVersions();
    }
  }
  async function save(r) {
    busy = r.article.url;
    const version = r.version.trim();
    const m = await call('versions_add', {
      wiki,
      id: r.item.id,
      version,
      released: r.released,
      url: r.article.url,
      title: r.article.title,
      written: r.article.day,
      maker: r.maker?.url ?? '',
      makerTitle: r.maker?.title ?? '',
    });
    busy = '';
    if (!m) return;
    say(m);
    if (!test) {
      r.state = 'there';
      r.item.now = [version];
      countVersions();
    }
  }
</script>

{#snippet item(r)}<button class="link" onclick={() => open('item', { id: r.item.id }, r.item.label || r.item.id, wiki)}>
    <bdi>{r.item.label || r.item.id}</bdi>
  </button> <span class="muted">{r.item.description}</span>{/snippet}
{#snippet current(r)}{#if r.item.now.length}On Wikidata: <bdi>{r.item.now.join(', ')}</bdi>{:else}No version on Wikidata
    yet{/if}{/snippet}
{#snippet source(r)}<span class="source">
    {#if r.article.day}<span class="muted">Tweakers, {day(r.article.day)}</span>{/if}
    <OpenUrl url={r.article.url} />
  </span>{/snippet}
{#snippet choose(r)}<div class="pick">
    <ItemPicker label="Item on Wikidata" begin={r.name} different={(x) => pick(r, x.id)} />
  </div>{/snippet}

<section>
  <h2>Software versions</h2>
  <p class="muted intro">
    Tweakers, a Dutch website, writes about new versions of software every day. The app compares the latest ones with
    Wikidata. You check each one and save it, with the article as its source.
  </p>
  <p>
    <button class="main" disabled={shared.busy} onclick={load}>
      {shared.busy ? 'Searching' : rows ? 'Search again' : 'Find new versions'}
    </button>
    {#if looked}<span class="muted">Last looked: {moment(looked)}</span>{/if}
  </p>
  <p>
    <label class="checkrow">
      <input type="checkbox" checked={shared.inst?.versions_daily} onchange={daily} /> Look once a day while the app is open,
      and show on the start screen what is new
    </label>{#if shared.inst?.versions_daily && looked}<span class="muted">
        Looks again by itself from {moment(looked + AGAIN)}.
      </span>{/if}
  </p>
  {#if rows}
    <h3>Newer than on Wikidata ({fresh.length})</h3>
    {#if !fresh.length}<p>Nothing found.</p>
    {:else}<p class="muted">
        Is it the right program? The app looks for the day of the release at the source that Tweakers links to, often
        GitHub. For that it may open the articles in a window. If that window asks for your privacy choice, make it
        there, and the app goes on by itself.
      </p>
      {#if undated.length}<p>
          <button disabled={shared.busy} onclick={() => days(undated)}>Look up the days of release</button>
        </p>{/if}
      <ul>
        {#each fresh as r (r.article.url)}<li>
            <p class="name"><strong><bdi>{r.name} {r.version}</bdi></strong> {@render source(r)}</p>
            <p>{@render item(r)}</p>
            <p>{@render current(r)}</p>
            <form
              onsubmit={(e) => {
                e.preventDefault();
                save(r);
              }}
            >
              <label>Version<input bind:value={r.version} dir="ltr" autocomplete="off" spellcheck="false" /></label>
              <label>Day of the release<input type="date" max={today} bind:value={r.released} /></label>
              <button class="main" disabled={!!busy || !r.version.trim()}>
                {busy === r.article.url ? 'Busy' : test ? 'Save (test)' : 'Save'}
              </button>
              <button type="button" class="link" aria-expanded={!!r.other} onclick={() => (r.other = !r.other)}>
                Other item
              </button>
            </form>
            {#if r.maker}<p class="source">
                <span>
                  {r.maker.day ? 'Day found at' : 'Day not found. Look for it at'}
                  <bdi>{r.maker.title || r.maker.url}</bdi>
                </span>
                <OpenUrl url={r.maker.url} />
              </p>{/if}
            {#if r.other}{@render choose(r)}{/if}
          </li>{/each}
      </ul>{/if}
    {#if unknown.length}
      <h3>No item with a version found ({unknown.length})</h3>
      <p class="muted">Choose the item yourself if there is one. The app remembers it for the next version.</p>
      <ul>
        {#each unknown as r (r.article.url)}<li>
            <p class="name"><strong><bdi>{r.name} {r.version}</bdi></strong> {@render source(r)}</p>
            {#if r.other}{@render choose(r)}{:else}<p>
                <button disabled={!!busy} onclick={() => (r.other = true)}>Choose item</button>
              </p>{/if}
          </li>{/each}
      </ul>
    {/if}
    {#if rest.length}
      <details>
        <summary>Nothing to add ({rest.length})</summary>
        <ul>
          {#each rest as r (r.article.url)}<li>
              <p class="name"><strong><bdi>{r.name} {r.version}</bdi></strong> {@render source(r)}</p>
              <p>{WHY[r.state]}</p>
              {#if r.item}<p>{@render item(r)}</p>
                <p>{@render current(r)}</p>
                {#if r.other}{@render choose(r)}{:else}<p>
                    <button class="link" onclick={() => (r.other = true)}>Other item</button>
                  </p>{/if}{/if}
            </li>{/each}
        </ul>
      </details>
    {/if}
  {/if}
</section>

<style>
  section {
    flex: 1;
    overflow-y: auto;
    padding: 14px 20px 24px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
  section > :global(*) {
    max-width: 820px;
  }
  h2 {
    font-size: 21px;
  }
  h3 {
    font-size: 16px;
    margin-top: 20px;
  }
  p {
    margin: 8px 0 0;
  }
  ul {
    list-style: none;
    margin: 9px 0 0;
    padding: 0;
    border: 1px solid var(--edge);
    border-radius: 8px;
    background: var(--surface);
  }
  li {
    padding: 10px 14px 12px;
    overflow-wrap: anywhere;
  }
  li + li {
    border-top: 1px solid var(--edge);
  }
  li p {
    margin-top: 4px;
  }
  .name {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 14px;
    align-items: baseline;
    margin-top: 0;
  }
  .name strong {
    font-size: 15px;
  }
  .source {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 10px;
    align-items: baseline;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: end;
    margin-top: 9px;
  }
  form label {
    flex: 0 1 190px;
  }
  .pick {
    max-width: 420px;
    margin-top: 9px;
  }
  summary {
    margin-top: 20px;
    cursor: pointer;
  }
</style>
