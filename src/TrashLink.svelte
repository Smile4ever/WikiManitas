<script>
  import { invoke } from '@tauri-apps/api/core';
  import { open } from './tabs.svelte.js';
  /** The way to the trash, when there is something in it. It counts again whenever `after` changes, such as the list you delete from. */
  let { after = null } = $props();
  let n = $state(0);
  $effect(() => {
    after;
    invoke('trash').then(
      (r) => (n = r.length),
      () => {},
    );
  });
</script>

{#if n}<button type="button" class="link" onclick={() => open('trash')}>Trash ({n})</button>{/if}
