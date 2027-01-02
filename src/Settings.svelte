<script module>
  import { PHONE } from './phone.js';
  export const SECTIONS = [
    ['general', 'General'],
    ['accounts', 'Accounts'],
    ['publish', 'Publish'],
    ['sentences', 'Outdated sentences'],
    ['ai', 'AI'],
    ['storage', 'Storage'],
    ...(PHONE
      ? []
      : [
          ['keys', 'Shortcuts'],
          ['extensions', 'Extensions'],
          ['catalog', 'Catalog'],
        ]),
    ['advanced', 'Advanced'],
    ['about', 'About WikiManitas'],
  ];
  // The open section; also set by a link that opens Settings at the right place.
  export const view = $state({ section: 'general' });
  // Changes that were not saved yet when you left this screen. In memory only, because keys can be among them.
  let kept = null;
</script>

<script>
  import { asis, LOCALE, LANGUAGES } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { FIRST } from './window.js';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import logo from '../brand/logo.svg';
  import Accounts from './Accounts.svelte';
  import Confirm from './Confirm.svelte';
  import { open } from './tabs.svelte.js';
  import Customs from './Customs.svelte';
  import Keys from './Keys.svelte';
  import Wording from './Wording.svelte';
  import Report from './Report.svelte';
  import ExtensionSettings from './ExtensionSettings.svelte';
  import { loadCatalog } from './extensions.svelte.js';
  import Fold from './Fold.svelte';
  import { keyOf, priced } from './models.js';
  import { ofWindow, putKept } from './carried.js';
  import UpdateNotice from './UpdateNotice.svelte';
  import AiChoice from './AiChoice.svelte';
  import Agreements from './Agreements.svelte';
  import ClaudeLimit from './ClaudeLimit.svelte';
  import { languageOf, isWikimedia } from './wiki.js';
  import { askLogin, shared, checkUpdate, isSaveKey } from './shared.svelte.js';
  let { inst, say, stored } = $props();
  // Test mode and the accounts change at once, also outside this screen.
  const AT_ONCE = [
    'testmode',
    'user',
    'mainuser',
    'accounts',
    'welcomed',
    'vertical_tabs',
    'versions_daily',
    'extensions_update',
    'toolbar',
    'toolbar_off',
    'start_parts',
    'start_off',
    'shortcuts',
  ];
  const start = () => ({
    i: $state.snapshot(inst),
    cats: inst.categories.join('\n'),
    words: inst.words.join('\n'),
    key: '',
  });
  // Only what you changed yourself is put back: the rest may have been changed elsewhere.
  const begin = untrack(() => {
    const b = start();
    return kept ? { ...b, ...kept, i: { ...b.i, ...kept.i } } : b;
  });
  let i = $state(begin.i);
  const home = $derived(URL.canParse(i.api_url) ? i.api_url : inst.api_url);
  let cats = $state(begin.cats);
  let words = $state(begin.words);
  let key = $state(begin.key);
  const changed = $derived.by(() => {
    const b = start(),
      out = {};
    const own = Object.fromEntries(
      Object.entries($state.snapshot(i)).filter(
        ([k, v]) => !AT_ONCE.includes(k) && JSON.stringify(v) !== JSON.stringify(b.i[k]),
      ),
    );
    if (Object.keys(own).length) out.i = own;
    if (cats !== b.cats) out.cats = cats;
    if (words !== b.words) out.words = words;
    if (key) out.key = key;
    return Object.keys(out).length ? out : null;
  });
  let round = $state(0);
  function reset() {
    ({ i, cats, words, key } = start());
    round++;
  }
  onDestroy(() => (kept = changed));
  let status = $state({});
  let busy = $state(false);
  const rules = (s) =>
    s
      .split('\n')
      .map((x) => x.trim())
      .filter(Boolean);
  const refresh = async () => (status = await invoke('secret_status'));
  let usage = $state([]);
  let storage = $state(null);
  const fetchStorage = async () => (storage = await invoke('storage'));
  let backups = $state([]),
    which = $state('');
  const fetchBackups = async () => {
    backups = await invoke('backups');
    which = backups[0]?.name ?? '';
  };
  /** Everything on the screen comes from the database, so the window starts again. */
  const restore = (name, file, preferences = false) =>
    call(async () => {
      sessionStorage.setItem('said', await invoke('backup_restore', { name, file, preferences }));
      if (preferences) putKept(localStorage, foreign.window);
      location.reload();
      return '';
    });
  // A backup from a file { path, preferences, window }, and whether to take its preferences too.
  let foreign = $state.raw(null),
    along = $state(true);
  const PARTS = {
    general: 'General',
    publish: 'Publish',
    sentences: 'Outdated sentences',
    agreements: 'Agreements with the AI',
    wikis: 'Other wikis',
    wording: 'Edit summaries',
    favourites: 'Favourites',
    snippets: 'Your own pieces of text',
  };
  const size = (n) => (n / 1048576).toLocaleString(LOCALE, { maximumFractionDigits: 1 });
  const number = (n) => Number(n).toLocaleString(LOCALE);
  // The catalog takes a few seconds, so it starts before you open it.
  onMount(() => {
    loadCatalog();
    fetchBackups().catch((e) => say(e, true));
    fetchStorage().catch((e) => say(e, true));
    invoke('usage')
      .then((r) => (usage = r))
      .catch((e) => say(e, true));
    refresh().catch((e) => say(e, true));
  });

  let form = $state();
  let page = $state();
  function show(section) {
    view.section = section;
    page.scrollTop = 0;
  }
  // Saving covers all sections. The browser cannot point at a wrong value in a hidden one, so open that section first.
  async function submit(e) {
    e.preventDefault();
    const wrong = form.querySelector(':is(input, select, textarea):invalid');
    if (wrong) {
      show(wrong.closest('[data-section]').dataset.section);
      await tick();
      wrong.reportValidity();
      return;
    }
    await call(async () => {
      await save();
      return 'Settings saved.';
    });
  }

  function saveKey(e) {
    if (!isSaveKey(e)) return;
    e.preventDefault();
    if (changed && !busy) submit(e);
  }

  async function save() {
    if (key) {
      await invoke('secret_set', { name: keyOf(i.ai_route), value: key });
      key = '';
    }
    const {
      testmode,
      user,
      mainuser,
      accounts,
      welcomed,
      vertical_tabs,
      versions_daily,
      extensions_update,
      toolbar,
      toolbar_off,
      start_parts,
      start_off,
      shortcuts,
      ...rest
    } = $state.snapshot(i);
    await invoke('save_settings', { updated: { ...rest, categories: rules(cats), words: rules(words) } });
    if (i.language !== inst.language) return location.reload();
    await Promise.all([refresh(), stored()]);
    // The core can have tidied up a value.
    await tick();
    reset();
  }
  async function call(f) {
    busy = true;
    try {
      say(await f());
    } catch (e) {
      say(e, true);
    }
    busy = false;
  }
  const change = (updated) =>
    call(async () => {
      await invoke('save_settings', { updated });
      await stored();
      return 'Settings saved.';
    });
  /** Publishing needs an account. */
  async function mode(box) {
    const testmode = box.checked;
    if (testmode || (await askLogin())) change({ testmode });
    else box.checked = true;
  }
  const wipe = () =>
    call(async () => {
      await invoke('secret_set', { name: keyOf(i.ai_route), value: '' });
      await refresh();
      return 'Deleted.';
    });
  let version = $state('');
  invoke('app_version').then((v) => (version = v));
  /** Whether the system opens the app; null when this copy cannot do that. */
  let atLogin = $state(null);
  const lookAtLogin = () =>
    invoke('autostart').then(
      (r) => (atLogin = r),
      () => {},
    );
  lookAtLogin();
  let crash = $state('');
  invoke('crash_last').then(
    (c) => (crash = c ?? ''),
    () => {},
  );
</script>

<svelte:window onkeydown={saveKey} />

<div class="settings">
  <nav aria-label="Settings">
    {#each SECTIONS.filter(([k]) => k !== 'sentences' || i.ai_route !== 'none') as [k, name]}<button
        type="button"
        aria-current={view.section === k ? 'page' : undefined}
        onclick={() => show(k)}
        {@attach (el) => {
          if (view.section === k) el.scrollIntoView({ block: 'nearest', inline: 'center' });
        }}
      >
        {name}
      </button>{/each}
  </nav>
  <form novalidate bind:this={form} onsubmit={submit}>
    <div class="page" bind:this={page}>
      <div data-section="general" hidden={view.section !== 'general'}>
        <fieldset>
          <legend>General</legend>
          <label>
            Default wiki<select
              value={new URL(home).hostname}
              onchange={(e) => (i.api_url = `https://${e.currentTarget.value}/w/api.php`)}
            >
              {#each [...new Set( [new URL(home).hostname, new URL(inst.api_url).hostname, ...i.wikis.map((w) => w.host)] )] as h}<option
                  value={h}
                >
                  {h}
                </option>{/each}
            </select><span class="muted">
              Every new tab starts on this wiki. Wikis that you choose on the start screen are in this list too.
            </span>
          </label>
          <label>
            App language
            <select bind:value={i.language}>
              <option value="">System language</option>{#each LANGUAGES as [k, n]}<option value={k} lang={k}>
                  {n}
                </option>{/each}
            </select>
          </label>
          <label class="checkrow"><input type="checkbox" bind:checked={i.letters} /> Single letters as shortcuts</label>
          <label class="checkrow"><input type="checkbox" bind:checked={i.colours} /> Colours in wikitext</label>
          <label class="checkrow">
            <input
              type="checkbox"
              checked={inst.vertical_tabs}
              onchange={(e) => change({ vertical_tabs: e.currentTarget.checked })}
            /> Show the tabs in a column at the side
          </label>
          {#if !PHONE}<label class="checkrow">
              <input
                type="checkbox"
                checked={!!atLogin}
                disabled={busy || atLogin === null}
                onchange={(e) => {
                  const on = e.currentTarget.checked;
                  call(async () => {
                    try {
                      await invoke('autostart_set', { on });
                    } finally {
                      atLogin = on;
                      await lookAtLogin();
                    }
                    return 'Settings saved.';
                  });
                }}
              />
              <span>
                Open WikiManitas when I log in to my computer{#if atLogin === null}{' '}<span class="muted">
                    This only works in the installed app.
                  </span>{/if}
              </span>
            </label>{/if}
          <p class="row">
            {#if FIRST}<button type="button" onclick={() => (shared.customizing = true)}>Customize toolbar</button>{/if}
            <button
              type="button"
              onclick={() => {
                open('start');
                shared.arranging = true;
              }}
            >
              Customize start screen
            </button>
          </p>
          {#if !PHONE}<label class="checkrow">
              <input
                type="checkbox"
                checked={localStorage.getItem('notify') !== '0'}
                onchange={(e) => localStorage.setItem('notify', e.currentTarget.checked ? '' : '0')}
              /> Show a notification when a task has finished
            </label>{/if}
          <label class="checkrow">
            <input
              type="checkbox"
              checked={localStorage.getItem('sound') === '1'}
              onchange={(e) => localStorage.setItem('sound', e.currentTarget.checked ? '1' : '')}
            /> Play a sound when a task has finished
          </label>
          {#if !PHONE}<label class="checkrow">
              <input type="checkbox" bind:checked={i.awake} /> Keep the computer and the screen on while a task runs
            </label>{/if}
        </fieldset>
      </div>
      <div data-section="accounts" hidden={view.section !== 'accounts'}>
        <fieldset>
          <legend>Accounts</legend>
          <Accounts />
        </fieldset>
      </div>
      <div data-section="publish" hidden={view.section !== 'publish'}>
        <fieldset>
          <legend>Publish</legend>
          <label class="checkrow">
            <input type="checkbox" checked={inst.testmode} onchange={(e) => mode(e.currentTarget)} /> Test mode: do not publish
            approved proposals
          </label>
          <label class="checkrow"><input type="checkbox" bind:checked={i.botflag} /> Mark edits as bot edits</label>
          <p class="muted">Only turn this on if your bot approval also covers this kind of edit.</p>
          <label>
            Minimum number of seconds between two edits<input
              type="number"
              min="0"
              max="300"
              bind:value={i.pause}
              required
            />
          </label>
          <label>
            Watchlist<select bind:value={i.watch}>
              <option value="preferences">As in my preferences on Wikipedia</option><option value="nochange">
                Do not add pages I edit
              </option><option value="watch">Add every page I edit</option><option value="unwatch">
                Remove the pages I edit
              </option>
            </select>
          </label>
          <label class="checkrow">
            <input type="checkbox" bind:checked={i.name_app} /> Name WikiManitas in the edit summary
          </label>
          <label class="checkrow">
            <input type="checkbox" bind:checked={i.stopswitch} /> Stop saving when there is a new message on my talk page
          </label>
        </fieldset>
        {#if i.wikis.length}
          <fieldset>
            <legend>Other wikis</legend>
            <p class="muted">
              Your accounts work on all Wikimedia wikis. Bot approval is per wiki: request it there first.
            </p>
            {#each i.wikis.filter((w) => !URL.canParse(i.api_url) || w.host !== new URL(i.api_url).hostname) as w (w.host)}<p
                class="wiki"
              >
                <strong>{w.host}</strong><label class="checkrow">
                  <input type="checkbox" bind:checked={w.bot} aria-label="Bot is approved on {w.host}" /> My bot is approved
                  here
                </label><button type="button" class="link" onclick={() => (i.wikis = i.wikis.filter((x) => x !== w))}>
                  Remove
                </button>
              </p>
              {#if view.section === 'publish' && inst.wikis.some((x) => x.host === w.host)}<p>
                  <Customs wiki={w.host} />
                </p>{/if}{/each}
          </fieldset>
        {/if}
        <fieldset>
          <legend>Edit summaries</legend>
          {#if view.section === 'publish'}<Wording />{/if}
        </fieldset>
      </div>
      <div data-section="sentences" hidden={view.section !== 'sentences'}>
        <fieldset>
          <legend>Outdated sentences</legend>
          <label>Categories, one per line<textarea rows="3" bind:value={cats}></textarea></label>
          <div class="two">
            <label>Subcategory levels<input type="number" min="0" max="5" bind:value={i.depth} required /></label>
            <label>
              Maximum number of articles<input type="number" min="1" max="50000" bind:value={i.max_articles} required />
            </label>
          </div>
          <label>Signal words, one per line<textarea rows="6" bind:value={words}></textarea></label>
          {#if languageOf('') === 'nl'}<p class="muted">
              The app always finds sentences such as "zal in 2009" and "anno 2010".
            </p>{/if}
        </fieldset>
      </div>
      <div data-section="ai" hidden={view.section !== 'ai'}>
        <fieldset>
          <legend>AI</legend>
          {#key round}<AiChoice bind:i bind:key {status} {wipe} {refresh} />{/key}
          {#if i.ai_route !== 'none'}<div class="two">
              <label>
                Sentences per round<input type="number" min="1" max="100" bind:value={i.per_round} required />
              </label>
              <label>
                Searches per sentence<input type="number" min="0" max="10" bind:value={i.searches} required />
              </label>
            </div>
            <label class="checkrow">
              <input type="checkbox" bind:checked={i.ai_learn} /> For outdated sentences, learn from what I rejected or edited
            </label>{/if}
        </fieldset>
        {#if i.ai_route !== 'none'}
          <fieldset>
            <legend>Agreements with the AI</legend>
            <Agreements bind:i home={new URL(home).hostname} />
          </fieldset>
          <fieldset>
            <legend>AI usage</legend>
            {#if view.section === 'ai'}<p><ClaudeLimit /></p>{/if}
            {#if usage.length}
              <p>This month:</p>
              <ul>
                {#each usage as v}<li>
                    {v.route}: {number(v.tokens)} tokens, {number(v.find)} searches{v.cost
                      ? `, $${v.cost.toLocaleString(LOCALE, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
                      : ''}
                  </li>{/each}
              </ul>
            {:else}<p class="muted">No AI usage yet this month.</p>{/if}
            <div class="two">
              <label>
                At most tokens per round<input type="number" min="0" step="1000" bind:value={i.max_tokens} required />
              </label>
              <label>
                At most dollars per round<input type="number" min="0" step="any" bind:value={i.max_cost} required />
              </label>
            </div>
            <p class="muted">
              Zero means no limit. The app checks after each page or sentence, so the last one may go slightly over.
            </p>
            {#if priced(i.ai_route)}<div class="two">
                <label>
                  API price per million input tokens ($)<input
                    type="number"
                    min="0"
                    step="any"
                    bind:value={i.price_in}
                    required
                  />
                </label>
                <label>
                  API price per million output tokens ($)<input
                    type="number"
                    min="0"
                    step="any"
                    bind:value={i.price_out}
                    required
                  />
                </label>
              </div>
              <p class="muted">
                Copy the price of your model from the pricing page of Anthropic or OpenAI. Claude Code reports an amount
                itself; with a subscription that is a converted value, not an invoice.
              </p>{/if}
          </fieldset>
        {/if}
      </div>
      <div data-section="storage" hidden={view.section !== 'storage'}>
        <fieldset>
          <legend>Storage</legend>
          {#if storage}<p>
              The database is {(storage[0] / 1048576).toLocaleString(LOCALE, { maximumFractionDigits: 1 })} MB. {storage[1]
                ? `${number(storage[1])} finished pages older than 30 days still keep their full text.`
                : 'There is nothing to clean up.'}
            </p>{/if}
          {#if storage?.[1]}<button
              type="button"
              disabled={busy}
              onclick={() =>
                call(async () => {
                  const r = await invoke('storage_cleanup');
                  await fetchStorage();
                  return r;
                })}
            >
              Delete old texts
            </button>
            <p class="muted">
              The log and reverting keep working. You just no longer see the difference in the app.
            </p>{/if}
        </fieldset>
        <fieldset>
          <legend>Trash</legend>
          <p class="muted">
            Tasks, drafts, translations, schedules and AI conversations that you delete stay in the trash for 30 days.
          </p>
          <p><button type="button" onclick={() => open('trash')}>Open the trash</button></p>
        </fieldset>
        <fieldset>
          <legend>Backups</legend>
          <p class="muted">
            WikiManitas makes a backup every day of your tasks, drafts, log and settings, and keeps the last seven.
            Passwords are not in it.
          </p>
          {#if backups.length}<label>
              Backup<select bind:value={which}>
                {#each backups as b}<option value={b.name}>{asis(`${b.time} (${size(b.size)} MB)`)}</option>{/each}
              </select>
            </label>
            <p class="row">
              <Confirm
                label="Put this backup back"
                yes="Yes, replace what I have now"
                note="What you have now becomes a backup too, so you can go back."
                disabled={busy || !which}
                action={() => restore(which, false)}
              />
            </p>
          {:else}<p class="muted">There is no backup yet. The first one is made shortly after the start.</p>{/if}
          {#if !PHONE}<p class="row">
              <button
                type="button"
                disabled={busy}
                onclick={() => call(async () => await invoke('backup_save', { window: ofWindow(localStorage) }))}
              >
                Save a backup elsewhere
              </button>
              <button
                type="button"
                disabled={busy}
                onclick={() =>
                  call(async () => {
                    foreign = await invoke('backup_choose');
                    along = true;
                    return '';
                  })}
              >
                Use a backup from a file
              </button>
            </p>{/if}
          {#if foreign}<p dir="auto">{foreign.path}</p>
            <p class="muted">
              Your tasks, drafts and log are replaced by those in the file. Programs and modules in tasks, extensions
              and schedules are switched off.
            </p>
            {#if foreign.preferences.length}<label class="checkrow">
                <input type="checkbox" bind:checked={along} disabled={busy} />
                <span>Take over the preferences too: {foreign.preferences.map((p) => PARTS[p]).join(', ')}</span>
              </label>
              <p class="muted">
                Only for a file of your own. Test mode, your accounts, your default wiki and the choice of AI stay as
                they are here.
              </p>
            {:else}<p class="muted">There are no preferences in this file.</p>{/if}
            <p class="row">
              <Confirm
                label="Put this backup back"
                yes="Yes, replace what I have now"
                note="What you have now becomes a backup too, so you can go back."
                disabled={busy}
                action={() => restore(foreign.path, true, along && foreign.preferences.length > 0)}
              />
            </p>{/if}
        </fieldset>
      </div>
      {#if !PHONE}<div data-section="keys" hidden={view.section !== 'keys'}>
          <fieldset>
            <legend>Shortcuts</legend>
            {#if view.section === 'keys'}<Keys
                own={inst.shortcuts}
                letters={inst.letters}
                {busy}
                change={(shortcuts) => change({ shortcuts })}
              />{/if}
          </fieldset>
        </div>{/if}
      {#if !PHONE}<div data-section="extensions" hidden={view.section !== 'extensions'}>
          <fieldset>
            <legend>Extensions</legend>
            <ExtensionSettings {call} {busy} catalog={() => show('catalog')} />
          </fieldset>
        </div>{/if}
      {#if !PHONE}<div data-section="catalog" hidden={view.section !== 'catalog'}>
          <fieldset>
            <legend>Catalog</legend>
            <ExtensionSettings part="catalog" {call} {busy} open={view.section === 'catalog'} />
          </fieldset>
        </div>{/if}
      <div data-section="advanced" hidden={view.section !== 'advanced'}>
        <fieldset>
          <legend>Advanced</legend>
          <label>API address<input bind:value={i.api_url} /></label>
          {#if i.oauth_client || (URL.canParse(i.api_url) && !isWikimedia(new URL(i.api_url).hostname))}
            <label>
              Client ID for logging in through the browser (OAuth)<input
                bind:value={i.oauth_client}
                spellcheck="false"
                autocomplete="off"
              />
            </label>
            <p class="muted">
              The wiki at this API address needs a client ID of its own for that. Ask the people who run the wiki.
              Without one, log in with a bot password.
            </p>
          {/if}
          <label>Address of the risk service (Lift Wing)<input bind:value={i.risk_url} required /></label>
          <label>Address of the Wikidata query service<input bind:value={i.wikidata_query} required /></label>
        </fieldset>
      </div>
      <div data-section="about" hidden={view.section !== 'about'}>
        <fieldset>
          <legend>About WikiManitas</legend>
          <p class="marker">
            <img src={logo} width="72" height="72" alt="" /><span>
              <strong>WikiManitas</strong><span class="muted">handy tools for Wikipedia editors</span><span>
                Version {version}
              </span>
            </span>
          </p>
          <button type="button" onclick={() => open('news')}>What is new?</button>
          <button type="button" disabled={busy} onclick={() => change({ welcomed: false })}>
            Show the welcome screens again
          </button>
          <label class="checkrow">
            <input type="checkbox" bind:checked={i.updates} /> Look on GitHub once a day for a newer version
          </label>
          {#if !PHONE}<label class="checkrow">
              <input type="checkbox" bind:checked={i.auto_update} disabled={!i.updates} /> Install a newer version by itself
              when I close the app
            </label>
            <p class="muted">
              Only a version that is signed by the makers of WikiManitas is installed. Your tasks and drafts stay.
            </p>{/if}
          <button
            type="button"
            disabled={busy}
            onclick={() =>
              call(async () => {
                await checkUpdate(true);
                return shared.update.version
                  ? `Version ${shared.update.version} is available.`
                  : 'You have the newest version.';
              })}
          >
            Check now
          </button>
          <UpdateNotice />
        </fieldset>
        <fieldset>
          <legend>Does something not work?</legend>
          <p class="muted">
            Opens a report on GitHub in your browser, with the version of the app filled in. You need an account on
            GitHub. The report is public; nothing is sent before you send it there.
          </p>
          {#if crash}
            <label>
              The last internal error of the app<textarea rows="6" spellcheck="false" bind:value={crash}></textarea>
            </label>
            <p class="muted">
              This goes along with your report. Take out what others may not read, such as text of a draft.
            </p>
          {/if}
          <p class="report">
            <Report link={false} text={crash} />
            {#if crash}<button
                type="button"
                onclick={() =>
                  call(async () => {
                    await invoke('crash_forget');
                    crash = '';
                    return '';
                  })}
              >
                Delete this error
              </button>{/if}
          </p>
        </fieldset>
      </div>
    </div>
    <!-- Accounts and shortcuts change at once: there is nothing to save, unless you changed something in another section. -->
    {#if changed || !['accounts', 'keys'].includes(view.section)}<footer>
        <button class="main" disabled={busy || !changed}>Save</button>{#if changed}<span role="status">
            Not saved yet.
          </span><button type="button" class="link" disabled={busy} onclick={reset}>Discard</button>{/if}
      </footer>{/if}
  </form>
</div>

<style>
  .wiki {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
    align-items: baseline;
  }
  .settings {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 210px minmax(0, 1fr);
    border-top: 1px solid var(--edge);
  }
  nav {
    overflow-y: auto;
    padding: 10px 8px;
    border-inline-end: 1px solid var(--edge);
    background: var(--calm);
  }
  nav button {
    display: block;
    width: 100%;
    text-align: start;
    border-color: transparent;
    background: none;
    padding: 7px 12px;
  }
  nav button[aria-current] {
    background: var(--choose);
    font-weight: 600;
  }
  form {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .page {
    flex: 1;
    overflow-y: auto;
    padding: 4px 26px 20px;
  }
  .page > * {
    max-width: 640px;
  }
  .page > [data-section='catalog'] {
    max-width: none;
  }
  footer {
    display: flex;
    gap: 14px;
    align-items: center;
    padding: 10px 26px;
    font-size: 14px;
    border-top: 1px solid var(--edge);
  }
  /* A narrow window: the sections in a row above the page, that you can swipe. */
  @container screen (max-width: 700px) {
    .settings {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto minmax(0, 1fr);
    }
    nav {
      display: flex;
      overflow-x: auto;
      scrollbar-width: none;
      gap: 2px;
      padding: 6px 12px;
      border-inline-end: 0;
      border-bottom: 1px solid var(--edge);
    }
    nav button {
      flex: none;
      width: auto;
      padding: 4px 10px;
    }
    .page,
    footer {
      padding-inline: 14px;
    }
  }
  fieldset {
    border: 0;
    padding: 14px 0 20px;
    margin: 0;
    min-width: 0;
  }
  fieldset + fieldset {
    border-top: 1px solid var(--edge);
  }
  legend {
    font-weight: 650;
    font-size: 17px;
    padding: 0;
    float: left;
    width: 100%;
    margin-bottom: 4px;
  }
  legend + :global(*) {
    clear: both;
  }
  label {
    display: block;
    margin-top: 12px;
  }
  label > :is(select, input[type='number']) {
    display: block;
    max-width: 320px;
  }
  .checkrow {
    display: flex;
    gap: 9px;
    align-items: center;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }
  p {
    margin-top: 6px;
    font-size: 14px;
  }
  .marker {
    display: flex;
    gap: 16px;
    align-items: center;
    margin-block: 10px 14px;
  }
  .marker > span {
    display: grid;
  }
  .marker strong {
    font-size: 19px;
  }
  ul {
    margin: 4px 0;
    padding-inline-start: 20px;
    font-size: 14px;
  }
  fieldset > button {
    margin-top: 10px;
  }
  .report {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 10px;
  }
</style>
