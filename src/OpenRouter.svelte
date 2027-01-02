<script>
  import { asis, tm } from './i18n.js';
  import { modelsOf } from './models.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, untrack } from 'svelte';
  // Leads you to a working connection: the browser brings a key, and the app tests it. `refresh` asks again which keys there are.
  let { key = $bindable(''), stored = false, free = false, model = '', wipe, refresh } = $props();
  const READY = 'You are connected. You can close this tab and go back to WikiManitas.';
  const FAILED = 'Connecting did not work. Go back to WikiManitas to see what went wrong.';
  const BACK = 'Back to WikiManitas';
  // '', 'browser' while you give permission, 'test' while the model answers.
  let busy = $state(''),
    missed = $state(''),
    own = $state(false);
  let check = $state(null),
    tested = $state('');
  async function look(m) {
    busy = m ? 'test' : '';
    missed = '';
    try {
      check = await invoke('openrouter_check', { model: m });
      tested = m;
    } catch (e) {
      check = null;
      missed = String(e);
    }
    busy = '';
  }
  async function connect() {
    busy = 'browser';
    missed = '';
    try {
      await invoke('openrouter_connect', { ready: READY, failed: FAILED, back: BACK });
      key = '';
      own = false;
      await refresh?.();
    } catch (e) {
      busy = '';
      if (String(e) !== 'Logging in was stopped.') missed = String(e);
      return;
    }
    // A paid model cannot answer without credit: see first whether there is any.
    await look('');
    if (check && !check.error && (free || check.credit)) await look(model);
  }
  const stop = () => invoke('account_oauth_stop').catch(() => {});
  const go = (page) =>
    invoke('open_web', { url: asis('https://openrouter.ai/settings/') + page }).catch((e) => (missed = String(e)));
  // Also when you just saved a key of your own.
  $effect(() => {
    if (stored)
      untrack(() => {
        if (!busy) look('');
      });
  });
  onDestroy(() => {
    if (busy === 'browser') stop();
  });
  const nameOf = (id) => modelsOf('openrouter').find((m) => m.id === id)?.name ?? id;
  // What was found about another model says nothing about this one.
  const about = $derived(check && (!check.error || !tested || tested === model) ? check : null);
</script>

<div class="router" role="group" aria-label="Connect to OpenRouter">
  {#if busy === 'browser'}
    <p role="status">
      <strong>Continue in your browser.</strong> Log in to OpenRouter there, or create an account, and give permission. Then
      come back here.
    </p>
    <p><button type="button" onclick={stop}>Cancel</button></p>
  {:else if stored}
    <p role="status">
      {#if busy}<span class="muted">Testing the model. This can take a minute.</span>
      {:else if about?.error}<span class="error">{tm(about.error)}</span>
      {:else if about?.instead && tested === model}The model you chose is too busy now, so {nameOf(about.instead)} answers
        instead.
      {:else if about?.answered && tested === model}<strong>Everything works.</strong> You are connected to OpenRouter and
        the model answers.
      {:else}You are connected to OpenRouter.{/if}
    </p>
    {#if !busy}
      {#if !free && check && !check.credit && !about?.error}<p class="error">
          This model costs money, and you have not bought credit yet. Buy credit, or choose the free model.
        </p>{/if}
      {#if about?.page === 'privacy'}<p>
          <button type="button" onclick={() => go('privacy')}>Open the privacy settings of OpenRouter</button>
        </p>
      {:else if about?.page === 'credits' || (!free && check && !check.credit)}<p>
          <button type="button" onclick={() => go('credits')}>Buy credit at OpenRouter</button>
        </p>{/if}
      <p class="links">
        <button type="button" class="link" onclick={() => look(model)}>Test the model</button>
        <button type="button" class="link" onclick={connect}>Connect again</button>
        {#if wipe}<button type="button" class="link" onclick={wipe}>Delete saved value</button>{/if}
      </p>
    {/if}
  {:else}
    <ol>
      <li>Click the button below. Your browser opens the website of OpenRouter.</li>
      <li>Log in there, or create a free account. You do not have to pay anything for the free model.</li>
      <li>Give permission. You come back here, and the app tests whether everything works.</li>
    </ol>
    <p class="links">
      <button type="button" class="main" onclick={connect}>Connect to OpenRouter</button>
      {#if !own}<button type="button" class="link" onclick={() => (own = true)}>I already have a key</button>{/if}
    </p>
  {/if}
  {#if missed}<p class="error" role="alert">{tm(missed)}</p>{/if}
  {#if own && !stored && busy !== 'browser'}<label>
      OpenRouter API key<input type="password" autocomplete="off" bind:value={key} placeholder="Not filled in yet" />
    </label>{/if}
</div>

<style>
  .router {
    margin-top: 12px;
  }
  ol {
    margin: 0;
    padding-inline-start: 22px;
    font-size: 14px;
  }
  li + li {
    margin-top: 4px;
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    align-items: center;
  }
  label {
    display: block;
    margin-top: 12px;
  }
</style>
