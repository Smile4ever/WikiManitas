<script>
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import { aiOn, shared, saving, say, call, inField, keyName, letter, isApproveKey } from './shared.svelte.js';
  import { alreadyOpen, closetab, open, refreshed, tabs } from './tabs.svelte.js';
  import { allRight, improve, runLong, ticked } from './assess.js';
  import { languageOf } from './wiki.js';
  import { pointsIn } from './chats.svelte.js';
  import { pointKey } from './pointed.js';
  import Points from './Points.svelte';
  import PageDetail from './PageDetail.svelte';
  import TitleInput from './TitleInput.svelte';
  let { tab: given } = $props();
  // After a switch the property is the visible tab; an answer that comes late belongs to this one.
  const tab = untrack(() => given);
  let p = $state.raw(null);
  let title = $state('');
  let loading = $state(false);
  let detail = $state();
  let helpBusy = $state(false);
  const open_ = $derived(p && ['ready', 'trial'].includes(p.status));
  // Ticks the points that no longer hold for the text, and opens them again if you undo that. What you tick yourself stays.
  let current = $state.raw('');
  $effect(() => {
    const text = current,
      points = $state.snapshot(tab.s.points ?? []);
    if (!open_ || !text || points.every((x) => x.ai)) return;
    let late = false;
    const h = setTimeout(
      () =>
        invoke('points_solved', { wiki: tab.wiki, title: p.title, text, points }).then(
          (r) => {
            if (late) return;
            r.forEach((yes, i) => {
              const x = tab.s.points[i];
              if (x && !!x.solved !== yes) x.solved = x.ready = yes;
            });
          },
          () => {},
        ),
      600,
    );
    return () => {
      late = true;
      clearTimeout(h);
    };
  });
  // A sentence from Outdated sentences is done once it is gone from the text, and open again if you undo that.
  $effect(() => {
    const text = current,
      was = p?.old;
    if (!open_ || !text || !was) return;
    untrack(() => {
      for (const x of tab.s.points ?? [])
        if (x.item) {
          const yes = was.includes(x.quote) && !text.includes(x.quote);
          if (!!x.placed !== yes) x.placed = x.ready = yes;
        }
    });
  });
  // What "Wikify" would work on is looked up for every article you open, without AI. Wikify itself only runs if you ask for it.
  let looked = 0;
  $effect(() => {
    const text = current,
      id = p?.id;
    if (!open_ || !text || looked === id || p.title.includes(':')) return;
    // Just after another page opens, this can still be the text of the one before.
    const h = setTimeout(() => {
      looked = id;
      if (tab.s.points) return;
      invoke('wikify_points', { wiki: tab.wiki, text }).then(
        (r) => {
          if (r.length && p?.id === id && !tab.s.points) tab.s.points = r;
        },
        () => {},
      );
    }, 300);
    return () => clearTimeout(h);
  });
  // On a phone the points and the text each get the whole screen, and you begin with the text.
  let roomWidth = $state(0);
  let windowHeight = $state(innerHeight);
  const phone = $derived(roomWidth > 0 && (roomWidth <= 600 || windowHeight <= 500));
  const folded = $derived(tab.s.folded ?? phone);
  async function run(point, what) {
    helpBusy = true;
    // What happens next is in the text.
    if (phone && !folded) {
      tab.s.folded = true;
      await tick();
    }
    await detail?.point(point, what);
    helpBusy = false;
  }
  /** The list in Assess articles this page came from. */
  const assessed = $derived(
    p
      ? tabs.list.find(
          (t) => t.kind === 'assessment' && t.wiki === tab.wiki && t.s.rows?.some((r) => r.title === p.title),
        )
      : undefined,
  );
  /** Where you are in that list. */
  const place = $derived.by(() => {
    const l = (assessed?.s.rows ?? []).filter((r) => !r.reason);
    return l.length > 1 ? `Article ${l.findIndex((r) => r.title === p.title) + 1} of ${l.length}` : '';
  });
  // An edit of the AI that you apply takes care of its point; undoing it opens the point again. What you tick yourself stays.
  const handled = $derived(p ? JSON.stringify(pointsIn(tab.wiki, p.title)) : '{}');
  $effect(() => {
    const done = JSON.parse(handled);
    untrack(() => {
      for (const x of tab.s.points ?? []) {
        const yes = done[pointKey(x)];
        if (yes !== undefined && !!x.applied !== yes) x.applied = x.ready = yes;
      }
    });
  });
  // What is done here is no longer a point in the list of Assess articles either.
  $effect(() => {
    const row = assessed?.s.rows.find((r) => r.title === p.title),
      here = new Map((tab.s.points ?? []).map((x) => [pointKey(x), !!x.ready]));
    if (row)
      untrack(() => {
        for (const x of row.points) {
          const yes = here.get(pointKey(x));
          if (yes !== undefined && !!x.ready !== yes) x.ready = yes;
        }
      });
  });
  /** Beside the text: also without points, so that you can still ask the AI. */
  const beside = $derived(!!(tab.s.points?.length || (tab.s.points && assessed)));
  const todo = $derived((tab.s.points ?? []).filter((x) => !x.ready).length);
  /** Nothing to change after all: on to the next article, or back to the list after the last one. What you typed stays as a draft. */
  async function fine(e) {
    // The next article comes under the same button, so a double click would skip it unseen.
    if (e.detail > 1 || loading) return;
    const { s } = assessed;
    allRight(s, p.title);
    const next = $state.snapshot(s.rows.find((r) => r.title === s.chosen));
    loading = true;
    const opened = !next.fine && (await improve(next, tab.wiki));
    // Not when you went to another tab in the meantime.
    if (!opened && tabs.active === tab.id) open('assessment', {}, undefined, tab.wiki);
    loading = false;
    closetab(tab.id);
  }
  /** The AI looks at the text as you have it now, and proposes edits for what it finds. Its earlier points make room for the new ones. */
  async function checkByAi() {
    const { title } = p,
      row = assessed?.s.rows.find((r) => r.title === title);
    const r = await runLong('assess_ai', { wiki: tab.wiki, title, text: current || null });
    if (!r) return;
    const mine = (x) => x.ai && !x.item && !['judgement', 'chat', 'proof'].includes(x.kind);
    const old = $state.snapshot(tab.s.points ?? []);
    tab.s.points = [...ticked(r.points, old), ...old.filter((x) => !mine(x))];
    if (row) row.points = [...r.points, ...row.points.filter((x) => !x.ai)];
    say(r.note);
    const found = tab.s.points.filter(
      (x) => x.ai && x.instruction && !x.ready && r.points.some((y) => y.text === x.text && y.quote === x.quote),
    );
    if (!found.length || !open_ || !detail) return;
    await run($state.snapshot(found), 'all');
    // What was left out is still good to know, unless something else happened since.
    if (!shared.text) say(r.note);
  }
  /** How many sentences have a source that the app can read, once you may ask about them. */
  let sourced = $state(0);
  $effect(() => {
    const text = current;
    if (!text || !open_ || !beside || !aiOn()) {
      sourced = 0;
      return;
    }
    let late = false;
    const h = setTimeout(async () => {
      const n = (await invoke('claims_judged').catch(() => false))
        ? await invoke('claim_count', { wiki: tab.wiki, text }).catch(() => 0)
        : 0;
      if (!late) sourced = n;
    }, 600);
    return () => {
      late = true;
      clearTimeout(h);
    };
  });
  /** The AI reads the sources behind the sentences. What they do not say becomes a point. */
  async function checkSources() {
    const r = await runLong('claim_all', { wiki: tab.wiki, title: p.title, text: current });
    if (!r) return;
    const old = $state.snapshot(tab.s.points ?? []);
    tab.s.points = [...ticked(r.points, old), ...old.filter((x) => x.kind !== 'proof')];
    say(r.note);
  }
  // Another screen can ask to open a tool right away.
  $effect(() => {
    if (detail && open_ && tab.s.help) {
      const h = tab.s.help;
      delete tab.s.help;
      if (h === 'ai' || h === 'show') run(tab.s.points[0], h);
      else detail.point({}, h);
    }
  });
  // Another screen can ask to take one edit out of the text.
  $effect(() => {
    if (detail && open_ && tab.s.undo) {
      const r = tab.s.undo;
      delete tab.s.undo;
      detail.undoEdit(r);
    }
  });
  // A script in a preview can ask for a template on top. What was already published is opened again for that.
  $effect(() => {
    const { top } = tab.s;
    if (!top || !p || p.status === 'saving' || (open_ && !detail)) return;
    delete tab.s.top;
    if (open_) untrack(() => detail.putOnTop(top));
    else
      untrack(() => begin(p.title, false, false, false)).then((ok) => {
        if (ok) tab.s.top = top;
      });
  });
  let unfinished = $state([]);
  // The pages you published last, without those that are unfinished.
  let latest = $state([]);
  const recent = $derived(
    [...new Set(latest.filter((r) => r.wiki === tab.wiki && !/^Q\d+$/.test(r.title)).map((r) => r.title))]
      .filter((t) => !unfinished.includes(t))
      .slice(0, 8),
  );
  async function load() {
    // Opened from a link: only the title is known.
    if (!tab.s.id && tab.s.title) {
      title = tab.s.title;
      delete tab.s.title;
      await begin(title, false, false, !tab.s.top);
      if (tab.s.id || !missing) return;
    }
    if (!tab.s.id) {
      unfinished = (await call('overview', { wiki: tab.wiki }))?.single ?? [];
      latest = await invoke('log', { find: '', kind: '' }).catch(() => []);
      return;
    }
    try {
      let r = await invoke('page', { id: tab.s.id });
      // After a refresh, take the newest version from the wiki. The core keeps unfinished work.
      if (refreshed(tab.id) && r.status === 'ready') {
        await invoke('single_open', { wiki: tab.wiki, title: r.title, fresh: false, create: false }).catch((e) => {
          if (!String(e).startsWith('This page does not exist: ')) say(e, true);
        });
        r = await invoke('page', { id: tab.s.id });
      }
      p = r;
      tab.name = p.title;
    } catch {
      tab.s = {};
      await load();
    }
  }
  let missing = $state('');
  /** True if the page is open. A redirect opens the page it leads to, unless `follow` is false. */
  async function begin(t, fresh = false, create = false, follow = !fresh && !create) {
    loading = true;
    missing = '';
    let id, from;
    const go = (title) => invoke('single_open', { wiki: tab.wiki, title, fresh, create });
    try {
      const r = follow ? await invoke('single_follow', { wiki: tab.wiki, title: t }).catch(() => null) : null;
      // If it leads nowhere, the redirect itself has to be repaired.
      if (r) {
        id = await go(r.to).catch(() => null);
        if (id) from = r.from;
      }
      id ??= await go(t);
      say('');
    } catch (e) {
      if (String(e).startsWith('This page does not exist: ')) {
        if (p) say(e, true);
        else {
          missing = String(e).slice(26);
          say('');
        }
      } else say(e, true);
    }
    loading = false;
    const { top } = tab.s;
    if (!id) {
      delete tab.s.top;
      return false;
    }
    if (tab.s.id !== id && alreadyOpen(id, tab.id)) {
      if (top) tabs.list.find((t) => t.id === tabs.active).s.top = top;
      return true;
    }
    tab.s = { ...(tab.s.id === id && tab.s), id, ...(from && { from }), ...(top && { top }) };
    await load();
    return true;
  }
  async function approve(p, text, summary, minor, computed) {
    await saving('page_approve', p, { text, summary, minor, computed });
    await load();
  }
  async function reverting(p) {
    const r = await call('page_revert', { id: p.id });
    if (r) say(r);
    await load();
  }
  function onkey(e) {
    if (isApproveKey(e)) detail?.onkey('g');
    else if (!inField(e) && letter(e, 'gbvdh')) detail?.onkey(keyName(e));
    else return;
    e.preventDefault();
  }
  onMount(() => {
    load();
    // Opened while it was still being saved.
    const u = listen('refreshed', () => {
      if (p?.status === 'saving') load();
    });
    return () => u.then((f) => f());
  });
</script>

<!-- The back button of a phone closes the points first. -->
<svelte:window
  bind:innerHeight={windowHeight}
  onkeydown={onkey}
  onphoneback={(e) => {
    if (phone && beside && !folded) {
      e.preventDefault();
      tab.s.folded = true;
    }
  }}
/>

{#if p}
  <div class="room" class:followed={tab.s.from} bind:clientWidth={roomWidth}>
    {#if tab.s.from}<p class="from">
        <span>Redirected from {tab.s.from}</span>
        <button class="link" disabled={loading} onclick={() => begin(tab.s.from, false, false, false)}>
          Edit the redirect
        </button>
      </p>{/if}
    <main class:along={beside} class:folded={beside && folded} class:phone>
      {#key p}<PageDetail
          bind:this={detail}
          {p}
          single
          bind:points={tab.s.points}
          differs={(x) => {
            if (!!tab.s.changed !== x) tab.s.changed = x;
          }}
          typed={(t) => (current = t)}
          {approve}
          {reverting}
          againOpen={() => begin(p.title, true, !p.old)}
        />{/key}
      {#if beside}<aside aria-label="Points to improve">
          <h2>
            <button class="fold" aria-expanded={!folded} onclick={() => (tab.s.folded = !folded)}>
              Points to improve{#if folded}
                <span class="muted">({todo})</span>{/if}
            </button>{#if phone && !folded}<button class="close" onclick={() => (tab.s.folded = true)}>
                Close
              </button>{/if}
          </h2>
          {#if !folded}{#if assessed}<p class="muted">
                {#if place}<span>{place}</span> ·
                {/if}<button
                  class="link"
                  onclick={() => {
                    assessed.s.step = 'improve';
                    open('assessment', {}, undefined, tab.wiki);
                  }}
                >
                  Back to the list
                </button>
              </p>{/if}
            <p class="muted">Still open: {todo}</p>
            {#if open_ && (assessed || tab.s.points.some((x) => !x.ai))}<p class="steps">
                {#if aiOn()}<button class="main" disabled={helpBusy || shared.busy} onclick={checkByAi}>
                    Have the AI check it too
                  </button>{/if}{#if sourced}<button
                    disabled={helpBusy || shared.busy}
                    title="The AI reads the sources and says which sentences they do not support. This takes a while."
                    onclick={checkSources}
                  >
                    Check the sources ({sourced})
                  </button>{/if}{#if assessed}<button disabled={helpBusy || loading} onclick={fine}>
                    All right
                  </button>{/if}
              </p>{/if}
            {#if !tab.s.points.length}<p class="block">
                No measurable points found. That does not mean the article is fine: the app does not check facts.
              </p>{/if}
            <Points
              language={languageOf(tab.wiki)}
              bind:points={tab.s.points}
              busy={helpBusy}
              run={open_ ? run : undefined}
            />{/if}
        </aside>{/if}
    </main>
  </div>
{:else if !tab.s.id}
  <section>
    <h2>Edit a single page</h2>
    <form
      onsubmit={(e) => {
        e.preventDefault();
        begin(title);
      }}
    >
      <!-- svelte-ignore a11y_autofocus -->
      <label>Title or address<TitleInput bind:value={title} wiki={tab.wiki} required autofocus /></label>
      <p><button class="main" disabled={loading || !title.trim()}>{loading ? 'Busy' : 'Open page'}</button></p>
    </form>
    {#if missing}<p class="block">
        {missing} does not exist yet. {#if missing.includes(':')}<button onclick={() => begin(missing, false, true)}>
            Create new page
          </button>{:else}<button onclick={() => open('article', { title: missing })}>Start new article</button>{/if}
      </p>{/if}
    {#if unfinished.length}
      <h3>Unfinished</h3>
      <ul>
        {#each unfinished as t}<li><button class="link" data-page={t} onclick={() => begin(t)}>{t}</button></li>{/each}
      </ul>
    {/if}
    {#if recent.length}
      <h3>Recently published</h3>
      <ul>
        {#each recent as t}<li>
            <button class="link" data-page={t} disabled={loading} onclick={() => begin(t)}>{t}</button>
          </li>{/each}
      </ul>
    {/if}
  </section>
{/if}

<style>
  /* The tabs can stand beside this screen, so its own width counts, not that of the window. */
  .room {
    flex: 1;
    min-height: 0;
    display: grid;
    container-type: inline-size;
    border-top: 1px solid var(--edge);
  }
  .followed {
    grid-template-rows: auto minmax(0, 1fr);
  }
  .from {
    margin: 0;
    padding: 6px 16px;
    font-size: 13px;
    border-bottom: 1px solid var(--edge);
  }
  main {
    min-height: 0;
    display: grid;
  }
  .along {
    grid-template-columns: minmax(0, 1fr) 330px;
  }
  aside {
    overflow-y: auto;
    padding: 14px;
    border-inline-start: 1px solid var(--edge);
  }
  aside h2 {
    font-size: 16px;
    margin: 0;
  }
  .fold {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    text-align: start;
  }
  .fold::before {
    content: '' / '';
    flex: none;
    width: 7px;
    height: 7px;
    margin-inline: 2px;
    border: solid var(--muted);
    border-width: 0 2px 2px 0;
    rotate: 45deg;
  }
  .fold .muted {
    font-weight: 400;
  }
  /* Folded away it is a strip along the edge, so that the text and the AI chat get the room. */
  .folded {
    grid-template-columns: minmax(0, 1fr) 40px;
  }
  .folded aside {
    padding: 0;
  }
  .folded h2,
  .folded .fold {
    height: 100%;
  }
  .folded .fold {
    justify-content: start;
    padding: 14px 0;
    writing-mode: vertical-rl;
  }
  .folded .fold::before {
    rotate: 135deg;
    margin: 2px 0;
  }
  aside p {
    margin: 0;
    font-size: 13px;
  }
  aside .steps {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 10px;
  }
  aside .block {
    margin-top: 12px;
  }
  @container (max-width: 860px) {
    .along {
      grid-template-columns: 1fr;
      grid-template-rows: minmax(0, 1fr) 220px;
    }
    aside {
      border-inline-start: 0;
      border-top: 1px solid var(--edge);
    }
    .folded {
      grid-template-columns: 1fr;
      grid-template-rows: minmax(0, 1fr) auto;
    }
    .folded .fold {
      padding: 9px 14px;
      writing-mode: horizontal-tb;
    }
    .folded .fold::before {
      rotate: -45deg;
      margin: 0 2px;
    }
  }
  /* A low window as well: scroll to the points, so that the text field keeps its room. */
  @media (max-height: 640px) {
    @container (max-width: 860px) {
      .along:not(.folded) {
        grid-template-rows: 88% auto;
        overflow-y: auto;
      }
      aside {
        overflow: visible;
      }
    }
  }
  /* The text stays where it was below the points. */
  .along.phone {
    position: relative;
    grid-template-rows: minmax(0, 1fr) auto;
    overflow: hidden;
  }
  .along.phone:not(.folded) aside {
    position: absolute;
    inset: 0;
    overflow-y: auto;
    border: 0;
    background: var(--bg);
  }
  .along.phone:not(.folded) aside h2 {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .along.phone:not(.folded) > :global(section) {
    visibility: hidden;
  }
  /* While you type, the keyboard takes the room of the bar. */
  @media (max-width: 600px) and (max-height: 500px), (max-height: 250px) {
    .phone.folded aside {
      display: none;
    }
  }
  .close {
    flex: none;
    font-size: 14px;
    font-weight: 400;
  }
  section {
    overflow-y: auto;
    flex: 1;
    padding: 26px;
    border-top: 1px solid var(--edge);
  }
  .block {
    max-width: 620px;
    font-size: 14px;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
  form {
    max-width: 520px;
  }
  h2 {
    font-size: 21px;
    margin-bottom: 12px;
  }
  h3 {
    font-size: 16px;
    margin-top: 24px;
  }
  p {
    margin-top: 12px;
  }
  ul {
    margin: 6px 0;
    padding-inline-start: 20px;
  }
</style>
