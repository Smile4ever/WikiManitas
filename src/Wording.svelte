<script>
  import { invoke } from '@tauri-apps/api/core';
  import { shared, call, say } from './shared.svelte.js';
  import { hostOf, languageOf } from './wiki.js';
  import { standardPhrase, useWording } from './phrases.js';
  /** The edit summaries that the app writes, per language, with your own words for them. */
  const wikis = $derived.by(() => {
    const all = ['', ...shared.inst.wikis.map((w) => w.host)];
    return all.filter((w, n) => all.findIndex((x) => languageOf(x) === languageOf(w)) === n);
  });
  let wiki = $state('');
  let w = $state(null);
  /** What is in the fields, by the English text. */
  let own = $state({});
  let busy = $state(false);
  let note = $state('');
  function take(r, asked) {
    if (asked !== wiki) return;
    w = r;
    own = Object.fromEntries(r.lines.map((l) => [l.english, l.own]));
    note = '';
  }
  $effect(() => {
    const asked = wiki;
    invoke('wording', { wiki: asked }).then(
      (r) => take(r, asked),
      (e) => say(e, true),
    );
  });
  const standard = (l) => l.standard || standardPhrase(w.standard, l.english);
  const changed = $derived(!!w && w.lines.some((l) => own[l.english] !== l.own));
  const name = (code) =>
    new Intl.DisplayNames([document.documentElement.lang || 'en', 'en'], { type: 'language' }).of(code);
  async function ask() {
    const asked = wiki;
    busy = true;
    const r = await call('wording_ask', { wiki: asked });
    busy = false;
    if (!r || asked !== wiki) return;
    // What you wrote yourself stays.
    for (const [english, text] of Object.entries(r.lines)) own[english] ||= text;
    note = r.missing;
  }
  async function save() {
    const asked = wiki;
    busy = true;
    const r = await call('wording_save', { wiki: asked, lines: $state.snapshot(own) });
    busy = false;
    if (!r) return;
    for (const x of wikis) if (languageOf(x) === languageOf(asked)) useWording(languageOf(x), r);
    take(r, asked);
    say('Edit summaries saved.');
  }
</script>

<label>
  Wiki<select bind:value={wiki} disabled={busy || changed}>
    {#each wikis as x (x)}<option value={x}>{hostOf(x)}</option>{/each}
  </select>
</label>
{#if w}
  <p class="muted">
    {#if w.lines.some((l) => l.own)}The app writes summaries here with your own words.{:else if w.standard === w.language}The
      app has summaries in the language of this wiki. You can improve them.{:else}The app has no summaries in the
      language of this wiki, and uses this language: {name(w.standard)}. Write them yourself, or let the AI translate
      them.{/if}
  </p>
  <details>
    <summary>Change the summaries</summary>
    <p>
      <button type="button" disabled={busy} onclick={ask}>{busy ? 'One moment…' : 'Let the AI translate them'}</button>
    </p>
    {#if note !== ''}<p role="status">
        Read the translations and correct them. Nothing counts before you save.{#if note}<br />The AI left out {note}.{/if}
      </p>{/if}
    <p class="muted">
      Keep the marks between braces: the app puts a title, a number or a name there. An empty field uses the grey text.
    </p>
    <!-- Enter would save the other settings. -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="lines"
      onkeydown={(e) => {
        if (e.key === 'Enter' && /** @type {HTMLElement} */ (e.target).tagName === 'INPUT') e.preventDefault();
      }}
    >
      {#each w.lines as l (l.english)}<label>
          <span translate="no" lang="en" dir="ltr">{l.english}</span><input
            type="text"
            translate="no"
            lang={w.language}
            dir="auto"
            maxlength="200"
            bind:value={own[l.english]}
            placeholder={standard(l)}
          />
        </label>{/each}
    </div>
    <p class="row">
      <button type="button" class="main" disabled={busy || !changed} onclick={save}>
        Save the summaries
      </button>{#if changed}<button type="button" disabled={busy} onclick={() => take(w, wiki)}>
          Undo changes
        </button>{/if}
    </p>
  </details>
{/if}

<style>
  .lines {
    max-height: 50vh;
    overflow: auto;
    display: grid;
    gap: 6px;
    padding-inline-end: 6px;
  }
  .row {
    display: flex;
    gap: 8px;
    margin-top: 8px;
  }
</style>
