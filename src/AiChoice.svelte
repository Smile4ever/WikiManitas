<script>
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { MODELS } from './models.js';
  import { PHONE } from './phone.js';
  // `i` are the settings of the screen, `key` a new API key; `stored` tells whether there already is one.
  let { i = $bindable(), key = $bindable(''), stored = false, wipe } = $props();
  const ABOUT = { 'claude-sonnet-5-6': 'Good balance, recommended', 'claude-opus-5-6': 'More thorough, uses more', 'claude-haiku-5-5': 'Fastest and cheapest', 'claude-fable-5-2': 'Most capable, uses the most' };
  let own = $state(untrack(() => !MODELS.some((m) => m.id === i.model)));
  function choose(e) {
    const m = MODELS.find((x) => x.id === e.currentTarget.value);
    own = !m;
    i.model = m?.id ?? '';
    // The price of the previous model no longer applies; for a model of your own it is unknown.
    [i.price_in, i.price_out] = m?.price ?? [0, 0];
  }
  let claude = $state({ busy: false, error: '', s: null });
  async function findClaude() {
    claude = { busy: true, error: '', s: null };
    try { claude = { busy: false, error: '', s: await invoke('claude_status', { path: i.claude_path }) }; }
    catch (e) { claude = { busy: false, error: String(e), s: null }; }
  }
  onMount(() => { if (PHONE) { i.ai_route = 'api'; i.fallback_api = false; } else findClaude(); });
</script>

{#if !PHONE}<label class="checkrow"><input type="radio" value="claude_code" bind:group={i.ai_route} /> Claude Code on this computer, with your own login</label>
<label class="checkrow"><input type="radio" value="api" bind:group={i.ai_route} /> Anthropic API, with your own key or API credit</label>{/if}
{#if i.ai_route === 'claude_code'}
  <p role="status">
    {#if claude.busy}<span class="muted">Looking for Claude Code</span>
    {:else if claude.error}<span class="error">{tm(claude.error)}</span>
    {:else if claude.s?.logged_in}{claude.s.version}, logged in via {claude.s.method}.
    {:else if claude.s}<span class="error">{claude.s.version} is not logged in. Run in a terminal: claude auth login</span>{/if}
    <button type="button" class="link" onclick={findClaude}>Check again</button>
  </p>
  {#if claude.s?.key_in_environment}<p class="error">ANTHROPIC_API_KEY is set in your environment. Claude Code then uses that key instead of your subscription.</p>{/if}
  <label>Path to Claude Code<input bind:value={i.claude_path} placeholder="Leave empty to search automatically" autocomplete="off" onchange={findClaude} /></label>
  <label class="checkrow"><input type="checkbox" bind:checked={i.fallback_api} /> Continue via the API when a limit is reached (paid or from your credit)</label>
{/if}
{#if i.ai_route === 'api' || i.fallback_api}
  <label>Anthropic API key<input type="password" autocomplete="off" bind:value={key} placeholder={stored ? 'Saved; fill in to replace' : 'Not filled in yet'} /></label>
  {#if stored && wipe}<p><button type="button" class="link" onclick={wipe}>Delete saved value</button></p>{/if}
{/if}
<label>Model<select value={own ? '+' : i.model} onchange={choose}>{#each MODELS as m}<option value={m.id}>{m.name}: {ABOUT[m.id]}</option>{/each}<option value="+">Another model</option></select></label>
{#if own}<label>Name of the model<input bind:value={i.model} placeholder="claude-…" autocomplete="off" spellcheck="false" required /></label>{/if}

<style>
  label { display: block; margin-top: 12px; }
  .checkrow { display: flex; gap: 9px; align-items: center; }
  p { margin-top: 6px; font-size: 14px; }
</style>
