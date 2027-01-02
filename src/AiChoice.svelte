<script>
  import { asis, tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { keyOf, modelsOf } from './models.js';
  import { PHONE } from './phone.js';
  import OpenRouter from './OpenRouter.svelte';
  // `i` are the settings of the screen, `key` a new API key; `status` tells which keys there already are.
  let { i = $bindable(), key = $bindable(''), status = {}, wipe = undefined, refresh } = $props();
  const ABOUT = {
    auto: 'Copilot chooses the model, recommended',
    'claude-sonnet-5-6': 'Good balance, recommended',
    'claude-opus-5-6': 'More thorough, uses more',
    'claude-haiku-5-5': 'Fastest and cheapest',
    'claude-fable-5-2': 'Most capable, uses the most',
    'gpt-6.2-sol': 'Good balance, recommended',
    'gpt-6.3-astra': 'Most capable, uses the most',
    'gpt-6.1-terra': 'Cheaper',
    'gpt-6-luna': 'Fastest and cheapest',
    'z-ai/glm-5.3:free': 'The free version, with a limit per day',
    '~recursive/flint-latest:free': 'Also free',
    'particle-ai/particle-1:free': 'Also free',
    'moonshotai/kimi-k3.2-flash': 'Better, and cheap',
    'deepseek/deepseek-v4.1-flash-1214': 'Cheaper',
    'anthropic/claude-sonnet-5.6': 'Better still, costs more',
    'anthropic/claude-opus-5.6': 'More thorough, uses more',
  };
  const models = $derived(listOf(i.ai_route)),
    stored = $derived(status[keyOf(i.ai_route)]);
  const ollama = $derived(i.ai_route === 'ollama'),
    router = $derived(i.ai_route === 'openrouter');
  const free = $derived(router && /:free$|^openrouter\/free$/.test(i.model));
  /** Copilot itself says which models your subscription has. */
  function listOf(route) {
    const all = modelsOf(route),
      more = (route === 'copilot' && found.route === route && found.s?.models) || [];
    return [...all, ...more.filter((m) => !all.some((x) => x.id === m.id)).map((m) => ({ ...m, price: [0, 0] }))];
  }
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
    if (PROGRAMS[route] && (found.route !== route || (!found.s && !found.busy))) findProgram();
    if (other) {
      key = '';
      choose(models[0]?.id);
    }
  }
  // Programs on this computer, with a login of their own. `path` is the setting that says where it is.
  const PROGRAMS = {
    ollama: { name: asis('Ollama'), path: 'ollama_url', status: 'ollama_status' },
    claude_code: {
      name: asis('Claude Code'),
      path: 'claude_path',
      status: 'claude_status',
      login: asis('claude auth login'),
    },
    codex: { name: asis('Codex'), path: 'codex_path', status: 'codex_status', login: asis('codex login') },
    copilot: {
      name: asis('GitHub Copilot'),
      path: 'copilot_path',
      status: 'copilot_status',
      login: asis('copilot login'),
    },
  };
  const program = $derived(PROGRAMS[i.ai_route]);
  // Those of the APIs, where you pay per use.
  const paid = $derived(!program || (i.fallback_api && i.ai_route === 'claude_code'));
  const about = (m) =>
    !ABOUT[m.id]
      ? m.name
      : paid && m.price[0]
        ? `${m.name}: ${ABOUT[m.id]}, $${m.price[0]} in and $${m.price[1]} out per million tokens`
        : `${m.name}: ${ABOUT[m.id]}`;
  let found = $state({ route: '', busy: false, error: '', s: null });
  async function findProgram() {
    const route = i.ai_route,
      p = PROGRAMS[route];
    if (!p) return;
    found = { route, busy: true, error: '', s: null };
    let [s, error] = [null, ''];
    try {
      s = await invoke(p.status, { path: i[p.path] });
    } catch (e) {
      error = String(e);
    }
    // You can have chosen the other one in the meantime.
    if (found.route !== route) return;
    found = { route, busy: false, error, s };
    if (route === 'copilot' && models.some((m) => m.id === i.model)) own = false;
    if (route === 'ollama' && s?.models.length && !i.model) i.model = s.models[0];
  }
  onMount(() => {
    if (PHONE) {
      if (!['openai', 'openrouter', 'none'].includes(i.ai_route)) i.ai_route = 'api';
      i.fallback_api = false;
    } else findProgram();
  });
</script>

{#snippet route(name)}<input
    type="radio"
    name="ai-route"
    checked={i.ai_route === name}
    onchange={() => changeRoute(name)}
  />{/snippet}
<div role="group" aria-labelledby="ai-free">
  <p class="kind" id="ai-free">Free to start</p>
  {#if !PHONE}<label class="checkrow">
      {@render route('copilot')} GitHub Copilot on this computer (every Copilot plan, also the free one)
    </label>{/if}
  <label class="checkrow">
    {@render route('openrouter')} OpenRouter, log in with your browser (free to start, models of many makers)
  </label>
  {#if !PHONE}<label class="checkrow">
      {@render route('ollama')} Ollama on this computer (free, but good models need a powerful computer)
    </label>{/if}
</div>
{#if !PHONE}<div role="group" aria-labelledby="ai-subscription">
    <p class="kind" id="ai-subscription">With a paid subscription</p>
    <label class="checkrow">
      {@render route('claude_code')} Claude Code on this computer (paid Claude subscription needed)
    </label>
    <label class="checkrow">
      {@render route('codex')} Codex on this computer (paid ChatGPT subscription needed, Plus or higher)
    </label>
  </div>{/if}
<div role="group" aria-labelledby="ai-key">
  <p class="kind" id="ai-key">Pay for what you use</p>
  <label class="checkrow">{@render route('api')} Anthropic API, with your own key (you pay for what you use)</label>
  <label class="checkrow">
    {@render route('openai')} OpenAI API, with the models behind ChatGPT and your own key (you pay for what you use)
  </label>
</div>
<div role="group" aria-labelledby="ai-off">
  <p class="kind" id="ai-off">Without AI</p>
  <label class="checkrow">{@render route('none')} No AI: hide everything that uses it</label>
</div>
{#if i.ai_route === 'openai'}<p class="muted">
    A ChatGPT subscription is not enough: OpenAI charges for the API separately.
  </p>{/if}
{#if i.ai_route === 'codex'}<p class="muted">
    With the free ChatGPT plan, Codex only works in OpenAI's own app, not here.
  </p>{/if}
{#if i.ai_route === 'copilot'}<p class="muted">
    With the free plan, only "Auto" works. Do you have Copilot through an organization? Then it must allow Copilot CLI.
  </p>{/if}
{#if free}<p class="muted">
    You can ask a free model 50 questions a day, or 1000 once you have bought $10 of credit. When the AI looks something
    up, one question of yours counts several times. The maker of a free model may use what you send to train it.
  </p>{/if}
{#if free && !own}<p class="muted">Is the model too busy? Then the app asks the next free one in the list.</p>{/if}
{#if ollama}
  <p class="muted">
    Your questions stay on your computer, unless the name of the model has "cloud" in it. The AI cannot search the web
    here, and small models make more mistakes.
  </p>
  <p role="status">
    {#if found.busy}<span class="muted">Looking for {program.name}</span>
    {:else if found.error}<span class="error">{tm(found.error)}</span>
    {:else if found.s?.models?.length}{program.name} {found.s.version}
    {:else if found.s}<span class="error">
        Ollama has no models yet. Run in a terminal: {asis('ollama pull gemma4:12b')}
      </span>{/if}
    <button type="button" class="link" onclick={findProgram}>Check again</button>
  </p>
  <label>
    Address of Ollama<input
      bind:value={i.ollama_url}
      placeholder={asis('http://127.0.0.1:11434')}
      autocomplete="off"
      spellcheck="false"
      onchange={findProgram}
    />
  </label>
{:else if program}
  <p role="status">
    {#if found.busy}<span class="muted">Looking for {program.name}</span>
    {:else if found.error}<span class="error">{tm(found.error)}</span>
    {:else if found.s?.logged_in}{found.s.version}, logged in via {found.s.method}.
    {:else if found.s}<span class="error">
        {found.s.version} is not logged in. Run in a terminal: {program.login}
      </span>{/if}
    <button type="button" class="link" onclick={findProgram}>Check again</button>
  </p>
  {#if found.s?.key_in_environment}<p class="error">
      ANTHROPIC_API_KEY is set in your environment. Claude Code then uses that key instead of your subscription.
    </p>{/if}
  {#if i.ai_route === 'copilot' && (found.error || (found.s && !found.s.logged_in))}<p class="muted">
      Rather not install anything? Choose OpenRouter: it works with your browser and has free models too.
    </p>{/if}
  <!-- Almost nobody needs this: the app finds the program by itself. What you filled in stays in sight. -->
  {#key i.ai_route}<details open={untrack(() => !!i[program.path])}>
      <summary>Advanced</summary>
      <label>
        Path to {program.name}<input
          bind:value={i[program.path]}
          placeholder="Leave empty to search automatically"
          autocomplete="off"
          onchange={findProgram}
        />
      </label>
    </details>{/key}
  {#if i.ai_route === 'claude_code'}<label class="checkrow">
      <input type="checkbox" bind:checked={i.fallback_api} /> Continue via the API when a limit is reached (paid or from your
      credit)
    </label>{/if}
{/if}
{#if i.ai_route !== 'none'}
  {#if router}<OpenRouter bind:key {stored} {free} model={i.model} {wipe} {refresh} />
  {:else if paid}
    <label>
      {i.ai_route === 'openai' ? 'OpenAI API key' : 'Anthropic API key'}<input
        type="password"
        autocomplete="off"
        bind:value={key}
        placeholder={stored ? 'Saved; fill in to replace' : 'Not filled in yet'}
      />
    </label>
    {#if stored && wipe}<p><button type="button" class="link" onclick={wipe}>Delete saved value</button></p>{/if}
  {/if}
  {#if ollama}<label>
      Model<select bind:value={i.model} required>
        {#each new Set([i.model, ...(found.s?.models ?? [])].filter(Boolean)) as m}<option value={m}>{m}</option>{/each}
      </select>
    </label>
  {:else}<label>
      Model<select value={own ? '+' : i.model} onchange={(e) => choose(e.currentTarget.value)}>
        {#each models as m}<option value={m.id}>{about(m)}</option>{/each}<option value="+">Another model</option>
      </select>
    </label>
    {#if own}<label>
        Name of the model<input
          bind:value={i.model}
          placeholder={['openai', 'copilot'].includes(keyOf(i.ai_route))
            ? 'gpt-…'
            : router
              ? asis('openai/gpt-6.2-sol')
              : 'claude-…'}
          autocomplete="off"
          spellcheck="false"
          required
        />
      </label>{/if}
    {#if free}<label class="checkrow">
        <input type="checkbox" bind:checked={i.openrouter_search} /> Let the free model search the web too (less than 1 cent
        per search, from your credit)
      </label>{/if}
  {/if}
{/if}

<style>
  label {
    display: block;
    margin-top: 12px;
  }
  .checkrow {
    display: flex;
    gap: 9px;
    align-items: center;
  }
  p {
    margin-top: 6px;
    font-size: 14px;
  }
  .kind {
    margin-top: 18px;
    font-weight: 600;
  }
  .kind + .checkrow {
    margin-top: 8px;
  }
  details {
    margin-top: 12px;
  }
</style>
