<!-- The first time that a newer version runs: says so once, with the way to what changed. Not after installing the app for the first time. -->
<script>
  import { invoke } from '@tauri-apps/api/core';
  import { open } from './tabs.svelte.js';
  let news = $state.raw(null);
  invoke('news').then((r) => (news = r), () => {});
  function close() { news = null; invoke('news_seen').catch(() => {}); }
</script>

{#if news?.fresh}
  <p class="block" role="status">WikiManitas is now version {news.current}. <button type="button" onclick={() => { close(); open('news'); }}>What is new?</button> <button class="link" type="button" onclick={close}>Close</button></p>
{/if}

<style>
  p { margin-bottom: 18px; }
  button { margin-inline-start: 6px; }
</style>
