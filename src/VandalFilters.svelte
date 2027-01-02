<script>
  import { invoke } from '@tauri-apps/api/core';
  import { language } from './i18n.js';
  import { clean, inUse, MOST_TAGS } from './vandalfilters.js';
  import TitleInput from './TitleInput.svelte';
  // Which changes the list shows. Folded there is one line, and only when a filter is on.
  let { wiki, filters = $bindable(), open, hidden = 0, change } = $props();
  const NAME = { new: 'New accounts', tags: 'Change tags', size: 'Size of the change', category: 'Category' };
  const on = $derived(inUse(filters));
  let tags = $state.raw(null);
  let missed = $state(false);
  const label = (name) => tags?.find((t) => t.name === name)?.label ?? name;
  $effect(() => {
    if (!open || tags || missed) return;
    invoke('vandal_tags', { wiki, language }).then(
      (r) => {
        tags = r.sort((a, b) => a.label.localeCompare(b.label));
      },
      () => {
        missed = true;
      },
    );
  });
  function addTag(e) {
    const name = e.target.value;
    e.target.value = '';
    if (!name) return;
    filters.tags = [...filters.tags, name];
    change();
  }
  function without(name) {
    filters.tags = filters.tags.filter((t) => t !== name);
    change();
  }
  function none() {
    filters = clean();
    change();
  }
</script>

{#if open}
  <section class="filters" aria-label="Filters">
    <label>
      Account younger than (days)<input type="number" min="1" bind:value={filters.days} onchange={change} />
    </label>
    <label>
      Account with fewer edits than<input type="number" min="1" bind:value={filters.edits} onchange={change} />
    </label>
    <label>
      Removed, at least (bytes)<input type="number" min="1" bind:value={filters.removed} onchange={change} />
    </label>
    <label>Added, at least (bytes)<input type="number" min="1" bind:value={filters.added} onchange={change} /></label>
    <div>
      <label>
        Change tag<select disabled={!tags || filters.tags.length >= MOST_TAGS} onchange={addTag}>
          <option value="">
            {missed ? 'The tags could not be fetched' : tags ? 'Choose a tag' : 'Fetching the tags'}
          </option>
          {#each (tags ?? []).filter((t) => !filters.tags.includes(t.name)) as t (t.name)}<option value={t.name}>
              {t.label}
            </option>{/each}
        </select>
      </label>
      {#if filters.tags.length}<p class="tags">
          {#each filters.tags as name (name)}<button aria-label={`Remove ${label(name)}`} onclick={() => without(name)}>
              <span dir="auto">{label(name)}</span> ×
            </button>{/each}
        </p>{/if}
    </div>
    <div>
      <label>
        Category<TitleInput
          bind:value={filters.category}
          {wiki}
          space={14}
          dir="auto"
          placeholder="Name of the category"
          onchange={change}
        />
      </label>
      {#if filters.category.trim()}<label class="checkrow">
          <input type="checkbox" bind:checked={filters.deep} onchange={change} /> Also its subcategories
        </label>{/if}
    </div>
  </section>
{/if}
{#if open || on.length}
  <p class="line">
    {#if on.length}<span>Filters on: {on.map((k) => NAME[k]).join(', ')}.</span>
      <span class="muted" title="Of the changes the app looked at. What the wiki leaves out itself is not counted.">
        Hidden by the filters: {hidden}.
      </span>
      <button class="link" onclick={none}>Turn off the filters</button>
    {:else}<span class="muted">You see a change if it fits everything you fill in here.</span>{/if}
  </p>
{/if}

<style>
  .filters {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 10px 16px;
    align-items: start;
    padding: 10px 16px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
  input:not([type='checkbox']),
  select {
    margin-top: 3px;
  }
  .checkrow {
    margin-top: 6px;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 6px;
  }
  .tags button {
    padding: 2px 9px;
    font-size: 13px;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    padding: 7px 16px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
</style>
