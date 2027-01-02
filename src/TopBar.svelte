<script>
  // The bar at the top: the tabs, and the buttons you chose for it. Which ones, and in which order, is in `bar`.
  import { isSpace } from './bar.js';
  import { partName } from './Customize.svelte';
  import { accountHere, byBot, loginHere, overlay, toggle } from './overlay.svelte.js';
  import { aiOn, shared, withKey } from './shared.svelte.js';
  import TabRow from './TabRow.svelte';
  import { canGo, go, open, refresh, reopen, tabs } from './tabs.svelte.js';
  import { talk } from './talkmessage.svelte.js';
  import { buttonMenu, press } from './webext.svelte.js';
  import { FIRST } from './window.js';
  // `buttons` has the buttons of extensions. `side`: the tabs are not here but at the side.
  let { tab, bar, buttons, side, canTurn, far, setMode } = $props();
  const account = $derived(accountHere());
  const login = $derived(loginHere());
  /** Right-click on the bar or on one of its buttons. */
  function barMenu(e) {
    if (e.defaultPrevented || e.shiftKey || !(FIRST || canTurn)) return;
    e.preventDefault();
    const el = e.target.closest('[data-item]'),
      r = (el ?? e.currentTarget).getBoundingClientRect();
    overlay.menu = {
      bar: el?.dataset.item ?? 'bar',
      from: el,
      label: 'Toolbar',
      x: e.clientX || r.left,
      y: e.clientY || r.bottom,
    };
  }
  /** The menu of the button of an extension. */
  function openButtonMenu(e, x) {
    const r = e.currentTarget.getBoundingClientRect(),
      m = buttonMenu(x, { from: e.currentTarget, x: e.clientX || r.left, y: e.clientY || r.bottom });
    if (m) {
      e.preventDefault();
      overlay.menu = { ...m, bar: `ext:${x.id}` };
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<header oncontextmenu={barMenu}>
  <h1 class="hidden">WikiManitas</h1>
  {#each bar as id (id)}
    {#if id === 'tabs'}{#if !side}<TabRow {far} />{/if}
    {:else if id === 'back'}<button
        data-item={id}
        class="go"
        disabled={!canGo(-1)}
        aria-label="Back"
        title="Back (Alt+←)"
        onclick={() => go(-1)}
      >
        <span translate="no">←</span>
      </button>
    {:else if id === 'forward'}<button
        data-item={id}
        class="go"
        disabled={!canGo(1)}
        aria-label="Forward"
        title="Forward (Alt+→)"
        onclick={() => go(1)}
      >
        <span translate="no">→</span>
      </button>
    {:else if id === 'goto'}<button
        data-item={id}
        class="goto"
        class:field={side}
        aria-expanded={overlay.panel === 'tabs'}
        title={withKey('Search tabs, tasks, settings and pages', 'search')}
        onclick={() => toggle('tabs')}
      >
        Search
      </button>
    {:else if isSpace(id)}<span class="space" data-item={id}></span>
    {:else if buttons[id]}{@const a = buttons[id]}<button
        data-item={id}
        class="extension"
        disabled={a.off}
        title={a.title}
        aria-label={a.title}
        translate="no"
        onclick={() => press(a)}
        oncontextmenu={(e) => openButtonMenu(e, a.x)}
      >
        {#if a.icon}<img src={a.icon} alt="" width="18" height="18" />{:else}{a.title.slice(
            0,
            2,
          )}{/if}{#if a.badge}<span class="badge" style:background={a.color || null}>{a.badge}</span>{/if}
      </button>
    {:else if id === 'aihelp'}{#if aiOn()}<button
          data-item={id}
          aria-expanded={overlay.panel === 'aihelp'}
          title="Ask the AI how something works in WikiManitas"
          onclick={() => toggle('aihelp')}
        >
          AI, help me!
        </button>{/if}
    {:else if id === 'shortcuts'}<button
        data-item={id}
        class="helpbutton"
        aria-expanded={overlay.help}
        onclick={() => (overlay.help = !overlay.help)}
      >
        Shortcuts
      </button>
    {:else if id === 'settings'}<button data-item={id} onclick={() => open('settings')}>Settings</button>
    {:else if id === 'message'}{#if talk.message}<button
          data-item={id}
          class="message"
          aria-expanded={overlay.panel === 'message'}
          aria-label="New message on your talk page"
          title="New message on your talk page"
          onclick={() => toggle('message')}
        >
          <span translate="no">✉</span>
        </button>{/if}
    {:else if id === 'account'}<button
        data-item={id}
        class="account"
        aria-expanded={overlay.panel === 'account'}
        title={byBot() ? 'Account for tasks' : 'Account for edits by hand'}
        onclick={() => toggle('account')}
      >
        {#if !account}Log in{:else if login === 'ok'}<span dir="auto">
            {account.name}
          </span>{:else if login === 'busy'}Logging in{:else}<span class="error">
            {account.name}: not logged in
          </span>{/if}
      </button>
    {:else if id === 'mode'}
      <!-- Switching it on is always safe. Switching it off first says what that means. -->
      <button
        data-item={id}
        class="mode"
        role="switch"
        aria-checked={shared.inst.testmode}
        title={shared.inst.testmode
          ? 'Nothing is published'
          : tab?.wiki
            ? `What you approve is published on ${tab.wiki}`
            : 'Approving publishes to Wikipedia'}
        onclick={() => (shared.inst.testmode ? toggle('mode') : setMode(true))}
      >
        Test mode<span class="switch"></span>
      </button>
    {:else if id === 'refresh'}<button
        data-item={id}
        title={withKey('Refresh', 'refresh')}
        onclick={() => refresh(tabs.active)}
      >
        Refresh
      </button>
    {:else if id === 'reopen'}<button data-item={id} title={withKey('Reopen closed tab', 'reopen')} onclick={reopen}>
        Reopen closed tab
      </button>
    {:else if partName(id)}<button data-item={id} onclick={() => open(id.slice(5))}>{partName(id)}</button>{/if}
  {/each}
  <span class="break"></span>
</header>

<style>
  /* With more buttons than fit, the bar scrolls. */
  header {
    display: flex;
    flex: none;
    gap: 8px;
    align-items: center;
    padding: 7px 12px;
    overflow-x: auto;
    scrollbar-width: thin;
    border-bottom: 1px solid var(--edge);
    font-size: 14px;
  }
  .break {
    display: none;
  }
  header > button {
    flex: none;
  }
  .go {
    padding-inline: 9px;
  }
  .go:disabled {
    opacity: 0.4;
  }
  :global([dir='rtl']) .go span {
    display: inline-block;
    transform: scaleX(-1);
  }
  .extension {
    position: relative;
    padding-inline: 8px;
  }
  .extension img {
    display: block;
  }
  .extension:disabled {
    opacity: 0.45;
  }
  .badge {
    position: absolute;
    inset-block-end: -5px;
    inset-inline-end: -4px;
    padding: 0 4px;
    border-radius: 6px;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 11px;
    font-weight: 650;
    line-height: 15px;
  }
  .account {
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* With the tabs at the side there is room for something that looks like a search field. */
  header > .field {
    flex: 0 1 360px;
    text-align: start;
    color: var(--muted);
  }
  @media (max-width: 900px) {
    header .helpbutton {
      display: none;
    }
  }
  @media (max-width: 700px) {
    header .goto {
      display: none;
    }
  }
  /* A phone: the tabs on a row of their own. */
  @media (max-width: 600px) {
    header {
      flex-wrap: wrap;
      gap: 6px;
      padding: 6px 10px;
    }
    header > .space,
    header > .go {
      display: none;
    }
    header > .break {
      display: block;
      order: 1;
      flex: 0 0 100%;
    }
    header > button {
      padding-inline: 9px;
    }
    header > .account {
      flex: 0 1 auto;
      min-width: 0;
      max-width: none;
    }
    /* Short, so that the buttons fit on one row. Its name stays for screen readers. */
    header > [data-item='aihelp'] {
      min-width: 40px;
      font-size: 0;
    }
    header > [data-item='aihelp']::after {
      content: '?' / '';
      font-size: 15px;
      font-weight: 600;
    }
  }
  /* While you type, the keyboard leaves little: then only the tabs. */
  @media (max-width: 600px) and (max-height: 500px) {
    :global(body:has(.screen :is(input:not([type='checkbox'], [type='radio']), textarea):focus))
      header
      > :is(button:not(.plus), .break) {
      display: none;
    }
  }
  .space {
    flex: 1;
  }
  .message {
    background: var(--warning);
  }
  .mode {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .mode[aria-checked='false'] {
    background: var(--warning);
  }
  .switch {
    flex: none;
    display: flex;
    width: 30px;
    padding: 2px;
    border: 1px solid var(--muted);
    border-radius: 9px;
  }
  .switch::before {
    content: '';
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--muted);
  }
  [aria-checked='true'] > .switch {
    justify-content: end;
    border-color: var(--accent);
    background: var(--accent);
  }
  [aria-checked='true'] > .switch::before {
    background: var(--on-accent);
  }
</style>
