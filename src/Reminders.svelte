<script>
  import { call } from './shared.svelte.js';
  import { LOCALE } from './i18n.js';
  import { open, short } from './tabs.svelte.js';
  import { hostOf } from './wiki.js';
  import { dateOf } from './remind.js';
  import Remind from './Remind.svelte';
  // Pages you wanted to look at again, on every wiki: what is due, and behind a click what is still to come.
  let all = $state.raw([]),
    coming = $state(false),
    changing = $state(0),
    gone = $state.raw(null);
  const load = async () => {
    all = (await call('reminders')) ?? all;
  };
  load();
  const due = $derived(all.filter((r) => r.now)),
    later = $derived(all.filter((r) => !r.now));
  const day = (r) => dateOf(r.due).toLocaleDateString(LOCALE, { day: 'numeric', month: 'short', year: 'numeric' });
  async function done(r, is) {
    if ((await call('reminder_done', { id: r.id, done: is })) === undefined) return;
    gone = is ? r : null;
    await load();
  }
</script>

{#snippet list(rows)}
  <ul>
    {#each rows as r (r.id)}<li>
        <span class="what">
          <strong><bdi>{r.title}</bdi></strong>
          <span class="muted">{short(hostOf(r.wiki))} · {day(r)}</span>{#if r.note}<span class="note" dir="auto">
              {r.note}
            </span>{/if}
        </span>
        <span class="buttons">
          <button onclick={() => open('page', { title: r.title }, r.title, r.wiki)}>Open</button>
          <button aria-expanded={changing === r.id} onclick={() => (changing = changing === r.id ? 0 : r.id)}>
            {r.now ? 'Postpone' : 'Change'}
          </button>
          <button onclick={() => done(r, true)}>Done</button>
        </span>
        {#if changing === r.id}<div>
            <Remind wiki={r.wiki} title={r.title} reminder={r} close={() => (changing = 0)} saved={load} />
          </div>{/if}
      </li>{/each}
  </ul>
{/snippet}

{#if all.length || gone}
  <section aria-label="Reminders">
    <h3>Reminders</h3>
    {#if gone}<p>
        <span>{`Done: ${gone.title}`}</span>
        <button class="link" onclick={() => done(gone, false)} {@attach (e) => e.focus()}>Undo</button>
      </p>{/if}
    {#if due.length}{@render list(due)}{/if}
    {#if later.length}<p>
        <button class="link" aria-expanded={coming} onclick={() => (coming = !coming)}>
          {`Coming reminders (${later.length})`}
        </button>
      </p>
      {#if coming}{@render list(later)}{/if}{/if}
  </section>
{/if}

<style>
  h3 {
    font-size: 16px;
    margin-top: 20px;
  }
  p {
    margin-top: 6px;
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    border: 1px solid var(--edge);
    border-radius: 8px;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    padding: 8px 14px;
  }
  li + li {
    border-top: 1px solid var(--edge);
  }
  .what {
    flex: 1 1 240px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .what .muted {
    font-size: 14px;
  }
  .note {
    display: block;
    font-size: 14px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .buttons button {
    padding: 4px 11px;
    font-size: 14px;
  }
  li > div {
    flex-basis: 100%;
  }
</style>
