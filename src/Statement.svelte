<script>
  import { untrack } from 'svelte';
  import OpenUrl from './OpenUrl.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { call, shared, say } from './shared.svelte.js';
  import { language, tm } from './i18n.js';
  import { tabWiki } from './tabs.svelte.js';
  import DateNote from './DateNote.svelte';
  import ItemPicker from './ItemPicker.svelte';
  // `begin` comes from the comparison: { p, article, q, sources }. `sources` are all web sources in the footnotes.
  let { id, begin = {}, sources = [], ready, close } = $props();
  const wiki = tabWiki();
  let heading = $state(null);
  let e = $state(null);
  let item = $state(null);
  let value = $state(untrack(() => begin.article ?? ''));
  let when = $state('');
  let julian = $state(null);
  let choice = $state(untrack(() => begin.sources?.[0]?.url ?? ''));
  let own = $state({ url: '', title: '' });
  let busy = $state(false);
  let clash = $state('');
  let priority = $state(false);
  const list = $derived([
    ...(begin.sources ?? []),
    ...sources.filter((b) => !(begin.sources ?? []).some((x) => x.url === b.url)),
  ]);
  async function load(p) {
    e = (await call('wd_property', { wiki, p, language })) ?? null;
  }
  $effect(() => {
    if (begin.p) load(begin.p);
  });
  // The item of the link in the infobox is already known; show it as a proposal.
  $effect(() => {
    if (begin.q)
      untrack(() => {
        item = { id: begin.q, label: begin.article, description: begin.q };
      });
  });
  const EXAMPLE = { time: '1950-05-03', quantity: '265086', url: 'https://', commonsMedia: 'Example.jpg' };
  async function addNew(also = false) {
    const source = choice === '+' ? own : (list.find((b) => b.url === choice) ?? { url: '', title: '' });
    busy = true;
    clash = '';
    try {
      const m = await invoke('wd_add', {
        wiki,
        id,
        p: e.p,
        value: e.datatype === 'wikibase-item' ? (item?.id ?? '') : value,
        when,
        sourceUrl: source.url,
        sourceTitle: source.title,
        also,
        priority: also && priority,
        julian,
      });
      say(m);
      ready();
    } catch (x) {
      if (String(x).startsWith('There is already another value')) clash = String(x);
      else say(x, true);
    }
    busy = false;
  }
</script>

<form
  class="statement"
  onsubmit={(x) => {
    x.preventDefault();
    addNew();
  }}
>
  <h3>Add statement to {id}</h3>
  {#if !begin.p && !e}<ItemPicker
      label="Property"
      kind="property"
      placeholder="For example population"
      bind:chosen={heading}
      different={(x) => load(x.id)}
    />
  {:else if e}
    <p><strong>{e.name}</strong> <span class="muted">{e.p}</span></p>
    {#if e.datatype === 'wikibase-item'}<ItemPicker
        label="Value"
        bind:chosen={item}
        begin={begin.q ? '' : (begin.article ?? '')}
      />
    {:else}<label>
        {e.unit ? `Value in ${e.unit}` : 'Value'}<input bind:value placeholder={EXAMPLE[e.datatype] ?? ''} required />
      </label>{#if e.datatype === 'time'}<DateNote {value} {wiki} bind:julian />{/if}{/if}
    {#if e.datatype === 'quantity'}<label>
        Valid on (optional)<input bind:value={when} placeholder="2024-01-01" />
      </label><DateNote value={when} {wiki} calendar={false} />{/if}
    <label>
      Source<select bind:value={choice}>
        <option value="">{e.source_needed ? 'Choose a source' : 'No source'}</option>{#each list as b}<option
            value={b.url}
          >
            {b.title || b.url}
          </option>{/each}<option value="+">Other address</option>
      </select>
    </label>
    {#if choice === '+'}<label>Address of a source<input type="url" bind:value={own.url} required /></label><label>
        Title<input bind:value={own.title} />
      </label>
    {:else if choice}<p class="muted address">{choice}</p>{/if}
    <p class="muted">
      Check for yourself that the source states this value. Wikidata will then show it in every language.{#if choice}
        <OpenUrl url={choice === '+' ? own.url.trim() : choice} />{/if}
    </p>
    {#if clash}<p
        class="block caution"
        role="alert"
        {@attach (n) => n.closest('form').scrollIntoView({ block: 'end' })}
      >
        {tm(clash)}
      </p>
      {#if e.datatype === 'quantity' && when.trim()}<label class="checkrow">
          <input type="checkbox" bind:checked={priority} /> This is the current value: give it priority
        </label>{/if}{/if}
    <p class="row">
      {#if clash}<button type="button" class="main" disabled={busy} onclick={() => addNew(true)}>Add anyway</button>
      {:else}<button
          class="main"
          disabled={busy || (e.source_needed && !choice) || (e.datatype === 'wikibase-item' ? !item : !value.trim())}
        >
          {shared.inst?.testmode ? 'Add (trial)' : 'Add to Wikidata'}
        </button>{/if}
      <button type="button" onclick={close}>Cancel</button>
    </p>
  {/if}
</form>

<style>
  .statement {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 9px 16px;
    align-items: start;
    max-width: 760px;
    margin-top: 10px;
    padding: 11px 13px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--surface);
  }
  h3 {
    font-size: 15px;
  }
  h3,
  p,
  .checkrow {
    grid-column: 1 / -1;
  }
  p {
    margin: 0;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .address {
    overflow-wrap: anywhere;
    font-size: 13px;
  }
</style>
