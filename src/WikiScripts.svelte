<script>
  import { invoke } from '@tauri-apps/api/core';
  import { asis, tm } from './i18n.js';
  import { extensionsChanged, installed, refresh, WIKI_ACCOUNT } from './extensions.svelte.js';
  // The scripts that you load on your own pages of a wiki, such as common.js, each with a tick to use it in previews too.
  let { call, busy } = $props();
  // null: you did not ask for them yet.
  let pages = $state.raw(null);
  const used = $derived(installed.list.find((x) => x.id === WIKI_ACCOUNT));
  const look = () =>
    call(async () => {
      pages = await invoke('wikiscripts');
      return '';
    });
  const choose = (key, on) =>
    call(async () => {
      const keys = pages
        .flatMap((p) => p.scripts)
        .filter((s) => (s.key === key ? on : s.on))
        .map((s) => s.key);
      try {
        await invoke('wikiscripts_choose', { on: keys });
        pages = pages.map((p) => ({ ...p, scripts: p.scripts.map((s) => ({ ...s, on: keys.includes(s.key) })) }));
      } catch (e) {
        // The tick goes back to how it was.
        pages = pages.map((p) => ({ ...p, scripts: p.scripts.map((s) => ({ ...s })) }));
        throw e;
      } finally {
        await refresh();
        await extensionsChanged(true);
      }
      return '';
    });
  const nameOf = (s) => asis(s.name.replace(/^[^:/]+:/, '') + (s.host ? ` (${s.host})` : ''));
</script>

<section aria-labelledby="wikiscripts">
  <h4 id="wikiscripts">Scripts from your wiki account</h4>
  <p class="muted">
    Scripts that you load in your common.js or global.js can work in previews too. They do not get your login, so they
    cannot edit. The app always keeps them up to date by itself.
  </p>
  {#if used?.problem}<p class="error">{tm(used.problem)}</p>{/if}
  {#if pages}
    {#each pages as p (p.host + p.title)}
      <fieldset disabled={busy}>
        <legend translate="no">{p.title} <span class="muted">{p.host}</span></legend>
        {#each p.scripts as s (s.key)}<label class="checkrow">
            <input
              type="checkbox"
              checked={s.on}
              disabled={!!s.problem}
              onchange={(e) => choose(s.key, e.currentTarget.checked)}
            />
            <span>
              {#if s.name}<span translate="no">{nameOf(s)}</span>{:else}What you wrote on this page yourself{/if}{#if s.problem}{' '}<span
                  class="muted"
                >
                  {tm(s.problem)}
                </span>{/if}
            </span>
          </label>{/each}
      </fieldset>
    {:else}<p>No scripts were found on your pages.</p>{/each}
  {/if}
  <p><button type="button" disabled={busy} onclick={look}>{pages ? 'Look again' : 'Show my scripts'}</button></p>
</section>

<style>
  section {
    margin-top: 12px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
  }
  h4 {
    margin: 0;
    font-size: 15px;
  }
  p {
    margin: 6px 0 0;
    font-size: 14px;
  }
  fieldset {
    margin: 10px 0 0;
    padding: 0;
    border: 0;
    font-size: 14px;
  }
  legend {
    padding: 0;
    font-weight: 600;
  }
  legend .muted {
    font-weight: 400;
  }
  .checkrow {
    display: flex;
    gap: 7px;
    align-items: start;
    margin-top: 4px;
    overflow-wrap: anywhere;
  }
</style>
