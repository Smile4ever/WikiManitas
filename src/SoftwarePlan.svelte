<script>
  // The task that looks for new versions of software: it has only a schedule, no pages and no edits.
  import Plan from './Plan.svelte';
  import { NAMES, open } from './tabs.svelte.js';
  let { overview } = $props();
</script>

<section class="run">
  <header>
    <h2>{NAMES.versions}</h2>
    <span class="space"></span><button onclick={() => open('versions')}>Open</button><button onclick={overview}>
      All tasks
    </button>
  </header>
  <p class="muted">The app compares the latest articles of Tweakers, a Dutch website about software, with Wikidata.</p>
  <Plan review={() => open('versions')} />
</section>

<style>
  .space {
    flex: 1;
  }
  .run {
    padding: 18px 26px 28px;
  }
  section.run {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    border-top: 1px solid var(--edge);
    display: grid;
    align-content: start;
    gap: 12px;
  }
  .run > :global(*) {
    max-width: 860px;
  }
  .run header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .run p {
    margin-top: 6px;
  }
  @container screen (max-width: 600px) {
    .run {
      padding: 20px 16px;
    }
  }
</style>
