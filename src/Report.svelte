<script>
  import { call } from './shared.svelte.js';
  import { tabs } from './tabs.svelte.js';
  /** Opens a report on GitHub in the browser, with the message on the screen filled in. */
  let { text = '', link = true } = $props();
  const wiki = $derived(tabs.list.find((t) => t.id === tabs.active)?.wiki ?? '');
</script>

<button
  type="button"
  class:link
  title="Opens GitHub in your browser, with this message and the version of the app filled in. Nothing is sent before you send it there."
  onclick={() => call('report_problem', { text, wiki })}
>
  Report a problem
</button>
