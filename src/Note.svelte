<script>
  // A message from the core, with a button for the address it ends with.
  import { asis, tm } from './i18n.js';
  import OpenUrl from './OpenUrl.svelte';
  // `urls`: for messages from an older version, which did not name the address.
  // `settle`: carries out what you found when you opened a link that is marked as dead.
  let { text, urls = [], settle = null } = $props();
  const marked = $derived(text.startsWith(asis('Marked as dead, but it responds.')));
  let busy = $state(false);
  async function decide(works) {
    busy = true;
    try {
      await settle(url, works, text);
    } finally {
      busy = false;
    }
  }
  // Wikitext that was left out is cut off, so an address in it may be incomplete.
  const url = $derived(/left out: /.test(text) ? '' : (/: (https?:\/\/\S+)$/.exec(text)?.[1] ?? ''));
</script>

<span class="text">{tm(text)}</span>
{#if url}<OpenUrl {url} archive={/archived version|Internet Archive/.test(text)} />{:else}{#each urls as u}<span
      class="old"
    >
      <span class="text">{u}</span>
      <OpenUrl url={u} />
    </span>{/each}{/if}
{#if settle && url && marked}<span class="decide">
    <button disabled={busy} onclick={() => decide(true)}>It works: remove the mark</button>
    <button disabled={busy} onclick={() => decide(false)}>It does not work: find an archived version</button>
  </span>{/if}

<style>
  .text {
    overflow-wrap: anywhere;
  }
  .old {
    display: block;
  }
  .decide {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-block: 5px 7px;
  }
</style>
