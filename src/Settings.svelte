<script>
  import { LOCALE, LANGUAGES, tm } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  let { inst, say, stored } = $props();
  let i = $state(untrack(() => $state.snapshot(inst)));
  let cats = $state(untrack(() => inst.categories.join('\n')));
  let words = $state(untrack(() => inst.words.join('\n')));
  let secret = $state({ anthropic: '', wikipedia: '', wikipedia_main: '' });
  let status = $state({});
  let busy = $state(false);
  const rules = (s) => s.split('\n').map((x) => x.trim()).filter(Boolean);
  const refresh = async () => (status = await invoke('secret_status'));
  let claude = $state({ busy: false, error: '', s: null });
  async function findClaude() {
    claude = { busy: true, error: '', s: null };
    try { claude = { busy: false, error: '', s: await invoke('claude_status', { path: i.claude_path }) }; }
    catch (e) { claude = { busy: false, error: String(e), s: null }; }
  }
  let usage = $state([]);
  let storage = $state(null);
  const fetchStorage = async () => (storage = await invoke('storage'));
  const number = (n) => Number(n).toLocaleString(LOCALE);
  onMount(() => { fetchStorage().catch((e) => say(e, true)); invoke('usage').then((r) => (usage = r)).catch((e) => say(e, true)); refresh().catch((e) => say(e, true)); findClaude(); });

  async function save() {
    for (const name of ['anthropic', 'wikipedia', 'wikipedia_main'])
      if (secret[name]) { await invoke('secret_set', { name, value: secret[name] }); secret[name] = ''; }
    await invoke('save_settings', { updated: { ...$state.snapshot(i), categories: rules(cats), words: rules(words) } });
    if (i.language !== inst.language) return location.reload();
    await Promise.all([refresh(), stored()]);
  }
  async function call(f) {
    busy = true;
    try { say(await f()); } catch (e) { say(e, true); }
    busy = false;
  }
  const wipe = (name) => call(async () => { await invoke('secret_set', { name, value: '' }); await refresh(); return 'Deleted.'; });
  let newer = $state('');
  let version = $state('');
  invoke('app_version').then((v) => (version = v));
</script>

{#snippet secretField(name, label)}
  <label>{label}
    <input type="password" autocomplete="off" bind:value={secret[name]} placeholder={status[name] ? 'Saved; fill in to replace' : 'Not filled in yet'} />
  </label>
  {#if status[name]}<p><button type="button" class="link" onclick={() => wipe(name)}>Delete saved value</button></p>{/if}
{/snippet}

<form onsubmit={(e) => { e.preventDefault(); call(async () => { await save(); return 'Settings saved.'; }); }}>
  <label>App language
    <select bind:value={i.language}><option value="">System language</option>{#each LANGUAGES as [k, n]}<option value={k} lang={k}>{n}</option>{/each}</select>
  </label>
  <fieldset>
    <legend>Publish</legend>
    <label class="checkrow"><input type="checkbox" bind:checked={i.testmode} /> Test mode: do not publish approved proposals</label>
    <label class="checkrow"><input type="checkbox" bind:checked={i.botflag} /> Mark edits as bot edits</label>
    <p class="muted">Only turn this on if your bot approval also covers this kind of edit.</p>
    <label>Minimum number of seconds between two edits<input type="number" min="0" max="300" bind:value={i.pause} required /></label>
    <label class="checkrow"><input type="checkbox" bind:checked={i.stopswitch} /> Stop saving when there is a new message on my talk page</label>
    <label class="checkrow"><input type="checkbox" bind:checked={i.letters} /> Single letters as shortcuts (G approves, A rejects)</label>
  </fieldset>
  <fieldset>
    <legend>Bot account</legend>
    <label>Bot username<input bind:value={i.user} placeholder="User@wikimanitas" autocomplete="off" /></label>
    {@render secretField('wikipedia', 'Bot password')}
    <p class="muted">Create this via Special:BotPasswords, with only the right to edit existing pages.</p>
    <button type="button" disabled={busy} onclick={() => call(async () => { await save(); return invoke('test_wiki'); })}>Save and test login</button>
    <label>API address<input bind:value={i.api_url} /></label>
  </fieldset>
  <fieldset>
    <legend>Main account</legend>
    <p class="muted">For what you do by hand: fighting vandalism and single pages. Without a main account the app uses your bot account, without the bot flag.</p>
    <label>Username of the main account<input bind:value={i.mainuser} placeholder="User@wikimanitas" autocomplete="off" /></label>
    {@render secretField('wikipedia_main', 'Bot password of the main account')}
    <p class="muted">Create this via Special:BotPasswords too, not your normal password. Grant the right to edit and create pages; the latter is needed for messages on a new talk page.</p>
    <button type="button" disabled={busy || !i.mainuser} onclick={() => call(async () => { await save(); return invoke('test_main'); })}>Save and test main account</button>
    <label>Address of the risk service (Lift Wing)<input bind:value={i.risk_url} required /></label>
    <label>Address of the Wikidata query service<input bind:value={i.wikidata_query} required /></label>
  </fieldset>
  {#if i.wikis.length}
    <fieldset>
      <legend>Other wikis</legend>
      <p class="muted">Your accounts work on all Wikimedia wikis. Bot approval is per wiki: request it there first.</p>
      {#each i.wikis as w, n (w.host)}<p class="wiki"><strong>{w.host}</strong><label class="checkrow"><input type="checkbox" bind:checked={w.bot} aria-label="Bot is approved on {w.host}" /> My bot is approved here</label><button type="button" class="link" onclick={() => i.wikis.splice(n, 1)}>Remove</button></p>{/each}
    </fieldset>
  {/if}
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
  <fieldset>
    <legend>AI</legend>
    <label class="checkrow"><input type="radio" value="claude_code" bind:group={i.ai_route} /> Claude Code on this computer, with your own login</label>
    <label class="checkrow"><input type="radio" value="api" bind:group={i.ai_route} /> Anthropic API, with your own key or API credit</label>
    {#if i.ai_route === 'claude_code'}
      <p role="status">
        {#if claude.busy}<span class="muted">Looking for Claude Code</span>
        {:else if claude.error}<span class="error">{tm(claude.error)}</span>
        {:else if claude.s?.logged_in}{claude.s.version}, logged in via {claude.s.method}.
        {:else if claude.s}<span class="error">{claude.s.version} is not logged in. Run in a terminal: claude auth login</span>{/if}
        <button type="button" class="link" onclick={findClaude}>Check again</button>
      </p>
      {#if claude.s?.key_in_environment}<p class="error">ANTHROPIC_API_KEY is set in your environment. Claude Code then uses that key instead of your subscription.</p>{/if}
      <label>Path to Claude Code<input bind:value={i.claude_path} placeholder="Leave empty to search automatically" autocomplete="off" onchange={findClaude} /></label>
      <label class="checkrow"><input type="checkbox" bind:checked={i.fallback_api} /> Continue via the API when a limit is reached (paid or from your credit)</label>
    {/if}
    {#if i.ai_route === 'api' || i.fallback_api}{@render secretField('anthropic', 'Anthropic API key')}{/if}
    <label>Model<input bind:value={i.model} required /></label>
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
  <fieldset>
    <legend>Storage</legend>
    {#if storage}<p>The database is {(storage[0] / 1048576).toLocaleString(LOCALE, { maximumFractionDigits: 1 })} MB. {storage[1] ? `${number(storage[1])} finished pages older than 30 days still keep their full text.` : 'There is nothing to clean up.'}</p>{/if}
    {#if storage?.[1]}<button type="button" disabled={busy} onclick={() => call(async () => { const r = await invoke('storage_cleanup'); await fetchStorage(); return r; })}>Delete old texts</button>
      <p class="muted">The log and reverting keep working. You just no longer see the difference in the app.</p>{/if}
  </fieldset>
  <fieldset>
    <legend>About WikiManitas</legend>
    <p>Version {version}</p>
    <label class="checkrow"><input type="checkbox" bind:checked={i.updates} /> Look on GitHub once a day for a newer version</label>
    <p class="muted">The app only reads the number of the newest release. You download and install it yourself.</p>
    <button type="button" disabled={busy} onclick={() => call(async () => { newer = await invoke('update_check', { now: true }); return newer ? `Version ${newer} is available.` : 'You have the newest version.'; })}>Check now</button>
    {#if newer}<p><button type="button" class="link" onclick={() => invoke('open_address', { what: 'release' })}>View it on GitHub</button></p>{/if}
  </fieldset>
  <p><button class="main" disabled={busy}>Save</button></p>
</form>

<style>
  .wiki { display: flex; flex-wrap: wrap; gap: 4px 18px; align-items: baseline; }
  form { overflow-y: auto; flex: 1; padding: 8px 26px 30px; border-top: 1px solid var(--edge); }
  form > * { max-width: 640px; }
  fieldset { border: 0; border-bottom: 1px solid var(--edge); padding: 14px 0 20px; margin: 0; }
  legend { font-weight: 650; font-size: 17px; padding: 0; float: left; width: 100%; margin-bottom: 4px; }
  legend + * { clear: both; }
  label { display: block; margin-top: 12px; }
  .checkrow { display: flex; gap: 9px; align-items: center; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  p { margin-top: 6px; font-size: 14px; }
  ul { margin: 4px 0; padding-inline-start: 20px; font-size: 14px; }
  form > p { margin-top: 18px; }
  fieldset > button { margin-top: 10px; }
</style>
