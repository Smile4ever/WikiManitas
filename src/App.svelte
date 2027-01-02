<script>
  import { tm, parts } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow, ProgressBarStatus } from '@tauri-apps/api/window';
  import { onBackButtonPress } from '@tauri-apps/api/app';
  import { onMount, tick, untrack } from 'svelte';
  import { quiet } from './keys.js';
  import {
    aiOn,
    askLogin,
    isKey,
    withKey,
    shared,
    say,
    call,
    loadInst,
    notify,
    loadAccounts,
    checkAccount,
    checkUpdate,
    countVersions,
  } from './shared.svelte.js';
  import Workbench from './Workbench.svelte';
  import Sentences from './Sentences.svelte';
  import Settings from './Settings.svelte';
  import Accounts from './Accounts.svelte';
  import AccountMenu from './AccountMenu.svelte';
  import LoginDialog from './LoginDialog.svelte';
  import Welcome from './Welcome.svelte';
  import Shortcuts from './Shortcuts.svelte';
  import Start from './Start.svelte';
  import Vandalism from './Vandalism.svelte';
  import Watchlist from './Watchlist.svelte';
  import Talk from './Talk.svelte';
  import Five from './Five.svelte';
  import Versions from './Versions.svelte';
  import Links from './Links.svelte';
  import Article from './Article.svelte';
  import Assessment from './Assessment.svelte';
  import Wikidata from './Wikidata.svelte';
  import Item from './Item.svelte';
  import Translation from './Translation.svelte';
  import Log from './Log.svelte';
  import Trash from './Trash.svelte';
  import Figures from './Figures.svelte';
  import Remind from './Remind.svelte';
  import { toTell } from './remind.js';
  import News from './News.svelte';
  import Iabot from './Iabot.svelte';
  import {
    actions,
    buttonMenu,
    menuClosed,
    press,
    screenMenu,
    shortcut,
    shown,
    showOptions,
    tabMenu,
    tabsInPanel,
  } from './webext.svelte.js';
  import Chat from './Chat.svelte';
  import { beginChat, looksAt } from './chats.svelte.js';
  import TabList from './TabList.svelte';
  import SinglePage from './SinglePage.svelte';
  import { fileIn, linkUnder, selectedUrl } from './linkat.js';
  import { findIn, projectOf, quoted, searchFor } from './selected.js';
  import { replaceEverywhere } from './newtask.js';
  import { digit } from './shared.svelte.js';
  import { previewTarget, wikiOrigin } from './preview.js';
  import { FIRST } from './window.js';
  import CloseQuestion from './CloseQuestion.svelte';
  import {
    NAMES,
    taskName,
    tabs,
    active,
    choose,
    open,
    closetab,
    closeOthers,
    move,
    shift,
    tabWiki,
    reopen,
    canReopen,
    duplicate,
    refresh,
    loadTabs,
    snapshot,
    short,
    homeMoved,
    isFavourite,
    toggleFavourite,
    visited,
    canGo,
    go,
    keysOf,
    showKey,
    onlyHere,
    newWindow,
    canMoveOut,
    moveOut,
    openInWindow,
  } from './tabs.svelte.js';
  import { hostOf, languageOf, verdictKey } from './wiki.js';
  import { useWording } from './phrases.js';
  import Report from './Report.svelte';
  import Help from './Help.svelte';
  import { switchExtension, updateExtensions, updateWikiScripts } from './extensions.svelte.js';
  import ClaudeLimit from './ClaudeLimit.svelte';
  import ExtensionFrames from './ExtensionFrames.svelte';
  import ExtensionPage from './ExtensionPage.svelte';
  import ExtensionScreen from './ExtensionScreen.svelte';
  import ExtensionSidebar from './ExtensionSidebar.svelte';
  import { PHONE } from './phone.js';
  import { percent } from './percent.js';
  import { isSpace, layout } from './bar.js';
  import MenuIcon from './MenuIcon.svelte';
  import Customize, { partName } from './Customize.svelte';

  const tab = $derived(active());
  // The window is called after the visible tab, so you also recognize it in the taskbar and with Alt+Tab.
  const windowTitle = $derived(
    tab && shared.inst?.welcomed
      ? `${tab.name}${tab.wiki ? ` (${short(tab.wiki)})` : ''} – WikiManitas`
      : 'WikiManitas',
  );
  // While a task runs, the title starts with how far it is, and the button in the taskbar fills up.
  const running = $derived(
    shared.scheduled ??
      (shared.busy && shared.working ? { done: shared.progress?.ready, total: shared.progress?.total } : null),
  );
  const far = $derived(
    running && shared.paused ? 'Paused' : running ? percent(running.done, running.total) || 'Busy' : '',
  );
  const fullTitle = $derived(far ? `${far} – ${windowTitle}` : windowTitle);
  // The tab with the tasks, and that of the task itself, do the same when it started by itself. Only what you see changes: the name itself is kept, and is in the title of the window.
  const label = (t) =>
    t.kind === 'workbench' && shared.scheduled && far && (!t.s.task || t.s.task === shared.scheduled.task)
      ? `${far} – ${t.name}`
      : t.name;
  $effect(() => {
    document.title = fullTitle;
    if (!PHONE)
      getCurrentWindow()
        .setTitle(fullTitle)
        .catch((e) => console.error(e));
  });
  const filled = $derived(
    !running ? -1 : running.total > 0 ? Math.floor(Math.min(running.done / running.total, 1) * 100) : 0,
  );
  $effect(() => {
    if (PHONE) return;
    getCurrentWindow()
      .setProgressBar(
        filled < 0
          ? { status: ProgressBarStatus.None }
          : filled
            ? { status: shared.paused ? ProgressBarStatus.Paused : ProgressBarStatus.Normal, progress: filled }
            : { status: ProgressBarStatus.Indeterminate },
      )
      .catch((e) => console.error(e));
  });
  // For Back and Forward.
  $effect(() => {
    if (tabs.ready) {
      const t = active();
      t?.id;
      t?.s.id;
      t?.s.task;
      t?.s.step;
      untrack(visited);
    }
  });
  // The database was damaged, or comes from a newer version.
  let trouble = $state(null);
  $effect(() => {
    if (!tabs.ready) return;
    const b = snapshot();
    const h = setTimeout(() => invoke('tabs_save', { tabs: b }).catch((e) => say(e, true)), 300);
    return () => clearTimeout(h);
  });
  // The other windows must know what is open here, right away.
  const keys = $derived(JSON.stringify(tabs.list.flatMap(keysOf)));
  $effect(() => {
    if (tabs.ready) invoke('window_keys', { keys: JSON.parse(keys) }).catch((e) => console.error(e));
  });
  const key = $derived(tab ? keysOf(tab)[0] : '');
  $effect(() => {
    if (tabs.ready && key) untrack(() => onlyHere(tab.id, key));
  });
  /** Another window changed the settings, such as test mode, or logged in with another account. */
  async function settingsElsewhere() {
    const who = () => JSON.stringify([shared.inst?.user, shared.inst?.mainuser, shared.inst?.accounts]),
      was = who();
    await stored();
    if (who() !== was) await loadAccounts();
  }
  async function favouritesElsewhere() {
    tabs.favourites = JSON.parse((await invoke('favourites')) ?? '[]').filter((f) => NAMES[f.kind]);
  }
  /** Pages that the browser sent here, with an address such as wikimanitas://open?url=… */
  async function openAsked() {
    if (!tabs.ready || !shared.inst?.welcomed) return;
    for (const { wiki, title, item, error } of (await call('pages_asked')) ?? []) {
      if (error) {
        say(error, true);
        continue;
      }
      if (item) {
        open('item', { id: item }, item);
        continue;
      }
      const there = tabs.list.find((t) => t.kind === 'page' && t.wiki === wiki && t.name === title);
      if (there) choose(there.id);
      else open('page', { title }, title, wiki);
    }
  }
  $effect(() => {
    if (tabs.ready && shared.inst?.welcomed) untrack(openAsked);
  });
  let stopswitch = $state(null);
  const look = async () => (stopswitch = await invoke('stopswitch'));
  // Every failed save can be the stop switch.
  $effect(() => {
    shared.text;
    shared.failed.length;
    look();
  });
  async function clear() {
    try {
      await invoke('stopswitch_reset');
      say('Saving works again.');
    } catch (e) {
      say(e, true);
    }
    await look();
  }
  // The app learns the customs of a wiki that is not built in, once. If that fails it tries again next time.
  const learned = new Set();
  $effect(() => {
    const wiki = tab?.wiki ?? '';
    if (!tabs.ready || !shared.inst?.welcomed || learned.has(wiki)) return;
    learned.add(wiki);
    invoke('habits', { wiki, again: false }).catch(() => learned.delete(wiki));
    invoke('wording', { wiki }).then(
      (w) => useWording(languageOf(wiki), w),
      () => {},
    );
  });
  /** A scheduled task started or ended. */
  const scheduled = () =>
    invoke('schedule_running').then(
      (r) => {
        if (r) shared.paused = r[5];
        else if (!shared.busy) shared.paused = false;
        shared.scheduled = r && {
          id: r[0],
          name: taskName(r[1]),
          task: r[2],
          done: r[3],
          total: r[4],
          progress: shared.scheduled?.id === r[0] ? shared.scheduled.progress : null,
        };
      },
      () => {},
    );
  // While it runs, the numbers go along.
  $effect(() => {
    if (!shared.scheduled?.id) return;
    const h = setInterval(scheduled, 3000);
    return () => clearInterval(h);
  });
  let help = $state(false);
  // What is open under the header, such as 'account' or 'mode'.
  let panel = $state('');
  // Tasks use the bot account, everything else is done by hand.
  const byBot = $derived(['workbench', 'sentences'].includes(tab?.kind));
  const account = $derived(shared.accounts.find((a) => (byBot ? a.bot : a.hand)));
  const login = $derived(account && shared.logins[account.login]);
  // Without a working account, the button with your name opens the login instead of the menu. That stays so until you close it.
  let loggingIn = $state(false);
  // What to search for right away.
  let asked = $state('');
  function toggle(p) {
    if (p === 'account') loggingIn = !account || !['ok', 'busy'].includes(login);
    asked = '';
    panel = panel === p ? '' : p;
  }
  // A new message on your own talk page: looked up after logging in, and every ten minutes while the window is in view.
  let message = $state.raw(null);
  const hand = $derived(shared.accounts.find((a) => a.hand && shared.logins[a.login] === 'ok')?.login);
  $effect(() => {
    if (!hand) {
      message = null;
      return;
    }
    let old = false;
    const ask = () => {
      if (!document.hidden)
        invoke('message', { wikis: [...new Set(['', ...tabs.list.map((t) => t.wiki)])] }).then(
          (m) => {
            if (!old) message = m;
          },
          () => {},
        );
    };
    ask();
    const h = setInterval(ask, 600_000);
    return () => {
      old = true;
      clearInterval(h);
    };
  });
  // A new version. The app itself asks GitHub at most once a day.
  $effect(() => {
    checkUpdate();
    const h = setInterval(checkUpdate, 3_600_000),
      off = listen('update', (e) => (shared.update = e.payload));
    return () => {
      clearInterval(h);
      off.then((f) => f());
    };
  });
  // New versions of software: at the start, and every ten minutes the app asks itself whether it is time again.
  const daily = $derived(!!shared.inst?.welcomed && shared.inst.versions_daily);
  $effect(() => {
    countVersions();
    if (!daily || !FIRST) return;
    countVersions(true);
    const h = setInterval(() => countVersions(true), 600_000);
    return () => clearInterval(h);
  });
  // Reminders with a page whose day has come: once after the app opens, and once when the day begins while it is open.
  const told = new Set();
  async function remind() {
    const due = toTell(await invoke('reminders').catch(() => []), told);
    if (!due.length) return;
    const names =
      due
        .slice(0, 3)
        .map((r) => r.title)
        .join(', ') + (due.length > 3 ? ', …' : '');
    notify('Reminder', due.length === 1 && due[0].note ? `${names}: ${due[0].note}` : names);
    if (!shared.busy && !shared.text && active()?.kind !== 'start') say(`Reminder on the start screen: ${names}`);
  }
  const reminding = $derived(FIRST && !!shared.inst?.welcomed);
  $effect(() => {
    if (!reminding) return;
    untrack(remind);
    const h = setInterval(remind, 600_000);
    return () => clearInterval(h);
  });
  /** The page of the link you right-clicked, for a new reminder. */
  let remembered = $state.raw(null);
  // Extensions update themselves. The app looks once a day at most, and asks itself every ten minutes whether it is time.
  async function newerExtensions() {
    updateWikiScripts();
    const names = await updateExtensions();
    if (names.length && !shared.busy && !shared.text) say(`Updated: ${names.join(', ')}`);
  }
  const extending = $derived(!PHONE && FIRST && !!shared.inst?.welcomed);
  $effect(() => {
    if (!extending) return;
    untrack(newerExtensions);
    const h = setInterval(newerExtensions, 600_000);
    return () => clearInterval(h);
  });
  // Right after you log in to your computer there may be no internet yet.
  function online() {
    for (const a of shared.accounts)
      if ((a.hand || a.bot) && !['ok', 'busy'].includes(shared.logins[a.login])) checkAccount(a.login);
    if (daily && FIRST) countVersions(true);
    if (extending) newerExtensions();
  }
  async function readMessage() {
    try {
      await invoke('message_read', { wiki: message.wiki });
      message = null;
      panel = '';
    } catch (e) {
      say(e, true);
    }
  }
  async function setMode(testmode) {
    // Publishing needs an account.
    if (!testmode && !(await askLogin())) return;
    try {
      await invoke('save_settings', { updated: { testmode } });
      await loadInst();
      say('');
      panel = '';
    } catch (e) {
      say(e, true);
    }
  }
  // On a phone there is no room at the side.
  const wide = $derived(!!shared.inst?.welcomed && !(windowWidth <= 600));
  // The panel of an extension shows the tabs already: then the app has none itself, at the top or at the side.
  const inPanel = $derived(wide && tabsInPanel());
  const vertical = $derived(wide && !inPanel && shared.inst.vertical_tabs);
  // Nothing in between when the settings arrive: two of these at the same time must not both move the tabs.
  async function stored() {
    const inst = await invoke('settings'),
      was = hostOf('');
    shared.inst = inst;
    if (hostOf('') !== was) homeMoved(was, hostOf(''));
  }
  /** Whether the tabs can go to the other place. */
  const canTurn = $derived(wide && !inPanel);
  async function turn() {
    menu = null;
    await call('save_settings', { updated: { vertical_tabs: !shared.inst.vertical_tabs } });
    await loadInst();
  }
  // Width of the column with tabs. A matter of this window only, so it stays with the window.
  const [NARROW, WIDE] = [180, 420];
  const fits = (w) => Math.round(Math.min(WIDE, Math.max(NARROW, w)));
  let width = $state(fits(Number(localStorage.getItem('tabs-width')) || 230));
  let sizing = $state(false);
  function setWidth(w) {
    width = fits(w);
    localStorage.setItem('tabs-width', width);
  }
  const rtl = () => document.documentElement.dir === 'rtl';
  function sizeKey(e) {
    const d = { ArrowLeft: -20, ArrowRight: 20 }[e.key];
    if (!d) return;
    e.preventDefault();
    e.stopPropagation();
    setWidth(width + (rtl() ? -d : d));
  }
  // The menu of a tab { id, x, y } or of a link { link, from, x, y }. In a preview, extensions can add `items`, also where there is no link.
  let menu = $state.raw(null);
  $effect(() => {
    if (!menu) menuClosed();
  });
  // Dragging a tab to another place. Not with the drag events of the browser: on Windows, Tauri keeps those for files.
  let drag = $state.raw(null);
  function grab(e, id) {
    if (e.button === 0 && e.pointerType !== 'touch' && !e.target.closest('.close'))
      drag = { id, x: e.clientX, y: e.clientY, on: false };
  }
  function dragging(e) {
    if (sizing) {
      if (e.buttons & 1) setWidth(rtl() ? innerWidth - e.clientX : e.clientX);
      else sizing = false;
      return;
    }
    if (!drag) return;
    if (!(e.buttons & 1)) {
      drag = null;
      return;
    }
    if (!drag.on) {
      if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 7) return;
      drag = { ...drag, on: true };
    }
    const over = document.elementFromPoint(e.clientX, e.clientY)?.closest('.tab');
    if (!over || Number(over.dataset.id) === drag.id) return;
    const from = tabs.list.findIndex((t) => t.id === drag.id),
      to = tabs.list.findIndex((t) => t.id === Number(over.dataset.id));
    // Only past the middle: otherwise tabs of different widths keep changing places.
    const r = over.getBoundingClientRect();
    const past = vertical
      ? e.clientY > r.top + r.height / 2
      : e.clientX > r.left + r.width / 2 !== (document.documentElement.dir === 'rtl');
    if (past === to > from) move(drag.id, to);
  }
  function drop() {
    sizing = false;
    if (drag?.on)
      addEventListener(
        'click',
        (e) => {
          e.stopPropagation();
          e.preventDefault();
        },
        { capture: true, once: true, signal: AbortSignal.timeout(50) },
      );
    drag = null;
  }
  // What is in the bar at the top. The tabs always are; on a phone the settings too, because there you have no other way to them.
  const FIXED = ['tabs', ...(PHONE ? ['settings'] : [])];
  const buttons = $derived(Object.fromEntries(actions().map((a) => [`ext:${a.x.id}`, a])));
  const bar = $derived(
    shared.inst?.welcomed ? layout(shared.inst.toolbar, shared.inst.toolbar_off, Object.keys(buttons), FIXED) : [],
  );
  // The tabs are elsewhere and "Search" is in front: then its list opens over the button.
  const over = $derived(
    (vertical || inPanel) && bar.find((id) => !['back', 'forward', 'tabs'].includes(id)) === 'goto',
  );
  function customize() {
    menu = null;
    panel = '';
    shared.customizing = true;
  }
  /** Right-click on the bar or on one of its buttons. */
  function barMenu(e) {
    if (e.defaultPrevented || e.shiftKey || !(FIRST || canTurn)) return;
    e.preventDefault();
    const el = e.target.closest('[data-item]'),
      r = (el ?? e.currentTarget).getBoundingClientRect();
    menu = {
      bar: el?.dataset.item ?? 'bar',
      from: el,
      label: 'Toolbar',
      x: e.clientX || r.left,
      y: e.clientY || r.bottom,
    };
  }
  /** The extension of the button that you right-clicked. */
  const clicked = $derived(menu?.bar?.startsWith('ext:') ? buttons[menu.bar]?.x : null);
  async function switchOff({ id, name }) {
    menu = null;
    try {
      await switchExtension(id, false);
      say(`${name} is switched off. You can switch it on again in Settings, under Extensions.`);
    } catch (e) {
      say(e, true);
    }
  }
  function takeOut() {
    const toolbar = bar.filter((id) => id !== menu.bar),
      toolbar_off = isSpace(menu.bar)
        ? shared.inst.toolbar_off
        : [...shared.inst.toolbar_off.filter((id) => id !== menu.bar), menu.bar];
    menu = null;
    Object.assign(shared.inst, { toolbar, toolbar_off });
    call('save_settings', { updated: { toolbar, toolbar_off } });
  }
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
  /** The wheel also moves the row of tabs. */
  function sideways(e) {
    if (!vertical && !e.deltaX) e.currentTarget.scrollLeft += rtl() ? -e.deltaY : e.deltaY;
  }
  function openMenu(e, t) {
    e.preventDefault();
    // The menu key gives no place of the mouse.
    const r = e.currentTarget.getBoundingClientRect();
    menu = tabMenu(t, e.clientX || e.clientY ? { x: e.clientX, y: e.clientY } : { x: r.left, y: r.bottom });
  }
  /** The menu of the button of an extension. */
  function openButtonMenu(e, x) {
    const r = e.currentTarget.getBoundingClientRect(),
      m = buttonMenu(x, { from: e.currentTarget, x: e.clientX || r.left, y: e.clientY || r.bottom });
    if (m) {
      e.preventDefault();
      menu = { ...m, bar: `ext:${x.id}` };
    }
  }
  // With selected text, the ordinary menu (copy, paste) is more useful. Some systems select a word on a right click, so look before that.
  // A selected file name or address is the exception: then you can open it as well.
  let selected = '';
  /** A panel floats over the screen: a click next to it closes it. The buttons that open one do that themselves. */
  function closePanel() {
    // Not while logging in: you may be fetching a password from elsewhere.
    // The help of the AI stays too, so that you can do what it says.
    if (panel !== 'aihelp' && !(panel === 'account' && loggingIn)) panel = '';
  }
  function pointer(e) {
    if (menu && !e.target.closest?.('.menu')) menu = null;
    if (!e.target.closest?.('.panel, [aria-expanded], .mode')) closePanel();
    // A selection in a field only counts in that field.
    const f = e.target;
    selected = /^(TEXTAREA|INPUT)$/.test(f.tagName)
      ? f.value.slice(f.selectionStart ?? 0, f.selectionEnd ?? 0)
      : String(getSelection());
  }
  /** Right-click on a link in the text or on a page in a list, or where extensions have something. With Shift you get the ordinary menu. */
  function linkMenu(e) {
    if (e.defaultPrevented || e.shiftKey) return;
    const text = e.button === 2 ? selected : '',
      file = text && fileIn(text),
      link = file ? { ...file, copy: text } : text ? selectedUrl(text, linkUnder(e)) : linkUnder(e);
    const r = e.target.getBoundingClientRect(),
      at = {
        link,
        copy: '',
        from: e.target,
        ...(e.clientX || e.clientY ? { x: e.clientX, y: e.clientY } : { x: r.left, y: r.top }),
      };
    // What is in a field for a password is for nobody.
    const field = !!e.target.closest?.('textarea, input'),
      image = e.target.closest?.('img')?.src;
    // A right-click next to the selection takes it away in some systems; then there is nothing to copy.
    const chosen = String(getSelection());
    at.copy = e.target.type === 'password' ? '' : field ? text : e.button === 2 && !text ? '' : chosen;
    const more =
      shared.inst?.welcomed && e.target.closest?.('.screen') && e.target.type !== 'password'
        ? screenMenu({ link, text, field, image: /^https:/.test(image ?? '') ? image : '' }, at)
        : at;
    // In a field you may want to cut the address or paste over it.
    if (!more.items?.length && (field ? !link || (text && link.url) : !link && (PHONE || !at.copy))) {
      menuClosed();
      // The menu of the browser (back, save as, print) only helps where you can copy or paste.
      const typing = e.target.closest?.(
        'textarea, input:not([type=button], [type=submit], [type=checkbox], [type=radio]), [contenteditable]',
      );
      if (!typing && !image && !at.copy) e.preventDefault();
      return;
    }
    e.preventDefault();
    menu = more;
  }
  function copyText() {
    const { copy } = menu;
    menu = null;
    navigator.clipboard.writeText(copy).catch((e) => say(e, true));
  }
  /** The selected text itself, not the menu, goes to a search, a question or a rule. */
  function withText(what) {
    const { copy } = menu,
      wiki = tabWiki();
    menu = null;
    if (what === 'search') {
      asked = searchFor(copy);
      panel = 'tabs';
    } else if (what === 'ask') open('chat', { chat: beginChat(wiki, quoted(copy)) }, NAMES.chat, wiki);
    else replaceEverywhere(wiki, findIn(copy));
  }
  function follow(what) {
    const { link } = menu,
      wiki = link.wiki ?? tabWiki();
    menu = null;
    if (what === 'copy')
      navigator.clipboard.writeText(link.copy ?? link.file ?? link.url ?? `[[${link.title}]]`).then(
        () => say(link.file ? 'File name copied.' : 'Link copied.'),
        (e) => say(e, true),
      );
    else if (what === 'page') open('page', { title: link.title }, link.title, wiki);
    else if (what === 'window') openInWindow(link.title, wiki);
    else if (what === 'remind') {
      remembered = { title: link.title, wiki };
      panel = 'remind';
    } else if (link.url) call('open_web', { url: link.url });
    else call('open_wiki', { wiki, title: link.title, view: true });
  }
  /** "Open link in new window" in the ordinary menu, which you get with Shift or on selected text. A page of the wiki opens in the app, the rest in the browser. */
  function askedWindow(address) {
    const u = new URL(address),
      wiki = tabWiki();
    // A link within the wiki has the address of the app in a preview without scripts.
    const to =
      u.origin === location.origin
        ? previewTarget(u.pathname + u.search + u.hash, wikiOrigin(wiki))
        : u.hostname.endsWith('.localhost')
          ? null
          : previewTarget(u.href, wikiOrigin(wiki));
    if (to?.title && !PHONE) openInWindow(to.title, wiki);
    else if (to?.url) call('open_web', { url: to.url });
  }
  /** Keeps the menu inside the window and puts the keyboard in it. */
  function place(el) {
    el.style.left = `${Math.max(4, Math.min(menu.x, innerWidth - el.offsetWidth - 4))}px`;
    el.style.top = `${Math.max(4, Math.min(menu.y, innerHeight - el.offsetHeight - 4))}px`;
    el.querySelector('button:enabled')?.focus();
  }
  function run(what) {
    const { id } = menu;
    menu = null;
    what(id);
  }
  function menuKey(e) {
    // Shortcuts keep working; other keys must not reach the screen behind the menu.
    if (e.ctrlKey || e.metaKey || e.altKey || /^F\d+$/.test(e.key)) {
      menu = null;
      return;
    }
    e.stopPropagation();
    const items = [...e.currentTarget.querySelectorAll('button:enabled')];
    const n = items.indexOf(document.activeElement);
    const to = { ArrowDown: n + 1, ArrowUp: n - 1, Home: 0, End: -1 }[e.key];
    if (to !== undefined) items.at(to % items.length).focus();
    else if (e.key === 'Escape' || e.key === 'Tab') {
      const { id, from } = menu;
      menu = null;
      (from ?? document.querySelector(`.tab[data-id="${id}"] .name`))?.focus();
    } else return;
    e.preventDefault();
  }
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
    else if (e.key === 'F1' && !e.shiftKey) help = !help;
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
    } else if (e.key === '?' && !typing) help = !help;
    else if (e.key === 'Escape' && typing) e.target.blur();
    else if (e.key === 'Escape' && (help || panel)) {
      help = false;
      panel = '';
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
    if (menu) menu = null;
    else if (panel || help) {
      panel = '';
      help = false;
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
      !!(menu || panel || help || shared.customizing || shared.arranging || (tab && tab.kind !== 'start')),
  );
  $effect(() => {
    if (!canBack) return;
    const l = onBackButtonPress(phoneBack);
    l.catch((e) => console.error(e));
    return () => l.then((x) => x.unregister()).catch((e) => console.error(e));
  });
  // With many tabs, keep the active one in view.
  let windowWidth = $state(innerWidth);
  $effect(() => {
    tabs.active;
    tabs.list.length;
    vertical;
    windowWidth;
    tick().then(() =>
      document.querySelector('.tab[data-active=true]')?.scrollIntoView({ inline: 'nearest', block: 'nearest' }),
    );
  });
  onMount(() => {
    invoke('trouble').then(
      (r) => (trouble = sessionStorage.getItem('trouble') ? null : r),
      () => {},
    );
    scheduled();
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
      listen('asked', openAsked),
      listen('new-window', (e) => askedWindow(e.payload)),
      listen('show-tab', (e) => showKey(e.payload)),
      listen('settings', () => settingsElsewhere().catch((e) => say(e, true))),
      listen('favourites', () => favouritesElsewhere().catch((e) => say(e, true))),
      listen('ai-looks', (e) => looksAt(e.payload)),
      listen('trouble', (e) => (trouble = e.payload)),
      // The task can be one of another window.
      listen('progress', (e) => {
        const p = { ...e.payload, text: tm(e.payload.text) };
        if (shared.busy) shared.progress = p;
        else if (shared.scheduled) shared.scheduled.progress = p;
      }),
      listen('schedule', scheduled),
      listen('paused', (e) => (shared.paused = e.payload)),
      listen('schedule-over', ({ payload: x }) => {
        countVersions();
        if (FIRST) notify(taskName(x.name), parts(x.text));
        if (!shared.busy && FIRST) say(`${taskName(x.name)}: ${parts(x.text)}`, x.failed);
      }),
      // Also arrives when the tab with vandalism is not active.
      listen('quarry', (e) => {
        if (shared.quarry) shared.quarry = { ...shared.quarry, ...e.payload };
      }),
      listen('watch-sorted', (e) => {
        for (const v of tabs.list)
          if (v.kind === 'watchlist' && (v.s.all || v.wiki === e.payload.wiki))
            v.s.sorted = {
              ...v.s.sorted,
              ...Object.fromEntries(e.payload.rows.map((x) => [verdictKey(v.wiki, { ...x, wiki: e.payload.wiki }), x])),
            };
      }),
      listen('verdict', (e) => {
        for (const v of tabs.list)
          if (v.kind === 'vandalism' && v.wiki === e.payload.wiki && v.s.verdicts)
            v.s.verdicts[e.payload.rev] = e.payload;
      }),
    ];
    return () => u.forEach((x) => x.then((f) => f()));
  });
</script>

<ExtensionFrames />
<CloseQuestion />
<LoginDialog />
{#if shared.inst?.welcomed && tab}<ExtensionScreen {tab} />{/if}
<svelte:window
  bind:innerWidth={windowWidth}
  ononline={online}
  onkeydown={onkey}
  onmousedown={sideButton}
  onmouseup={sideButton}
  onframekey={frameKey}
  onframepress={() => {
    menu = null;
    closePanel();
  }}
  onpointerdown={pointer}
  onpointermove={dragging}
  onpointerup={drop}
  oncontextmenu={linkMenu}
  onpreviewlink={(e) => (menu = e.detail)}
  onblur={() => ((menu = null), (drag = null))}
  onresize={() => (menu = null)}
/>

{#snippet tablist()}
  <nav aria-label="Tabs" onwheel={sideways}>
    {#each tabs.list as t (t.id)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <span
        class="tab"
        data-id={t.id}
        data-active={t.id === tabs.active}
        class:home={t.kind === 'start'}
        class:dragged={drag?.on && drag.id === t.id}
        onpointerdown={(e) => {
          if (t.kind !== 'start') grab(e, t.id);
        }}
        oncontextmenu={(e) => openMenu(e, t)}
      >
        <button
          class="name"
          dir="auto"
          aria-current={t.id === tabs.active ? 'page' : undefined}
          title={t.wiki ? `${t.s?.question ?? t.name} (${t.wiki})` : (t.s?.question ?? label(t))}
          onclick={() => choose(t.id)}
          onauxclick={(e) => {
            if (e.button === 1) closetab(t.id);
          }}
        >
          <span>{label(t)}</span>
        </button>{#if t.s?.changed}<span
            class="changed"
            role="img"
            aria-label="Not published yet"
            title="Not published yet"
          >
            ●
          </span>{/if}{#if t.wiki}<span class="wiki" aria-hidden="true">{short(t.wiki)}</span>{/if}
        {#if t.kind !== 'start'}<button class="close" aria-label="Close {t.name}" onclick={() => closetab(t.id)}>
            ×
          </button>{/if}
      </span>
    {/each}
  </nav>
  <button class="plus" aria-label="New tab" title={withKey('New tab', 'newtab')} onclick={() => open('start')}>
    +
  </button>
  {#if !vertical && tabs.list.length > 4}<button
      class="plus all"
      aria-expanded={panel === 'tabs'}
      aria-label="All tabs: {tabs.list.length}"
      title={withKey(`All tabs: ${tabs.list.length}`, 'search')}
      onclick={() => toggle('tabs')}
    >
      {tabs.list.length}
    </button>{/if}
{/snippet}

{#if shared.inst?.welcomed}{#if shared.customizing}<Customize
      fixed={FIXED}
      tabsHere={!vertical && !inPanel}
      done={() => (shared.customizing = false)}
    />{:else}<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <header oncontextmenu={barMenu}>
      <h1 class="hidden">WikiManitas</h1>
      {#each bar as id (id)}
        {#if id === 'tabs'}{#if !vertical && !inPanel}{@render tablist()}{/if}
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
            class:field={vertical || inPanel}
            aria-expanded={panel === 'tabs'}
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
              aria-expanded={panel === 'aihelp'}
              title="Ask the AI how something works in WikiManitas"
              onclick={() => toggle('aihelp')}
            >
              AI, help me!
            </button>{/if}
        {:else if id === 'shortcuts'}<button
            data-item={id}
            class="helpbutton"
            aria-expanded={help}
            onclick={() => (help = !help)}
          >
            Shortcuts
          </button>
        {:else if id === 'settings'}<button data-item={id} onclick={() => open('settings')}>Settings</button>
        {:else if id === 'message'}{#if message}<button
              data-item={id}
              class="message"
              aria-expanded={panel === 'message'}
              aria-label="New message on your talk page"
              title="New message on your talk page"
              onclick={() => toggle('message')}
            >
              <span translate="no">✉</span>
            </button>{/if}
        {:else if id === 'account'}<button
            data-item={id}
            class="account"
            aria-expanded={panel === 'account'}
            title={byBot ? 'Account for tasks' : 'Account for edits by hand'}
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
        {:else if id === 'reopen'}<button
            data-item={id}
            title={withKey('Reopen closed tab', 'reopen')}
            onclick={reopen}
          >
            Reopen closed tab
          </button>
        {:else if partName(id)}<button data-item={id} onclick={() => open(id.slice(5))}>{partName(id)}</button>{/if}
      {/each}
      <span class="break"></span>
    </header>{/if}
  {#if menu}{#key menu}<div
        class="menu"
        role="menu"
        tabindex="-1"
        aria-label={menu.link
          ? (menu.link.file ?? menu.link.url ?? menu.link.title)
          : (tabs.list.find((t) => t.id === menu.id)?.name ?? menu.label ?? menu.copy?.slice(0, 80))}
        onkeydown={menuKey}
        oncontextmenu={(e) => e.preventDefault()}
        {@attach place}
      >
        {#if menu.link}
          <span class="target" dir="auto">{menu.link.file ?? menu.link.url ?? menu.link.title}</span>
          {#if menu.link.title && !menu.link.other && !menu.link.file}<button
              role="menuitem"
              tabindex="-1"
              onclick={() => follow('page')}
            >
              Open link in new tab
            </button>
            {#if !PHONE}<button role="menuitem" tabindex="-1" onclick={() => follow('window')}>
                Open link in new window
              </button>{/if}
            <button role="menuitem" tabindex="-1" onclick={() => follow('remind')}>Remind me</button>{/if}
          <button role="menuitem" tabindex="-1" onclick={() => follow('browser')}>
            {menu.link.image
              ? 'Open image in my browser'
              : menu.link.file
                ? 'Open file in my browser'
                : 'Open link in web browser'}
          </button>
          <button role="menuitem" tabindex="-1" onclick={() => follow('copy')}>
            {menu.link.file ? 'Copy file name' : 'Copy link'}
          </button>
        {:else if menu.id}
          <button role="menuitem" tabindex="-1" onclick={() => run(refresh)}>Refresh</button>
          {#if menu.id !== tabs.list[0].id}<button role="menuitem" tabindex="-1" onclick={() => run(duplicate)}>
              Duplicate
            </button>
            {#if !PHONE && canMoveOut(tabs.list.find((t) => t.id === menu.id))}<button
                role="menuitem"
                tabindex="-1"
                onclick={() => run(moveOut)}
              >
                Move to new window
              </button>{/if}
            <button role="menuitem" tabindex="-1" onclick={() => run(toggleFavourite)}>
              {isFavourite(tabs.list.find((t) => t.id === menu.id)) ? 'Remove from favourites' : 'Add to favourites'}
            </button>
            <button role="menuitem" tabindex="-1" onclick={() => run(closetab)}>Close</button>{/if}
          {#if tabs.list.some((t, n) => n && t.id !== menu.id)}<button
              role="menuitem"
              tabindex="-1"
              onclick={() => run(closeOthers)}
            >
              Close other tabs
            </button>{/if}
          {#if canReopen()}<button role="menuitem" tabindex="-1" onclick={() => run(reopen)}>
              Reopen closed tab
            </button>{/if}
          {#if wide}<button role="menuitem" tabindex="-1" class="apart" onclick={turn}>
              {vertical ? 'Tabs at the top' : 'Tabs at the side'}
            </button>{/if}
        {/if}
        {#if menu.copy && !menu.link?.file}<button role="menuitem" tabindex="-1" onclick={copyText}>Copy</button>
          {#if shared.inst?.welcomed && searchFor(menu.copy)}
            {#if !menu.link}<button role="menuitem" tabindex="-1" onclick={() => withText('search')}>
                Search {projectOf(hostOf(tabWiki()))}
              </button>{/if}
            {#if aiOn()}<button role="menuitem" tabindex="-1" onclick={() => withText('ask')}>
                Ask the AI about this
              </button>{/if}
            {#if findIn(menu.copy)}<button role="menuitem" tabindex="-1" onclick={() => withText('replace')}>
                Replace everywhere…
              </button>{/if}
          {/if}{/if}
        {#each menu.items ?? [] as item, n (n)}<button
            role="menuitem"
            tabindex="-1"
            class:apart={n ? item.apart : menu.link || menu.id || menu.copy}
            translate="no"
            dir="auto"
            title={item.from}
            onclick={(e) => {
              menu = null;
              item.run(e);
            }}
          >
            {#if item.icon}<img src={item.icon} alt="" width="16" height="16" />{/if}{item.title}
          </button>{/each}
        {#if menu.button?.page.options}<button
            role="menuitem"
            tabindex="-1"
            class:apart={menu.items.length > 0}
            onclick={() => {
              const x = menu.button;
              menu = null;
              showOptions(x);
            }}
          >
            <MenuIcon name="settings" />Settings
          </button>{/if}
        {#if menu.bar}
          {#if clicked}<button role="menuitem" tabindex="-1" onclick={() => switchOff(clicked)}>
              <MenuIcon name="off" />Switch off
            </button>{/if}
          {#if FIRST && menu.bar !== 'bar' && !FIXED.includes(menu.bar)}<button
              role="menuitem"
              tabindex="-1"
              class:apart={menu.button}
              onclick={takeOut}
            >
              <MenuIcon name="remove" />Remove from toolbar
            </button>{/if}
          <!-- Another window does not know the buttons of extensions, and would lose their place. -->
          {#if FIRST}<button role="menuitem" tabindex="-1" onclick={customize}>
              <MenuIcon name="customize" />Customize toolbar
            </button>{/if}
          {#if canTurn}<button role="menuitem" tabindex="-1" class:apart={FIRST} onclick={turn}>
              <MenuIcon name={vertical ? 'top' : 'side'} />{vertical ? 'Tabs at the top' : 'Tabs at the side'}
            </button>{/if}
        {/if}
      </div>{/key}{/if}
  {#if panel}<div class="anchor">
      {#if panel === 'tabs'}<div class="panel" class:start={over} {@attach over ? under('goto') : undefined}>
          <TabList {asked} side={vertical || inPanel} done={() => (panel = '')} />
        </div>
      {:else if panel === 'aihelp'}<div class="panel end" {@attach under('aihelp')}>
          <Help
            {tab}
            message={shared.failed.length
              ? shared.failed.map((x) => tm(x.text)).join('\n')
              : shared.error
                ? shared.text
                : ''}
            done={() => (panel = '')}
          />
        </div>
      {:else if panel === 'remind'}<div class="panel end">
          <strong><bdi>{remembered.title}</bdi></strong><Remind {...remembered} close={() => (panel = '')} />
        </div>
      {:else if panel === 'account' && !loggingIn && account}<div class="panel end mine" {@attach under('account')}>
          <AccountMenu {account} done={() => (panel = '')} />
        </div>
      {:else}<div class="panel end" {@attach under(panel)}>
          {#if panel === 'account'}<Accounts />
          {:else if panel === 'message'}{#if message}<p>
                {message.who || 'Somebody'} wrote on your talk page{message.what ? `: ${message.what}` : '.'}
              </p>
              <button
                class="main"
                onclick={() => {
                  panel = '';
                  open('talk', { title: message.title }, message.title, message.wiki);
                }}
              >
                Open talk page
              </button> <button onclick={readMessage}>Mark as read</button>{/if}
          {:else}<p>
              Everything works, but nothing is published. What you already approved in test mode stays unpublished until
              you approve it again.
            </p>
            <button class="main" onclick={() => setMode(false)}>Start publishing</button>{/if}
          <button onclick={() => (panel = '')}>Close</button>
        </div>{/if}
    </div>{/if}{/if}

<div class="body">
  {#if vertical}<aside style:width="{width}px">{@render tablist()}</aside>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="edge"
      class:sizing
      role="separator"
      aria-orientation="vertical"
      aria-label="Width of the tabs"
      aria-valuenow={width}
      aria-valuemin={NARROW}
      aria-valuemax={WIDE}
      tabindex="0"
      onpointerdown={(e) => {
        if (e.button === 0) {
          e.preventDefault();
          sizing = true;
        }
      }}
      ondblclick={() => setWidth(230)}
      onkeydown={sizeKey}
    ></div>{/if}
  {#if wide}<ExtensionSidebar />{/if}
  <div class="screen">
    <div class="status" class:empty={!shared.busy && !shared.text && !shared.saving && !shared.scheduled}>
      {#if shared.busy}
        {#if shared.progress?.total}<progress max={shared.progress.total} value={shared.progress.ready}></progress>{/if}
        <span class="clip">
          {shared.progress?.text ?? 'Busy'}{!shared.progress?.total
            ? ''
            : shared.progress.text.endsWith('%')
              ? ''
              : ` (${shared.progress.ready} of ${shared.progress.total})`}
        </span>
        {#if shared.working}<button class="minor" onclick={() => invoke('pause', { on: !shared.paused })}>
            {shared.paused ? 'Go on' : 'Pause'}
          </button>{/if}
        <button
          class="minor"
          onclick={() => {
            shared.stopped = true;
            invoke('stop');
          }}
        >
          Stop
        </button>
      {:else if shared.scheduled}
        <span class="clip">
          <strong><bdi>{shared.scheduled.name}</bdi></strong>
          {shared.scheduled.progress?.text ?? 'Busy'}{far && shared.scheduled.total ? ` (${far})` : ''}
        </span>
        <button class="minor" onclick={() => open('workbench')}>Tasks</button>
        <button class="minor" onclick={() => invoke('pause', { on: !shared.paused })}>
          {shared.paused ? 'Go on' : 'Pause'}
        </button>
        <button class="minor" onclick={() => invoke('stop')}>Stop</button>
      {/if}
      <!-- Only messages: progress changes too often to read out. -->
      <span role="status" class={shared.error && !shared.busy ? 'error' : ''}>{shared.busy ? '' : shared.text}</span>
      {#if shared.error && !shared.busy && shared.text}<Report text={shared.text} />{/if}
      {#if shared.saving}<span class="muted">{shared.saving} still to save</span>{/if}
      <ClaudeLimit warn />
    </div>

    {#if shared.failed.length}
      <div class="failed" role="alert">
        <strong>Not saved: {shared.failed.length}</strong>
        <ul>
          {#each shared.failed as x (x.id)}<li>{tm(x.text)}</li>{/each}
        </ul>
        <button onclick={() => (shared.failed = [])}>Close</button>
        <Report text={shared.failed.map((x) => tm(x.text)).join('\n')} />
      </div>
    {/if}
    {#if trouble}
      <div class="failed" class:fatal={trouble.fatal} role="alert">
        <span>{tm(trouble.text)}</span>
        {#if !trouble.fatal}<button
            onclick={() => {
              trouble = null;
              sessionStorage.setItem('trouble', '1');
            }}
          >
            Close
          </button>{/if}
        <Report text={tm(trouble.text)} />
      </div>
    {/if}
    {#if help}<Shortcuts letters={shared.inst?.letters ?? true} close={() => (help = false)} />{/if}
    {#if stopswitch}
      <div class="stopswitch" role="alert">
        <span>{tm(stopswitch.text)} Nothing will be saved until you have read the message.</span>
        <button onclick={() => open('talk', { title: stopswitch.page }, stopswitch.page, stopswitch.wiki)}>
          Open talk page
        </button>
        <button onclick={clear}>Read, continue</button>
      </div>
    {/if}

    {#if trouble?.fatal}<p></p>
    {:else if shared.inst && !shared.inst.welcomed}<Welcome />
    {:else}{#key `${tabs.active} ${tabs.round}`}
        {#if !tab || !shared.inst}<p></p>
        {:else if tab.kind === 'start'}<Start {tab} />
        {:else if tab.kind === 'workbench'}<Workbench {tab} />
        {:else if tab.kind === 'vandalism'}<Vandalism {tab} />
        {:else if tab.kind === 'watchlist'}<Watchlist {tab} />
        {:else if tab.kind === 'talk'}<Talk {tab} />
        {:else if tab.kind === 'five'}<Five {tab} />
        {:else if tab.kind === 'links'}<Links {tab} />
        {:else if tab.kind === 'page'}<SinglePage {tab} />
        {:else if tab.kind === 'article'}<Article {tab} />
        {:else if tab.kind === 'assessment'}<Assessment {tab} />
        {:else if tab.kind === 'wikidata'}<Wikidata {tab} />
        {:else if tab.kind === 'versions'}<Versions {tab} />
        {:else if tab.kind === 'item'}<Item {tab} />
        {:else if tab.kind === 'translation'}<Translation {tab} />
        {:else if tab.kind === 'sentences'}<Sentences {tab} />
        {:else if tab.kind === 'log'}<Log />
        {:else if tab.kind === 'figures'}<Figures />
        {:else if tab.kind === 'trash'}<Trash />
        {:else if tab.kind === 'news'}<News />
        {:else if tab.kind === 'iabot'}<Iabot
            {tab}
            covered={!!(menu || panel || shared.login || sizing || drag?.on || shown.page)}
          />
        {:else if tab.kind === 'chat'}<Chat {tab} />
        {:else if tab.kind === 'extension'}<ExtensionPage {tab} />
        {:else}<Settings inst={shared.inst} {say} {stored} />{/if}
      {/key}{/if}
  </div>
</div>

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
  header > nav {
    min-width: 120px;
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
    header > nav {
      order: 2;
      flex: 0 1 auto;
      min-width: 0;
      max-width: calc(100% - 100px);
    }
    header > .plus {
      order: 3;
    }
    header > nav .tab {
      flex: none;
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
  nav {
    display: flex;
    flex: 0 1 auto;
    gap: 4px;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tab {
    display: flex;
    flex: 0 1 auto;
    min-width: 116px;
    max-width: 200px;
    border: 1px solid var(--edge);
    border-radius: 6px;
  }
  /* The start screen stays in view while the other tabs scroll. */
  .home {
    position: sticky;
    inset-inline-start: 0;
    z-index: 1;
    flex: none;
    min-width: 0;
    background: var(--surface);
  }
  /* A tab that scrolls below it stops at a gap, instead of running into its name. */
  header .home {
    box-shadow: 0 0 0 4px var(--bg);
  }
  .home .name {
    padding-inline-end: 13px;
  }
  nav {
    scroll-padding-inline-start: 96px;
  }
  .tab {
    user-select: none;
  }
  .dragged {
    opacity: 0.6;
    cursor: grabbing;
  }
  .tab[data-active='true'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  .tab button,
  .plus {
    border: 0;
    background: none;
  }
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
  aside {
    flex: none;
    max-width: 40vw;
    display: flex;
    flex-direction: column;
    padding: 8px;
    border-inline-end: 1px solid var(--edge);
    background: var(--calm);
    font-size: 14px;
  }
  aside nav {
    flex-direction: column;
    overflow: hidden auto;
    scrollbar-width: thin;
  }
  aside .tab {
    flex: none;
    max-width: none;
    border-color: transparent;
  }
  aside .home {
    top: 0;
    background: var(--calm);
  }
  aside nav {
    scroll-padding: 40px 0 0;
  }
  aside .tab:hover {
    border-color: var(--edge);
  }
  aside .tab[data-active='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
  /* There is room for longer names here. */
  aside .name {
    white-space: normal;
  }
  aside .name span {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    overflow-wrap: anywhere;
    line-height: 1.35;
  }
  aside .plus {
    align-self: start;
    margin-top: 4px;
  }
  /* Lies over the line, so that it is easy to grab without taking room. */
  .edge {
    flex: none;
    width: 9px;
    margin-inline: -5px -4px;
    z-index: 2;
    cursor: col-resize;
    touch-action: none;
  }
  .edge:hover,
  .edge.sizing {
    background: linear-gradient(to right, transparent 3px, var(--accent) 3px 6px, transparent 6px);
  }
  .changed {
    align-self: center;
    font-size: 9px;
    color: var(--accent);
  }
  .name {
    unicode-bidi: plaintext;
    flex: 1;
    min-width: 0;
    text-align: start;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding-inline-end: 2px;
  }
  .wiki {
    align-self: center;
    font-size: 12px;
    font-weight: 650;
    margin-inline-start: 3px;
    padding: 0 5px;
    border-radius: 4px;
    background: var(--accent);
    color: var(--on-accent);
  }
  .menu {
    position: fixed;
    z-index: 10;
    display: grid;
    min-width: 150px;
    padding: 4px;
    background: var(--surface);
    border: 1px solid var(--edge);
    border-radius: 7px;
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.25);
    font-size: 14px;
  }
  .menu button {
    border: 0;
    background: none;
    text-align: start;
  }
  .menu button:has(> img, > :global(svg)) {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .menu img {
    flex: none;
  }
  .menu button:is(:hover, :focus) {
    background: var(--choose);
    outline: none;
  }
  .menu .apart {
    margin-top: 4px;
    border-top: 1px solid var(--edge);
    border-radius: 0;
  }
  .target {
    max-width: 340px;
    padding: 3px 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    font-size: 13px;
  }
  .close {
    padding: 0 9px;
  }
  .space {
    flex: 1;
  }
  .plus {
    font-size: 19px;
    line-height: 1;
    flex: none;
  }
  .all {
    font-size: 13px;
  }
  .all::after {
    content: '▾' / '';
    margin-inline-start: 4px;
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
  .stopswitch {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 12px;
    align-items: center;
    padding: 9px 16px;
    background: var(--dropped);
  }
  .failed {
    display: flex;
    gap: 12px;
    align-items: start;
    padding: 9px 16px;
    background: var(--dropped);
    font-size: 14px;
  }
  .failed strong {
    flex: none;
  }
  .failed button {
    flex: none;
  }
  .failed ul {
    flex: 1;
    min-width: 0;
    max-height: 110px;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    overflow-wrap: anywhere;
    list-style: none;
  }
  /* Below the screen, close to the buttons. In the page order it comes first, for screen readers. */
  .status {
    order: 1;
    margin-top: auto;
    border-top: 1px solid var(--edge);
    min-height: 34px;
    padding: 4px 16px;
    display: flex;
    gap: 10px;
    align-items: center;
    font-size: 14px;
  }
  /* Keeps its room, so that the buttons above it stay in place when a message appears. */
  .status.empty {
    border-color: transparent;
  }
  /* Unless the keyboard of a phone leaves hardly any. */
  @media (max-width: 600px) and (max-height: 500px) {
    .status.empty {
      min-height: 0;
      padding-block: 0;
      border: 0;
    }
  }
  .status:has(> .error) {
    background: var(--dropped);
  }
  /* The header already has a line below it. */
  .screen > :global(.status + *) {
    border-top: 0;
  }
  .clip {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .minor {
    padding: 1px 9px;
    font-size: 13px;
  }
  progress {
    width: 160px;
    accent-color: var(--accent);
  }
</style>
