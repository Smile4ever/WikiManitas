<script>
  // The panel that is open under the header: the list of tabs, the help of the AI, your account, a message or test mode. `overlay.panel` says which one.
  import AccountMenu from './AccountMenu.svelte';
  import Accounts from './Accounts.svelte';
  import Help from './Help.svelte';
  import { tm } from './i18n.js';
  import { accountHere, overlay } from './overlay.svelte.js';
  import Remind from './Remind.svelte';
  import { shared } from './shared.svelte.js';
  import TabList from './TabList.svelte';
  import { open } from './tabs.svelte.js';
  import { readMessage, talk } from './talkmessage.svelte.js';
  // `side`: the tabs are not in the header. `over`: the list of tabs opens over the button "Search".
  let { tab, side, over, windowWidth, setMode } = $props();
  const account = $derived(accountHere());
  /** Puts a panel under the button that opened it, wherever that is in the bar. */
  const under = (item) => (el) => {
    const r = document.querySelector(`header [data-item="${item}"]`)?.getBoundingClientRect();
    if (!r?.width) return;
    const left = r.left + r.width / 2 > windowWidth / 2 ? r.right - el.offsetWidth : r.left;
    Object.assign(el.style, {
      insetInline: 'auto',
      marginInline: '0',
      left: `${Math.max(12, Math.min(left, windowWidth - el.offsetWidth - 12))}px`,
    });
  };
</script>

<div class="anchor">
  {#if overlay.panel === 'tabs'}<div class="panel" class:start={over} {@attach over ? under('goto') : undefined}>
      <TabList asked={overlay.asked} {side} done={() => (overlay.panel = '')} />
    </div>
  {:else if overlay.panel === 'aihelp'}<div class="panel end" {@attach under('aihelp')}>
      <Help
        {tab}
        message={shared.failed.length
          ? shared.failed.map((x) => tm(x.text)).join('\n')
          : shared.error
            ? shared.text
            : ''}
        done={() => (overlay.panel = '')}
      />
    </div>
  {:else if overlay.panel === 'remind'}<div class="panel end">
      <strong><bdi>{overlay.remembered.title}</bdi></strong><Remind
        {...overlay.remembered}
        close={() => (overlay.panel = '')}
      />
    </div>
  {:else if overlay.panel === 'account' && !overlay.loggingIn && account}<div
      class="panel end mine"
      {@attach under('account')}
    >
      <AccountMenu {account} done={() => (overlay.panel = '')} />
    </div>
  {:else}<div class="panel end" {@attach under(overlay.panel)}>
      {#if overlay.panel === 'account'}<Accounts />
      {:else if overlay.panel === 'message'}{#if talk.message}<p>
            {talk.message.who || 'Somebody'} wrote on your talk page{talk.message.what ? `: ${talk.message.what}` : '.'}
          </p>
          <button
            class="main"
            onclick={() => {
              overlay.panel = '';
              open('talk', { title: talk.message.title }, talk.message.title, talk.message.wiki);
            }}
          >
            Open talk page
          </button> <button onclick={readMessage}>Mark as read</button>{/if}
      {:else}<p>
          Everything works, but nothing is published. What you already approved in test mode stays unpublished until you
          approve it again.
        </p>
        <button class="main" onclick={() => setMode(false)}>Start publishing</button>{/if}
      <button onclick={() => (overlay.panel = '')}>Close</button>
    </div>{/if}
</div>

<style>
  /* Without height of its own, so that opening a panel moves nothing. */
  .anchor {
    position: relative;
    z-index: 5;
    height: 0;
  }
  .panel {
    position: absolute;
    top: 6px;
    inset-inline: 0;
    width: min(640px, 100% - 24px);
    max-height: 75vh;
    overflow-y: auto;
    margin-inline: auto;
    padding: 10px;
    background: var(--surface);
    border: 1px solid var(--edge);
    border-radius: 8px;
    box-shadow: 0 8px 28px rgb(0 0 0 / 0.25);
  }
  /* Below the button it belongs to. */
  .panel.end {
    width: min(480px, 100% - 24px);
    margin-inline: auto 12px;
    padding: 10px 16px 14px;
  }
  .panel.mine {
    width: min(340px, 100% - 24px);
    padding: 8px;
  }
  .panel > button {
    margin-top: 10px;
  }
  .panel p {
    font-size: 14px;
  }
  /* Over the field in the header, so that there is one field to type in. */
  .panel.start {
    top: -46px;
    margin-inline: 8px auto;
  }
</style>
