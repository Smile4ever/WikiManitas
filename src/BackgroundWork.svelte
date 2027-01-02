<script>
  // What happens by itself while the app is open: scheduled tasks, reminders, and looking for new versions. Shows nothing itself.
  // News from the core that belongs to a tab also arrives here, because that tab need not be the visible one.
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, untrack } from 'svelte';
  import { looksAt } from './chats.svelte.js';
  import { updateExtensions, updateWikiScripts } from './extensions.svelte.js';
  import { parts, tm } from './i18n.js';
  import { PHONE } from './phone.js';
  import { useWording } from './phrases.js';
  import { toTell } from './remind.js';
  import { checkAccount, checkUpdate, countVersions, notify, say, shared } from './shared.svelte.js';
  import { active, tabs, taskName } from './tabs.svelte.js';
  import { languageOf, verdictKey } from './wiki.js';
  import { FIRST } from './window.js';
  const tab = $derived(active());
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
  onMount(() => {
    scheduled();
    const u = [
      listen('ai-looks', (e) => looksAt(e.payload)),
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

<svelte:window ononline={online} />
