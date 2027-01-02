<script>
  import { call, shared, say } from './shared.svelte.js';
  import { language } from './i18n.js';
  import { tabWiki } from './tabs.svelte.js';
  import ItemPicker from './ItemPicker.svelte';
  import SnakInput from './SnakInput.svelte';
  // One statement: `edit` is { claim, mark, main, rank, qualifiers, references }. It belongs to the tab, so it stays when you switch.
  let { id, edit = $bindable(), saved, close, ai = false } = $props();
  const wiki = tabWiki();
  let busy = $state(false);
  // What the search field for a property shows; it is empty again after a choice.
  let main = $state(null),
    extra = $state(null),
    at = $state(-1),
    more = $state(null);
  async function empty(p, input = '') {
    const e = await call('wd_property', { wiki, p, language });
    return (
      e && {
        p,
        name: e.name,
        datatype: e.datatype,
        kind: 'value',
        input,
        label: '',
        language: '',
        unit: '',
        unit_name: '',
        julian: null,
        editable: true,
        keep: '',
        text: '',
      }
    );
  }
  async function start(x) {
    edit.main = (await empty(x.id)) ?? null;
    main = null;
  }
  async function qualify(x) {
    const s = await empty(x.id);
    extra = null;
    if (s) edit.qualifiers.push(s);
  }
  /** An address, and the day you looked at it. */
  async function source() {
    const d = new Date(),
      day = [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
    busy = true;
    const s = await Promise.all([empty('P854'), empty('P813', day)]);
    busy = false;
    if (s.every(Boolean)) edit.references.push(s);
  }
  async function detail(x) {
    const s = await empty(x.id),
      n = at;
    more = null;
    at = -1;
    if (s) edit.references[n].push(s);
  }
  async function save() {
    busy = true;
    const m = await call('wd_claim', { wiki, id, change: edit, ai });
    busy = false;
    if (!m) return;
    say(m);
    // In test mode nothing changed, so what you typed stays.
    if (!shared.inst?.testmode) saved();
  }
</script>

<form
  onsubmit={(e) => {
    e.preventDefault();
    save();
  }}
>
  {#if !edit.main}
    <ItemPicker
      label="Property"
      kind="property"
      {language}
      placeholder="For example population"
      bind:chosen={main}
      different={start}
    />
    <p class="row"><button type="button" onclick={close}>Cancel</button></p>
  {:else}
    <SnakInput bind:s={edit.main} />
    <label class="rank">
      Rank<select bind:value={edit.rank}>
        <option value="preferred">Preferred</option><option value="normal">Normal</option><option value="deprecated">
          Deprecated
        </option>
      </select>
    </label>
    <h4>Qualifiers</h4>
    {#each edit.qualifiers as s, i (s)}<SnakInput
        bind:s={edit.qualifiers[i]}
        remove={() => edit.qualifiers.splice(i, 1)}
      />{/each}
    <ItemPicker
      label="Add qualifier"
      kind="property"
      {language}
      placeholder="For example point in time"
      bind:chosen={extra}
      different={qualify}
    />
    <h4>Sources</h4>
    {#each edit.references as r, i (r)}<fieldset>
        <legend>Source {i + 1}</legend>
        {#each r as s, k (s)}<SnakInput
            bind:s={edit.references[i][k]}
            remove={() => {
              r.splice(k, 1);
              if (!r.length) edit.references.splice(i, 1);
            }}
          />{/each}
        {#if at === i}<ItemPicker
            label="Property"
            kind="property"
            {language}
            placeholder="For example title"
            bind:chosen={more}
            different={detail}
          />{:else}<p>
            <button type="button" class="link" onclick={() => (at = i)}>Add something to this source</button>
          </p>{/if}
      </fieldset>{/each}
    <p><button type="button" disabled={busy} onclick={source}>Add source</button></p>
    <p class="row">
      <button class="main" disabled={busy}>{shared.inst?.testmode ? 'Save (test)' : 'Save'}</button><button
        type="button"
        onclick={close}
      >
        Cancel
      </button>
    </p>
  {/if}
</form>

<style>
  form {
    display: grid;
    gap: 10px;
    max-width: 760px;
    margin-block: 6px;
    padding: 11px 13px;
    border: 1px solid var(--accent);
    border-radius: 7px;
    background: var(--surface);
  }
  h4 {
    font-size: 14px;
    margin: 4px 0 0;
  }
  p {
    margin: 0;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .rank {
    max-width: 200px;
  }
  fieldset {
    display: grid;
    gap: 8px;
    border: 1px solid var(--edge);
    border-radius: 6px;
    padding: 8px 11px;
    min-width: 0;
  }
</style>
