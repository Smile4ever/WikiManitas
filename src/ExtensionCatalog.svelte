<script>
  import { invoke } from '@tauri-apps/api/core';
  import { asis, LOCALE, tm } from './i18n.js';
  import { catalog, installed, loadCatalog } from './extensions.svelte.js';
  // Extensions and user scripts on other sites that work here. `choose` downloads one; `review` shows what the chosen one may do.
  let { choose, chosen, review, busy } = $props();
  // Settings already began with this when it opened; after an error or an hour this tries again.
  loadCatalog();
  const mine = (x) => installed.list.find((y) => y.id === x.id);
  const facts = (x) =>
    asis(
      [x.author, x.version, x.rating ? `★ ${x.rating.toLocaleString(LOCALE, { maximumFractionDigits: 1 })}` : '']
        .filter(Boolean)
        .join(' · '),
    );
</script>

<p class="muted">These extensions are on addons.mozilla.org or greasyfork.org, and were tried in WikiManitas.</p>
{#if !catalog.list && catalog.error}<p class="error">{tm(catalog.error)}</p>
  <button type="button" onclick={loadCatalog}>Try again</button>
{:else if !catalog.list}<p class="muted" id="catalog-loading">Loading catalog</p>
  <progress aria-labelledby="catalog-loading" max={catalog.total || 1} value={catalog.total ? catalog.ready : undefined}
  ></progress>
{:else}<ul>
    {#each catalog.list as x (x.id)}
      {@const own = mine(x)}
      <li class:open={chosen?.id === x.id}>
        {#if x.picture}<img class="picture" src={x.picture} alt="" />{:else}<div class="picture">
            {#if x.icon}<img src={x.icon} alt="" />{/if}
          </div>{/if}
        <div class="top">
          {#if x.icon && x.picture}<img src={x.icon} alt="" width="32" height="32" />{/if}
          <h4 translate="no">{x.name}</h4>
        </div>
        <p dir="auto" translate="no">{x.summary}</p>
        <p class="muted" translate="no">{facts(x)}</p>
        {#if chosen?.id === x.id}{@render review()}
        {:else}<p class="row">
            {#if !own || own.problem}<button
                type="button"
                class="main"
                disabled={busy}
                aria-label="Install {x.name}"
                onclick={() => choose(x.id)}
              >
                Install
              </button>
            {:else if own.version !== x.version}<button
                type="button"
                class="main"
                disabled={busy}
                aria-label="Update {x.name}"
                onclick={() => choose(x.id)}
              >
                Update
              </button>
            {:else}<span class="there">✓ Installed</span>{/if}
            <button type="button" class="link" onclick={() => invoke('open_web', { url: x.page })}>
              View on {x.site}
            </button>
          </p>{/if}
      </li>
    {/each}
  </ul>{/if}

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 14px;
    margin: 12px 0 0;
    padding: 0;
    list-style: none;
  }
  progress {
    display: block;
    width: 100%;
    margin-top: 8px;
    accent-color: var(--accent);
  }
  li {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--edge);
    border-radius: 9px;
    padding: 0 13px 12px;
    overflow: hidden;
    font-size: 14px;
  }
  li.open {
    background: var(--calm);
  }
  .picture {
    display: grid;
    place-items: center;
    width: calc(100% + 26px);
    height: 130px;
    margin: 0 -13px;
    object-fit: cover;
    object-position: top;
    background: var(--choose);
    border-bottom: 1px solid var(--edge);
  }
  .top {
    display: flex;
    gap: 9px;
    align-items: center;
    margin-top: 11px;
  }
  h4 {
    margin: 0;
    font-size: 15px;
  }
  p {
    margin: 6px 0 0;
    font-size: 14px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 12px;
    align-items: center;
    margin-top: auto;
    padding-top: 11px;
  }
  .there {
    font-weight: 600;
  }
</style>
