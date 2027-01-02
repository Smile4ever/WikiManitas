<script>
  // The window: the bar at the top, the tabs, the visible screen and the line at the bottom. Each is a component of its own.
  // Here is what they share: where the tabs are, what is in the toolbar, the settings, and what happens at the start.
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick } from 'svelte';
  import Alerts from './Alerts.svelte';
  import AppKeys from './AppKeys.svelte';
  import BackgroundWork from './BackgroundWork.svelte';
  import { layout } from './bar.js';
  import CloseQuestion from './CloseQuestion.svelte';
  import ContextMenu from './ContextMenu.svelte';
  import Customize from './Customize.svelte';
  import ExtensionFrames from './ExtensionFrames.svelte';
  import ExtensionScreen from './ExtensionScreen.svelte';
  import ExtensionSidebar from './ExtensionSidebar.svelte';
  import HeaderPanel from './HeaderPanel.svelte';
  import LoginDialog from './LoginDialog.svelte';
  import { overlay } from './overlay.svelte.js';
  import { percent } from './percent.js';
  import { PHONE } from './phone.js';
  import { askLogin, call, loadAccounts, loadInst, say, shared } from './shared.svelte.js';
  import Shortcuts from './Shortcuts.svelte';
  import StatusLine from './StatusLine.svelte';
  import StopSwitch from './StopSwitch.svelte';
  import TabColumn from './TabColumn.svelte';
  import TabKeeper from './TabKeeper.svelte';
  import { active, choose, homeMoved, loadTabs, open, tabs } from './tabs.svelte.js';
  import TabScreen from './TabScreen.svelte';
  import { lookForMessages } from './talkmessage.svelte.js';
  import TopBar from './TopBar.svelte';
  import { actions, tabsInPanel } from './webext.svelte.js';
  import Welcome from './Welcome.svelte';
  import { hostOf } from './wiki.js';
  import WindowTitle from './WindowTitle.svelte';

  const tab = $derived(active());
  // How far the running task is, for the title of the window, its tab and the line at the bottom.
  const running = $derived(
    shared.scheduled ??
      (shared.busy && shared.working ? { done: shared.progress?.ready, total: shared.progress?.total } : null),
  );
  const far = $derived(
    running && shared.paused ? 'Paused' : running ? percent(running.done, running.total) || 'Busy' : '',
  );
  // The database was damaged, or comes from a newer version.
  let trouble = $state(null);
  lookForMessages();

  let windowWidth = $state(innerWidth);
  // On a phone there is no room at the side.
  const wide = $derived(!!shared.inst?.welcomed && !(windowWidth <= 600));
  // The panel of an extension shows the tabs already: then the app has none itself, at the top or at the side.
  const inPanel = $derived(wide && tabsInPanel());
  const vertical = $derived(wide && !inPanel && shared.inst.vertical_tabs);
  /** The tabs are not in the header. */
  const side = $derived(vertical || inPanel);
  /** Whether the tabs can go to the other place. */
  const canTurn = $derived(wide && !inPanel);
  async function turn() {
    overlay.menu = null;
    await call('save_settings', { updated: { vertical_tabs: !shared.inst.vertical_tabs } });
    await loadInst();
  }
  // With many tabs, keep the active one in view.
  $effect(() => {
    tabs.active;
    tabs.list.length;
    vertical;
    windowWidth;
    tick().then(() =>
      document.querySelector('.tab[data-active=true]')?.scrollIntoView({ inline: 'nearest', block: 'nearest' }),
    );
  });

  // What is in the bar at the top. The tabs always are; on a phone the settings too, because there you have no other way to them.
  const FIXED = ['tabs', ...(PHONE ? ['settings'] : [])];
  const buttons = $derived(Object.fromEntries(actions().map((a) => [`ext:${a.x.id}`, a])));
  const bar = $derived(
    shared.inst?.welcomed ? layout(shared.inst.toolbar, shared.inst.toolbar_off, Object.keys(buttons), FIXED) : [],
  );
  // The tabs are elsewhere and "Search" is in front: then its list opens over the button.
  const over = $derived(side && bar.find((id) => !['back', 'forward', 'tabs'].includes(id)) === 'goto');

  // Nothing in between when the settings arrive: two of these at the same time must not both move the tabs.
  async function stored() {
    const inst = await invoke('settings'),
      was = hostOf('');
    shared.inst = inst;
    if (hostOf('') !== was) homeMoved(was, hostOf(''));
  }
  /** Another window changed the settings, such as test mode, or logged in with another account. */
  async function settingsElsewhere() {
    const who = () => JSON.stringify([shared.inst?.user, shared.inst?.mainuser, shared.inst?.accounts]),
      was = who();
    await stored();
    if (who() !== was) await loadAccounts();
  }
  async function setMode(testmode) {
    // Publishing needs an account.
    if (!testmode && !(await askLogin())) return;
    try {
      await invoke('save_settings', { updated: { testmode } });
      await loadInst();
      say('');
      overlay.panel = '';
    } catch (e) {
      say(e, true);
    }
  }

  onMount(() => {
    invoke('trouble').then(
      (r) => (trouble = sessionStorage.getItem('trouble') ? null : r),
      () => {},
    );
    const said = sessionStorage.getItem('said');
    if (said) {
      sessionStorage.removeItem('said');
      say(said);
    }
    const settings = loadInst().catch((e) => say(e, true));
    loadAccounts().catch((e) => say(e, true));
    // Started with --task: that task comes in front.
    loadTabs()
      .then(() => settings)
      .then(() => invoke('startup'))
      .then((r) => {
        if (!r || !shared.inst?.welcomed) return;
        const [task, name, wiki, start] = r;
        const there = tabs.list.find((t) => t.kind === 'workbench' && t.s.task === task);
        if (there) {
          there.s = { ...there.s, step: 'reviewing', start };
          // A screen only looks at this when it opens, and that of the tab in front is open already.
          if (there.id === tabs.active) tabs.round++;
          else choose(there.id);
        } else open('workbench', { task, step: 'reviewing', start }, name, wiki);
      })
      .catch((e) => say(e, true));
    const u = [
      listen('settings', () => settingsElsewhere().catch((e) => say(e, true))),
      listen('trouble', (e) => (trouble = e.payload)),
    ];
    return () => u.forEach((x) => x.then((f) => f()));
  });
</script>

<svelte:window bind:innerWidth={windowWidth} />
<ExtensionFrames />
<CloseQuestion />
<LoginDialog />
{#if shared.inst?.welcomed && tab}<ExtensionScreen {tab} />{/if}
<AppKeys />

{#if shared.inst?.welcomed}{#if shared.customizing}<Customize
      fixed={FIXED}
      tabsHere={!side}
      done={() => (shared.customizing = false)}
    />{:else}<TopBar {tab} {bar} {buttons} {side} {canTurn} {far} {setMode} />{/if}{/if}
<ContextMenu {bar} {buttons} fixed={FIXED} {wide} {vertical} {canTurn} {turn} />
{#if shared.inst?.welcomed && overlay.panel}<HeaderPanel {tab} {side} {over} {windowWidth} {setMode} />{/if}

<div class="body">
  {#if vertical}<TabColumn {far} />{/if}
  {#if wide}<ExtensionSidebar />{/if}
  <div class="screen">
    <StatusLine {far} />
    <Alerts bind:trouble />
    {#if overlay.help}<Shortcuts letters={shared.inst?.letters ?? true} close={() => (overlay.help = false)} />{/if}
    <StopSwitch />

    {#if trouble?.fatal}<p></p>
    {:else if shared.inst && !shared.inst.welcomed}<Welcome />
    {:else}{#key `${tabs.active} ${tabs.round}`}<TabScreen {tab} {stored} />{/key}{/if}
  </div>
</div>

<!-- These show nothing. They are last, so that they look at a change after the screens have handled it. -->
<WindowTitle {tab} {running} {far} />
<TabKeeper />
<BackgroundWork />

<style>
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  /* The screens look at the room that the tabs at the side leave, not at the window. */
  .screen {
    container: screen / inline-size;
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  /* The header already has a line below it. */
  .screen > :global(.status + *) {
    border-top: 0;
  }
</style>
