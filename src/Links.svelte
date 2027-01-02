<script>
  import { onMount, untrack } from 'svelte';
  import { shared, say, call } from './shared.svelte.js';
  import { PHONE } from './phone.js';
  import { open } from './tabs.svelte.js';
  import PageFinder from './PageFinder.svelte';
  let { tab: given } = $props();
  // The property follows the visible tab; this screen belongs to one tab, also after a wait.
  const tab = untrack(() => given);
  let text = $state(untrack(() => tab.s.text ?? ''));
  let tasks = $state([]);
  let task = $state(null);
  let busy = $state(false);
  let changed = $state(null);
  $effect(() => {
    tab.s = { text };
  });
  const count = $derived(
    new Set(
      text
        .split('\n')
        .map((t) => t.trim())
        .filter(Boolean),
    ).size,
  );
  onMount(async () => (tasks = ((await call('tasks', { wiki: tab.wiki })) ?? []).filter((t) => t.counts.waiting)));
  async function copyTitles() {
    const r = (await call('pages', { id: task, statuses: ['waiting'] })) ?? [];
    text = r.map((x) => x.title).join('\n');
    say(`${r.length} waiting pages copied${r.length === 500 ? ', the maximum' : ''}.`);
  }
  async function itself() {
    const config = { dead_links: true, dead_links_plain: true };
    let name = 'Dead links';
    const id = await call('task_new', { wiki: tab.wiki, name, config });
    if (!id || !(await call('list_paste', { id, text }))) return;
    // Named after its pages. The core has turned addresses and [[links]] into titles by now.
    const pages = (await call('pages', { id, statuses: ['waiting'] })) ?? [];
    if (pages.length) {
      const title = pages[0].title,
        more = (pages.length < 500 ? pages.length : count) - 1;
      name = more > 0 ? `Dead links: ${title} and ${more} more` : `Dead links: ${title}`;
      await call('task_save', { id, name, config });
    }
    open('workbench', { task: id, step: 'reviewing', start: true }, name);
  }
  async function iabot(browser) {
    busy = true;
    const r = await call('iabot_open', { wiki: tab.wiki, text, browser });
    busy = false;
    if (r) say(r);
    else if (r === '') open('iabot');
  }
  const copy = () =>
    navigator.clipboard.writeText(text).then(
      () => say('Titles copied.'),
      () => say('Copying failed. Select the titles yourself.', true),
    );
  async function check() {
    busy = true;
    changed = (await call('iabot_check', { wiki: tab.wiki })) ?? null;
    busy = false;
  }
</script>

<div class="columns">
  <div>
    <h2>Choose pages</h2>
    <PageFinder wiki={tab.wiki} bind:text deadLinks />
    <label>One title or address per line<textarea rows="12" bind:value={text}></textarea></label>
    {#if tasks.length}
      <p class="row">
        <label>
          Or the waiting pages of a task<select bind:value={task}>
            <option value={null}>Choose a task</option>{#each tasks as t}<option value={t.id}>
                {`${t.name} (${t.counts.waiting})`}
              </option>{/each}
          </select>
        </label><button disabled={!task} onclick={copyTitles}>Accept</button>
      </p>
    {/if}
  </div>
  <div>
    <h2>Check it yourself</h2>
    <p>The app looks for dead links and an archived version. You approve each page.</p>
    <p><button class="main" disabled={!count || shared.busy} onclick={itself}>Find dead links</button></p>

    <h2>InternetArchiveBot</h2>
    <p>
      IABot saves to Wikipedia itself, without a proposal first. It changes a single page under your own name; more
      pages go to its queue.
    </p>
    <p class="row">
      {#if !PHONE}<button disabled={!count || busy || shared.inst?.testmode} onclick={() => iabot(false)}>
          Open IABot{count > 1 ? ` with ${count} pages` : ''}
        </button>{/if}
      <button disabled={!count || busy || shared.inst?.testmode} onclick={() => iabot(true)}>Open in my browser</button>
      {#if count > 1}<button onclick={copy}>Copy titles</button>{/if}
    </p>
    {#if shared.inst?.testmode}<p class="block caution">
        Not possible in test mode, because IABot does not take it into account.
      </p>
    {:else}<p class="muted">
        You log in at Wikimedia and start IABot there yourself. The titles are already filled in.
      </p>{/if}

    <h2>Result of IABot</h2>
    <p><button disabled={busy} onclick={check}>See what changed</button></p>
    {#if changed?.length}
      <ul>
        {#each changed as g}<li>
            <button
              class="link"
              onclick={() => call('open_wiki', { wiki: tab.wiki, title: g.title, diff: g.updated, old: g.old })}
            >
              {g.title}
            </button> <span class="muted">{g.user}: {g.summary || 'no summary'}</span>
          </li>{/each}
      </ul>
    {:else if changed}<p class="muted">
        No changes yet since you opened IABot. A queued job can take a long time.
      </p>{/if}
  </div>
</div>

<style>
  .columns {
    display: grid;
    grid-template-columns: minmax(280px, 440px) minmax(0, 560px);
    gap: 40px;
    padding: 6px 20px 24px;
    overflow-y: auto;
    flex: 1;
    border-top: 1px solid var(--edge);
    align-content: start;
  }
  h2 {
    font-size: 16px;
    margin: 18px 0 2px;
  }
  label {
    display: block;
    margin-top: 6px;
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  ul {
    margin: 8px 0;
    padding-inline-start: 20px;
    font-size: 14px;
  }
  @container screen (max-width: 860px) {
    .columns {
      grid-template-columns: 1fr;
      gap: 0;
    }
  }
</style>
