<script>
  import { asis } from './i18n.js';
  import { say } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  /** On some wikis the talk page of a translation names its source. `lines` are the templates for that. */
  let { title, lines } = $props();
  const text = $derived(lines.join('\n'));
  let copied = $state('');
  const copy = () =>
    navigator.clipboard.writeText(text).then(
      () => (copied = text),
      () => say('Copying failed. Select the text yourself.'),
    );
</script>

<div class="block">
  <p>On this wiki, the talk page of a translation names the source too. Add this there:</p>
  <pre class="mono" translate="no" dir="ltr">{text}</pre>
  <p>
    <button onclick={copy}>{copied === text ? 'Copied' : 'Copy'}</button>
    <button onclick={() => open('page', { title: asis(`Talk:${title}`) }, asis(`Talk:${title}`))}>
      Open talk page
    </button>
  </p>
</div>

<style>
  .block {
    margin-top: 10px;
    font-size: 14px;
  }
  pre {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    margin: 6px 0;
  }
</style>
