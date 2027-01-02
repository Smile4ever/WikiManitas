<script>
  // Logging in at the moment you need it, over what you were doing: nothing behind it changes. `askLogin` opens it.
  import { shared } from './shared.svelte.js';
  import Accounts from './Accounts.svelte';
  const show = (d) => {
    d.showModal();
  };
  const account = $derived(shared.accounts.find((a) => a.hand) ?? shared.accounts[0]);
  function done() {
    const answer = shared.login;
    shared.login = null;
    answer?.(shared.accounts.length > 0);
  }
  // Logged in, and nothing is missing: then there is nothing left to read here.
  $effect(() => {
    if (shared.login && account && shared.missing[account.login]?.length === 0) done();
  });
</script>

{#if shared.login}
  <!-- Keys must not reach the screen behind it. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <dialog aria-labelledby="login-needed" {@attach show} onclose={done} onkeydown={(e) => e.stopPropagation()}>
    <h2 id="login-needed">{account ? 'Logged in' : 'Log in to go on'}</h2>
    {#if !account}<p>You need a Wikipedia account for this. What you were doing stays as it is.</p>{/if}
    <Accounts />
    <p class="buttons">
      {#if account}<button type="button" class="main" onclick={done}>Continue</button>{:else}<button
          type="button"
          onclick={done}
        >
          Not now
        </button>{/if}
    </p>
  </dialog>
{/if}

<style>
  dialog {
    width: min(600px, 94vw);
    max-height: 90vh;
    overflow-y: auto;
    padding: 18px 20px;
    border: 1px solid var(--edge);
    border-radius: 9px;
    background: var(--surface);
    color: inherit;
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 0.35);
  }
  h2 {
    margin: 0 0 8px;
    font-size: 18px;
  }
  p {
    margin: 0 0 10px;
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    margin: 16px 0 0;
  }
</style>
