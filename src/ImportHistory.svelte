<script>
  import { shared, say, call } from './shared.svelte.js';
  import { IMPORTS } from './sourcelanguages.js';
  import Confirm from './Confirm.svelte';
  /** The German Wikipedia wants the history of the source in the article. `history` is what the app knows about that import. */
  let { id, wiki, history, changed } = $props();
  let busy = $state(false);
  const go = (title) => call('open_wiki', { wiki, title, view: true });
  async function run(command) {
    busy = true;
    const r = await call(command, { id });
    busy = false;
    if (r) {
      say(r);
      changed();
    }
  }
</script>

<div class="block">
  {#if history.ready}
    <p>
      The app puts your translation on top of the history of the source, and moves that page when you publish the
      article. <button class="link" onclick={() => go(history.page)}>{history.page}</button>
    </p>
  {:else if history.asked}
    <p>
      An administrator still has to put the history of the source on {history.page}.
      <button class="link" onclick={() => go(IMPORTS)}>{IMPORTS}</button>
    </p>
    <p><button disabled={busy} onclick={() => run('translate_import_check')}>Check whether it is there</button></p>
  {:else}
    <p>
      {#if history.later}The history of the source is still missing in this article. The app can ask an administrator to
        import it.{:else}German Wikipedia wants the history of the source imported before you publish a translation. The
        app can ask for that, for the page {history.page}.{/if}
      <button class="link" onclick={() => go(IMPORTS)}>{IMPORTS}</button>
    </p>
    <p class="row">
      <Confirm
        label="Ask for the import"
        yes={shared.inst?.testmode ? 'Yes, try it' : 'Yes, place the request'}
        disabled={busy}
        action={() => run('translate_import_ask')}
      />
    </p>
  {/if}
</div>

<style>
  .block {
    margin-top: 10px;
  }
  p + p {
    margin-top: 6px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
</style>
