<script>
  import { onMount } from 'svelte';
  import { call, shared, say } from './shared.svelte.js';
  import { language } from './i18n.js';
  import { open } from './tabs.svelte.js';
  import ClaimEditor from './ClaimEditor.svelte';
  import Confirm from './Confirm.svelte';
  // A change on Wikidata that the AI proposes: { item, action, property, value, was, rank, language, unit, qualifiers, sources }.
  // It is filled in here as if you typed it yourself, so you see the real names and can change everything first.
  let { p = $bindable(), wiki } = $props();
  let item = $state.raw(null);
  let claim = $state.raw(null);
  let edit = $state(null);
  let names = $state(null);
  let trouble = $state('');
  let busy = $state(false);
  const nameOf = async (id) =>
    ((await call('wd_find', { wiki, text: id, kind: 'item', language })) ?? []).find((x) => x.id === id)?.label ?? '';
  const EMPTY = ['somevalue', 'novalue'];
  async function snak({ property, value = '', language: tongue = '', unit = '' }) {
    const e = await call('wd_property', { wiki, p: property, language });
    if (!e) return null;
    const empty = EMPTY.includes(value),
      linked = e.datatype === 'wikibase-item';
    const input = empty || (linked && !/^Q\d+$/.test(value)) ? '' : value;
    return {
      p: property,
      name: e.name,
      datatype: e.datatype,
      kind: empty ? value : 'value',
      input,
      label: linked && input ? await nameOf(input) : '',
      language: tongue,
      unit,
      unit_name: unit ? await nameOf(unit) : '',
      julian: null,
      editable: true,
      keep: '',
      text: '',
    };
  }
  const kept = (s) => ({ ...s, keep: s.hash });
  async function load() {
    busy = true;
    trouble = '';
    try {
      await fill();
    } finally {
      busy = false;
    }
  }
  async function fill() {
    const w = await call('wd_whole', { wiki, id: p.item, language });
    if (!w) return;
    item = w;
    if (p.action === 'label' || p.action === 'description') {
      const l = p.language || w.home;
      const was = w.names.find((n) => n.language === l) ?? { language: l, label: '', description: '', aliases: [] };
      names = { was, now: { ...was, [p.action]: p.value } };
      return;
    }
    const there = w.groups.find((g) => g.p === p.property)?.claims ?? [];
    let c = null;
    if (p.action !== 'add') {
      const same = p.was ? there.filter((x) => [x.main.input, x.main.text].includes(p.was)) : there;
      if (same.length !== 1) {
        trouble = 'This value is not on Wikidata exactly once. Open the item to look.';
        return;
      }
      c = same[0];
    }
    if (p.action === 'remove') {
      claim = c;
      return;
    }
    const main = c && (!p.value || p.value === c.main.input) ? kept(c.main) : await snak(p);
    const extra = await Promise.all(p.qualifiers.map(snak));
    const d = new Date(),
      day = [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-');
    const sources = await Promise.all(
      p.sources.map((url) =>
        Promise.all([snak({ property: 'P854', value: url }), snak({ property: 'P813', value: day })]),
      ),
    );
    if (!main || [...extra, ...sources.flat()].some((x) => !x)) return;
    edit = {
      claim: c?.id ?? '',
      mark: c?.mark ?? '',
      main,
      rank: p.rank || c?.rank || 'normal',
      qualifiers: [...(c?.qualifiers ?? []).filter((q) => !extra.some((x) => x.p === q.p)).map(kept), ...extra],
      references: [...(c?.references ?? []).map((r) => r.map(kept)), ...sources],
    };
  }
  onMount(() => {
    if (p.state === 'open') load();
  });
  /** In test mode nothing changed, so you can still save it later. */
  async function save(cmd, args) {
    busy = true;
    const m = await call(cmd, { id: item.id, ai: true, ...args });
    busy = false;
    if (!m) return;
    if (!shared.inst?.testmode) p.state = 'posted';
    say(m);
  }
  const close = () => (p.state = 'refused');
</script>

<p class="line">
  <button
    type="button"
    class="link"
    dir="auto"
    onclick={() => open('item', { id: item?.id ?? p.item }, item?.label || p.item)}
  >
    {item?.label ? `${item.label} (${item.id})` : p.item}
  </button>
</p>
{#if p.state !== 'open'}<p dir="auto">{p.property ? `${p.property}: ` : ''}{p.value || p.was}</p>
{:else if edit}<ClaimEditor id={item.id} ai bind:edit saved={() => (p.state = 'posted')} {close} />
{:else if names}
  <label>
    {p.action === 'label' ? `Label (${names.now.language})` : `Description (${names.now.language})`}<input
      bind:value={names.now[p.action]}
      maxlength="250"
      lang={names.now.language}
      dir="auto"
    />
  </label>
  {#if names.was[p.action]}<p class="muted" dir="auto"><del>{names.was[p.action]}</del></p>{/if}
  <p>
    <button
      type="button"
      class="main"
      disabled={busy || !names.now[p.action].trim()}
      onclick={() => save('wd_names', names)}
    >
      {shared.inst?.testmode ? 'Save (test)' : 'Save'}
    </button>
  </p>
{:else if claim}
  <p dir="auto"><strong>{claim.main.name}:</strong> <del>{claim.main.text}</del></p>
  <Confirm
    label="Remove"
    yes="Yes, remove"
    disabled={busy}
    action={() => save('wd_claim_remove', { claim: claim.id, seen: claim.mark })}
  />
{:else if busy}<p class="muted">Loading Wikidata</p>
{:else}<p>{trouble}</p>
  <p><button type="button" onclick={load}>Try again</button></p>{/if}

<style>
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  label {
    display: block;
    font-size: 13px;
  }
</style>
