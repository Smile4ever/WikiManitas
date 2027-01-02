<script>
  // Pages with the same change, judged once. The core compares the texts; here are only the examples.
  import { untrack } from 'svelte';
  import { shared, call } from './shared.svelte.js';
  import { visible } from './groups.js';
  import Confirm from './Confirm.svelte';
  let { id, cause, find, ready, note, approve, reject, look, open } = $props();
  let data = $state.raw(null);
  let asked = 0;
  const off = $derived(shared.busy || !!shared.scheduled);
  const user = $derived((shared.inst?.user ?? '').split('@')[0]);
  $effect(() => {
    const args = { id, cause, find };
    void ready;
    // While pages are being saved the numbers change all the time.
    if (shared.busy && untrack(() => data)) return;
    const h = setTimeout(
      async () => {
        const nr = ++asked,
          r = await call('groups', args);
        if (nr === asked && r) data = r;
      },
      untrack(() => data) ? 250 : 0,
    );
    return () => clearTimeout(h);
  });
</script>

<section aria-label="Identical changes">
  <h2>Identical changes</h2>
  <p class="muted">Judge a change once for all pages that have it. The text around it can differ per page.</p>
  {#if !data}<p class="muted">Comparing the proposals</p>
  {:else}
    {#if !data.groups.length}<p>No two proposals make exactly the same change.</p>{/if}
    <ul>
      {#each data.groups as g (g.key)}
        <li>
          <h3>{g.pages.length} pages</h3>
          {#each g.example as c}<p class="mono" dir="auto">
              {visible(c.before)}{#if c.old}<del>{visible(c.old)}</del>{/if}{#if c.new}<ins>
                  {visible(c.new)}
                </ins>{/if}{visible(c.after)}
            </p>{/each}
          <p class="muted">
            Example: <button class="link" dir="auto" onclick={() => open(g.pages[0])}>{g.title}</button>
          </p>
          <div class="do">
            <Confirm
              label={`Approve all ${g.pages.length}`}
              yes={shared.inst?.testmode
                ? `Yes: approve ${g.pages.length} pages in test mode`
                : `Yes: publish ${g.pages.length} pages as ${user}`}
              {note}
              disabled={off}
              action={() => approve(g)}
            />
            <button disabled={off} onclick={() => reject(g)}>Reject</button>
            <button onclick={() => look(g)}>Look at the pages</button>
          </div>
        </li>
      {/each}
    </ul>
    {#if data.more}<p class="muted">Only the {data.groups.length} largest groups are shown.</p>{/if}
    {#if data.alone || data.own}<p class="muted">
        Not in a group: {data.alone} with a change of their own, and {data.own} that need a closer look, for example because
        of a warning or a draft.
      </p>{/if}
  {/if}
</section>

<style>
  section {
    overflow-y: auto;
    min-width: 0;
    padding: 14px 20px 22px;
  }
  h2 {
    font-size: 21px;
    line-height: 1.25;
  }
  h3 {
    font-size: 15px;
  }
  p {
    margin-top: 6px;
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 14px 0 0;
    padding: 0;
    display: grid;
    gap: 10px;
  }
  li {
    min-width: 0;
    padding: 10px 14px 12px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    background: var(--surface);
  }
  .mono {
    font-size: 13px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  del {
    background: var(--dropped);
  }
  ins {
    background: var(--at);
  }
  .do {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
  }
  @container screen (max-width: 600px) {
    section {
      padding-inline: 16px;
    }
  }
</style>
