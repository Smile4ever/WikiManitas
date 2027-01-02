<script>
  // The title of the window, and how far a task is on the button in the taskbar. Shows nothing itself.
  import { getCurrentWindow, ProgressBarStatus } from '@tauri-apps/api/window';
  import { PHONE } from './phone.js';
  import { shared } from './shared.svelte.js';
  import { short } from './tabs.svelte.js';
  // `running` is { done, total } while a task runs, and `far` says in words how far it is.
  let { tab, running, far } = $props();
  // The window is called after the visible tab, so you also recognize it in the taskbar and with Alt+Tab.
  const windowTitle = $derived(
    tab && shared.inst?.welcomed
      ? `${tab.name}${tab.wiki ? ` (${short(tab.wiki)})` : ''} – WikiManitas`
      : 'WikiManitas',
  );
  const fullTitle = $derived(far ? `${far} – ${windowTitle}` : windowTitle);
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
</script>
