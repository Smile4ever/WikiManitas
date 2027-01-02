<script>
  // The keys that work everywhere, the buttons on the side of a mouse, and the back button of a phone. Shows nothing itself.
  // The keys of one screen are in that screen.
  import { onBackButtonPress } from '@tauri-apps/api/app';
  import { quiet } from './keys.js';
  import { overlay, toggle } from './overlay.svelte.js';
  import { PHONE } from './phone.js';
  import { digit, isKey, shared } from './shared.svelte.js';
  import {
    active,
    canGo,
    choose,
    closetab,
    go,
    move,
    newWindow,
    open,
    refresh,
    reopen,
    shift,
    tabs,
  } from './tabs.svelte.js';
  import { shortcut } from './webext.svelte.js';
  const tab = $derived(active());
  /** The buttons on the side of a mouse. */
  function sideButton(e) {
    const step = { 3: -1, 4: 1 }[e.button];
    if (step) {
      e.preventDefault();
      if (shared.inst?.welcomed && e.type === 'mouseup') go(step);
    }
  }
  /** The keys for tabs and help. These also work when the keyboard is in a preview or in a page of an extension. */
  function tabKey(e) {
    const n = digit(e);
    const ctrl = (e.ctrlKey || e.metaKey) && !e.altKey;
    const k = e.key.toLowerCase();
    if (isKey(e, 'back') || isKey(e, 'forward')) go(isKey(e, 'back') ? -1 : 1);
    else if (ctrl && n) {
      if (tabs.list[n - 1]) choose(tabs.list[n - 1].id);
    } else if (isKey(e, 'newwindow') && !PHONE) {
      if (!e.repeat) newWindow();
    } else if (isKey(e, 'newtab')) open('start');
    else if (isKey(e, 'reopen')) reopen();
    // Not the whole window but this tab. In a task, F5 calculates proposals.
    else if (isKey(e, 'refresh')) {
      if (!e.repeat && !(isKey(e, 'calculate') && tab?.kind === 'workbench')) refresh(tabs.active);
    } else if (isKey(e, 'search')) {
      if (!e.repeat) toggle('tabs');
    } else if (isKey(e, 'closetab')) {
      if (!e.repeat) closetab(tabs.active);
    } else if (ctrl && e.shiftKey && (k === 'pageup' || k === 'pagedown'))
      move(tabs.active, tabs.list.findIndex((t) => t.id === tabs.active) + (k === 'pageup' ? -1 : 1));
    else if (e.ctrlKey && k === 'tab') shift(e.shiftKey ? -1 : 1);
    else if (e.key === 'F1' && !e.shiftKey) overlay.help = !overlay.help;
    else return false;
    return true;
  }
  /** A key from a frame: `detail` says which one. Nothing that publishes or decides listens to this, because an extension can make such a key itself. */
  function frameKey(e) {
    if (shared.inst?.welcomed && (tabKey(e.detail) || shortcut(e.detail) || quiet(e.detail))) e.preventDefault();
  }
  function onkey(e) {
    if (!shared.inst?.welcomed) return;
    const typing = /INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
    if (tabKey(e)) {
      /* done */
    }
    // The screens save themselves; without this the browser offers to save the window as a web page.
    else if (isKey(e, 'save')) {
      /* only stop the browser */
    } else if (e.key === '?' && !typing) overlay.help = !overlay.help;
    else if (e.key === 'Escape' && typing) e.target.blur();
    else if (e.key === 'Escape' && (overlay.help || overlay.panel)) {
      overlay.help = false;
      overlay.panel = '';
    } else if (e.key === 'Escape' && shared.customizing) shared.customizing = false;
    else if (e.key === 'Escape' && shared.arranging) shared.arranging = false;
    // The keys of the app itself come first.
    else if (!e.repeat && shortcut(e)) {
      /* an extension has it */
    } else if (quiet(e)) {
      /* the browser would load or print the window */
    } else return;
    e.preventDefault();
  }
  // The back button of a phone: closes what is open over the screen, then goes to where you were. From the start screen Android leaves the app, as it does by itself when nobody listens.
  function phoneBack() {
    if (overlay.menu) overlay.menu = null;
    else if (overlay.panel || overlay.help) {
      overlay.panel = '';
      overlay.help = false;
    } else if (shared.customizing) shared.customizing = false;
    // The screen can have something open itself.
    else if (!dispatchEvent(new CustomEvent('phoneback', { cancelable: true }))) {
      /* closed */
    } else if (canGo(-1)) go(-1);
    else open('start');
  }
  const canBack = $derived(
    PHONE &&
      !!shared.inst?.welcomed &&
      !!(
        overlay.menu ||
        overlay.panel ||
        overlay.help ||
        shared.customizing ||
        shared.arranging ||
        (tab && tab.kind !== 'start')
      ),
  );
  $effect(() => {
    if (!canBack) return;
    const l = onBackButtonPress(phoneBack);
    l.catch((e) => console.error(e));
    return () => l.then((x) => x.unregister()).catch((e) => console.error(e));
  });
</script>

<svelte:window onkeydown={onkey} onmousedown={sideButton} onmouseup={sideButton} onframekey={frameKey} />
