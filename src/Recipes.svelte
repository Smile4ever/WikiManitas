<script>
  // Ready-made tasks: a form with only the fields that are needed makes an ordinary task. The tasks themselves are in recipes.js.
  import { invoke } from '@tauri-apps/api/core';
  import { tm } from './i18n.js';
  import { rule } from './newtask.js';
  import { RECIPES, taskOf } from './recipes.js';
  import { runCommand, say, shared } from './shared.svelte.js';
  import { hostOf } from './wiki.js';
  import ReplaceAddress from './ReplaceAddress.svelte';
  import TitleInput from './TitleInput.svelte';
  // `which`: the recipe of which you see the form, or 'all' to go back to the choices in NewTask.svelte.
  let { wiki, which = $bindable(), made } = $props();
  const r = $derived(RECIPES.find((x) => x.id === which));
  let values = $state({});
  const filled = $derived(!!r && !r.own && r.fields.every((f) => f.check || f.optional || values[f.id]?.trim()));
  function choose(id) {
    values = {};
    which = id;
    say('');
  }
  async function make(e) {
    e.preventDefault();
    if (shared.busy || !filled) return;
    const own = shared.inst?.wikis?.find((w) => w.host === hostOf(wiki));
    const t = taskOf(r.id, $state.snapshot(values), { 6: own?.file, 14: own?.cat });
    if (t.error) {
      say(t.error, true);
      return;
    }
    const { source } = t,
      name = r.named ? [tm(r.name), t.name].filter(Boolean).join(': ').slice(0, 120) : t.name,
      list = r.list;
    let id;
    shared.busy = true;
    say('');
    try {
      id = await invoke('task_new', { wiki, name, config: null });
      const { config } = (await invoke('tasks', { wiki })).find((x) => x.id === id);
      await invoke('task_save', {
        id,
        name,
        config: { ...config, ...t.config, ...(t.config.rules && { rules: t.config.rules.map(rule) }) },
      });
    } catch (x) {
      say(x, true);
      if (id === undefined) return;
    } finally {
      shared.busy = false;
    }
    // If this fails, such as without internet, the task is there with its source filled in, and you click Get.
    const fine =
      !shared.error &&
      (await runCommand('list_build', {
        id,
        kind: source.kind,
        value: source.value,
        spaces: source.spaces.join('|'),
        max: 1000,
        depth: source.depth,
        mode: 'add',
      }));
    const count = (await invoke('pages', { id, statuses: ['waiting'] }).catch(() => [])).length;
    await made(id, source);
    if (!fine) return;
    if (!count) say('No pages found. Check what you filled in, or get pages from another source.', true);
    // The list on the screen holds at most 500; the message of the core has the real number.
    else if (!list && count < 500)
      say(`Pages found: ${count}. Click Start task for the proposals. Nothing is published until you approve it.`);
  }
</script>

{#if r?.own}<ReplaceAddress {wiki} {made} cancel={() => choose('all')} />
{:else}<section>
    {#key which}<h2>{tm(r.name)}</h2>
      <p>{tm(r.what)}</p>
      <form onsubmit={make}>
        {#each r.fields as f, n (f.id)}
          {#if f.check}<label class="checkrow">
              <input type="checkbox" bind:checked={values[f.id]} disabled={shared.busy} />
              {tm(f.name)}
            </label>
          {:else}<label
              {@attach (el) => {
                if (!n) el.querySelector('input').focus();
              }}
            >
              {tm(f.name)}{#if f.space !== undefined}<TitleInput
                  bind:value={() => values[f.id] ?? '', (v) => (values[f.id] = v)}
                  {wiki}
                  space={f.space}
                  placeholder={f.example}
                  disabled={shared.busy}
                  required
                />{:else}<input
                  dir="auto"
                  bind:value={values[f.id]}
                  placeholder={f.example}
                  disabled={shared.busy}
                  required={!f.optional}
                />{/if}
            </label>{/if}
        {/each}
        <p class="muted">
          The app looks for the pages and makes an ordinary task, in which you can still change everything. It takes at
          most 1000 pages. Nothing is published by itself.
        </p>
        <p class="row">
          <button class="main" disabled={shared.busy || !filled}>Find pages and make the task</button><button
            type="button"
            disabled={shared.busy}
            onclick={() => choose('all')}
          >
            Cancel
          </button>
        </p>
      </form>{/key}
  </section>{/if}

<style>
  section {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 26px;
    border-top: 1px solid var(--edge);
  }
  section > * {
    max-width: 640px;
  }
  h2 {
    font-size: 20px;
  }
  p {
    margin-top: 8px;
  }
  label {
    display: block;
    margin-top: 12px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 14px;
  }
</style>
