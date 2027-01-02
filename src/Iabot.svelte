<script module>
  // The core shows one website. What this screen asks of it goes one after the other, or a tab that closes could hide the next one.
  let queue = Promise.resolve();
  const next = (what) => (queue = queue.then(what, what));
  let current;
</script>

<script>
  import { onMount, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { shared, call } from './shared.svelte.js';
  import { tm } from './i18n.js';
  import { tabs, refreshed } from './tabs.svelte.js';
  // The website of IABot lies over this screen, in the empty room below the buttons. HTML cannot come in front of it,
  // so it goes away while something of the app has to: `covered`.
  let { tab, covered = false } = $props();
  const me = {};
  current = me;
  let room = $state();
  let host = $state('');
  let trouble = $state('');
  const visible = $derived(!covered && !shared.inst.testmode);
  let waiting = false;
  function place() {
    if (waiting) return;
    waiting = true;
    next(async () => {
      waiting = false;
      if (current !== me || !room) return;
      const r = room.getBoundingClientRect(),
        k = devicePixelRatio;
      try {
        host =
          (await invoke('iabot_show', {
            x: r.left * k,
            y: r.top * k,
            width: r.width * k,
            height: r.height * k,
            visible,
          })) ?? host;
        trouble = '';
      } catch (e) {
        trouble = tm(String(e));
      }
    });
  }
  $effect(() => {
    visible;
    untrack(place);
  });
  onMount(() => {
    const o = new ResizeObserver(place);
    o.observe(room);
    if (refreshed(tab.id)) next(() => invoke('iabot_do', { what: 'reload' }).catch(() => {}));
    const off = listen('iabot-at', (e) => (host = e.payload));
    return () => {
      o.disconnect();
      off.then((f) => f());
      next(async () => {
        if (current !== me) return;
        const open = tabs.list.some((t) => t.kind === 'iabot');
        await invoke(open ? 'iabot_do' : 'iabot_close', open ? { what: 'hide' } : {}).catch(() => {});
      });
    };
  });
</script>

<div class="all">
  <p class="bar">
    <button disabled={!visible} onclick={() => call('iabot_do', { what: 'back' })}>Back</button>
    <button disabled={!visible} onclick={() => call('iabot_do', { what: 'reload' })}>Refresh</button>
    <!-- Shows where you log in. -->
    <span class="muted" dir="ltr" translate="no">{host}</span>
    <button disabled={!visible} onclick={() => call('iabot_do', { what: 'browser' })}>Open in my browser</button>
  </p>
  {#if shared.inst.testmode}<p class="block caution">
      Not possible in test mode, because IABot does not take it into account.
    </p>{/if}
  {#if trouble}<p class="error" role="alert">{trouble}</p>{/if}
  <div class="room" bind:this={room}></div>
</div>

<style>
  .all {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    border-top: 1px solid var(--edge);
  }
  p {
    margin: 0;
    padding: 6px 12px;
    font-size: 14px;
  }
  .bar {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .bar span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .room {
    flex: 1;
    min-height: 0;
  }
</style>
