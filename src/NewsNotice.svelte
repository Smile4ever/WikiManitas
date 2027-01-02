<!-- The first time that a newer version runs: says so once, in a few sentences, with the way to everything that changed. Not after installing the app for the first time. -->
<script>
  import { invoke } from '@tauri-apps/api/core';
  import { tm } from './i18n.js';
  import { newer } from './news.js';
  import { SUMMARY } from './newsummary.js';
  import { open } from './tabs.svelte.js';
  let news = $state.raw(null);
  invoke('news').then(
    (r) => (news = r),
    () => {},
  );
  function close() {
    news = null;
    invoke('news_seen').catch(() => {});
  }
</script>

{#if news?.fresh}
  <div class="block" role="status">
    <p><strong>WikiManitas is now version {news.current}.</strong></p>
    <button class="close" type="button" aria-label="Close" title="Close" onclick={close}>×</button>
    {#if newer(SUMMARY.version, news.before)}<p>{SUMMARY.lines.map((x) => tm(x)).join(' ')}</p>{/if}
    <p>
      <button
        type="button"
        onclick={() => {
          close();
          open('news');
        }}
      >
        Details
      </button>
    </p>
  </div>
{/if}

<style>
  .block {
    position: relative;
    display: grid;
    gap: 8px;
    margin-bottom: 18px;
    padding-inline-end: 52px;
  }
  p {
    margin: 0;
  }
  .close {
    position: absolute;
    top: 8px;
    inset-inline-end: 8px;
    padding: 4px 11px;
    border-color: transparent;
    background: none;
    color: var(--muted);
    font-size: 18px;
    line-height: 1.2;
  }
  .close:hover {
    background: var(--choose);
  }
</style>
