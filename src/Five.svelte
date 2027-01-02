<script module>
  /** The round you are in, per wiki. The texts are too large to keep with the tab, so the core keeps them for the next time the app opens. */
  const rounds = new Map();
  /** What is going on, and for which wiki: 'search' or 'ai'. You may be on another screen meanwhile. */
  const run = $state({ wiki: null, what: '' });
</script>

<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { aiOn, askLogin, call, say, shared } from './shared.svelte.js';
  import { asis, tm } from './i18n.js';
  import { runLong } from './assess.js';
  import { meaning } from './diff.js';
  import { added, EMPTY, improved, KINDS, kindsOn, rest, resumed } from './five.js';
  import { pagediff } from './pagediff.js';
  import { phrase } from './phrases.js';
  import { previewPage } from './preview.js';
  import { hostOf, languageOf } from './wiki.js';
  import { open } from './tabs.svelte.js';
  import { tagged } from './summary.js';
  import Diff from './Diff.svelte';
  import FiveAi from './FiveAi.svelte';
  import OpenUrl from './OpenUrl.svelte';
  import Preview from './Preview.svelte';
  // One small improvement at a time, for somebody who never edited before. The explanations are fixed, and nothing is published without a look.
  let { tab } = $props();
  const wiki = untrack(() => tab.wiki);
  const language = languageOf(wiki);
  const HEAD = {
    description: 'What is this about, in a few words?',
    meaning: 'Which one is meant here?',
    orphan: 'No other article leads here',
    deadlink: 'This source is gone',
    markup: 'Something is wrong in this line',
  };
  const WHY = {
    description:
      'Search results and apps show a short description under the title. This one has none yet. Write what it is, not a full sentence: "railway station in Kenya". Leave out opinions and the name itself.',
    meaning:
      'This link leads to a list of meanings, so the reader has to search again. Choose the page that fits this sentence. If you are not sure, skip it.',
    orphan:
      'Nobody finds an article that nothing links to. This sentence mentions the subject, so a link would help. Check that it really is the same person, place or thing.',
    deadlink:
      'The page behind this footnote no longer exists, so nobody can check the sentence. The Internet Archive kept a copy. Open it and see whether it is the right page.',
    markup:
      'Bold and italic text and links have signs at the start and at the end. One of them is missing here or stands there by mistake, so the reader sees stray signs. Repair the line, and change nothing else.',
  };
  const AFTER = {
    description: 'The reader sees this description in search results.',
    meaning: 'The reader goes to the right page at once.',
    orphan: 'The reader can go from this sentence to the other article.',
    deadlink: 'The footnote leads to the saved copy.',
    markup: 'The reader sees the text as it was meant.',
  };
  const KIND = {
    description: 'Description',
    meaning: 'Links to disambiguation pages',
    orphan: 'Orphaned pages',
    deadlink: 'Dead links',
    markup: 'Markup',
  };
  const MOST = 250;
  /** Whether the round of last time was looked up; before that nothing may be written over it. */
  let fetched = $state(rounds.has(wiki));
  const r = $state(rounds.get(wiki) ?? { ...EMPTY, done: [] });
  rounds.set(wiki, r);
  let subject = $state(untrack(() => tab.s.subject ?? ''));
  /** The kinds to look for; what you switched off is remembered. */
  let kinds = $state(kindsOn((localStorage.getItem('five-off') ?? '').split(',')));
  const few = untrack(() => kinds.length < KINDS.length);
  const going = $derived(run.wiki === wiki ? run.what : '');
  let choice = $state('');
  let busy = $state(false);
  let error = $state('');
  let html = $state('');
  let fate = $state.raw(null);
  let heading = $state();
  /** What still seems wrong in the line you typed. */
  let left = $state('');
  let checked = $state('');
  const x = $derived(r.list?.[r.nr]);
  const test = $derived(!!shared.inst?.testmode);
  const text = $derived(x ? improved(x, choice) : null);
  const rows = $derived(text ? pagediff(x.old, text).filter((d) => d.kind !== '=' && d.kind !== '…') : []);
  const ready = $derived(
    x?.kind === 'description'
      ? !!choice.trim() && choice.trim().length <= MOST
      : x?.kind === 'markup'
        ? !!text && checked === text && !left
        : !!text,
  );
  const published = $derived(r.done.filter((d) => d.how === 'published').length);
  const tried = $derived(r.done.filter((d) => d.how === 'tried'));

  onMount(() => {
    invoke('five_fate', { wiki }).then(
      (f) => (fate = f),
      () => {},
    );
  });
  onMount(async () => {
    if (fetched) return;
    const read = (t) => {
      try {
        return JSON.parse(t || 'null');
      } catch {
        return null; /* unreadable: start empty */
      }
    };
    try {
      const kept = await invoke('five_kept', { wiki }),
        old = resumed(read(kept.round), read(kept.found));
      if (old && !r.list) {
        Object.assign(r, old);
        subject ||= old.subject ?? '';
        if (kept.found) keep($state.snapshot(r), true);
      }
    } catch {
      /* start empty */
    }
    fetched = true;
  });
  let waiting = null;
  /** `searched`: what the last search found is in it. */
  function keep(round, searched = false) {
    clearTimeout(waiting);
    waiting = null;
    invoke('five_keep', { wiki, round: round.list?.length ? JSON.stringify(round) : '', searched }).catch(() => {});
  }
  $effect(() => {
    const now = $state.snapshot(r);
    if (!fetched) return;
    clearTimeout(waiting);
    waiting = setTimeout(() => keep(now), 300);
  });
  onDestroy(() => {
    if (waiting) keep($state.snapshot(r));
  });
  $effect(() => {
    if (x && !r.advice) untrack(begin);
  });
  function begin() {
    choice = x.kind === 'markup' ? x.line : '';
    error = html = left = checked = '';
  }
  // Whether the mistake is gone, once you stop typing.
  $effect(() => {
    const now = text;
    if (!now || x.kind !== 'markup') return;
    let late = false;
    const { title, old, remark } = x;
    const h = setTimeout(async () => {
      const [a, b] = await Promise.all(
        [old, now].map((t) => invoke('check_text', { title, text: t, old, wiki }).catch(() => null)),
      );
      if (late || !a || !b) return;
      // Repairing one mistake must not make another.
      left =
        b.errors.length < a.errors.length
          ? ''
          : (b.errors.find((e) => !a.errors.some((y) => y.text === e.text))?.text ?? remark);
      checked = now;
    }, 400);
    return () => {
      late = true;
      clearTimeout(h);
    };
  });
  async function long(what, cmd, args) {
    if (shared.busy) return;
    Object.assign(run, { wiki, what });
    try {
      return await runLong(cmd, { wiki, ...args });
    } finally {
      run.wiki = null;
    }
  }
  /** With `ai`, the AI works out all five, and you look at them together. */
  async function find(ai) {
    tab.s.subject = subject.trim();
    const about = { subject: subject.trim(), kinds: $state.snapshot(kinds) };
    const list = await long('search', 'five_find', { ...about, known: [], ai });
    if (!list) return;
    Object.assign(r, { ...EMPTY, ...about, done: [], list, ai });
    // Also if you went to another screen in the meantime, or if the app closes while the AI is busy.
    keep($state.snapshot(r), true);
    // If the AI fails, you can still do them yourself or ask it again; the reason is on the screen.
    const failed = ai && list.length && !(await work());
    if (!list.length) say('Nothing found. Try another subject.');
    else if (!failed && list.length < 5 && !shared.stopped) say(`Found: ${list.length}. A wider subject gives more.`);
    await focus();
  }
  /** The AI works out what you did not decide about yet. Only after a click. True if it did. */
  async function work() {
    const list = $state.snapshot(rest(r));
    const advice = await long('ai', 'five_ai', { things: list.map(({ old, updated, ...x }) => x) });
    if (!advice) return false;
    Object.assign(r, { list, nr: 0, advice, marks: null, interrupted: false });
    keep($state.snapshot(r));
    return true;
  }
  async function askAi() {
    await work();
    await focus();
  }
  /** Goes on with a search that was interrupted. What you have stays. */
  async function more() {
    const known = rest(r).map(({ kind, title }) => ({ kind, title }));
    const list = await long('search', 'five_find', {
      subject: r.subject ?? '',
      kinds: $state.snapshot(r.kinds ?? []),
      known,
      ai: r.ai,
    });
    if (!list) return;
    const fresh = added(r.list, list);
    Object.assign(r, { list: [...r.list, ...fresh], interrupted: false });
    keep($state.snapshot(r), true);
    say(fresh.length ? '' : 'Nothing more was found.');
    await focus();
  }
  function toggle(kind) {
    const off = KINDS.filter((k) => kinds.includes(k) === (k === kind));
    kinds = kindsOn(off);
    localStorage.setItem('five-off', KINDS.filter((k) => !kinds.includes(k)).join(','));
  }
  async function focus() {
    await tick();
    heading?.focus();
  }
  function note({ title, kind, target }, how) {
    const item = kind === 'description' ? target : '';
    r.done.push({ title, kind, how, item });
    invoke('five_done', { wiki, title, kind, item, published: how === 'published' }).catch(() => {});
  }
  /** All that the AI worked out was dealt with. */
  async function together(list) {
    for (const { x, how } of list) note(x, how);
    r.nr = r.list.length;
    // Also if you are on another screen by now.
    keep($state.snapshot(r));
    await focus();
  }
  async function next(how, message = '') {
    note(x, how);
    r.nr++;
    say(message);
    await focus();
  }
  /** The page in the editor, if it is still as it was and nobody works on it. */
  async function page(x) {
    const id = await invoke('single_open', { wiki, title: x.title, fresh: false, create: false });
    const p = await invoke('page', { id });
    return p.old === x.old && p.updated === p.old && !p.drafttext ? p : null;
  }
  /** Publishes one. `ai`: the AI chose or wrote it, and the summary says so. */
  async function send(x, choice, ai = false) {
    const how = test ? 'tried' : 'published';
    if (x.kind === 'description')
      return {
        how,
        message: await invoke('wd_set', { wiki, id: x.target, what: 'description', value: choice.trim(), was: '', ai }),
      };
    const now = improved(x, choice),
      p = await page(x);
    if (!p) return { how: 'changed', message: 'Somebody changed this page in the meantime, so this one was skipped.' };
    const own = x.kind === 'meaning' ? phrase(language, 'solved', `[[${x.target}]] → [[${choice}]]`) : x.summary,
      summary = ai ? tagged(own) : own;
    return {
      how,
      message: await invoke('page_approve', { id: p.id, text: now, summary, minor: false, computed: now }),
    };
  }
  async function publish() {
    if (busy || !ready) return;
    busy = true;
    error = '';
    try {
      const { how, message } = await send(x, choice);
      busy = false;
      await next(how, message);
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
  async function look() {
    busy = true;
    error = '';
    const now = text;
    try {
      const p = await page(x);
      const h = p && (await invoke('example', { id: p.id, text: now }));
      if (h && now === text) html = previewPage(h);
      if (!p) error = 'Somebody changed this page in the meantime. Skip this one.';
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
  function stop() {
    Object.assign(r, { ...EMPTY, done: [] });
    say('');
  }
  const article = (title) => call('open_wiki', { wiki, title, view: true });
  const wikiOf = (kind) => (kind === 'description' ? 'https://www.wikidata.org' : `https://${hostOf(wiki)}`);
  const talk = (u) => {
    const title = asis(`User talk:${u.user}`);
    open('talk', { title }, title, u.kind === 'description' ? 'www.wikidata.org' : wiki);
  };
  const change = (u) => call('open_web', { url: `${wikiOf(u.kind)}/wiki/Special:Diff/${u.rev}` });
  const again = (d) =>
    d.item ? open('item', { id: d.item }, d.title, wiki) : open('page', { title: d.title }, d.title, wiki);
</script>

<section>
  <div class="all">
    {#if !r.list?.length}
      <h2>Five small things</h2>
      <p>
        Choose a subject you like. You get five small improvements, one at a time, with an explanation. You decide, and
        you see what changes before it is published.
      </p>
      {#if fate?.total}<div class="block" role="status">
          <strong>{fate.standing} of your {fate.total} improvements are still there.</strong>
          {#if fate.undone.length}<p>
              Being undone happens to everybody. The reason often teaches you how this wiki works.
            </p>
            <ul>
              {#each fate.undone as u (`${u.kind}${u.rev}`)}<li>
                  <strong><bdi>{u.title}</bdi></strong>{#if u.user}{' '}<span class="muted">
                      Undone by {u.user}
                    </span>{/if}{#if u.comment}<q dir="auto">{u.comment}</q>{/if}
                  <span class="buttons">
                    <button class="small" onclick={() => change(u)}>View your edit</button>{#if u.user}<button
                        class="small"
                        onclick={() => talk(u)}
                      >
                        Ask on their talk page
                      </button>{/if}
                  </span>
                </li>{/each}
            </ul>{/if}
        </div>{/if}
      <form
        onsubmit={(e) => {
          e.preventDefault();
          find(false);
        }}
      >
        <!-- svelte-ignore a11y_autofocus -->
        <label>Subject<input bind:value={subject} placeholder="trains, Kenya, jazz" autofocus /></label>
        <button class="main" disabled={shared.busy}>{shared.busy ? 'Searching' : 'Find five'}</button>
        {#if aiOn()}<button type="button" disabled={shared.busy} onclick={() => find(true)}>
            Find five with AI
          </button>{/if}
      </form>
      {#if aiOn()}<p class="muted">
          With AI, you get all five worked out on one page. You look at them, and publish what is right with one click.
        </p>{/if}
      <details open={few}>
        <summary>Which kinds?</summary>
        <div role="group" aria-label="Which kinds?">
          {#each KINDS as k}<label class="checkrow">
              <input
                type="checkbox"
                checked={kinds.includes(k)}
                disabled={shared.busy || (kinds.length === 1 && kinds[0] === k)}
                onchange={() => toggle(k)}
              />
              {KIND[k]}
            </label>{/each}
        </div>
        <p class="muted">With fewer kinds, searching can take longer, and there may be fewer than five.</p>
      </details>
      <p class="muted">
        {#if !kinds.includes('deadlink')}Leave it empty for any subject. Stop earlier, and you get what was found so
          far.{:else}Leave it empty for any subject. Searching can take two minutes, because the app also visits
          websites to see whether they still exist. Stop earlier, and you get what was found so far.{/if}
      </p>
    {:else if x && going === 'ai'}
      <h2 tabindex="-1" bind:this={heading}>Five small things</h2>
      <p role="status">AI is working out the improvements</p>
    {:else if x && r.advice}
      <h2 tabindex="-1" bind:this={heading}>Five small things</h2>
      <FiveAi
        {wiki}
        {language}
        list={r.list}
        advice={r.advice}
        bind:marks={r.marks}
        heads={HEAD}
        {send}
        done={together}
        {stop}
      />
    {:else if x}
      {#if r.interrupted || (r.ai && aiOn())}<div class="block">
          {#if r.interrupted}<p>
              The search was interrupted. What was found until then is still here: {rest(r).length}.
            </p>{/if}
          {#if r.ai && aiOn()}<p>The AI has not worked these out yet.</p>{/if}
          <p class="buttons">
            {#if r.interrupted}<button disabled={busy || shared.busy} onclick={more}>
                {going ? 'Searching' : 'Search for more'}
              </button>{/if}
            {#if r.ai && aiOn()}<button disabled={busy || shared.busy} onclick={askAi}>
                Have the AI work these out
              </button>{/if}
          </p>
        </div>{/if}
      <p class="muted">{r.nr + 1} of {r.list.length}</p>
      <h2 tabindex="-1" bind:this={heading}>{HEAD[x.kind]}</h2>
      <p>
        In the article <button class="link" title="Open in my browser" onclick={() => article(x.title)}>
          <bdi>{x.title}</bdi>
        </button>
      </p>
      {#if x.context}<blockquote lang={language} dir="auto">{x.context}</blockquote>{/if}
      <p>{WHY[x.kind]}</p>
      {#if x.kind === 'description'}
        <label>Description<input lang={language} bind:value={choice} maxlength={MOST} dir="auto" /></label>
      {:else if x.kind === 'meaning'}
        <fieldset>
          <legend>Meanings of <bdi>{x.target}</bdi></legend>{#each x.choices as c (c.title)}<label class="checkrow">
              <input type="radio" name="meaning" value={c.title} bind:group={choice} />
              <span lang={language} dir="auto">{meaning(c)}</span>
            </label>{/each}
        </fieldset>
      {:else if x.kind === 'orphan'}
        <p>
          It would link to <button class="link" title="Open in my browser" onclick={() => article(x.target)}>
            <bdi>{x.target}</bdi>
          </button>
        </p>
        {#if x.about}<blockquote lang={language} dir="auto">{x.about}</blockquote>{/if}
      {:else if x.kind === 'deadlink'}
        <ul class="links">
          <li>The page that is gone <OpenUrl url={x.url} /></li>
          <li>The saved copy <OpenUrl url={x.archive} /></li>
        </ul>
      {:else}
        <p><strong>{tm(x.remark)}</strong></p>
        <label>
          The line<textarea
            class="mono"
            rows="4"
            lang={language}
            dir="auto"
            spellcheck="false"
            bind:value={choice}
            oninput={() => (html = '')}></textarea>
        </label>
        {#if text && checked === text}<p class:error={left} role="status">
            {left ? tm(left) : 'The mistake is gone.'}
          </p>{/if}
      {/if}
      {#if rows.length}<h3>What changes</h3>
        <Diff {rows} />{/if}
      {#if ready}<p class="muted">{AFTER[x.kind]}</p>{/if}
      {#if html}<div class="preview"><Preview {html} title={x.title} /></div>{/if}
      {#if error}<p class="error" role="alert">{tm(error)}</p>{/if}
      <p class="buttons steps">
        <button class="main" disabled={busy || !!going || !ready} onclick={publish}>
          {busy ? 'Busy' : test ? 'Save (test)' : 'Publish'}
        </button>
        {#if x.kind === 'markup' && ready && !html}<button disabled={busy} onclick={look}>Preview</button>{/if}
        <button disabled={busy || !!going} onclick={() => next('skipped')}>Skip</button><button
          class="link"
          disabled={busy || !!going}
          onclick={stop}
        >
          Stop
        </button>
      </p>
      {#if test}<p class="muted">Test mode is on, so nothing is published.</p>{/if}
    {:else}
      <h2 tabindex="-1" bind:this={heading}>{published ? 'Thank you' : 'That was the last one'}</h2>
      {#if published}<p>
          Improvements published: {published}. Come back in a few days to see whether they are still there.
        </p>{/if}
      {#if tried.length}
        <p>
          You tried these in test mode, so nothing was published. Do you want to? Log in, switch off test mode at the
          top, and open them one by one.
        </p>
        <ul class="links">
          {#each tried as d}<li><button class="link" onclick={() => again(d)}><bdi>{d.title}</bdi></button></li>{/each}
        </ul>
        {#if !shared.accounts.length}<p><button onclick={askLogin}>Log in</button></p>{/if}
      {/if}
      <p class="buttons steps">
        <button class="main" disabled={shared.busy} onclick={() => find(r.ai && aiOn())}>
          {shared.busy ? 'Searching' : 'Five more'}
        </button><button onclick={stop}>Done</button>
      </p>
    {/if}
  </div>
</section>

<style>
  /* Made for the width of a phone; a wide window only gives it more room. */
  section {
    flex: 1;
    overflow-y: auto;
    padding: 22px max(16px, env(safe-area-inset-left));
    border-top: 1px solid var(--edge);
  }
  .all {
    max-width: 640px;
    margin-inline: auto;
  }
  h2 {
    font-size: 22px;
    margin: 2px 0 0;
  }
  h2:focus {
    outline: none;
  }
  h3 {
    font-size: 15px;
    margin: 18px 0 0;
  }
  p,
  form,
  .block,
  fieldset,
  details {
    margin: 12px 0 0;
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: end;
  }
  form label {
    flex: 1 1 200px;
  }
  summary {
    cursor: pointer;
  }
  details > div {
    display: grid;
    gap: 7px;
    margin-top: 9px;
  }
  .all > label {
    display: block;
    margin-top: 14px;
  }
  textarea {
    width: 100%;
  }
  blockquote {
    margin: 12px 0 0;
    padding: 2px 0;
    padding-inline-start: 12px;
    border-inline-start: 3px solid var(--accent);
    overflow-wrap: anywhere;
  }
  fieldset {
    display: grid;
    gap: 9px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    padding: 8px 14px 13px;
    min-width: 0;
  }
  fieldset label {
    overflow-wrap: anywhere;
  }
  .block {
    padding: 12px 14px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    background: var(--calm);
    font-size: 14px;
  }
  .block p {
    margin-top: 6px;
  }
  ul {
    list-style: none;
    margin: 10px 0 0;
    padding: 0;
  }
  li + li {
    margin-top: 10px;
  }
  .links li {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 10px;
    align-items: center;
  }
  q {
    display: block;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
  .small {
    padding: 1px 9px;
    font-size: 13px;
  }
  .steps {
    margin-top: 18px;
  }
  .preview {
    display: grid;
    height: 360px;
    margin-top: 12px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    overflow: hidden;
  }
</style>
