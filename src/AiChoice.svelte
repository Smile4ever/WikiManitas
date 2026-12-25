<script>
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { keyOf, modelsOf } from './models.js';
  import { PHONE } from './phone.js';
  // `i` are the settings of the screen, `key` a new API key; `status` tells which keys there already are.
  let { i = $bindable(), key = $bindable(''), status = {}, wipe } = $props();
  const ABOUT = { 'claude-sonnet-5-6': 'Good balance, recommended', 'claude-opus-5-6': 'More thorough, uses more', 'claude-haiku-5-5': 'Fastest and cheapest', 'claude-fable-5-2': 'Most capable, uses the most',
    'gpt-6.2-sol': 'Good balance, recommended', 'gpt-6.3-astra': 'Most capable, uses the most', 'gpt-6.1-terra': 'Cheaper', 'gpt-6-luna': 'Fastest and cheapest' };
  const models = $derived(modelsOf(i.ai_route)), stored = $derived(status[keyOf(i.ai_route)]);
  let own = $state(untrack(() => !modelsOf(i.ai_route).some((m) => m.id === i.model)));
  function choose(id) {
    const m = models.find((x) => x.id === id);
    own = !m;
    i.model = m?.id ?? '';
    // The price of the previous model no longer applies; for a model of your own it is unknown.
    [i.price_in, i.price_out] = m?.price ?? [0, 0];
  }
  /** A model and a key of one company do not work at another. */
  function changeRoute(route) {
    const other = keyOf(route) !== keyOf(i.ai_route);
    i.ai_route = route;
    if (route === 'none') return;
    if (route === 'claude_code' && !claude.s && !claude.busy) findClaude();
    if (other) { key = ''; choose(models[0].id); }
  }
  let claude = $state({ busy: false, error: '', s: null });
  async function findClaude() {
    claude = { busy: true, error: '', s: null };
    try { claude = { busy: false, error: '', s: await invoke('claude_status', { path: i.claude_path }) }; }
    catch (e) { claude = { busy: false, error: String(e), s: null }; }
  }
  onMount(() => { if (PHONE) { if (!['openai', 'none'].includes(i.ai_route)) i.ai_route = 'api'; i.fallback_api = false; } else if (i.ai_route !== 'none') findClaude(); });
</script>

{#snippet route(name)}<input type="radio" name="ai-route" checked={i.ai_route === name} onchange={() => changeRoute(name)} />{/snippet}
{#if !PHONE}<label class="checkrow">{@render route('claude_code')} Claude Code on this computer, with your own login</label>{/if}
<label class="checkrow">{@render route('api')} Anthropic API, with your own key or API credit</label>
<label class="checkrow">{@render route('openai')} OpenAI API, with the models behind ChatGPT and your own key</label>
<label class="checkrow">{@render route('none')} No AI: hide everything that uses it</label>
{#if i.ai_route === 'openai'}<p class="muted">A ChatGPT subscription is not enough: OpenAI charges for the API separately.</p>{/if}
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
{#if i.ai_route !== 'none'}
{#if i.ai_route !== 'claude_code' || i.fallback_api}
  <label>{i.ai_route === 'openai' ? 'OpenAI API key' : 'Anthropic API key'}<input type="password" autocomplete="off" bind:value={key} placeholder={stored ? 'Saved; fill in to replace' : 'Not filled in yet'} /></label>
  {#if stored && wipe}<p><button type="button" class="link" onclick={wipe}>Delete saved value</button></p>{/if}
{/if}
<label>Model<select value={own ? '+' : i.model} onchange={(e) => choose(e.currentTarget.value)}>{#each models as m}<option value={m.id}>{m.name}: {ABOUT[m.id]}</option>{/each}<option value="+">Another model</option></select></label>
{#if own}<label>Name of the model<input bind:value={i.model} placeholder={i.ai_route === 'openai' ? 'gpt-…' : 'claude-…'} autocomplete="off" spellcheck="false" required /></label>{/if}
{/if}

<style>
  label { display: block; margin-top: 12px; }
  .checkrow { display: flex; gap: 9px; align-items: center; }
  p { margin-top: 6px; font-size: 14px; }
</style>
