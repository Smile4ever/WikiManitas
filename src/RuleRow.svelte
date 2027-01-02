<script>
  import Itself from './RuleRow.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { untrack } from 'svelte';
  import { tm } from './i18n.js';
  // One find-and-replace rule, with optional conditions and sub-rules. `compact` leaves out what only matters in a longer list of rules.
  // `failing` are its examples that do not come out right, as `rule_examples` gives them.
  let {
    r = $bindable(),
    nr,
    deep = 0,
    first,
    up,
    dropped,
    vies,
    fill = false,
    compact = false,
    failing = [],
  } = $props();
  const updated = () => ({
    find: '',
    door: '',
    regex: r.regex,
    casesensitive: true,
    on: true,
    minor: false,
    once: false,
    problem_note: '',
    asif_contains: '',
    asif_not_contains: '',
    in_template: '',
    protect: '',
    repeat: 1,
    after: false,
    sub: [],
  });
  const special = $derived(
    !!(
      r.after ||
      r.asif_contains ||
      r.asif_not_contains ||
      r.in_template ||
      r.protect ||
      r.repeat > 1 ||
      r.sub.length ||
      r.examples?.length
    ),
  );
  let open = $state(false);
  // Made from selected text, without a replacement yet. That would remove the text, so the rule only goes on once you fill it in, or tick it yourself.
  let waiting = $state(untrack(() => fill && !r.on && !r.door));
  const cursor = (el) =>
    untrack(() => {
      if (waiting) el.focus();
    });
  // A mistake in a regular expression shows while you type. Sub-rules say it themselves.
  let wrong = $state([]);
  $effect(() => {
    const rule = { ...$state.snapshot(r), sub: [] };
    if (!rule.regex || !rule.on) {
      wrong = [];
      return;
    }
    let old = false;
    const h = setTimeout(
      () =>
        invoke('rule_check', { rule }).then(
          (x) => {
            if (!old) wrong = x;
          },
          () => {},
        ),
      300,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
  const example = (stays) => {
    r.examples = [...(r.examples ?? []), { text: '', becomes: '', stays }];
    vies();
  };
  const shift = (i) => {
    const [x] = r.sub.splice(i, 1);
    r.sub.splice(i - 1, 0, x);
    vies();
  };
</script>

<div class="rule" class:inside={deep > 0}>
  <div class="main-row">
    {#if !compact}<input
        type="checkbox"
        bind:checked={r.on}
        onchange={() => (waiting = false)}
        aria-label="Rule {nr} on"
      />{/if}
    <label>Find<input class="mono" bind:value={r.find} aria-label="Find, rule {nr}" /></label>
    <label>
      Replace with<input
        class="mono"
        bind:value={r.door}
        oninput={(e) => {
          if (waiting) r.on = !!e.currentTarget.value;
        }}
        {@attach cursor}
        aria-label="Replace with, rule {nr}"
      />
    </label>
    <span class="buttons">
      <button type="button" aria-expanded={open} onclick={() => (open = !open)} aria-label="More options, rule {nr}">
        More{special ? ' (in use)' : ''}
      </button>
      <button type="button" class="up" disabled={first} onclick={up} aria-label="Move rule {nr} up">↑</button>
      <button type="button" onclick={dropped} aria-label="Remove rule {nr}">×</button>
    </span>
  </div>
  <div class="options">
    <label class="checkrow"><input type="checkbox" bind:checked={r.regex} aria-label="Regex, rule {nr}" /> Regex</label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={r.casesensitive} aria-label="Case sensitive, rule {nr}" /> Case sensitive
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={r.once} aria-label="Only the first hit, rule {nr}" /> Only the first hit
    </label>
    {#if deep === 0 && !compact}<label class="checkrow">
        <input type="checkbox" bind:checked={r.minor} aria-label="Minor rule {nr}" /> Minor
      </label>{/if}
  </div>
  {#if waiting && !r.on}<p role="status">
      This rule is still off. It goes on when you fill in the new text. To remove the text instead, tick the box in
      front of the rule.
    </p>{/if}
  {#if wrong.length}<p class="error" role="status">{wrong.map((x) => tm(x)).join(' ')}</p>{/if}
  {#if failing.length}<div class="failing" role="status">
      {#each failing as f (f.example)}{@const e = r.examples?.[f.example]}{#if e}
          <p>
            <strong class="error">
              {e.stays
                ? `Example ${f.example + 1} does not stay as it is.`
                : `Example ${f.example + 1} gives something else.`}
            </strong> <code dir="auto">{e.text}</code> → <code dir="auto">{f.got || '∅'}</code>
            {#each f.why as w}<span class="muted">{tm(w)}</span>
            {/each}{#if f.alone}<span class="muted">Another rule causes this: this one alone does it right.</span>{/if}
          </p>
        {/if}{/each}
    </div>{/if}
  {#if open}
    <div class="more">
      <label>
        Only within template (* is any)<input bind:value={r.in_template} aria-label="Only within template, rule {nr}" />
      </label>
      <label>
        Repeat at most this many times<input
          type="number"
          min="1"
          max="50"
          bind:value={r.repeat}
          aria-label="Repeat, rule {nr}"
        />
      </label>
      <label>
        Only if the text contains this<input
          class="mono"
          bind:value={r.asif_contains}
          aria-label="If contains, rule {nr}"
        />
      </label>
      <label>
        Not if the text contains this<input
          class="mono"
          bind:value={r.asif_not_contains}
          aria-label="If not contains, rule {nr}"
        />
      </label>
      <label class="wide">
        Templates, footnotes, link targets, files, quotes and URLs<select
          bind:value={r.protect}
          onchange={vies}
          aria-label="Protected text, rule {nr}"
        >
          <option value="">{deep ? 'As the rule above' : 'As for the task'}</option><option value="yes">
            Leave alone
          </option><option value="no">Change them too</option>
        </select>
      </label>
      {#if deep === 0}<label class="checkrow wide">
          <input type="checkbox" bind:checked={r.after} aria-label="After the other steps, rule {nr}" /> Only after all other
          steps of the task
        </label>
        <label class="wide">
          Description for the summary<input bind:value={r.problem_note} aria-label="Description, rule {nr}" />
        </label>{/if}
      {#if deep === 0}<div class="wide examples">
          <span class="muted">
            Examples show whether the rules still do what you want. They go through all rules of the task.
          </span>
          {#each r.examples ?? [] as e, i}<div class="example" role="group" aria-label="Example {i + 1}, rule {nr}">
              <label>
                {e.stays ? 'This text must stay as it is' : 'This text'}<textarea
                  class="mono"
                  rows="1"
                  bind:value={e.text}></textarea>
              </label>
              {#if !e.stays}<label>
                  Should become<textarea class="mono" rows="1" bind:value={e.becomes}></textarea>
                </label>{/if}
              <button
                type="button"
                onclick={() => {
                  r.examples.splice(i, 1);
                  vies();
                }}
                aria-label="Remove"
              >
                ×
              </button>
            </div>{/each}
          <span class="add">
            <button type="button" onclick={() => example(false)}>Add example</button><button
              type="button"
              onclick={() => example(true)}
            >
              Add text that must stay
            </button>
          </span>
        </div>{/if}
    </div>
    {#each r.sub as _, i}
      <Itself
        bind:r={r.sub[i]}
        nr="{nr}.{i + 1}"
        deep={deep + 1}
        first={i === 0}
        up={() => shift(i)}
        dropped={() => {
          r.sub.splice(i, 1);
          vies();
        }}
        {vies}
      />
    {/each}
    {#if deep < 4}<p>
        <button
          type="button"
          onclick={() => {
            r.sub.push(updated());
            vies();
          }}
        >
          Subrule for {nr}
        </button>
        <span class="muted">Only works on what this rule finds. Leave Replace with empty to keep that text.</span>
      </p>{/if}
  {/if}
</div>

<style>
  .rule {
    padding: 8px 0;
    border-bottom: 1px solid var(--edge);
  }
  .inside {
    margin-inline-start: 26px;
    border-bottom: 0;
  }
  .main-row {
    display: flex;
    gap: 10px;
    align-items: end;
  }
  .main-row > input {
    margin-bottom: 11px;
  }
  .main-row label {
    flex: 1;
    min-width: 0;
  }
  label {
    font-size: 14px;
  }
  .buttons {
    display: flex;
    gap: 4px;
  }
  .options {
    display: flex;
    gap: 18px;
    margin-block: 4px 0;
    margin-inline: 24px 0;
    flex-wrap: wrap;
  }
  .more {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px 14px;
    margin-block: 8px 0;
    margin-inline: 24px 0;
  }
  .wide {
    grid-column: 1 / -1;
  }
  .examples {
    display: grid;
    gap: 6px;
    font-size: 14px;
  }
  .example {
    display: flex;
    gap: 10px;
    align-items: end;
  }
  .example label {
    flex: 1;
    min-width: 0;
  }
  .example textarea {
    field-sizing: content;
  }
  .add {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .failing code {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  @container screen (max-width: 600px) {
    .main-row {
      flex-wrap: wrap;
      gap: 6px 10px;
    }
    .main-row label {
      flex: 1 0 calc(100% - 44px);
      margin-inline-start: 30px;
    }
    .main-row > input + label {
      margin-inline-start: 0;
    }
    .buttons {
      margin-inline-start: 30px;
    }
    .example {
      flex-wrap: wrap;
    }
    .example label {
      flex-basis: 100%;
    }
    .more {
      grid-template-columns: 1fr;
      margin-inline-start: 30px;
    }
    .inside {
      margin-inline-start: 12px;
    }
  }
  p {
    margin-block: 8px 0;
    margin-inline: 24px 0;
    font-size: 14px;
  }
</style>
