<script>
  import Itself from './RuleRow.svelte';
  // One find-and-replace rule, with optional conditions and sub-rules.
  let { r = $bindable(), nr, deep = 0, first, up, dropped, vies } = $props();
  const updated = () => ({ find: '', door: '', regex: r.regex, casesensitive: true, on: true, minor: false, problem_note: '', asif_contains: '', asif_not_contains: '', in_template: '', repeat: 1, sub: [] });
  const special = $derived(!!(r.asif_contains || r.asif_not_contains || r.in_template || r.repeat > 1 || r.sub.length));
  let open = $state(false);
  const shift = (i) => { const [x] = r.sub.splice(i, 1); r.sub.splice(i - 1, 0, x); vies(); };
</script>

<div class="rule" class:inside={deep > 0}>
  <div class="main-row">
    <input type="checkbox" bind:checked={r.on} aria-label="Rule {nr} on" />
    <label>Find<input class="mono" bind:value={r.find} aria-label="Find, rule {nr}" /></label>
    <label>Replace with<input class="mono" bind:value={r.door} aria-label="Replace with, rule {nr}" /></label>
    <span class="buttons">
      <button type="button" aria-expanded={open} onclick={() => (open = !open)} aria-label="More options, rule {nr}">More{special ? ' (in use)' : ''}</button>
      <button type="button" disabled={first} onclick={up} aria-label="Move rule {nr} up">↑</button>
      <button type="button" onclick={dropped} aria-label="Remove rule {nr}">×</button>
    </span>
  </div>
  <div class="options">
    <label class="checkrow"><input type="checkbox" bind:checked={r.regex} aria-label="Regex, rule {nr}" /> Regex</label>
    <label class="checkrow"><input type="checkbox" bind:checked={r.casesensitive} aria-label="Case sensitive, rule {nr}" /> Case sensitive</label>
    {#if deep === 0}<label class="checkrow"><input type="checkbox" bind:checked={r.minor} aria-label="Minor rule {nr}" /> Minor</label>{/if}
  </div>
  {#if open}
    <div class="more">
      <label>Only within template<input bind:value={r.in_template} aria-label="Only within template, rule {nr}" /></label>
      <label>Repeat at most this many times<input type="number" min="1" max="50" bind:value={r.repeat} aria-label="Repeat, rule {nr}" /></label>
      <label>Only if the text contains this<input class="mono" bind:value={r.asif_contains} aria-label="If contains, rule {nr}" /></label>
      <label>Not if the text contains this<input class="mono" bind:value={r.asif_not_contains} aria-label="If not contains, rule {nr}" /></label>
      {#if deep === 0}<label class="wide">Description for the summary<input bind:value={r.problem_note} aria-label="Description, rule {nr}" /></label>{/if}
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
  .options { display: flex; gap: 18px; margin: 4px 0 0 24px; }
  .more { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 14px; margin: 8px 0 0 24px; }
  .wide { grid-column: 1 / -1; }
  p { margin: 8px 0 0 24px; font-size: 14px; }
</style>
