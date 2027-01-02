<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import logo from '../brand/logo.svg';
  import { LANGUAGES, language, chooseLanguage } from './i18n.js';
  import { shared, say, loadInst } from './shared.svelte.js';
  import Accounts from './Accounts.svelte';
  import AiChoice from './AiChoice.svelte';
  import { keyOf } from './models.js';
  // Choosing a language loads the window again; the step survives that.
  const STEP = 'welcome-step';
  let step = $state(Number(sessionStorage.getItem(STEP)) || 0);
  let i = $state(untrack(() => $state.snapshot(shared.inst)));
  let key = $state('');
  let status = $state({});
  let busy = $state(false);
  let heading = $state();
  const refresh = async () => (status = await invoke('secret_status'));
  onMount(() => {
    refresh().catch(() => {});
  });
  $effect(() => {
    sessionStorage.setItem(STEP, String(step));
    heading?.focus();
  });
  // Logging in can wait until you first publish. Then test mode is on, and there is nothing to choose about that.
  let now = $state('');
  const last = $derived(shared.accounts.length ? 3 : 2);
  const TITLES = [
    'Choose your language',
    'Look around first, or log in?',
    'Do you want to use AI?',
    'Try first or publish right away?',
  ];
  async function language_(k) {
    sessionStorage.setItem(STEP, '1');
    try {
      await chooseLanguage(k);
    } catch (e) {
      say(e, true);
    }
  }
  async function next() {
    busy = true;
    try {
      if (step === 2) {
        if (key) {
          await invoke('secret_set', { name: keyOf(i.ai_route), value: key });
          key = '';
          status = await invoke('secret_status');
        }
        const {
          ai_route,
          claude_path,
          codex_path,
          copilot_path,
          ollama_url,
          openrouter_search,
          fallback_api,
          model,
          price_in,
          price_out,
        } = $state.snapshot(i);
        await invoke('save_settings', {
          updated: {
            ai_route,
            claude_path,
            codex_path,
            copilot_path,
            ollama_url,
            openrouter_search,
            fallback_api,
            model,
            price_in,
            price_out,
          },
        });
      }
      say('');
      if (step < last) step++;
      else {
        await invoke('save_settings', { updated: { testmode: i.testmode || !shared.accounts.length, welcomed: true } });
        await loadInst();
        sessionStorage.removeItem(STEP);
      }
    } catch (e) {
      say(e, true);
    }
    busy = false;
  }
</script>

<section>
  <p class="marker">
    <img src={logo} width="44" height="44" alt="" /><span>
      <strong>WikiManitas</strong><span class="muted">handy tools for Wikipedia editors</span>
    </span>
  </p>
  <p class="muted">Step {step + 1} of {last + 1}</p>
  <h2 tabindex="-1" bind:this={heading}>{TITLES[step]}</h2>
  {#if step === 0}
    <div class="languages">
      {#each LANGUAGES as [k, n]}<button lang={k} aria-pressed={k === language} onclick={() => language_(k)}>
          {n}
        </button>{/each}
    </div>
  {:else if step === 1}
    {#if !shared.accounts.length}
      <label class="checkrow choice">
        <input type="radio" value="look" bind:group={now} /><span>
          <strong>Look around first</strong><span class="muted">
            You can try everything in test mode, and nothing is published. You log in when you first want to publish.
          </span>
        </span>
      </label>
      <label class="checkrow choice">
        <input type="radio" value="login" bind:group={now} /><span>
          <strong>Log in now</strong><span class="muted">
            With your Wikipedia account, so that you can publish right away.
          </span>
        </span>
      </label>
    {/if}
    {#if now === 'login' || shared.accounts.length}<div class="accounts"><Accounts /></div>{/if}
  {:else if step === 2}
    <p>AI can make proposals; you always decide yourself. Everything else works without AI.</p>
    <form
      id="ai"
      onsubmit={(e) => {
        e.preventDefault();
        next();
      }}
    >
      <AiChoice bind:i bind:key {status} {refresh} />
    </form>
  {:else}
    <label class="checkrow choice">
      <input type="radio" value={true} bind:group={i.testmode} /><span>
        <strong>Test mode</strong><span class="muted">
          Everything works, but nothing is published. Recommended to start with.
        </span>
      </span>
    </label>
    <label class="checkrow choice">
      <input type="radio" value={false} bind:group={i.testmode} /><span>
        <strong>Publish</strong><span class="muted">What you approve appears on Wikipedia right away.</span>
      </span>
    </label>
    <p class="muted">You can switch at any time with the button at the top right.</p>
  {/if}
  <footer>
    {#if step > 0}<button disabled={busy} onclick={() => step--}>Back</button>
      <!-- A button of its own per step: one that turns into a submit button during the click sends the form right away, and skips the step. -->
      {#if step === 2}<button class="main" disabled={busy} form="ai">{last === 2 ? 'Get started' : 'Next'}</button>
      {:else}<button
          class="main"
          type="button"
          disabled={busy || (step === 1 && !now && !shared.accounts.length)}
          onclick={next}
        >
          {step === 3
            ? 'Get started'
            : now === 'login' && !shared.accounts.length
              ? 'Continue without account'
              : 'Next'}
        </button>{/if}
    {:else}<button class="main" onclick={() => language_(language)}>Next</button>{/if}
  </footer>
</section>

<style>
  section {
    overflow-y: auto;
    flex: 1;
    padding: 34px 26px;
  }
  section > :global(*) {
    max-width: 620px;
  }
  .marker {
    display: flex;
    gap: 12px;
    align-items: center;
    margin: 0 0 26px;
  }
  .marker span {
    display: grid;
  }
  .marker strong {
    font-size: 19px;
  }
  h2 {
    font-size: 24px;
    margin-bottom: 10px;
    outline: none;
  }
  .languages {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 8px;
  }
  .languages button {
    text-align: start;
    padding: 10px 14px;
  }
  .languages [aria-pressed='true'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  .choice {
    margin-top: 12px;
  }
  .choice strong {
    display: block;
  }
  .accounts {
    margin-top: 14px;
  }
  p {
    margin-top: 8px;
  }
  footer {
    display: flex;
    gap: 10px;
    margin-top: 26px;
  }
</style>
