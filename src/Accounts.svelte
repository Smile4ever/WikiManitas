<script>
  import { onDestroy } from 'svelte';
  import { tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { shared, call, say, loadAccounts, checkAccount, checkMissing } from './shared.svelte.js';
  import { isBotPassword, mistake, read } from './botpassword.js';
  import BotSteps from './BotSteps.svelte';
  import Confirm from './Confirm.svelte';
  import Grants, { nameOf } from './Grants.svelte';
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
  const REFUSED =
    'You did not give permission, so WikiManitas is not logged in. Was it the wrong account? Then log out of Wikipedia first, go back to WikiManitas and try again. You can then log in with the right one.';
  const LOGOUT = 'Log out of Wikipedia';
  const BACK = 'Back to WikiManitas';
  $effect(() => {
    shared.inst?.oauth_client;
    invoke('account_browser').then(
      (r) => (browser = r),
      () => {},
    );
  });
  onDestroy(() => {
    if (waiting) stop();
  });
  const stop = () => invoke('account_oauth_stop').catch(() => {});
  async function throughBrowser() {
    waiting = true;
    missed = '';
    try {
      say(
        await invoke('account_oauth', { ready: READY, failed: FAILED, refused: REFUSED, logout: LOGOUT, back: BACK }),
      );
      adding = false;
      await loadAccounts();
    } catch (e) {
      if (String(e) !== 'Logging in was stopped.') missed = String(e);
    }
    waiting = false;
  }
  const form = $derived(adding || !shared.accounts.length);
  async function enter() {
    if (busy || !login.trim() || !password.trim()) return;
    filled = false;
    const wrong = mistake(login, password);
    if (wrong) {
      // Your normal password does not have to stay on the screen either.
      if (!isBotPassword(password)) password = '';
      missed =
        wrong === 'name'
          ? 'That looks like your normal username. Here you need the one that Wikipedia gives for this app, such as Name@WikiManitas.'
          : 'That is not a bot password: those have at least 32 small letters and digits. Your normal password does not belong here, so nothing was sent.';
      return;
    }
    busy = true;
    missed = '';
    try {
      say(await invoke('account_login', { login, password }));
      login = '';
      password = '';
      adding = false;
      await loadAccounts();
    } catch (e) {
      missed = String(e);
    }
    busy = false;
  }
  // Both at once, from the page that Wikipedia shows.
  let filled = $state(false);
  function take(text, html) {
    const r = read(text, html);
    if (!r) return false;
    if (r.login) login = r.login;
    password = r.password;
    missed = '';
    filled = !!r.login;
    return true;
  }
  function paste(e) {
    if (take(e.clipboardData?.getData('text/plain'), e.clipboardData?.getData('text/html'))) e.preventDefault();
  }
  /** Some keyboards of phones put the text in without pasting. In this field a password would be readable. */
  function typed() {
    const text = login;
    filled = false;
    if (read(text)) {
      login = '';
      take(text);
    }
  }
  // What an account may not do yet, before you run into it.
  $effect(() => {
    for (const a of shared.accounts)
      if (shared.logins[a.login] === 'ok' && shared.missing[a.login] === undefined) checkMissing(a.login);
  });
  const appOf = (l) => (l.includes('@') ? l.split('@').at(-1) : '');
  async function recheck(a) {
    await checkMissing(a.login, true);
    await checkAccount(a.login);
  }
  const onkey = (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      enter();
    }
  };
  // With one account that does everything there is nothing to choose.
  const choice = $derived(shared.accounts.length > 1 || shared.accounts.some((a) => !a.hand || !a.bot));
  async function use(login, bot) {
    await call('account_use', { login, bot });
    await loadAccounts();
  }
  async function out(a) {
    await call('account_remove', { login: a.login });
    await loadAccounts();
  }
  // A new password for an account that could not log in.
  function again(a) {
    if (a.browser) {
      adding = true;
      own = false;
      throughBrowser();
      return;
    }
    own = true;
    login = a.login;
    password = '';
    missed = '';
    adding = true;
  }
</script>

{#if shared.accounts.length}
  <ul>
    {#each shared.accounts as a (a.login)}{@const l = shared.logins[a.login]}{@const wrong =
        l && l !== 'ok' && l !== 'busy'}
      <li>
        <span class="initial" aria-hidden="true">{[...a.name][0]?.toUpperCase()}</span>
        <span class="who">
          <strong><bdi>{a.name}</bdi></strong>
          <span class="muted">
            {#if a.browser}<span>Through the browser</span>{:else}<span>Bot password</span> ·
              <span dir="ltr">{a.login}</span>{/if}
          </span>
        </span>
        <span class="state" class:ok={l === 'ok'} class:wrong role="status">
          {#if l === 'ok'}Logged in{:else if l === 'busy'}Logging in{:else if l}{tm(l)}{:else}Not in use{/if}
        </span>
        <span class="do">
          {#if wrong}<button type="button" onclick={() => checkAccount(a.login)}>Check again</button><button
              type="button"
              disabled={waiting}
              onclick={() => again(a)}
            >
              {a.browser ? 'Log in again' : 'New password'}
            </button>{/if}
          <Confirm
            label="Log out"
            yes={a.browser ? 'Yes, log out' : 'Yes, log out and forget the password'}
            action={() => out(a)}
          />
        </span>
        {#if shared.missing[a.login]?.length}
          <div class="missing">
            <strong>Not allowed yet</strong>
            <Grants only={shared.missing[a.login]} named={!a.browser} />
            {#if a.browser}<button type="button" disabled={waiting} onclick={() => again(a)}>Log in again</button>
            {:else}<p class="muted">
                Tick these on Wikipedia and click "{nameOf('update')}". Your password stays the same.
              </p>
              <button
                type="button"
                onclick={() => call('open_address', { what: 'botpasswords', source: appOf(a.login) })}
              >
                Open the page on Wikipedia
              </button> <button type="button" onclick={() => recheck(a)}>Check again</button>{/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
  {#if choice}
    <div class="roles">
      {@render role(
        'Account for edits by hand',
        'Fighting vandalism, single pages and messages. Always without the bot flag.',
        false,
      )}
      {@render role('Account for tasks', 'Tasks on many pages, and outdated sentences.', true)}
    </div>
  {/if}
{/if}
{#snippet role(name, what, bot)}
  {@const now = shared.accounts.find((a) => (bot ? a.bot : a.hand))?.login ?? ''}
  <label>
    <span><strong>{name}</strong><span class="muted">{what}</span></span>
    <select value={now} onchange={(e) => use(e.currentTarget.value, bot)}>
      {#if !now}<option value="" disabled>Choose an account</option>{/if}
      {#each shared.accounts as a (a.login)}<option value={a.login}>
          {shared.accounts.some((b) => b !== a && b.name === a.name) ? a.login : a.name}
        </option>{/each}
    </select>
  </label>
{/snippet}
{#if form}
  <div class="login" class:more={shared.accounts.length} role="group" aria-label="Log in to Wikipedia">
    {#if browser}
      {#if waiting}
        <p role="status">
          <strong>Continue in your browser.</strong> Log in to Wikipedia there and give permission. Then come back here.
        </p>
        <p><button type="button" onclick={stop}>Cancel</button></p>
      {:else}
        <p class="muted">
          You log in on Wikipedia itself. The app never sees your password. For another account, first log in with that
          account in your browser.
        </p>
        {#if missed && !own}<p class="error" role="alert">{tm(missed)}</p>{/if}
        <p>
          <button type="button" class="main" onclick={throughBrowser}>Log in with the browser</button>
          {#if shared.accounts.length && !own}<button
              type="button"
              onclick={() => {
                adding = false;
                missed = '';
              }}
            >
              Cancel
            </button>{/if}
          {#if !own}<button
              type="button"
              class="link"
              onclick={() => {
                own = true;
                missed = '';
              }}
            >
              Use a bot password
            </button>{/if}
        </p>
      {/if}
    {/if}
    {#if !browser || (own && !waiting)}
      <BotSteps app={shared.accounts.some((a) => a.login === login) ? appOf(login) : ''} />
      <label>
        Username<input
          bind:value={login}
          placeholder="Name@WikiManitas"
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          onpaste={paste}
          oninput={typed}
          onkeydown={onkey}
        />
      </label>
      <label>
        App password (bot password)<input
          type="password"
          bind:value={password}
          autocomplete="off"
          onpaste={paste}
          onkeydown={onkey}
        />
      </label>
      <p class="muted" role="status">
        {#if filled}Both fields are filled in. Check the username, and then log in.{/if}
      </p>
      {#if missed && (own || !browser)}<p class="error" role="alert">{tm(missed)}</p>{/if}
      <p>
        <button
          type="button"
          class:main={!browser}
          disabled={busy || !login.trim() || !password.trim()}
          onclick={enter}
        >
          {busy ? 'Logging in' : 'Log in'}
        </button>
        {#if shared.accounts.length}<button
            type="button"
            onclick={() => {
              adding = false;
              missed = '';
            }}
          >
            Cancel
          </button>{/if}
      </p>
    {/if}
  </div>
{:else}<p class="add">
    <button
      type="button"
      onclick={() => {
        login = '';
        password = '';
        own = false;
        missed = '';
        adding = true;
      }}
    >
      Add another account
    </button>{#if !choice}<span class="muted">
        {shared.accounts[0].robot
          ? 'Do you also have a normal account? Add it, and choose what each account does.'
          : 'Do you also have a bot account? Add it, and choose what each account does.'}
      </span>{/if}
  </p>{/if}

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 10px 0 0;
    display: grid;
    gap: 8px;
    font-size: 14px;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 14px;
    align-items: center;
    padding: 12px 14px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    background: var(--surface);
  }
  .initial {
    flex: none;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: var(--choose);
    color: var(--accent);
    font-size: 16px;
    font-weight: 650;
  }
  .who {
    flex: 1 1 140px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .who strong {
    display: block;
    font-size: 15px;
  }
  .who > .muted {
    font-size: 13px;
  }
  .state {
    display: flex;
    gap: 7px;
    align-items: baseline;
    color: var(--muted);
  }
  .state::before {
    content: '';
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: currentColor;
  }
  .state.ok {
    color: var(--text);
  }
  .state.ok::before {
    background: light-dark(#2c8049, #7fcf98);
  }
  /* What went wrong can be a long sentence: a line of its own. */
  .state.wrong {
    flex-basis: 100%;
    order: 1;
    color: var(--error);
    overflow-wrap: anywhere;
  }
  .state.wrong + .do {
    order: 2;
  }
  .do {
    margin-inline-start: auto;
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px 8px;
  }
  .missing {
    flex-basis: 100%;
    order: 3;
  }
  .roles {
    margin-top: 20px;
    font-size: 14px;
  }
  .roles label {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 20px;
    align-items: center;
    margin: 0;
    padding: 12px 0;
    border-top: 1px solid var(--edge);
  }
  .roles label > span {
    flex: 1 1 240px;
  }
  .roles label > span > * {
    display: block;
  }
  .roles select {
    flex: 0 1 220px;
    width: auto;
    min-width: 0;
  }
  .login label {
    display: block;
    margin-top: 12px;
  }
  .login.more {
    margin-top: 12px;
    padding: 4px 14px 14px;
    border: 1px solid var(--edge);
    border-radius: 8px;
  }
  p {
    margin-top: 10px;
    font-size: 14px;
  }
  .add {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: center;
    margin-top: 14px;
  }
  .add button {
    flex: none;
  }
  .add span {
    flex: 1 1 240px;
    font-size: 13px;
  }
</style>
