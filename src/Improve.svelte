<script module>
  // What the AI can improve; the instruction for each part is in improve.js.
  const PARTS = {
    language: 'Spelling and grammar',
    readability: 'Long or unclear sentences',
    neutrality: 'Promotional or judging wording',
    outdated: 'Vague words for time, such as "currently"',
    introduction: 'An introduction that leaves out the most important things',
    links: 'Links to other articles',
    markup: 'Mistakes in the wikitext',
    sources: 'Sources for sentences without a footnote (uses more)',
  };
</script>

<script>
  // The parts that the AI improves. They make the instruction, and are read back from it.
  import { untrack } from 'svelte';
  import { compose, partsOf } from './improve.js';
  let { value = $bindable() } = $props();
  let chosen = $state([]),
    more = $state('');
  $effect(() => {
    const text = value;
    untrack(() => {
      const made = text !== compose(chosen, more) && partsOf(text);
      if (made) {
        chosen = made.parts;
        more = made.more;
      }
    });
  });
  const changed = () => {
    value = compose(chosen, more);
  };
</script>

<fieldset>
  <legend>What should be improved?</legend>
  {#each Object.entries(PARTS) as [k, n] (k)}<label class="checkrow">
      <input type="checkbox" value={k} bind:group={chosen} onchange={changed} />
      {n}
    </label>{/each}
  <label class="more">
    Something else (optional)<textarea rows="2" bind:value={more} oninput={changed}></textarea>
  </label>
</fieldset>

<style>
  fieldset {
    display: grid;
    gap: 7px;
    margin: 10px 0 0;
    padding: 8px 14px 14px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    min-width: 0;
  }
  legend {
    padding: 0 6px;
    font-weight: 650;
  }
  .more {
    margin-top: 4px;
  }
</style>
