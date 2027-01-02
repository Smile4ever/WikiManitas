<script>
  import { onMount } from 'svelte';
  import { PHONE } from './phone.js';
  import { call, say } from './shared.svelte.js';
  import { fileText } from './filetext.js';
  import { called } from './rulesets.js';
  import TrashLink from './TrashLink.svelte';
  // Your sets of rules: add one to this task, or keep the rules of this task as a set.
  let { config, add } = $props();
  // null: still loading.
  let sets = $state.raw(null);
  let name = $state('');
  // The set that gets another name, and that name.
  let naming = $state(null),
    typed = $state('');
  const load = async () => {
    sets = (await call('rulesets')) ?? sets ?? [];
  };
  onMount(load);
  const some = $derived(config.rules.some((r) => r.find || r.sub.length));
  const there = $derived(called(sets ?? [], name));
  async function take(s) {
    const r = await call('ruleset', { id: s.id });
    if (r) add(r, s.name);
  }
  async function keep(e) {
    e.preventDefault();
    const set = $state.snapshot({ rules: config.rules, protecting: config.protecting, archives: config.archives });
    const r = await call('ruleset_save', { name, set, replace: !!there });
    if (!r) return;
    say(`Saved as set “${name.trim()}”.`);
    name = '';
    await load();
  }
  /** Nothing comes back from these when they work, and the message says it when they don't. */
  const done = (cmd, args) => call(cmd, args).then((r) => r !== undefined);
  async function rename(e) {
    e.preventDefault();
    if (await done('ruleset_rename', { id: naming, name: typed })) naming = null;
    await load();
  }
  async function remove(s) {
    if (await done('ruleset_delete', { id: s.id })) say(`${s.name} is in the trash for 30 days.`);
    await load();
  }
  async function save(s) {
    const r = await call('ruleset_export', { id: s.id });
    if (r) say(r);
  }
  async function read(e) {
    const f = e.target.files[0];
    e.target.value = '';
    if (!f) return;
    const r = await call('ruleset_import', { text: await fileText(f) });
    if (r) {
      say(`Saved as set “${r}”.`);
      await load();
    }
  }
</script>

<!-- What you type here is no change of the task. -->
<section class="block" aria-label="Rule sets" oninput={(e) => e.stopPropagation()}>
  <p class="muted">
    A set keeps rules to use them in other tasks. A task gets a copy, so what you change there stays out of the set.
  </p>
  {#if sets?.length}<ul>
      {#each sets as s (s.id)}<li>
          {#if naming === s.id}<form onsubmit={rename}>
              <input
                aria-label="Name of the set"
                maxlength="200"
                bind:value={typed}
                {@attach (el) => el.select()}
              /><button>Save</button><button type="button" onclick={() => (naming = null)}>Cancel</button>
            </form>
          {:else}<span class="what" id="set-{s.id}">
              <strong dir="auto">{s.name}</strong> <span class="muted">{s.count} rules</span>
            </span>
            <button type="button" aria-describedby="set-{s.id}" onclick={() => take(s)}>Add to this task</button>
            <button
              type="button"
              aria-describedby="set-{s.id}"
              onclick={() => {
                typed = s.name;
                naming = s.id;
              }}
            >
              Rename
            </button>
            {#if !PHONE}<button type="button" aria-describedby="set-{s.id}" onclick={() => save(s)}>Export</button>{/if}
            <button type="button" aria-describedby="set-{s.id}" onclick={() => remove(s)}>Remove</button>{/if}
        </li>{/each}
    </ul>{/if}
  <div class="row">
    {#if some}<form onsubmit={keep}>
        <label>
          Save the rules of this task as a set<input placeholder="Name of the set" maxlength="200" bind:value={name} />
        </label><button disabled={!name.trim()}>{there ? 'Replace this set' : 'Save'}</button>
      </form>{/if}
    <label class="file">Import set<input type="file" accept=".json" onchange={read} /></label>
    <TrashLink after={sets} />
  </div>
  {#if there}<p class="muted">
      <span>There is already a set with this name.</span> <span>It goes to the trash.</span>
    </p>{/if}
</section>

<style>
  section {
    margin-top: 10px;
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 8px 0 0;
    padding: 0;
  }
  li,
  form,
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    align-items: center;
  }
  li {
    padding: 5px 0;
    border-top: 1px solid var(--edge);
  }
  .what {
    flex: 1 1 200px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .row {
    align-items: end;
    margin-top: 10px;
  }
  .row form {
    align-items: end;
  }
  form input {
    width: 260px;
    max-width: 100%;
  }
  p {
    margin-top: 6px;
  }
</style>
