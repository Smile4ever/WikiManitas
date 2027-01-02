<script>
  import { invoke } from '@tauri-apps/api/core';
  import { untrack } from 'svelte';
  import { tm } from './i18n.js';
  import { offered, refresh } from './extensions.svelte.js';
  import { say } from './shared.svelte.js';
  import { tabWiki } from './tabs.svelte.js';
  // What the checks of extensions noticed, while "Check text" is open.
  let { text, title, show, write, any = $bindable(false) } = $props();
  const wiki = tabWiki();
  let found = $state.raw([]),
    about = $state('');
  $effect(() => {
    const [t, checks] = [text, offered('checks')];
    let late = false;
    const h = setTimeout(
      async () => {
        const all = [];
        for (const c of checks) {
          if (late) return;
          try {
            all.push({
              ...c,
              remarks: await invoke('extension_check', {
                id: c.id,
                check: c.item.id,
                page: { wiki, title, text: t, selection: { start: 0, end: 0, text: '' } },
              }),
            });
          } catch (e) {
            all.push({ ...c, remarks: [], error: String(e) });
          }
        }
        if (late) return;
        [found, about] = [all, t];
        // One that keeps failing has been switched off, and is gone from this list; so say it elsewhere. Only then: a new list starts the checks again.
        const off = all.find((c) => c.error?.includes('is switched off'));
        if (off) {
          say(off.error, true);
          refresh().catch(() => {});
        }
      },
      untrack(() => (found.length ? 900 : 0)),
    );
    return () => {
      late = true;
      clearTimeout(h);
    };
  });
  $effect(() => {
    any = found.some((c) => c.error || c.remarks.length);
  });
  const fresh = $derived(text === about);
</script>

{#each found.filter((c) => c.error || c.remarks.length) as c (`${c.id} ${c.item.id}`)}
  <h4 translate="no">{c.name}: {c.item.title}</h4>
  {#if c.error}<p class="error">{tm(c.error)}</p>{/if}
  <ul>
    {#each c.remarks as r}<li>
        <span>
          <span dir="auto" translate="no">{r.message}</span>
          <span class="muted piece" dir="ltr" translate="no">
            {about.slice(r.start, Math.min(r.end, r.start + 45)).split('\n')[0]}
          </span>
        </span>
        {#if r.fix !== null}<button
            disabled={!fresh}
            title={r.fix.slice(0, 200)}
            onclick={() => {
              if (fresh) write(r.start, r.end, r.fix);
            }}
          >
            Apply
          </button>{/if}<button disabled={!fresh} onclick={() => show(r.start, r.end - r.start)}>Show</button>
      </li>{/each}
  </ul>
{/each}

<style>
  .piece {
    font:
      12.5px ui-monospace,
      Consolas,
      monospace;
    margin-inline-start: 6px;
  }
  h4 {
    font-size: 14px;
    margin: 10px 0 2px;
  }
  p {
    margin: 7px 0 0;
  }
  ul {
    list-style: none;
    margin: 2px 0 0;
    padding: 0;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 8px;
    align-items: center;
    padding: 3px 0;
  }
  li > span {
    flex: 1;
    min-width: 160px;
    overflow-wrap: anywhere;
  }
  li button {
    padding: 2px 9px;
    font-size: 13px;
  }
</style>
