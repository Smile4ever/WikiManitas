<script>
  // The button next to an address the user should look at.
  import { call } from './shared.svelte.js';
  let { url, archive = false } = $props();
  const ARCHIVE = 'https://web.archive.org/web/*/';
  const web = $derived(/^https?:\/\/[^/]/i.test(url ?? ''));
  const show = (address) => call('open_web', { url: address });
</script>

{#if web}<button type="button" title={url} onclick={() => show(url)}>
    Open in my browser
  </button>{#if archive}{' '}<button type="button" title={url} onclick={() => show(`${ARCHIVE}${url}`)}>
      Search the Internet Archive
    </button>{/if}{/if}

<style>
  button {
    padding: 1px 9px;
    font-size: 13px;
    font-weight: 400;
    margin-block: 2px;
  }
</style>
