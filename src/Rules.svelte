<script>
  import { tm } from './i18n.js';
  import { onMount } from 'svelte';
  import { call, say } from './shared.svelte.js';
  import { diff } from './diff.js';
  import RuleRow from './RuleRow.svelte';
  let { config = $bindable(), vies, wiki = '' } = $props();
  let fixes = $state([]);
  let test = $state({ title: 'Preview', text: '', out: null });
  onMount(async () => { typoInfo(); fixes = ((await call('fixes')) ?? []).filter((f) => !wiki || f.everywhere); });

  const list = (field) => ({ get v() { return config[field].join('\n'); }, set v(s) { config[field] = s.split('\n'); vies(); } });
  const added = list('category_added'), dropped = list('category_removed'), replace = list('cat_replace'), files = list('files'), avoid = list('skip_templates_over'), dpOnly = list('dp_only');
  const ACTIONS = [['param_fill', 'Fill in parameter if empty'], ['param_set', 'Always set parameter'], ['param_rename', 'Rename parameter'], ['param_dropped', 'Remove parameter'], ['rename', 'Rename template'], ['remove', 'Remove template']];
  let typo = $state(null);
  let loading = $state(false);
  async function typoInfo() { typo = config.typo_page.trim() ? await call('typo_info', { wiki, title: config.typo_page }) : null; }
  async function typoLoad() { loading = true; const r = await call('typo_load', { wiki, title: config.typo_page }); if (r) say(r); loading = false; await typoInfo(); }
  const updated = () => { config.rules.push({ find: '', door: '', regex: false, casesensitive: true, on: true, minor: false, problem_note: '', asif_contains: '', asif_not_contains: '', in_template: '', repeat: 1, sub: [] }); vies(); };
  const shift = (i, d) => { const [r] = config.rules.splice(i, 1); config.rules.splice(i + d, 0, r); vies(); };
  function fix(id, on) { config.fixes = on ? [...config.fixes, id] : config.fixes.filter((x) => x !== id); vies(); }
  async function attempt() {
    test.out = (await call('trial', { wiki, config: $state.snapshot(config), title: test.title, text: test.text })) ?? null;
  }
  async function file(e) {
    const f = e.target.files[0]; e.target.value = '';
    if (!f) return;
    const r = await call('importfile', { text: await f.text() });
    if (!r) return;
    if (r.config) { config = r.config; say(`Task '${r.name}' imported. Click Save to keep it.`); }
    else { config.rules.push(...r.rules); say(`${r.rules.length} rules imported.${r.advanced ? ' The advanced rules in this file were not imported; recreate them under More.' : ''} Click Save to keep them.`); }
    vies();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="form" oninput={vies}>
  <fieldset>
    <legend>Find and replace</legend>
    <div>
    {#each config.rules as _, i}
      <RuleRow bind:r={config.rules[i]} nr={String(i + 1)} first={i === 0} up={() => shift(i, -1)} dropped={() => { config.rules.splice(i, 1); vies(); }} {vies} />
    {/each}
    </div>
    <p class="row">
      <button type="button" onclick={updated}>Add rule</button>
      <label class="file">Import rules or task<input type="file" accept=".xml,.json,.txt" onchange={file} /></label>
    </p>
    <p class="muted">Regex knows $1, {'${name}'} and %%title%%. You can import an AWB settings file or a list of &lt;Typo&gt; rules. A minor rule on its own is no reason to edit a page.</p>
    <label class="checkrow"><input type="checkbox" bind:checked={config.protecting} /> Leave templates, footnotes, link targets, files, quotes and URLs alone</label>
  </fieldset>

  <fieldset>
    <legend>Spelling list</legend>
    <label>Wiki page with &lt;Typo&gt; rules<input bind:value={config.typo_page} onchange={typoInfo} placeholder="Leave empty to use no list" /></label>
    {#if config.typo_page.trim()}
      <p class="row"><button type="button" disabled={loading} onclick={typoLoad}>{typo ? 'Update' : 'Load'}</button> <span class="muted">{typo ? `${typo[0]} rules, updated on ${typo[1]}.` : 'Not loaded yet.'}</span></p>
    {/if}
  </fieldset>

  <fieldset>
    <legend>Disambiguation pages</legend>
    <label class="checkrow"><input type="checkbox" bind:checked={config.dp} /> Resolve links to disambiguation pages</label>
    {#if config.dp}
      <label class="checkrow"><input type="checkbox" bind:checked={config.dp_ai} /> Let the AI propose a choice for each link</label>
      <label>Only these disambiguation pages, one per line<textarea rows="2" bind:value={dpOnly.v} placeholder="Leave empty for all"></textarea></label>
      <p class="muted">You choose the right page yourself when reviewing. In step 1, get pages with "Links to a page" to finish one disambiguation page.</p>
    {/if}
  </fieldset>

  <fieldset>
    <legend>Standard corrections</legend>
    {#each fixes as f}
      <label class="checkrow"><input type="checkbox" checked={config.fixes.includes(f.id)} onchange={(e) => fix(f.id, e.target.checked)} /> {tm(f.name)}{f.cosmetic ? ' (cosmetic)' : ''}</label>
    {/each}
    {#if !wiki}<label class="checkrow"><input type="checkbox" bind:checked={config.dead_links} /> Add an archive link to dead links in {'{{Citeer web}}'} (slower)</label>
    <label class="checkrow"><input type="checkbox" bind:checked={config.dead_links_plain} /> Replace dead plain external links with an archive link (slower)</label>
    {:else}<p class="muted">Corrections for Dutch text and templates are not listed here, because this is {wiki}. For dead links you can use IABot there.</p>{/if}
  </fieldset>

  <fieldset>
    <legend>AI instruction</legend>
    <label>What should the AI do on each page?<textarea rows="3" bind:value={config.ai_instruction} placeholder="Leave empty to use no AI"></textarea></label>
    <label class="checkrow"><input type="checkbox" bind:checked={config.ai_learn} /> Let the AI learn from what I rejected or edited in this task</label>
    <p class="muted">The AI returns separate replacements. You see every change before it is saved.</p>
  </fieldset>

  <fieldset>
    <legend>Templates and files</legend>
    {#each config.templates as a, i}
      <div class="template">
        <label>Action<select bind:value={a.action} onchange={vies} aria-label="Template action {i + 1}">{#each ACTIONS as [k, n]}<option value={k}>{n}</option>{/each}</select></label>
        <label>Template<input bind:value={a.template} aria-label="Template {i + 1}" /></label>
        {#if a.action.startsWith('param')}<label>Parameter<input bind:value={a.param} aria-label="Parameter {i + 1}" /></label>{/if}
        {#if !['param_dropped', 'remove'].includes(a.action)}<label>{a.action.includes('rename') ? 'New name' : 'Value'}<input bind:value={a.value} aria-label="Value {i + 1}" /></label>{/if}
        <button type="button" onclick={() => { config.templates.splice(i, 1); vies(); }} aria-label="Remove template action {i + 1}">×</button>
      </div>
    {/each}
    <p><button type="button" onclick={() => { config.templates.push({ action: 'param_fill', template: '', param: '', value: '' }); vies(); }}>Add template action</button></p>
    <p class="muted">As a value you can use data from Wikidata: %%wikidata:P569%% with link, %%wikidata:P569:text%% without link. If Wikidata has nothing, the action is skipped for that page. With a list from Quarry, %%quarry:column%% gives the value from that column, also in rules and categories.</p>
    <label>Replace files, per line "Old.jpg &gt; New.jpg"<textarea rows="2" bind:value={files.v}></textarea></label>
    <p class="muted">Leave the part after &gt; empty to remove a file.</p>
  </fieldset>

  <fieldset>
    <legend>Categories and fixed text</legend>
    <div class="two">
      <label>Add, one per line<textarea rows="2" bind:value={added.v}></textarea></label>
      <label>Remove, one per line<textarea rows="2" bind:value={dropped.v}></textarea></label>
    </div>
    <label>Replace, per line "Old &gt; New"<textarea rows="2" bind:value={replace.v}></textarea></label>
    <div class="two">
      <label>Text at the start<textarea class="mono" rows="2" bind:value={config.prepend}></textarea></label>
      <label>Text at the end<textarea class="mono" rows="2" bind:value={config.append}></textarea></label>
    </div>
  </fieldset>

  <fieldset>
    <legend>Skip pages</legend>
    <div class="two">
      <label>Only if the page contains this<input class="mono" bind:value={config.must_containing} /></label>
      <label>Not if the page contains this<input class="mono" bind:value={config.mag_not_containing} /></label>
    </div>
    <label class="checkrow"><input type="checkbox" bind:checked={config.condition_regex} /> These are regular expressions</label>
    <label>With one of these templates, one per line<textarea rows="3" bind:value={avoid.v}></textarea></label>
    <div class="three">
      <label>Edited by someone else in the last hours<input type="number" min="0" max="8760" bind:value={config.recent_hours} /></label>
      <label>Shorter than (characters)<input type="number" min="0" bind:value={config.min_chars} /></label>
      <label>Longer than (characters)<input type="number" min="0" bind:value={config.max_chars} /></label>
    </div>
    <p class="muted">Zero means no limit.</p>
    <label class="checkrow"><input type="checkbox" bind:checked={config.redirects_skip} /> Skip redirects</label>
    <label class="checkrow"><input type="checkbox" bind:checked={config.only_minor_skip} /> Skip if there are only minor or cosmetic changes</label>
  </fieldset>

  <fieldset>
    <legend>Summary</legend>
    <label>Edit summary<input bind:value={config.summary} placeholder="%%actions%%" /></label>
    <p class="muted">%%actions%% becomes the list of changes made.</p>
    <label class="checkrow"><input type="checkbox" bind:checked={config.minor_edit} /> Mark as minor edit</label>
  </fieldset>
</div>

<div class="form">
  <fieldset>
    <legend>Try out rules</legend>
    <label>Page title<input bind:value={test.title} /></label>
    <label>Example text<textarea class="mono" rows="4" bind:value={test.text}></textarea></label>
    <p><button type="button" onclick={attempt} disabled={!test.text}>Try out</button></p>
    {#if test.out}
      <p class="block mono out">{#each diff(test.text, test.out.text).updated as s}{#if s.w}<ins>{s.t}</ins>{:else}{s.t}{/if}{/each}</p>
      <p>{test.out.skip ? `Would be skipped: ${test.out.skip}.` : test.out.actions.length ? test.out.summary : 'No change.'}</p>
      {#each test.out.notes as m}<p class="error">{tm(m)}</p>{/each}
    {/if}
    <p class="muted">Dead links, disambiguation pages and the AI instruction are not included here.</p>
  </fieldset>
</div>

<style>
  .form { padding: 0 20px; max-width: 1040px; }
  fieldset { border: 0; border-bottom: 1px solid var(--edge); padding: 14px 0 18px; margin: 0; min-width: 0; }
  legend { font-weight: 650; font-size: 16px; padding: 0; float: left; width: 100%; margin-bottom: 6px; }
  legend + * { clear: both; }
  label { display: block; margin-top: 10px; }
  .checkrow { display: flex; margin-top: 7px; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  p { margin-top: 8px; font-size: 14px; }
  .row { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; }
  .file { margin: 0; display: flex; gap: 8px; align-items: center; }
  .file input { width: auto; border: 0; background: none; padding: 0; }
  .three { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
  .template { display: flex; gap: 10px; align-items: end; }
  .template label { flex: 1; min-width: 0; }
  .out { white-space: pre-wrap; overflow-wrap: anywhere; }
  ins { background: var(--at); }
</style>
