<script module>
  /** What is on the screen, per round. Publishing goes on when you look at something else, and the screen that comes back shows how far it is. */
  const live = new WeakMap();
</script>

<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { call, shared } from './shared.svelte.js';
  import { tm } from './i18n.js';
  import { meaning } from './diff.js';
  import { improved } from './five.js';
  import { pagediff } from './pagediff.js';
  import AiNote from './AiNote.svelte';
  import Diff from './Diff.svelte';
  import OpenUrl from './OpenUrl.svelte';
  // What the AI made of five small things, all on one page. You tick what is right; only that is published.
  let { wiki, language, list, advice, marks = $bindable(), heads, send, done, stop } = $props();
  const was = untrack(() => live.get(advice));
  const s = $state(
    was ?? {
      busy: false,
      rows: untrack(() =>
        list.map((x, i) => {
          const a = advice[i];
          return {
            x,
            a,
            choice: a.choice || (x.kind === 'markup' ? x.line : ''),
            on: a.verdict === 'yes',
            wrong: '',
            how: '',
            ...marks?.[i],
          };
        }),
      ),
    },
  );
  untrack(() => live.set(advice, s));
  const rows = s.rows;
  const busy = $derived(s.busy);
  // What you changed, ticked and published stays when you leave this screen or close the app.
  $effect(() => {
    marks = rows.map(({ choice, on, wrong, how }) => ({ choice, on, wrong, how }));
  });
  const test = $derived(!!shared.inst?.testmode);
  const text = (r) => improved(r.x, r.choice);
  const ready = (r) => (r.x.kind === 'description' ? !!r.choice.trim() : !!text(r));
  const changes = (r) => {
    const t = text(r);
    return t ? pagediff(r.x.old, t).filter((d) => d.kind !== '=' && d.kind !== '…') : [];
  };
  const chosen = $derived(rows.filter((r) => r.on && !r.how && ready(r)));
  /** What is still wrong in a repaired line, or empty. */
  async function mistake(r) {
    if (r.x.kind !== 'markup') return '';
    const now = text(r),
      { title, old, remark } = r.x;
    if (!now) return remark;
    const [a, b] = await Promise.all([old, now].map((t) => invoke('check_text', { title, text: t, old, wiki })));
    return b.errors.length < a.errors.length
      ? ''
      : (b.errors.find((e) => !a.errors.some((y) => y.text === e.text))?.text ?? remark);
  }
  onMount(async () => {
    if (was) return;
    for (const r of rows) {
      if (r.x.kind !== 'markup' || !r.on || r.how) continue;
      try {
        r.wrong = await mistake(r);
      } catch (e) {
        r.wrong = String(e);
      }
      if (r.wrong) r.on = false;
    }
  });
  async function publish() {
    if (s.busy) return;
    s.busy = true;
    for (const r of [...chosen]) {
      r.wrong = '';
      try {
        r.wrong = await mistake(r);
        if (r.wrong) continue;
        r.how = (await send(r.x, r.choice, true)).how;
      } catch (e) {
        r.wrong = String(e);
      }
    }
    s.busy = false;
    // What went wrong stays on the screen, so that you can look at it.
    if (!rows.some((r) => r.on && !r.how)) finish();
  }
  const finish = () => done(rows.map((r) => ({ x: r.x, how: r.how || 'skipped' })));
  const VERDICT = { unsure: 'The AI is not sure.', no: 'The AI advises against this.' };
  const HOW = {
    published: 'Published',
    tried: 'Tried in test mode',
    changed: 'Somebody changed this page in the meantime, so this one was skipped.',
  };
</script>

<p>Look at each one, and take away the tick if you do not agree. What has no tick is skipped.</p>
<AiNote />
<ul>
  {#each rows as r (`${r.x.kind}${r.x.title}`)}<li>
      <label class="checkrow">
        <input type="checkbox" bind:checked={r.on} disabled={busy || !!r.how || !ready(r)} />
        <strong>{heads[r.x.kind]}</strong>
      </label>
      <p>
        In the article <button
          class="link"
          title="Open in my browser"
          onclick={() => call('open_wiki', { wiki, title: r.x.title, view: true })}
        >
          <bdi>{r.x.title}</bdi>
        </button>
      </p>
      {#if r.x.context}<blockquote lang={language} dir="auto">{r.x.context}</blockquote>{/if}
      {#if r.x.kind === 'description'}<label>
          Description<input
            lang={language}
            bind:value={r.choice}
            maxlength="250"
            dir="auto"
            disabled={busy || !!r.how}
          />
        </label>
      {:else if r.x.kind === 'meaning'}<label>
          Meaning<select lang={language} bind:value={r.choice} disabled={busy || !!r.how}>
            <option value=""></option>{#each r.x.choices as c (c.title)}<option value={c.title}>
                {meaning(c)}
              </option>{/each}
          </select>
        </label>
      {:else if r.x.kind === 'orphan'}<p>
          It would link to <button
            class="link"
            title="Open in my browser"
            onclick={() => call('open_wiki', { wiki, title: r.x.target, view: true })}
          >
            <bdi>{r.x.target}</bdi>
          </button>
        </p>
        {#if r.x.about}<blockquote lang={language} dir="auto">{r.x.about}</blockquote>{/if}
      {:else if r.x.kind === 'deadlink'}<p class="buttons">The page that is gone <OpenUrl url={r.x.url} /></p>
        <p class="buttons">The saved copy <OpenUrl url={r.x.archive} /></p>
      {:else}<label>
          The line<textarea
            class="mono"
            rows="3"
            lang={language}
            dir="auto"
            spellcheck="false"
            bind:value={r.choice}
            oninput={() => (r.wrong = '')}
            disabled={busy || !!r.how}></textarea>
        </label>{/if}
      {#if changes(r).length}<Diff rows={changes(r)} />{/if}
      <p class="muted">
        {#if VERDICT[r.a.verdict]}<strong>{VERDICT[r.a.verdict]}</strong>{' '}{/if}<span dir="auto">{r.a.why}</span>
      </p>
      {#if r.wrong}<p class="error" role="alert">{tm(r.wrong)}</p>{/if}
      {#if r.how}<p role="status"><strong>{HOW[r.how]}</strong></p>{/if}
    </li>{/each}
</ul>
<p class="buttons steps">
  <button class="main" disabled={busy || !chosen.length} onclick={publish}>
    {busy ? 'Busy' : test ? `Save (test): ${chosen.length}` : `Publish: ${chosen.length}`}
  </button>
  <button disabled={busy} onclick={finish}>{rows.some((r) => r.how) ? 'Done' : 'Skip'}</button>
  <button class="link" disabled={busy} onclick={stop}>Stop</button>
</p>
{#if test}<p class="muted">Test mode is on, so nothing is published.</p>{/if}

<style>
  p {
    margin: 9px 0 0;
  }
  ul {
    list-style: none;
    margin: 14px 0 0;
    padding: 0;
  }
  li {
    padding: 12px 14px;
    border: 1px solid var(--edge);
    border-radius: 8px;
    background: var(--surface);
    overflow-wrap: anywhere;
  }
  li + li {
    margin-top: 10px;
  }
  li > label:not(.checkrow) {
    display: block;
    margin: 9px 0;
  }
  textarea {
    width: 100%;
  }
  blockquote {
    margin: 9px 0 0;
    padding-inline-start: 12px;
    border-inline-start: 3px solid var(--accent);
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
  .steps {
    margin-top: 18px;
  }
</style>
