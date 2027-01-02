<script>
  // Which AI and which model: with `by` the one that gave an answer, without it the one that gets your next question.
  import { shared } from './shared.svelte.js';
  import { modelName, ROUTES } from './models.js';
  import { PHONE } from './phone.js';
  import { open } from './tabs.svelte.js';
  import { view } from './Settings.svelte';
  let { by = null } = $props();
  const route = $derived(shared.inst?.ai_route),
    model = $derived(shared.inst?.model ?? '');
  // On a phone there are no programs, and the core asks the API instead.
  const via = $derived(ROUTES[PHONE && route === 'claude_code' ? 'api' : route]);
  function change() {
    view.section = 'ai';
    open('settings');
  }
</script>

{#if by}<p class="muted">Answer by {modelName(by.model)}, via {by.route}</p>
{:else if via}<p class="muted now">
    {#if route === 'copilot' && model === 'auto'}<span>
        AI: GitHub Copilot, which chooses the model
      </span>{:else if model}<span>AI: {modelName(model)}, via {via}</span>{:else}<span>AI: {via}</span>{/if}
    <button type="button" class="link" title="Choose another AI or model in Settings" onclick={change}>Change</button>
  </p>{/if}

<style>
  p {
    margin: 0;
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  .now {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 8px;
    padding: 6px 12px;
  }
</style>
