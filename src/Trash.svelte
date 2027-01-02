<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { LOCALE } from './i18n.js';
  import { call, say } from './shared.svelte.js';
  import { restore } from './chats.svelte.js';
  import { NAMES, open, taskName } from './tabs.svelte.js';
  import Confirm from './Confirm.svelte';
  // Everything you deleted in the app, of every kind and every wiki, to put back.
  // null: still loading.
  let rows = $state.raw(null);
  const KIND = {
    task: NAMES.workbench,
    article: NAMES.article,
    translation: NAMES.translation,
    schedule: 'Times of a task',
    ruleset: 'Rule set',
    chat: NAMES.chat,
  };
  const load = async () => {
    rows = (await call('trash')) ?? rows ?? [];
  };
  onMount(load);
  const when = (time) => new Date(time).toLocaleString(LOCALE, { dateStyle: 'short', timeStyle: 'short' });
  /** Where you find it again. */
  const PLACE = {
    task: (x) => open('workbench', { task: x.id }, x.name, x.wiki),
    article: (x) => open('article', { id: x.id }, x.name, x.wiki),
    translation: (x) => open('translation', { id: x.id }, x.name, x.wiki),
    schedule: () => open('workbench'),
  };
  let back = $state.raw(null);
  async function putBack(x) {
    const done = await (x.kind === 'chat' ? restore(x.id) : invoke('trash_restore', { kind: x.kind, id: x.id })).then(
      () => true,
      (e) => {
        say(e, true);
        return false;
      },
    );
    if (done) back = x;
    load();
  }
  async function remove(x) {
    await call('trash_delete', { kind: x.kind, id: x.id });
    load();
  }
  async function empty() {
    back = null;
    await call('trash_empty');
    load();
  }
</script>

<section>
  <h2>Trash</h2>
  <p class="muted">What you delete in the app stays here for 30 days. After that it is gone for good.</p>
  {#if back}<p class="block" role="status">
      <span>{`${taskName(back.name)} is back in its place.`}</span>
      {#if back.kind === 'schedule'}<span>The schedule is paused.</span>{/if}
      {#if PLACE[back.kind]}<button class="link" onclick={() => PLACE[back.kind](back)}>Open</button>{/if}
    </p>{/if}
  {#if !rows}<p class="muted">Busy</p>
  {:else if rows.length}
    <ul>
      {#each rows as x (x.kind + x.id)}<li>
          <span class="what">
            <strong dir="auto">{taskName(x.name)}</strong><span class="muted">
              {KIND[x.kind]}{#if x.wiki}{' · '}<bdi>{x.wiki}</bdi>{/if}
            </span><span class="muted">Deleted on {when(x.time)}</span>
          </span>
          <button onclick={() => putBack(x)}>Restore</button>
          <Confirm label="Delete" yes="Yes, delete for good" action={() => remove(x)} />
        </li>{/each}
    </ul>
    <p class="row"><Confirm label="Empty trash" yes="Yes, delete everything for good" action={empty} /></p>
  {:else}<p>The trash is empty.</p>{/if}
</section>

<style>
  section {
    flex: 1;
    overflow-y: auto;
    padding: 18px 24px;
    border-top: 1px solid var(--edge);
  }
  section > * {
    max-width: 860px;
  }
  ul {
    list-style: none;
    margin: 14px 0;
    padding: 0;
    border: 1px solid var(--edge);
    border-radius: 8px;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    padding: 8px 10px 8px 14px;
    font-size: 14px;
  }
  li + li {
    border-top: 1px solid var(--edge);
  }
  .what {
    flex: 1 1 200px;
    min-width: 0;
    display: grid;
  }
  .what strong {
    overflow-wrap: anywhere;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .block {
    margin-top: 12px;
  }
</style>
