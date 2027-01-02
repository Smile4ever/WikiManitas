<script module>
  // What was fetched stays while the app runs, so that going to another tab and back asks nothing again.
  const kept = new Map();
</script>

<script>
  import { fromTop } from './phone.js';
  import { tick, untrack } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { LOCALE, tm } from './i18n.js';
  import { aiOn, askLogin, call, inField, keyName, letter, runCommand, say, shared } from './shared.svelte.js';
  import { open, refreshed, short } from './tabs.svelte.js';
  import { hostOf, verdictKey } from './wiki.js';
  import { pagediff } from './pagediff.js';
  import { plain } from './summary.js';
  import { previewPage } from './preview.js';
  import Diff from './Diff.svelte';
  import Preview from './Preview.svelte';
  import Confirm from './Confirm.svelte';
  import TitleInput from './TitleInput.svelte';
  import Remind from './Remind.svelte';
  import ChangeScripts from './ChangeScripts.svelte';
  import { isThanked, loadThanks } from './thanks.svelte.js';
  let { tab: given } = $props();
  // After a switch the property is the visible tab; an answer that comes late belongs to this one.
  const tab = untrack(() => given);
  untrack(() => {
    if (!tab.s.part) tab.s = { part: 'changes', days: 7, which: 'all', unseen: true, bots: false };
  });
  const LOG = { move: 'Moved', delete: 'Deleted', protect: 'Protection changed' };
  const again = untrack(() => refreshed(tab.id));
  const store = untrack(() => {
    if (again || !kept.has(tab.id)) kept.set(tab.id, {});
    return kept.get(tab.id);
  });
  // Undefined: not fetched yet.
  let rows = $state.raw(store.rows),
    notices = $state.raw(store.notices),
    pages = $state.raw(store.pages);
  // All your wikis in one list: those that could not be read.
  let missing = $state.raw(store.missing ?? []),
    reminding = $state(false);
  let missed = $state(''),
    loading = $state(false),
    busy = $state(false);
  let chosen = $state(null),
    notice = $state(null);
  let find = $state(''),
    ticked = $state([]),
    added = $state(''),
    keep = $state(''),
    onlyTicked = $state(false);
  $effect(() => {
    Object.assign(store, { rows, notices, pages, missing });
  });

  const part = $derived(tab.s.part);
  const others = $derived((shared.inst?.wikis ?? []).some((w) => w.host !== hostOf('')));
  const key = (r) => `${r.wiki} ${r.title} ${r.time}`;
  const verdict = (r) => sorted[verdictKey(tab.wiki, r)];
  // What the AI said, per revision. First what needs you, last what you can skip.
  const VERDICT = { check: 'Check first', look: 'Worth a look', routine: 'Routine' };
  const sorted = $derived(aiOn() ? (tab.s.sorted ?? {}) : {});
  const PLACE = { check: 0, look: 1, routine: 3 };
  const place = (r) => PLACE[verdict(r)?.verdict] ?? 2;
  const shown = $derived(
    (rows ?? [])
      .filter(
        (r) =>
          (!tab.s.unseen || r.since) &&
          (tab.s.bots || !r.bot) &&
          (tab.s.which === 'all' || (tab.s.which === 'articles' ? r.space === 0 : r.space % 2 === 1)),
      )
      .sort((a, b) => place(a) - place(b)),
  );
  const unsorted = $derived(shown.filter((r) => r.rev && r.since && !verdict(r)));
  const routine = $derived(shown.filter((r) => r.since && verdict(r)?.verdict === 'routine'));
  const row = $derived(shown.find((r) => key(r) === chosen));
  const note = $derived(notices?.find((n) => n.id === notice));
  const unseen = $derived((rows ?? []).filter((r) => r.since).length),
    unread = $derived((notices ?? []).filter((n) => !n.read).length);
  const found = $derived(
    (pages ?? []).filter(
      (t) => t.toLowerCase().includes(find.trim().toLowerCase()) && (!onlyTicked || ticked.includes(t)),
    ),
  );
  const MOST = 500;
  const when = (t) => {
    const d = new Date(t),
      today = d.toDateString() === new Date().toDateString();
    return d.toLocaleString(
      LOCALE,
      today
        ? { hour: '2-digit', minute: '2-digit' }
        : { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' },
    );
  };

  let turn = 0;
  async function load() {
    const mine = ++turn,
      what = part;
    loading = true;
    missed = '';
    try {
      if (what === 'changes') {
        const all = !!tab.s.all && others,
          from = new Date(Date.now() - tab.s.days * 864e5).toISOString().replace(/\.\d+/, '');
        const found = all
          ? await invoke('watch_everywhere', { from })
          : {
              rows: (await invoke('watch_changes', { wiki: tab.wiki, from })).map((x) => ({ ...x, wiki: tab.wiki })),
              missing: [],
            };
        const r = found.rows;
        // What the AI said about other wikis waits until they are in the list again.
        if (mine === turn) {
          rows = r;
          missing = found.missing;
          if (tab.s.sorted)
            tab.s.sorted = Object.fromEntries(
              Object.entries($state.snapshot(tab.s.sorted)).filter(
                ([k]) => (!all && k.includes(' ')) || r.some((x) => verdictKey(tab.wiki, x) === k),
              ),
            );
          if (!r.some((x) => key(x) === chosen)) chosen = null;
        }
      } else if (what === 'notices') {
        const r = await invoke('notices_list', { wiki: tab.wiki });
        if (mine === turn) notices = r;
      } else {
        const r = await invoke('watch_titles', { wiki: tab.wiki });
        if (mine === turn) {
          pages = r;
          ticked = [];
        }
      }
    } catch (e) {
      if (mine === turn) missed = String(e);
    }
    if (mine === turn) loading = false;
  }
  $effect(() => {
    const there = { changes: rows, notices, pages }[part];
    untrack(() => {
      missed = '';
      if (!there) load();
    });
  });
  // The first one is open right away; what you handled makes room for the next.
  $effect(() => {
    if (part === 'changes' && !row && shown.length) chosen = key(shown[0]);
  });
  $effect(() => {
    if (part === 'notices' && !note && notices?.length) notice = (notices.find((n) => !n.read) ?? notices[0]).id;
  });

  // The difference on the right, of a change or of the edit a notification is about.
  let d = $state.raw(null),
    wrong = $state('');
  const target = $derived(
    part === 'changes'
      ? row?.rev && { wiki: row.wiki, title: row.title, rev: row.rev, since: row.since }
      : part === 'notices' && note?.rev && note.title
        ? { wiki: tab.wiki, title: note.title, rev: note.rev, since: '' }
        : null,
  );
  const wanted = $derived(target ? JSON.stringify(target) : '');
  $effect(() => {
    d = null;
    wrong = '';
    if (!wanted) return;
    let old = false;
    // A moment later, so that stepping through the list doesn't ask for every page.
    const h = setTimeout(
      () =>
        invoke('watch_diff', JSON.parse(wanted)).then(
          (x) => {
            if (!old) d = x;
          },
          (e) => {
            if (!old) wrong = String(e);
          },
        ),
      200,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  // The page after the change, below the difference. Fetched once the difference is there.
  let preview = $state.raw({ html: '', error: '' });
  const pictured = $derived(d && target ? target.rev : 0);
  const wikiNow = $derived(target ? target.wiki : tab.wiki);
  $effect(() => {
    preview = { html: '', error: '' };
    const at = wikiNow;
    if (!pictured) return;
    let old = false;
    const h = setTimeout(
      () =>
        invoke('vandal_preview', { wiki: at, rev: pictured }).then(
          (x) => {
            if (!old) preview = { html: previewPage(x), error: '' };
          },
          (e) => {
            if (!old) preview = { html: '', error: String(e) };
          },
        ),
      200,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  const diff = $derived(d ? pagediff(d.old, d.updated) : []);

  const focus = () =>
    tick().then(() => {
      if (!/INPUT|TEXTAREA|SELECT/.test(document.activeElement?.tagName))
        document.querySelector('.row[aria-current=true]')?.focus();
    });
  /** Goes to the change after this one, before this one possibly leaves the list. */
  function onward(r) {
    const n = shown.findIndex((x) => key(x) === key(r)),
      v = shown[n + 1] ?? shown[n - 1];
    if (v && key(r) === chosen) chosen = key(v);
    focus();
  }
  // The list can have been fetched again in the meantime: the same change is then another object.
  const change = (r, x) => (rows = rows?.map((y) => (key(y) === key(r) && y.rev === r.rev ? { ...y, ...x } : y)));
  async function seen() {
    const r = row;
    if (!r || busy) return;
    if (!r.since) {
      onward(r);
      return;
    }
    busy = true;
    const m = await call('watch_seen', { wiki: r.wiki, title: r.title, rev: r.rev });
    busy = false;
    if (m === undefined) return;
    say(m);
    onward(r);
    if (!shared.inst?.testmode) change(r, { since: '' });
  }
  /** Has the AI look at these changes. The answers come in through App.svelte, also when this tab is not in front. */
  async function sort(rs) {
    const many = rs.length > 1;
    for (const wiki of new Set(rs.map((r) => r.wiki))) {
      const good = await runCommand('watch_sort', {
        wiki,
        rows: rs.filter((r) => r.wiki === wiki).map(({ title, rev, since }) => ({ title, rev, since })),
      });
      if (!good || shared.stopped) break;
    }
    if (many && shown.length) {
      chosen = key(shown[0]);
      focus();
    }
  }
  async function routineSeen() {
    const rs = routine;
    let n = 0;
    busy = true;
    for (const r of rs) {
      const m = await call('watch_seen', { wiki: r.wiki, title: r.title, rev: r.rev });
      if (m === undefined) break;
      if (shared.inst?.testmode) {
        say(m);
        break;
      }
      change(r, { since: '' });
      n++;
      if (n === rs.length) say(`Marked as seen: ${n}`);
    }
    busy = false;
  }
  /** Ticks what the AI thinks can go. Taking it off the watchlist stays your click. */
  async function tickAi() {
    if (shared.busy) return;
    shared.busy = true;
    shared.stopped = false;
    shared.progress = null;
    say('');
    const r = await call('watch_tick', { wiki: tab.wiki, keep, titles: $state.snapshot(found) });
    shared.busy = false;
    shared.progress = null;
    if (!r) return;
    ticked = r.titles;
    onlyTicked = r.titles.length > 0;
    say(r.text);
  }
  async function allSeen() {
    busy = true;
    for (const wiki of new Set(rows.filter((r) => r.since).map((r) => r.wiki))) {
      const m = await call('watch_seen', { wiki, title: null, rev: 0 });
      if (m === undefined) break;
      say(m);
      if (shared.inst?.testmode) break;
      rows = rows.map((r) => (r.wiki === wiki ? { ...r, since: '' } : r));
    }
    busy = false;
  }
  async function patrol() {
    const r = row;
    busy = true;
    const m = await call('patrol', { wiki: r.wiki, title: r.title, rev: r.rev, after: d.base, user: '' });
    if (!m) {
      busy = false;
      return;
    }
    say(m);
    onward(r);
    // What you checked, you have seen. If only that fails, the page stays new.
    if (!shared.inst?.testmode) {
      const known = !r.since || (await call('watch_seen', { wiki: r.wiki, title: r.title, rev: r.rev })) !== undefined;
      change(r, { unpatrolled: false, ...(known && { since: '' }) });
    }
    busy = false;
  }
  async function thank() {
    const e = d.edits[0],
      { wiki, title } = row;
    busy = true;
    const m = await call('vandal_thank', { wiki, title, rev: e.rev, user: e.user });
    busy = false;
    if (m) say(m);
    loadThanks(wiki);
  }
  // User scripts look for the buttons of the wiki. These do what the ones on this screen do.
  let scripts = $state();
  $effect(() => {
    loadThanks(wikiNow);
  });
  const thanked = $derived(!!d && isThanked(wikiNow, d.edits[0]?.rev));
  const following = $derived(shown[shown.indexOf(row) + 1]);
  const can = $derived({ patrol: !!row?.unpatrolled, next: !!following, thank: !!d?.edits.length && !thanked });
  function act(what) {
    if (busy || !can[what]) return;
    if (what === 'patrol') patrol();
    else if (what === 'thank') thank();
    else {
      chosen = key(following);
      focus();
    }
  }
  async function unwatch() {
    const r = row;
    busy = true;
    const m = await call('page_action', { wiki: r.wiki, title: r.title, action: { what: 'unwatch' } });
    busy = false;
    if (!m) return;
    say(m);
    if (shared.inst?.testmode) return;
    onward(r);
    rows = rows.filter((x) => x.title !== r.title || x.wiki !== r.wiki);
    pages = undefined;
  }
  async function read(ids) {
    busy = true;
    const r = await call('notices_read', { wiki: tab.wiki, ids });
    busy = false;
    if (r === undefined) return;
    notices = notices.map((n) => (!ids.length || ids.includes(n.id) ? { ...n, read: true } : n));
    const next = ids.length && notices.find((n) => !n.read);
    if (next) notice = next.id;
    focus();
  }
  async function add() {
    busy = true;
    const m = await call('page_action', { wiki: tab.wiki, title: added.trim(), action: { what: 'watch' } });
    busy = false;
    if (!m) return;
    say(m);
    added = '';
    load();
  }
  async function remove() {
    busy = true;
    const m = await call('watch_remove', { wiki: tab.wiki, titles: $state.snapshot(ticked) });
    busy = false;
    if (!m) return;
    say(m);
    if (!shared.inst?.testmode) {
      pages = pages.filter((t) => !ticked.includes(t));
      ticked = [];
      onlyTicked = false;
      rows = undefined;
    }
  }
  const edit = (title, s = {}, wiki = tab.wiki) => open('page', { title, ...s }, title, wiki);
  $effect(() => {
    chosen;
    part;
    reminding = false;
  });
  function onkey(e) {
    if (inField(e) || part === 'pages') return;
    const k = keyName(e);
    const step = { arrowdown: 1, arrowup: -1 }[k] ?? (letter(e, 'jk') ? (k === 'j' ? 1 : -1) : 0);
    if (step) {
      const [list, now] = part === 'changes' ? [shown.map(key), chosen] : [(notices ?? []).map((n) => n.id), notice];
      const v = list[Math.min(list.length - 1, Math.max(0, list.indexOf(now) + step))];
      if (v) {
        if (part === 'changes') chosen = v;
        else notice = v;
        focus();
      }
    } else if (letter(e, 'o')) {
      if (part === 'changes') seen();
      else if (note && !note.read && !busy) read([note.id]);
    } else if (letter(e, 'b') && (part === 'changes' ? row : note?.title))
      part === 'changes' ? edit(row.title, {}, row.wiki) : edit(note.title);
    else {
      scripts?.press(e);
      return;
    }
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="bar swipe">
  <span class="parts">
    <button aria-pressed={part === 'changes'} onclick={() => (tab.s.part = 'changes')}>
      {rows ? `Changes (${unseen})` : 'Changes'}
    </button>
    <button aria-pressed={part === 'notices'} onclick={() => (tab.s.part = 'notices')}>
      {notices ? `Notifications (${unread})` : 'Notifications'}
    </button>
    <button aria-pressed={part === 'pages'} onclick={() => (tab.s.part = 'pages')}>
      {pages ? `Followed pages (${pages.length})` : 'Followed pages'}
    </button>
  </span>
  {#if part === 'changes'}
    {#if others}<select
        aria-label="Wiki"
        value={tab.s.all ? 'all' : 'one'}
        onchange={(e) => {
          tab.s.all = e.currentTarget.value === 'all';
          load();
        }}
      >
        <option value="one">{short(hostOf(tab.wiki))}</option><option value="all">All my wikis</option>
      </select>{/if}
    <select aria-label="Period" bind:value={tab.s.days} onchange={load}>
      {#each [1, 3, 7, 14, 30] as n}<option value={n}>{n === 1 ? 'Last day' : `Last ${n} days`}</option>{/each}
    </select>
    <select aria-label="Kind of page" bind:value={tab.s.which}>
      <option value="all">All pages</option><option value="articles">Only articles</option><option value="talk">
        Only talk pages
      </option>
    </select>
    <label class="checkrow"><input type="checkbox" bind:checked={tab.s.unseen} /> Only what I have not seen</label>
    <label class="checkrow"><input type="checkbox" bind:checked={tab.s.bots} /> Also bots</label>
    {#if aiOn()}<button
        disabled={shared.busy || !unsorted.length}
        title="The AI sorts the list, with what you should check first at the top. It can be wrong."
        onclick={() => sort(unsorted)}
      >
        Let AI look at {unsorted.length}
      </button>
      {#if routine.length}<Confirm
          label={`Mark ${routine.length} routine changes as seen`}
          yes="Yes, mark as seen"
          disabled={busy || shared.busy}
          action={routineSeen}
        />{/if}{/if}
  {/if}
  <span class="space"></span>
  <button disabled={loading} onclick={load}>Refresh</button>
  {#if part === 'changes' && unseen}<Confirm
      label="Mark all as seen"
      yes={tab.s.all ? 'Yes, on all these wikis' : 'Yes, the whole watchlist'}
      disabled={busy}
      action={allSeen}
    />
  {:else if part === 'notices' && unread}<Confirm
      label="Mark all as read"
      yes="Yes, all notifications"
      disabled={busy}
      action={() => read([])}
    />{/if}
</div>

{#if part === 'changes' && missing.length}<p class="missing muted">
    {`Not in this list: ${missing.map((m) => `${short(m.wiki)} (${tm(m.why)})`).join(', ')}`}
  </p>{/if}

{#snippet difference(title)}
  {#if wrong}<p class="block caution">{tm(wrong)}</p>
  {:else if d}
    {#if d.edits.length > 1}<p>
        {d.more
          ? 'You have not seen more than 49 edits. These are the last ones:'
          : `Edits you have not seen: ${d.edits.length}`}
      </p>{/if}
    <ul class="edits">
      {#each d.edits as e}<li>
          <button class="link" onclick={() => call('open_wiki', { wiki: wikiNow, title, diff: e.rev })}>
            {when(e.time)}
          </button> <strong dir="auto">{e.user}</strong>
          <span class="muted">{e.diff > 0 ? '+' : ''}{e.diff}{plain(e.summary) ? ` · ${plain(e.summary)}` : ''}</span>
        </li>{/each}
    </ul>
    <Diff rows={diff} headings={['Before', 'After the change']} />
    <h3>Page after the change</h3>
    {#if preview.html}<Preview html={preview.html} {title} wiki={wikiNow} look="after-change" />{:else}<p class="muted">
        {preview.error ? tm(preview.error) : 'Loading preview'}
      </p>{/if}
  {:else}<p class="muted">Loading difference</p>{/if}
{/snippet}

{#if missed}<section class="alone">
    <p class="block caution">
      {tm(missed)}{#if !shared.accounts.length}
        <button
          class="link"
          onclick={async () => {
            if (await askLogin()) load();
          }}
        >
          Log in
        </button>{/if}
    </p>
  </section>
{:else if part === 'pages'}
  <section class="alone">
    <form
      onsubmit={(e) => {
        e.preventDefault();
        add();
      }}
    >
      <label>Follow a page<TitleInput bind:value={added} wiki={tab.wiki} /></label><button
        disabled={busy || !added.trim()}
      >
        Watch
      </button>
    </form>
    {#if pages}
      {#if aiOn() && pages.length}<form
          onsubmit={(e) => {
            e.preventDefault();
            tickAi();
          }}
        >
          <label>
            What do you want to keep following?<textarea
              rows="2"
              bind:value={keep}
              placeholder="For example: Belgian politics, trams and everything about coffee"></textarea>
          </label><button disabled={shared.busy || !keep.trim() || !found.length}>Have the AI tick what can go</button>
        </form>
        <p class="muted">
          The AI only sees the titles. Check what is ticked before you take it off your watchlist.
        </p>{/if}
      <div class="tools">
        <input type="search" aria-label="Filter" placeholder="Filter" bind:value={find} />
        {#if ticked.length || onlyTicked}<label class="checkrow">
            <input type="checkbox" bind:checked={onlyTicked} /> Only what is ticked
          </label>{/if}
        {#if ticked.length}<Confirm
            label={`Unwatch (${ticked.length})`}
            yes="Yes, take off my watchlist"
            disabled={busy}
            action={remove}
          />{/if}
      </div>
      <ul class="pages">
        {#each found.slice(0, MOST) as t (t)}<li>
            <input type="checkbox" value={t} aria-label={t} bind:group={ticked} />
            <button class="link" dir="auto" onclick={() => edit(t)}>{t}</button>
          </li>{:else}<li class="muted">No pages found.</li>{/each}
      </ul>
      {#if found.length > MOST}<p class="muted">Not all pages fit here. Use the filter to find the others.</p>{/if}
    {:else}<p class="muted">Loading</p>{/if}
  </section>
{:else}
  <main class="split" {@attach fromTop(part === 'changes' ? chosen : notice)}>
    <nav aria-label={part === 'changes' ? 'Changes' : 'Notifications'}>
      <ul>
        {#if part === 'changes'}
          {#each shown as r (key(r))}<li>
              <button
                class="row"
                class:new={r.since}
                aria-current={key(r) === chosen}
                onclick={() => (chosen = key(r))}
              >
                <span class="name" dir="auto">{r.title}</span><span class="muted">
                  {tab.s.all ? `${short(hostOf(r.wiki))} · ` : ''}{r.user} · {when(r.time)}
                </span>{#if verdict(r)}<span class:urgent={verdict(r).verdict === 'check'}>
                    AI: {VERDICT[verdict(r).verdict]}
                  </span>{/if}{#if r.unpatrolled}<span class="mark">Not patrolled yet</span>{/if}
              </button>
            </li>{/each}
        {:else}
          {#each notices ?? [] as n (n.id)}<li>
              <button class="row" class:new={!n.read} aria-current={n.id === notice} onclick={() => (notice = n.id)}>
                <span class="name wrap" dir="auto">{n.text}</span><span class="muted">{when(n.time)}</span>
              </button>
            </li>{/each}
        {/if}
      </ul>
    </nav>
    {#if part === 'changes' && row}
      <section aria-label={row.title}>
        <div class="content">
          <h2 dir="auto">{row.title}</h2>
          <p class="muted">
            {#if tab.s.all}{hostOf(row.wiki)}{/if}
            <button class="link" onclick={() => call('open_wiki', { wiki: row.wiki, title: row.title, view: true })}>
              Page
            </button>
            <button class="link" onclick={() => call('open_wiki', { wiki: row.wiki, title: row.title })}>
              History
            </button>
            {#if row.rev}<button
                class="link"
                onclick={() =>
                  call('open_wiki', {
                    wiki: row.wiki,
                    title: row.title,
                    diff: row.rev,
                    ...(d?.base && { old: d.base }),
                  })}
              >
                On Wikipedia
              </button>{/if}
          </p>
          {#if reminding}<Remind wiki={row.wiki} title={row.title} close={() => (reminding = false)} />{/if}
          {#if verdict(row)}<p class="block">
              <strong>{VERDICT[verdict(row).verdict]} according to the AI.</strong>
              <span dir="auto">{verdict(row).explanation}</span>
            </p>{/if}
          {#if row.rev}{@render difference(row.title)}{#if d}<ChangeScripts
                bind:this={scripts}
                wiki={row.wiki}
                title={row.title}
                rev={row.rev}
                base={d.base}
                {can}
                {act}
                {busy}
              />{/if}
          {:else}<p><strong>{LOG[row.log] ?? 'Changed in another way'}</strong> · {row.user} · {when(row.time)}</p>
            {#if plain(row.summary)}<p>{plain(row.summary)}</p>{/if}{/if}
        </div>
        <footer>
          {#if row.rev && row.unpatrolled}<button
              class="main"
              disabled={busy || !d}
              title="Everybody can see in the log that you did this. It cannot be undone."
              onclick={patrol}
            >
              Mark as patrolled
            </button>{/if}
          <button class:main={!(row.rev && row.unpatrolled)} disabled={busy} onclick={seen}>
            {row.since ? 'Seen' : 'Next'}
          </button>
          <button onclick={() => edit(row.title, {}, row.wiki)}>Edit</button>
          {#if row.rev}
            <button
              disabled={!d}
              title="Takes the last edit out of the text, for you to check and publish"
              onclick={() => edit(row.title, { undo: row.rev }, row.wiki)}
            >
              Undo it in the editor
            </button>
            {#if thanked}<button disabled title="You can thank somebody once for each edit.">
                ✓ Thanked
              </button>{:else}{#key chosen}<Confirm
                  label="Thank"
                  once="thank"
                  yes={'Yes, thank publicly'}
                  disabled={!d || busy}
                  action={thank}
                />{/key}{/if}
            {#if aiOn() && !verdict(row)}<button disabled={shared.busy || !d} onclick={() => sort([row])}>
                AI judgement
              </button>{/if}
          {/if}
          <button disabled={busy} onclick={unwatch}>Unwatch</button>
          <button aria-expanded={reminding} onclick={() => (reminding = !reminding)}>Remind me</button>
        </footer>
      </section>
    {:else if part === 'notices' && note}
      <section aria-label="Notification">
        <div class="content">
          <h2 dir="auto">{note.text}</h2>
          <p class="muted">{when(note.time)}</p>
          {#if note.body}<p dir="auto">{note.body}</p>{/if}
          {#if note.links.length}<p class="links">
              {#each note.links as l}<button onclick={() => call('open_web', { url: l.url })}>
                  <bdi>{l.label}</bdi>
                </button>{/each}
            </p>{/if}
          {#if target}{@render difference(note.title)}{/if}
        </div>
        <footer>
          {#if !note.read}<button class="main" disabled={busy} onclick={() => read([note.id])}>
              Mark as read
            </button>{/if}
          {#if note.title}<button onclick={() => edit(note.title)}>Edit</button>{/if}
        </footer>
      </section>
    {:else}
      <section class="empty">
        <h2>{loading ? 'Loading' : part === 'changes' ? 'No changes in the list' : 'No notifications'}</h2>
        {#if !loading && part === 'changes' && tab.s.unseen && rows?.length}<p>
            You have seen everything. <button class="link" onclick={() => (tab.s.unseen = false)}>
              Show all ({rows.length})
            </button>
          </p>{/if}
      </section>
    {/if}
  </main>
{/if}

<style>
  .space {
    flex: 1;
  }
  .missing {
    padding: 0 16px 9px;
    font-size: 14px;
  }
  .bar select {
    width: auto;
  }
  .parts {
    display: flex;
  }
  .parts button {
    border-radius: 0;
    margin-inline-start: -1px;
  }
  .parts button:first-child {
    border-start-start-radius: 6px;
    border-end-start-radius: 6px;
  }
  .parts button:last-child {
    border-start-end-radius: 6px;
    border-end-end-radius: 6px;
  }
  .parts [aria-pressed='true'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
    position: relative;
  }
  main {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(230px, 320px) 1fr;
    border-top: 1px solid var(--edge);
  }
  nav {
    min-height: 0;
    overflow-y: auto;
    border-inline-end: 1px solid var(--edge);
    padding: 6px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .row {
    width: 100%;
    display: block;
    text-align: start;
    border-color: transparent;
    background: none;
    padding: 6px 8px;
    font-size: 13px;
  }
  .row[aria-current='true'] {
    background: var(--choose);
    border-color: var(--accent);
  }
  .row > * {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    font-size: 14px;
  }
  .row .urgent {
    font-weight: 650;
  }
  .row .wrap {
    white-space: normal;
  }
  .new .name {
    font-weight: 650;
  }
  .row .mark {
    width: fit-content;
    padding: 0 7px;
    border-radius: 5px;
    background: var(--warning);
  }
  section {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    font-size: 14px;
  }
  .content {
    flex: 1;
    overflow-y: auto;
    padding: 14px 20px 22px;
  }
  .content p {
    margin-top: 8px;
  }
  h2 {
    font-size: 21px;
    line-height: 1.25;
  }
  h3 {
    font-size: 14px;
    margin-top: 18px;
  }
  .edits {
    margin-block: 8px 12px;
  }
  .edits li + li {
    margin-top: 3px;
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding: 10px 20px;
    border-top: 1px solid var(--edge);
  }
  .empty {
    padding: 30px 26px;
    gap: 8px;
  }
  .alone {
    flex: 1;
    overflow-y: auto;
    padding: 16px 20px 24px;
    border-top: 1px solid var(--edge);
    gap: 12px;
  }
  .alone > :global(*) {
    width: 100%;
    max-width: 760px;
    flex: none;
  }
  form,
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  form label {
    flex: 1 1 260px;
  }
  .tools input {
    flex: 0 1 300px;
  }
  .pages li {
    display: flex;
    gap: 9px;
    align-items: baseline;
    padding: 3px 0;
  }
  .pages .link {
    text-align: start;
  }
  @media (pointer: coarse) {
    .pages li {
      align-items: center;
      min-height: 44px;
    }
    .pages .link {
      flex: 1;
    }
  }
  @container screen (max-width: 900px) {
    main {
      grid-template-columns: 210px minmax(0, 1fr);
    }
  }
</style>
