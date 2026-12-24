<script>
  import { onDestroy } from 'svelte';
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { shared, call, say, loadAccounts, checkAccount } from './shared.svelte.js';
  import Confirm from './Confirm.svelte';
  let adding = $state(false);
  let login = $state('');
  let password = $state('');
  let busy = $state(false);
  let missed = $state('');
  // Logging in through the browser needs a registered app; without one only the bot password is left.
  let browser = $state(false);
  let waiting = $state(false);
  let own = $state(false);
  // Shown in the browser once Wikipedia sends you back.
  const READY = 'You are logged in. You can close this tab and go back to WikiManitas.';
  const FAILED = 'Logging in did not work. Go back to WikiManitas to see what went wrong.';
  $effect(() => { shared.inst?.oauth_client; invoke('account_browser').then((r) => (browser = r), () => {}); });
  onDestroy(() => { if (waiting) stop(); });
  const stop = () => invoke('account_oauth_stop').catch(() => {});
  async function throughBrowser() {
    waiting = true; missed = '';
    try {
      say(await invoke('account_oauth', { ready: READY, failed: FAILED }));
      adding = false;
      await loadAccounts();
    } catch (e) { if (String(e) !== 'Logging in was stopped.') missed = String(e); }
    waiting = false;
  }
  const form = $derived(adding || !shared.accounts.length);
  async function enter() {
    if (busy || !login.trim() || !password.trim()) return;
    busy = true; missed = '';
    try {
      say(await invoke('account_login', { login, password }));
      login = ''; password = ''; adding = false;
      await loadAccounts();
    } catch (e) { missed = String(e); }
    busy = false;
  }
  const onkey = (e) => { if (e.key === 'Enter') { e.preventDefault(); enter(); } };
  async function use(a, bot) { await call('account_use', { login: a.login, bot }); await loadAccounts(); }
  async function out(a) {
    await call('account_remove', { login: a.login }); await loadAccounts();
  }
  // A new password for an account that could not log in.
  function again(a) { if (a.browser) { adding = true; own = false; throughBrowser(); return; } own = true; login = a.login; password = ''; missed = ''; adding = true; }
</script>

{#if shared.accounts.length}
  <ul>{#each shared.accounts as a (a.login)}{@const l = shared.logins[a.login]}
    <li>
      <span class="who"><strong dir="auto">{a.name}</strong> <span class="muted">{a.browser ? 'Through the browser' : a.login}</span></span>
      <span class="state" role="status">{#if l === 'ok'}Logged in{:else if l === 'busy'}<span class="muted">Logging in</span>{:else if l}<span class="error">{tm(l)}</span>{:else}<span class="muted">Not in use</span>{/if}</span>
      {#if shared.accounts.length > 1 || !a.hand || !a.bot}
        <label class="checkrow"><input type="radio" name="hand" checked={a.hand} onchange={() => use(a, false)} /> For edits by hand</label>
        <label class="checkrow"><input type="radio" name="bot" checked={a.bot} onchange={() => use(a, true)} /> For bot edits</label>
      {/if}
      <span class="do">
        {#if l && l !== 'ok' && l !== 'busy'}<button type="button" class="link" onclick={() => checkAccount(a.login)}>Check again</button><button type="button" class="link" disabled={waiting} onclick={() => again(a)}>{a.browser ? 'Log in again' : 'New password'}</button>{/if}
        <Confirm label="Log out" yes={a.browser ? 'Yes, log out' : 'Yes, log out and forget the password'} action={() => out(a)} />
      </span>
    </li>
  {/each}</ul>
{/if}
{#if form}
  <div class="login" role="group" aria-label="Log in to Wikipedia">
    {#if browser}
      {#if waiting}
        <p role="status"><strong>Continue in your browser.</strong> Log in to Wikipedia there and give permission. Then come back here.</p>
        <p><button type="button" onclick={stop}>Cancel</button></p>
      {:else}
        <p class="muted">You log in on Wikipedia itself. The app never sees your password. For another account, first log in with that account in your browser.</p>
        {#if missed && !own}<p class="error" role="alert">{tm(missed)}</p>{/if}
        <p><button type="button" class="main" onclick={throughBrowser}>Log in with the browser</button>
          {#if shared.accounts.length && !own}<button type="button" onclick={() => { adding = false; missed = ''; }}>Cancel</button>{/if}
          {#if !own}<button type="button" class="link" onclick={() => { own = true; missed = ''; }}>Use a bot password</button>{/if}</p>
      {/if}
    {/if}
    {#if !browser || (own && !waiting)}
    <p class="muted">Wikipedia gives apps their own password. Create one, with the right to edit and create pages, and copy the username and password here. Your normal password is not needed. <button type="button" class="link" onclick={() => call('open_address', { what: 'botpasswords' })}>Create a bot password on Wikipedia</button></p>
    <label>Username<input bind:value={login} placeholder="User@wikimanitas" autocomplete="off" spellcheck="false" onkeydown={onkey} /></label>
    <label>App password (bot password)<input type="password" bind:value={password} autocomplete="off" onkeydown={onkey} /></label>
    {#if missed && (own || !browser)}<p class="error" role="alert">{tm(missed)}</p>{/if}
    <p><button type="button" class:main={!browser} disabled={busy || !login.trim() || !password.trim()} onclick={enter}>{busy ? 'Logging in' : 'Log in'}</button>
      {#if shared.accounts.length}<button type="button" onclick={() => { adding = false; missed = ''; }}>Cancel</button>{/if}</p>
    {/if}
  </div>
{:else}<p><button type="button" onclick={() => { login = ''; password = ''; own = false; missed = ''; adding = true; }}>Add another account</button></p>{/if}

<style>
  ul { list-style: none; margin: 8px 0 0; padding: 0; border: 1px solid var(--edge); border-radius: 7px; font-size: 14px; }
  li { display: flex; flex-wrap: wrap; gap: 4px 16px; align-items: center; padding: 9px 13px; }
  li + li { border-top: 1px solid var(--edge); }
  .who { flex: 1 1 65%; overflow-wrap: anywhere; }
  .do { margin-inline-start: auto; display: flex; flex-wrap: wrap; gap: 4px 14px; }
  .login label { display: block; margin-top: 12px; }
  p { margin-top: 10px; font-size: 14px; }
</style>
