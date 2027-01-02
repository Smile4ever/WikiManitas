<script>
  import { language } from './i18n.js';
  import { placeOf } from './map.js';
  import { tabWiki } from './tabs.svelte.js';
  import DateNote from './DateNote.svelte';
  import ItemPicker from './ItemPicker.svelte';
  import MapPicker from './MapPicker.svelte';
  // One property with one value on Wikidata. `s.keep` is there as long as nobody touched it: then it goes back exactly as it was.
  let { s = $bindable(), label = '', remove = undefined } = $props();
  const touch = () => (s.keep = '');
  const EXAMPLE = {
    time: '1950-05-03',
    quantity: '265086',
    url: 'https://',
    commonsMedia: 'Example.jpg',
    'globe-coordinate': '51.5055, -0.0754',
  };
  const wiki = tabWiki();
  let map = $state(false);
  const picked = (id, name) => (id ? { id, label: name || id, description: '' } : null);
</script>

<div class="snak">
  <div class="field">
    {#if !s.editable && s.keep}<p>
        <strong>{label || s.name}</strong>: {s.text}
        <span class="muted">You can only change this value on Wikidata itself.</span>
      </p>
    {:else if s.kind !== 'value'}<p><strong>{label || s.name}</strong></p>
    {:else if s.datatype === 'wikibase-item' || s.datatype === 'wikibase-property'}
      <ItemPicker
        label={label || s.name}
        {language}
        kind={s.datatype === 'wikibase-property' ? 'property' : 'item'}
        bind:chosen={
          () => picked(s.input, s.label),
          (x) => {
            s.input = x?.id ?? '';
            s.label = x?.label ?? '';
            touch();
          }
        }
      />
    {:else}
      <label>
        {label || s.name}<input
          bind:value={s.input}
          oninput={touch}
          placeholder={EXAMPLE[s.datatype] ?? ''}
          spellcheck="false"
        />
      </label>
      {#if s.datatype === 'quantity'}<ItemPicker
          label="Unit (optional)"
          {language}
          placeholder="For example metre"
          bind:chosen={
            () => picked(s.unit, s.unit_name),
            (x) => {
              s.unit = x?.id ?? '';
              s.unit_name = x?.label ?? '';
              touch();
            }
          }
        />{/if}
      {#if s.datatype === 'monolingualtext'}<label class="code">
          Language code<input bind:value={s.language} oninput={touch} placeholder="en" spellcheck="false" />
        </label>{/if}
      {#if s.datatype === 'time'}<DateNote value={s.input} bind:julian={s.julian} {touch} />{/if}
      {#if s.datatype === 'globe-coordinate'}
        {#if map}<MapPicker
            begin={placeOf(s.input)}
            {wiki}
            choose={(x) => {
              s.input = x.join(', ');
              touch();
              map = false;
            }}
            close={() => (map = false)}
          />
        {:else}<p><button type="button" class="link" onclick={() => (map = true)}>Choose on a map</button></p>{/if}
      {/if}
    {/if}
  </div>
  {#if s.editable || !s.keep}<select aria-label="Kind of value" bind:value={s.kind} onchange={touch}>
      <option value="value">Value</option><option value="somevalue">Unknown value</option><option value="novalue">
        No value
      </option>
    </select>{/if}
  {#if remove}<button type="button" class="link" onclick={remove}>Remove</button>{/if}
</div>

<style>
  .snak {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 12px;
    align-items: end;
  }
  .field {
    flex: 1 1 260px;
    display: grid;
    gap: 6px;
  }
  .code {
    max-width: 130px;
  }
  select {
    width: auto;
    font-size: 13px;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
