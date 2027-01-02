<script>
  import { call, say } from './shared.svelte.js';
  // The edits because of which a task no longer saves by itself: others undid them.
  let { task, wiki, edits, done } = $props();
  async function goOn() {
    const r = await call('undone_seen', { id: task });
    if (r) say(r);
    await done();
  }
</script>

<section class="block caution" aria-label="Undone by somebody else">
  <p><strong>Edits undone by somebody else: {edits.length}</strong></p>
  <p>
    This task does not save anything automatically until you have looked at them. One of the edits in step 2 may be
    wrong.
  </p>
  <ul>
    {#each edits as e (e.rev)}<li>
        <strong data-page={e.title} data-wiki={wiki}><bdi>{e.title}</bdi></strong>
        {#if e.user}<span class="muted">
            <bdi>{e.user}</bdi>{#if e.comment}: <bdi>{e.comment}</bdi>{/if}
          </span>{/if}
        <button class="link" onclick={() => call('open_wiki', { wiki, title: e.title, diff: e.rev })}>
          View change
        </button>
        <button class="link" onclick={() => call('open_wiki', { wiki, title: e.title })}>History</button>
      </li>{/each}
  </ul>
  <p><button onclick={goOn}>I have looked: it may go on</button></p>
</section>

<style>
  section {
    display: grid;
    gap: 6px;
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 170px;
    overflow-y: auto;
  }
  li {
    padding: 3px 0;
    overflow-wrap: anywhere;
  }
</style>
