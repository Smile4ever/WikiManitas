<script>
  // A message from the core, with a button for the address it ends with.
  import { tm } from './i18n.js';
  import OpenUrl from './OpenUrl.svelte';
  // `urls`: for messages from an older version, which did not name the address.
  let { text, urls = [] } = $props();
  // Wikitext that was left out is cut off, so an address in it may be incomplete.
  const url = $derived(/left out: /.test(text) ? '' : /: (https?:\/\/\S+)$/.exec(text)?.[1] ?? '');
</script>

<span class="text">{tm(text)}</span> {#if url}<OpenUrl {url} archive={/archived version|Internet Archive/.test(text)} />{:else}{#each urls as u}<span class="old"><span class="text">{u}</span> <OpenUrl url={u} /></span>{/each}{/if}

<style>
  .text { overflow-wrap: anywhere; }
  .old { display: block; }
</style>
