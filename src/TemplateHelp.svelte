<script>
  import { onMount, untrack } from 'svelte';
  import { call, say } from './shared.svelte.js';
  import { placeNow } from './place.js';
  import { fields, filled, found as placeIn, placeOf, replaced } from './map.js';
  import MapPicker from './MapPicker.svelte';
  import { tabWiki } from './tabs.svelte.js';
  const wiki = tabWiki();
  let { spot, title, text, ready, close } = $props();
  let name = $state(untrack(() => spot.name));
  let found = $state([]);
  let info = $state(null);
  let values = $state({});
  let loading = $state(false);
  let all = $state(false);
  let item = $state(null);
  // The text can change while this is open.
  const base = untrack(() => text),
    old = untrack(() => text.slice(spot.begin, spot.end));
  let timer;
  function find() {
    clearTimeout(timer);
    timer = setTimeout(async () => {
      const mine = timer,
        r = (await call('template_find', { wiki, text: name })) ?? [];
      if (mine === timer) found = r;
    }, 250);
  }
  async function fetch(n = name) {
    // Suggestions for what you typed before do not come back over the form.
    clearTimeout(timer);
    timer = null;
    name = n;
    found = [];
    loading = true;
    info = (await call('template_info', { wiki, name: n })) ?? null;
    loading = false;
    if (!info) return;
    const now = Object.fromEntries(spot.values);
    // A value under another spelling of the same parameter stays there.
    values = Object.fromEntries(
      info.fields.map((v) => {
        const k = [v.name, ...v.aliases].find((a) => a in now) ?? v.name;
        return [k, now[k] ?? ''];
      }),
    );
    for (const [k, w] of spot.values) if (!(k in values)) values[k] = w;
  }
  let first = $state();
  onMount(() => {
    if (spot.name) fetch();
    else first.focus();
  });
  const key = (v) => [v.name, ...v.aliases].find((a) => a in values) ?? v.name;
  const visible = $derived(
    info?.fields
      .filter((v) => !v.outdated || values[key(v)])
      .filter(
        (v) =>
          all ||
          !info.documented ||
          v.required ||
          v.suggested ||
          values[key(v)] ||
          !info.fields.some((x) => x.required || x.suggested),
      ) ?? [],
  );
  const foreign = $derived(
    info ? Object.keys(values).filter((k) => !info.fields.some((v) => v.name === k || v.aliases.includes(k))) : [],
  );
  const misses = $derived(info?.fields.filter((v) => v.required && !values[key(v)]?.trim()) ?? []);
  async function fromWikidata() {
    item = (await call('wd_item', { wiki, title, id: '' })) ?? { statements: [], empty: true };
  }
  const tips = (v) =>
    (item?.statements ?? []).filter((u) => v.wikidata.includes(u.p) || u.name.toLowerCase() === v.name.toLowerCase());
  /** One proposal with what is current, or each separately if the app cannot choose. */
  const groups = (u) => (u.choice.length ? [u.choice.map((k) => u.values[k])] : u.values.map((w) => [w]));
  const value = (v, u, p) =>
    ['wiki-page-name', 'wiki-file-name', 'url', 'date', 'number'].includes(v.kind) ||
    ['P18', 'P154', 'P41', 'P94', 'P856'].includes(p)
      ? u[0].text
      : u.map((w) => w.wiki).join(', ');
  let map = $state(false);
  // {{coord}} itself: its parameters have no names, so its text changes as a whole.
  const coord = $derived(placeIn(old));
  const isCoord = $derived(/^\s*coord\s*$/i.test(spot.name) && !!coord);
  const place = $derived(
    info && !isCoord
      ? fields(
          [...new Set([...info.fields.filter((v) => !v.outdated || values[key(v)]).map(key), ...Object.keys(values)])],
          values,
          wiki,
        )
      : null,
  );
  const begin = $derived(
    isCoord
      ? coord
      : place?.lat
        ? placeOf(`${values[place.lat]}, ${values[place.lon]}`)
        : place && placeIn(values[place.both]),
  );
  function put(x) {
    map = false;
    if (isCoord) insert(replaced(old, x));
    else if (place) Object.assign(values, Object.fromEntries(filled(place, values, x)));
  }
  async function usage() {
    const r = await call('template_build', { old, name: info.name, values: Object.entries(values), block: info.block });
    if (r !== undefined) insert(r);
  }
  function insert(r) {
    const at = placeNow(base, text, spot.begin, spot.end);
    if (at) ready(...at, r);
    else say('Your text changed in the meantime, so this proposal was not applied. Try again.', true);
  }
</script>

<section aria-label="Template help">
  <form
    onsubmit={(e) => {
      e.preventDefault();
      fetch();
    }}
  >
    <label>
      Template<input
        bind:this={first}
        bind:value={name}
        oninput={find}
        disabled={!!spot.name}
        placeholder="For example Infobox"
      />
    </label>
    {#if !spot.name}<button disabled={!name.trim() || loading}>Show parameters</button>{/if}
    <button type="button" disabled={!info || !!item} onclick={fromWikidata}>Suggestions from Wikidata</button>
    <span class="space"></span><button type="button" onclick={close}>Close</button>
  </form>
  {#if found.length}<p class="choices">
      {#each found as g}<button onclick={() => fetch(g)}>{g}</button>{/each}
    </p>{/if}
  {#if loading}<p class="muted">Loading template</p>{/if}
  {#if info}
    {#if info.explanation}<p>{info.explanation}</p>{/if}
    {#if !info.documented}<p class="muted">
        This template has no documentation for parameters. The names come from the code.
      </p>{/if}
    {#if isCoord || place}{#if map}<MapPicker {begin} {wiki} choose={put} close={() => (map = false)} />{:else}<p>
          <button onclick={() => (map = true)}>Choose on a map</button>
        </p>{/if}{/if}
    {#if item?.empty}<p class="muted">This article is not linked to Wikidata yet.</p>{/if}
    <div class="fields">
      {#each visible as v (v.name)}
        <div>
          <label>
            {v.label || v.name}{#if v.required}<span class="marker"> required</span>{:else if v.suggested}<span
                class="muted"
              >
                recommended
              </span>{/if}
            {#if v.kind === 'content' || v.kind === 'unbalanced-wikitext'}<textarea rows="2" bind:value={values[key(v)]}
              ></textarea>
            {:else}<input
                bind:value={values[key(v)]}
                list={v.options.length ? `o-${v.name}` : undefined}
                placeholder={v.example || v.fallback}
                aria-label={v.name}
              />{/if}
          </label>
          {#if v.options.length}<datalist id="o-{v.name}">
              {#each v.options as o}<option value={o}></option>{/each}
            </datalist>{/if}
          {#if v.explanation || v.label}<p class="muted">
              {v.label ? v.name : ''}{v.label && v.explanation ? '. ' : ''}{v.explanation}
            </p>{/if}
          {#each tips(v) as u}{#each groups(u) as g}<p>
                <button
                  class="tip"
                  title={g[0].sources ? `Source: ${g[0].source}` : 'No source'}
                  onclick={() => (values[key(v)] = value(v, g, u.p))}
                >
                  {u.name}: {g.map((w) => (w.when ? `${w.text} (${w.when})` : w.text)).join(', ')}
                </button>
              </p>{/each}{/each}
        </div>
      {/each}
      {#each foreign as k}<div>
          <label>{k}<span class="marker"> unknown</span><input bind:value={values[k]} aria-label={k} /></label>
        </div>{/each}
    </div>
    <p class="row">
      <button class="main" onclick={usage}>{spot.name ? 'Update template' : 'Insert template'}</button>
      {#if visible.length < info.fields.filter((v) => !v.outdated).length || all}<button
          aria-pressed={all}
          onclick={() => (all = !all)}
        >
          {all ? 'Only important parameters' : `All ${info.fields.length} parameters`}
        </button>{/if}
      {#if misses.length}<span class="marker">
          Still to fill in: {misses.map((v) => v.label || v.name).join(', ')}
        </span>{/if}
    </p>
  {/if}
</section>

<style>
  section {
    flex: none;
    margin-top: 10px;
    padding: 10px 13px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
    max-height: 52vh;
    overflow-y: auto;
  }
  form,
  .row,
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  form label {
    width: 260px;
  }
  .space {
    flex: 1;
  }
  .choices button {
    padding: 2px 9px;
  }
  p {
    margin-top: 7px;
  }
  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 10px 18px;
    margin-top: 10px;
  }
  .fields p {
    margin-top: 2px;
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  label > .marker,
  label > .muted {
    margin-inline-start: 6px;
  }
  .marker {
    color: var(--error);
    font-size: 13px;
  }
  .tip {
    padding: 1px 8px;
    font-size: 13px;
    text-align: start;
    background: var(--choose);
  }
  .row {
    margin-top: 12px;
    align-items: center;
  }
</style>
