<script module>
  // The open section; also set by a link that opens Settings at the right place.
  export const view = $state({ section: 'general' });
  // Changes that were not saved yet when you left this screen. In memory only, because the API key can be among them.
  let kept = null;
</script>

<script>
  import { LOCALE, LANGUAGES } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import Accounts from './Accounts.svelte';
  import AiChoice from './AiChoice.svelte';
  import { isSaveKey } from './shared.svelte.js';
  let { inst, say, stored } = $props();
  // Test mode and the accounts change at once, also outside this screen.
  const AT_ONCE = ['testmode', 'user', 'mainuser', 'accounts', 'welcomed', 'vertical_tabs'];
  const start = () => ({ i: $state.snapshot(inst), cats: inst.categories.join('\n'), words: inst.words.join('\n'), key: '' });
  // Only what you changed yourself is put back: the rest may have been changed elsewhere.
  const begin = untrack(() => { const b = start(); return kept ? { ...b, ...kept, i: { ...b.i, ...kept.i } } : b; });
  let i = $state(begin.i);
  let cats = $state(begin.cats);
  let words = $state(begin.words);
  let key = $state(begin.key);
  const changed = $derived.by(() => {
    const b = start(), out = {};
    const own = Object.fromEntries(Object.entries($state.snapshot(i)).filter(([k, v]) => !AT_ONCE.includes(k) && JSON.stringify(v) !== JSON.stringify(b.i[k])));
    if (Object.keys(own).length) out.i = own;
    if (cats !== b.cats) out.cats = cats;
    if (words !== b.words) out.words = words;
    if (key) out.key = key;
    return Object.keys(out).length ? out : null;
  });
  let round = $state(0);
  function reset() { ({ i, cats, words, key } = start()); round++; }
  onDestroy(() => (kept = changed));
  let status = $state({});
  let busy = $state(false);
  const rules = (s) => s.split('\n').map((x) => x.trim()).filter(Boolean);
  const refresh = async () => (status = await invoke('secret_status'));
  let usage = $state([]);
  let storage = $state(null);
  const fetchStorage = async () => (storage = await invoke('storage'));
  const number = (n) => Number(n).toLocaleString(LOCALE);
  onMount(() => { fetchStorage().catch((e) => say(e, true)); invoke('usage').then((r) => (usage = r)).catch((e) => say(e, true)); refresh().catch((e) => say(e, true)); });

  const SECTIONS = [['general', 'General'], ['accounts', 'Accounts'], ['publish', 'Publish'], ['sentences', 'Outdated sentences'], ['ai', 'AI'], ['storage', 'Storage'], ['advanced', 'Advanced'], ['about', 'About WikiManitas']];
  let form = $state();
  let page = $state();
  function show(section) { view.section = section; page.scrollTop = 0; }
  // Saving covers all sections. The browser cannot point at a wrong value in a hidden one, so open that section first.
  async function submit(e) {
    e.preventDefault();
    const wrong = form.querySelector(':is(input, select, textarea):invalid');
    if (wrong) { show(wrong.closest('[data-section]').dataset.section); await tick(); wrong.reportValidity(); return; }
    await call(async () => { await save(); return 'Settings saved.'; });
  }

  function saveKey(e) {
    if (!isSaveKey(e)) return;
    e.preventDefault();
    if (changed && !busy) submit(e);
  }

  async function save() {
    if (key) { await invoke('secret_set', { name: 'anthropic', value: key }); key = ''; }
    const { testmode, user, mainuser, accounts, welcomed, vertical_tabs, ...rest } = $state.snapshot(i);
    await invoke('save_settings', { updated: { ...rest, categories: rules(cats), words: rules(words) } });
    if (i.language !== inst.language) return location.reload();
    await Promise.all([refresh(), stored()]);
    // The core can have tidied up a value.
    await tick();
    reset();
  }
  async function call(f) {
    busy = true;
    try { say(await f()); } catch (e) { say(e, true); }
    busy = false;
  }
  const change = (updated) => call(async () => { await invoke('save_settings', { updated }); await stored(); return 'Settings saved.'; });
  const wipe = () => call(async () => { await invoke('secret_set', { name: 'anthropic', value: '' }); await refresh(); return 'Deleted.'; });
  let newer = $state('');
  let version = $state('');
  invoke('app_version').then((v) => (version = v));
</script>

<svelte:window onkeydown={saveKey} />

<div class="settings">
  <nav aria-label="Settings">
    {#each SECTIONS as [k, name]}<button type="button" aria-current={view.section === k ? 'page' : undefined} onclick={() => show(k)}>{name}</button>{/each}
  </nav>
  <form novalidate bind:this={form} onsubmit={submit}>
    <div class="page" bind:this={page}>
      <div data-section="general" hidden={view.section !== 'general'}>
        <fieldset>
          <legend>General</legend>
          <label>App language
            <select bind:value={i.language}><option value="">System language</option>{#each LANGUAGES as [k, n]}<option value={k} lang={k}>{n}</option>{/each}</select>
          </label>
          <label class="checkrow"><input type="checkbox" bind:checked={i.letters} /> Single letters as shortcuts (G approves, A rejects)</label>
          <label class="checkrow"><input type="checkbox" checked={inst.vertical_tabs} onchange={(e) => change({ vertical_tabs: e.currentTarget.checked })} /> Show the tabs in a column at the side</label>
        </fieldset>
      </div>
      <div data-section="accounts" hidden={view.section !== 'accounts'}>
        <fieldset>
          <legend>Accounts</legend>
          <p class="muted">By hand: fighting vandalism, single pages and messages, always without the bot flag. Bot edits: tasks on many pages and outdated sentences.</p>
          <Accounts />
        </fieldset>
      </div>
      <div data-section="publish" hidden={view.section !== 'publish'}>
        <fieldset>
          <legend>Publish</legend>
          <label class="checkrow"><input type="checkbox" checked={inst.testmode} onchange={(e) => change({ testmode: e.currentTarget.checked })} /> Test mode: do not publish approved proposals</label>
          <label class="checkrow"><input type="checkbox" bind:checked={i.botflag} /> Mark edits as bot edits</label>
          <p class="muted">Only turn this on if your bot approval also covers this kind of edit.</p>
          <label>Minimum number of seconds between two edits<input type="number" min="0" max="300" bind:value={i.pause} required /></label>
          <label class="checkrow"><input type="checkbox" bind:checked={i.stopswitch} /> Stop saving when there is a new message on my talk page</label>
        </fieldset>
        {#if i.wikis.length}
          <fieldset>
            <legend>Other wikis</legend>
            <p class="muted">Your accounts work on all Wikimedia wikis. Bot approval is per wiki: request it there first.</p>
            {#each i.wikis as w, n (w.host)}<p class="wiki"><strong>{w.host}</strong><label class="checkrow"><input type="checkbox" bind:checked={w.bot} aria-label="Bot is approved on {w.host}" /> My bot is approved here</label><button type="button" class="link" onclick={() => i.wikis.splice(n, 1)}>Remove</button></p>{/each}
          </fieldset>
        {/if}
      </div>
      <div data-section="sentences" hidden={view.section !== 'sentences'}>
        <fieldset>
          <legend>Outdated sentences</legend>
          <label>Categories, one per line<textarea rows="3" bind:value={cats}></textarea></label>
          <div class="two">
            <label>Subcategory levels<input type="number" min="0" max="5" bind:value={i.depth} required /></label>
            <label>Maximum number of articles<input type="number" min="1" max="50000" bind:value={i.max_articles} required /></label>
          </div>
          <label>Signal words, one per line<textarea rows="6" bind:value={words}></textarea></label>
          <p class="muted">The app always finds sentences such as "zal in 2009" and "anno 2010".</p>
        </fieldset>
      </div>
      <div data-section="ai" hidden={view.section !== 'ai'}>
        <fieldset>
          <legend>AI</legend>
          {#key round}<AiChoice bind:i bind:key stored={status.anthropic} {wipe} />{/key}
          <div class="two">
            <label>Sentences per round<input type="number" min="1" max="100" bind:value={i.per_round} required /></label>
            <label>Searches per sentence<input type="number" min="0" max="10" bind:value={i.searches} required /></label>
          </div>
          <label class="checkrow"><input type="checkbox" bind:checked={i.ai_learn} /> For outdated sentences, learn from what I rejected or edited</label>
        </fieldset>
        <fieldset>
          <legend>AI usage</legend>
          {#if usage.length}
            <p>This month:</p>
            <ul>{#each usage as v}<li>{v.route}: {number(v.tokens)} tokens, {number(v.find)} searches{v.cost ? `, $${v.cost.toLocaleString(LOCALE, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}` : ''}</li>{/each}</ul>
          {:else}<p class="muted">No AI usage yet this month.</p>{/if}
          <div class="two">
            <label>At most tokens per round<input type="number" min="0" step="1000" bind:value={i.max_tokens} required /></label>
            <label>At most dollars per round<input type="number" min="0" step="any" bind:value={i.max_cost} required /></label>
          </div>
          <p class="muted">Zero means no limit. The app checks after each page or sentence, so the last one may go slightly over.</p>
          <div class="two">
            <label>API price per million input tokens ($)<input type="number" min="0" step="any" bind:value={i.price_in} required /></label>
            <label>API price per million output tokens ($)<input type="number" min="0" step="any" bind:value={i.price_out} required /></label>
          </div>
          <p class="muted">Copy the price of your model from Anthropic's pricing page. Claude Code reports an amount itself; with a subscription that is a converted value, not an invoice.</p>
        </fieldset>
      </div>
      <div data-section="storage" hidden={view.section !== 'storage'}>
        <fieldset>
          <legend>Storage</legend>
          {#if storage}<p>The database is {(storage[0] / 1048576).toLocaleString(LOCALE, { maximumFractionDigits: 1 })} MB. {storage[1] ? `${number(storage[1])} finished pages older than 30 days still keep their full text.` : 'There is nothing to clean up.'}</p>{/if}
          {#if storage?.[1]}<button type="button" disabled={busy} onclick={() => call(async () => { const r = await invoke('storage_cleanup'); await fetchStorage(); return r; })}>Delete old texts</button>
            <p class="muted">The log and reverting keep working. You just no longer see the difference in the app.</p>{/if}
        </fieldset>
      </div>
      <div data-section="advanced" hidden={view.section !== 'advanced'}>
        <fieldset>
          <legend>Advanced</legend>
          <label>API address<input bind:value={i.api_url} /></label>
          <label>Address of the risk service (Lift Wing)<input bind:value={i.risk_url} required /></label>
          <label>Address of the Wikidata query service<input bind:value={i.wikidata_query} required /></label>
        </fieldset>
      </div>
      <div data-section="about" hidden={view.section !== 'about'}>
        <fieldset>
          <legend>About WikiManitas</legend>
          <p>Version {version}</p>
          <button type="button" disabled={busy} onclick={() => change({ welcomed: false })}>Show the welcome screens again</button>
          <label class="checkrow"><input type="checkbox" bind:checked={i.updates} /> Look on GitHub once a day for a newer version</label>
          <p class="muted">The app only reads the number of the newest release. You download and install it yourself.</p>
          <button type="button" disabled={busy} onclick={() => call(async () => { newer = await invoke('update_check', { now: true }); return newer ? `Version ${newer} is available.` : 'You have the newest version.'; })}>Check now</button>
          {#if newer}<p><button type="button" class="link" onclick={() => invoke('open_address', { what: 'release' })}>View it on GitHub</button></p>{/if}
        </fieldset>
      </div>
    </div>
    <footer><button class="main" disabled={busy}>Save</button>{#if changed}<span role="status">Not saved yet.</span><button type="button" class="link" disabled={busy} onclick={reset}>Discard</button>{/if}</footer>
  </form>
</div>

<style>
  .wiki { display: flex; flex-wrap: wrap; gap: 4px 18px; align-items: baseline; }
  .settings { flex: 1; min-height: 0; display: grid; grid-template-columns: 210px minmax(0, 1fr); border-top: 1px solid var(--edge); }
  nav { overflow-y: auto; padding: 10px 8px; border-inline-end: 1px solid var(--edge); background: var(--calm); }
  nav button { display: block; width: 100%; text-align: start; border-color: transparent; background: none; padding: 7px 12px; }
  nav button[aria-current] { background: var(--choose); font-weight: 600; }
  form { display: flex; flex-direction: column; min-height: 0; }
  .page { flex: 1; overflow-y: auto; padding: 4px 26px 20px; }
  .page > * { max-width: 640px; }
  footer { display: flex; gap: 14px; align-items: center; padding: 10px 26px; font-size: 14px; border-top: 1px solid var(--edge); }
  /* A narrow window: the sections in rows above the page. */
  @media (max-width: 700px) {
    .settings { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); }
    nav { display: flex; flex-wrap: wrap; gap: 2px; padding: 6px 12px; border-inline-end: 0; border-bottom: 1px solid var(--edge); }
    nav button { width: auto; padding: 4px 10px; }
    .page, footer { padding-inline: 14px; }
  }
  fieldset { border: 0; padding: 14px 0 20px; margin: 0; min-width: 0; }
  fieldset + fieldset { border-top: 1px solid var(--edge); }
  legend { font-weight: 650; font-size: 17px; padding: 0; float: left; width: 100%; margin-bottom: 4px; }
  legend + :global(*) { clear: both; }
  label { display: block; margin-top: 12px; }
  label > :is(select, input[type='number']) { display: block; max-width: 320px; }
  .checkrow { display: flex; gap: 9px; align-items: center; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  p { margin-top: 6px; font-size: 14px; }
  ul { margin: 4px 0; padding-inline-start: 20px; font-size: 14px; }
  fieldset > button { margin-top: 10px; }
</style>
