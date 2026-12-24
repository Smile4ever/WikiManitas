<script>
  import { invoke } from '@tauri-apps/api/core';
  import { asis, tm } from './i18n.js';
  import Confirm from './Confirm.svelte';
  import { installed, refresh } from './extensions.svelte.js';
  // `call` runs something, and says what comes back or what went wrong.
  let { call, busy } = $props();
  /** The file you chose; nothing of it is installed yet. */
  let chosen = $state(null);
  const before = $derived(installed.list.find((x) => x.id === chosen?.id));
  const act = (f) => call(async () => { try { return await f(); } finally { await refresh(); } });
  const choose = () => call(async () => { chosen = (await invoke('extension_choose')) ?? chosen; return ''; });
  const install = () => act(async () => { const { id } = chosen; chosen = null; await invoke('extension_install', { id }); return 'The extension is installed.'; });
  const change = (x, on) => act(async () => { await invoke('extension_on', { id: x.id, on }); return ''; });
  const remove = (x) => act(async () => { await invoke('extension_remove', { id: x.id }); return 'Deleted.'; });
</script>

{#snippet about(x)}
  {#if x.description}<p dir="auto" translate="no">{x.description}</p>{/if}
  <ul>
    {#if x.permissions.includes('page.read')}<li>Reads the page you use it on</li>{:else}<li>Reads only what you select</li>{/if}
    {#if x.permissions.includes('page.propose')}<li>Proposes changes, which you see before you publish</li>{/if}
    {#if x.permissions.includes('storage')}<li>Remembers its own data on this computer</li>{/if}
  </ul>
{/snippet}

<p class="muted">An extension adds buttons and checks to the editor. It cannot publish, log in, reach the internet or open your files. Extensions for a browser do not work here.</p>
{#each installed.list as x (x.id)}
  <section aria-label={x.name ?? x.id}>
    <p class="top"><strong translate="no">{x.name ?? x.id}</strong> <span class="muted" translate="no">{x.version ?? ''}</span><span class="space"></span>
      <label class="checkrow"><input type="checkbox" checked={x.on} disabled={busy} onchange={(e) => change(x, e.currentTarget.checked)} aria-label="Use {x.name ?? x.id}" /> In use</label>
      <Confirm label="Remove" yes="Yes, remove it" note="What it remembered is deleted too." disabled={busy} action={() => remove(x)} /></p>
    {#if x.problem}<p class="error">{tm(x.problem)}</p>{:else}{@render about(x)}{/if}
    {#if x.log}<details><summary>What it wrote the last time</summary><pre translate="no" dir="ltr">{x.log}</pre></details>{/if}
  </section>
{/each}
{#if chosen}
  <section class="chosen" aria-label={chosen.name}>
    <p class="top"><strong translate="no">{chosen.name}</strong> <span class="muted" translate="no">{asis([before && !before.problem ? `${before.version} → ${chosen.version}` : chosen.version, chosen.author].filter(Boolean).join(' · '))}</span></p>
    {@render about(chosen)}
    {#if chosen.ignored.length}<p class="muted">WikiManitas does not use this part of it: <span translate="no">{chosen.ignored.join(', ')}</span></p>{/if}
    <p>WikiManitas does not check who made it. Only install an extension from somebody you trust.</p>
    <p class="row"><button type="button" class="main" disabled={busy} onclick={install}>Install and allow</button> <button type="button" onclick={() => (chosen = null)}>Cancel</button></p>
  </section>
{:else}<button type="button" disabled={busy} onclick={choose}>Install from a file</button>{/if}

<style>
  section { margin-top: 12px; padding: 10px 13px 12px; border: 1px solid var(--edge); border-radius: 7px; }
  .chosen { background: var(--calm); }
  .top { display: flex; flex-wrap: wrap; gap: 6px 10px; align-items: center; margin: 0; }
  .space { flex: 1; }
  .checkrow { display: flex; gap: 7px; align-items: center; }
  p { margin: 6px 0 0; font-size: 14px; }
  ul { margin: 6px 0 0; padding-inline-start: 20px; font-size: 14px; }
  details { margin-top: 8px; font-size: 14px; }
  pre { max-height: 200px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; font-size: 12.5px; }
  section + button { margin-top: 12px; }
</style>
