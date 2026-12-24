<script>
  import Itself from './RuleRow.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { tm } from './i18n.js';
  // One find-and-replace rule, with optional conditions and sub-rules.
  let { r = $bindable(), nr, deep = 0, first, up, dropped, vies } = $props();
  const updated = () => ({ find: '', door: '', regex: r.regex, casesensitive: true, on: true, minor: false, once: false, problem_note: '', asif_contains: '', asif_not_contains: '', in_template: '', repeat: 1, after: false, sub: [] });
  const special = $derived(!!(r.after || r.asif_contains || r.asif_not_contains || r.in_template || r.repeat > 1 || r.sub.length));
  let open = $state(false);
  // A mistake in a regular expression shows while you type. Sub-rules say it themselves.
  let wrong = $state([]);
  $effect(() => {
    const rule = { ...$state.snapshot(r), sub: [] };
    if (!rule.regex || !rule.on) { wrong = []; return; }
    let old = false;
    const h = setTimeout(() => invoke('rule_check', { rule }).then((x) => { if (!old) wrong = x; }, () => {}), 300);
    return () => { old = true; clearTimeout(h); };
  });
  const shift = (i) => { const [x] = r.sub.splice(i, 1); r.sub.splice(i - 1, 0, x); vies(); };
</script>

<div class="rule" class:inside={deep > 0}>
  <div class="main-row">
    <input type="checkbox" bind:checked={r.on} aria-label="Rule {nr} on" />
    <label>Find<input class="mono" bind:value={r.find} aria-label="Find, rule {nr}" /></label>
    <label>Replace with<input class="mono" bind:value={r.door} aria-label="Replace with, rule {nr}" /></label>
    <span class="buttons">
      <button type="button" aria-expanded={open} onclick={() => (open = !open)} aria-label="More options, rule {nr}">More{special ? ' (in use)' : ''}</button>
      <button type="button" class="up" disabled={first} onclick={up} aria-label="Move rule {nr} up">↑</button>
      <button type="button" onclick={dropped} aria-label="Remove rule {nr}">×</button>
    </span>
  </div>
  <div class="options">
    <label class="checkrow"><input type="checkbox" bind:checked={r.regex} aria-label="Regex, rule {nr}" /> Regex</label>
    <label class="checkrow"><input type="checkbox" bind:checked={r.casesensitive} aria-label="Case sensitive, rule {nr}" /> Case sensitive</label>
    <label class="checkrow"><input type="checkbox" bind:checked={r.once} aria-label="Only the first hit, rule {nr}" /> Only the first hit</label>
    {#if deep === 0}<label class="checkrow"><input type="checkbox" bind:checked={r.minor} aria-label="Minor rule {nr}" /> Minor</label>{/if}
  </div>
  {#if wrong.length}<p class="error" role="status">{wrong.map((x) => tm(x)).join(' ')}</p>{/if}
  {#if open}
    <div class="more">
      <label>Only within template (* is any)<input bind:value={r.in_template} aria-label="Only within template, rule {nr}" /></label>
      <label>Repeat at most this many times<input type="number" min="1" max="50" bind:value={r.repeat} aria-label="Repeat, rule {nr}" /></label>
      <label>Only if the text contains this<input class="mono" bind:value={r.asif_contains} aria-label="If contains, rule {nr}" /></label>
      <label>Not if the text contains this<input class="mono" bind:value={r.asif_not_contains} aria-label="If not contains, rule {nr}" /></label>
      {#if deep === 0}<label class="checkrow wide"><input type="checkbox" bind:checked={r.after} aria-label="After the other steps, rule {nr}" /> Only after all other steps of the task</label>
      <label class="wide">Description for the summary<input bind:value={r.problem_note} aria-label="Description, rule {nr}" /></label>{/if}
    </div>
    {#each r.sub as _, i}
      <Itself bind:r={r.sub[i]} nr="{nr}.{i + 1}" deep={deep + 1} first={i === 0} up={() => shift(i)} dropped={() => { r.sub.splice(i, 1); vies(); }} {vies} />
    {/each}
    {#if deep < 4}<p><button type="button" onclick={() => { r.sub.push(updated()); vies(); }}>Subrule for {nr}</button> <span class="muted">Only works on what this rule finds. Leave Replace with empty to keep that text.</span></p>{/if}
  {/if}
</div>

<style>
  .rule { padding: 8px 0; border-bottom: 1px solid var(--edge); }
  .inside { margin-inline-start: 26px; border-bottom: 0; }
  .main-row { display: flex; gap: 10px; align-items: end; }
  .main-row > input { margin-bottom: 11px; }
  .main-row label { flex: 1; min-width: 0; }
  label { font-size: 14px; }
  .buttons { display: flex; gap: 4px; }
  .options { display: flex; gap: 18px; margin-block: 4px 0; margin-inline: 24px 0; flex-wrap: wrap; }
  .more { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 14px; margin-block: 8px 0; margin-inline: 24px 0; }
  .wide { grid-column: 1 / -1; }
  @container screen (max-width: 600px) {
    .main-row { flex-wrap: wrap; gap: 6px 10px; }
    .main-row label { flex: 1 0 calc(100% - 44px); margin-inline-start: 30px; }
    .main-row > input + label { margin-inline-start: 0; }
    .buttons { margin-inline-start: 30px; }
    .more { grid-template-columns: 1fr; margin-inline-start: 30px; }
    .inside { margin-inline-start: 12px; }
  }
  p { margin-block: 8px 0; margin-inline: 24px 0; font-size: 14px; }
</style>
