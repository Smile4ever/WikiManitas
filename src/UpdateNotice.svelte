<!-- Tells about a new version, and installs it if you want. Shows nothing if there is none. -->
<script>
  import { shared, call } from './shared.svelte.js';
  const update = $derived(shared.update);
  let busy = $state(false);
  async function install() {
    busy = true;
    // What you typed last is kept as a draft within a second.
    document.activeElement?.blur();
    await new Promise((ready) => setTimeout(ready, 1200));
    await call('update_install');
    busy = false;
  }
</script>

{#if update?.version}
  <p class="block" role="status">
    {#if update.step === 'ready'}Version {update.version} is ready. It is installed when you close the app.
    {:else if update.step === 'downloading'}Version {update.version} is being downloaded.
    {:else}Version {update.version} of WikiManitas is available.{/if}
    {#if update.tried && update.step === 'available'}Installing it did not work last time.{/if}
    {#if update.step === 'ready' || update.step === 'available'}<button type="button" disabled={busy || shared.busy || shared.saving > 0} onclick={install}>{busy ? 'Busy' : update.step === 'ready' ? 'Restart now' : 'Install now'}</button>{/if}
    <button class="link" type="button" onclick={() => call('open_address', { what: 'release' })}>View it on GitHub</button>
  </p>
{:else if update?.fresh}
  <p class="block" role="status">WikiManitas is now version {update.current}. <button class="link" type="button" onclick={() => call('open_address', { what: 'release' })}>What is new?</button></p>
{/if}

<style>
  p { margin-bottom: 18px; }
  button { margin-inline-start: 6px; }
</style>
