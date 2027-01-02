<script>
  import { asis, tm } from './i18n.js';
  import { PHONE } from './phone.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, tick, untrack } from 'svelte';
  import { aiOn, call, say } from './shared.svelte.js';
  import { fileText } from './filetext.js';
  import { pagediff } from './pagediff.js';
  import Diff from './Diff.svelte';
  import Fold from './Fold.svelte';
  import Improve from './Improve.svelte';
  import { fromParts, partsOf } from './improve.js';
  import RuleRow from './RuleRow.svelte';
  import RuleSets from './RuleSets.svelte';
  import RuleWriter from './RuleWriter.svelte';
  import { copied, looser } from './rulesets.js';
  import TitleInput from './TitleInput.svelte';
  let {
    config = $bindable(),
    vies,
    wiki = '',
    first = [],
    id,
    listed,
    incoming = null,
    taken,
    summaries = [],
    fill = false,
    failed = $bindable(0),
  } = $props();
  let fixes = $state([]);
  let test = $state({ title: 'Preview', text: '', out: null });
  const known = call('fixes', { wiki: untrack(() => wiki) }).then((r) => (fixes = r ?? []));
  onMount(typoInfo);

  const list = (field) => ({
    get v() {
      return config[field].join('\n');
    },
    set v(s) {
      config[field] = s.split('\n');
      vies();
    },
  });
  const added = list('category_added'),
    dropped = list('category_removed'),
    replace = list('cat_replace'),
    files = list('files'),
    unlink = list('unlink'),
    avoid = list('skip_templates_over'),
    dpOnly = list('dp_only');
  const ACTIONS = [
    ['add', 'Add template if missing'],
    ['param_fill', 'Fill in parameter if empty'],
    ['param_set', 'Always set parameter'],
    ['param_rename', 'Rename parameter'],
    ['param_dropped', 'Remove parameter'],
    ['rename', 'Rename template'],
    ['remove', 'Remove template'],
    ['subst', 'Substitute template'],
  ];
  const lines = (l) => l.filter((x) => x.trim()).length;
  // Not the skips that every task starts with.
  const skips = $derived(
    [
      config.must_containing,
      config.mag_not_containing,
      config.recent_hours,
      config.min_chars,
      config.max_chars,
      config.need_rule,
      config.need_typo,
      config.need_remark,
      config.skip_no_links,
      config.skip_fixes,
      config.skip_space,
      config.skip_case,
      config.ignore_nobots,
      config.missing,
    ].filter(Boolean).length,
  );
  // An instruction made of parts: you can choose others, until you change the text yourself.
  const made = untrack(() => !!partsOf(config.ai_instruction));
  let typo = $state(null);
  let loading = $state(false);
  async function typoInfo() {
    typo = config.typo_page.trim() ? await call('typo_info', { wiki, title: config.typo_page }) : null;
  }
  async function typoLoad() {
    loading = true;
    const r = await call('typo_load', { wiki, title: config.typo_page });
    if (r) say(r);
    loading = false;
    await typoInfo();
  }
  // An imported file can have thousands of rules: a few at a time, and a field to find one.
  const MANY = 50;
  let most = $state(MANY),
    fresh = $state(Infinity),
    wanted = $state('');
  const says = (r, q) =>
    `${r.find}\n${r.door}\n${r.problem_note}`.toLowerCase().includes(q) || r.sub.some((s) => says(s, q));
  const matching = $derived.by(() => {
    const q = wanted.trim().toLowerCase();
    return config.rules.map((r, i) => i).filter((i) => !q || i >= fresh || says(config.rules[i], q));
  });
  const visible = $derived(matching.filter((i, n) => n < most || i >= fresh));
  const updated = () => {
    fresh = Math.min(fresh, config.rules.length);
    config.rules.push({
      find: '',
      door: '',
      regex: false,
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
    vies();
  };
  let form = $state();
  /** The rule keeps its own row, so its open options and the keyboard go along. */
  const shift = async (i, d) => {
    const [r] = config.rules.splice(i, 1);
    config.rules.splice(i + d, 0, r);
    vies();
    await tick();
    form.querySelectorAll('.rules > .rule')[visible.indexOf(i + d)]?.querySelector('.up:not(:disabled)')?.focus();
  };
  function fix(id, on) {
    config.fixes = on ? [...config.fixes, id] : config.fixes.filter((x) => x !== id);
    vies();
  }
  let fetching = $state(false);
  /** Tries the rules at once on the current text of a page. */
  async function getText() {
    fetching = true;
    const r = await call('page_text', { wiki, title: test.title });
    fetching = false;
    if (r) {
      [test.title, test.text] = r;
      await attempt();
    }
  }
  /** Starts with the first page from your list that has text. It doesn't try the rules yet: a module or program only runs when you ask. */
  async function getFirst(titles) {
    test.title = titles[0];
    fetching = true;
    for (const t of titles) {
      const r = await invoke('page_text', { wiki, title: t }).catch(() => null);
      // You chose another page or typed something yourself in the meantime.
      if (test.title !== titles[0] || test.text) break;
      if (r?.[1]) {
        [test.title, test.text] = r;
        break;
      }
    }
    fetching = false;
  }
  let begun = false;
  $effect(() => {
    if (first.length && !begun) {
      begun = true;
      untrack(() => {
        if (test.title === 'Preview' && !test.text) getFirst([...first]);
      });
    }
  });
  async function attempt() {
    test.out =
      (await call('trial', { wiki, config: $state.snapshot(config), title: test.title, text: test.text })) ?? null;
  }
  // What the AI thinks can go wrong, per rule. A rule you change after that loses its outcome.
  let risks = $state.raw(null);
  let judging = $state(false);
  const RISK = { low: 'Low risk', medium: 'Medium risk', high: 'High risk' };
  const active = $derived(config.rules.some((r) => r.on && (r.find || r.sub.length)));
  async function estimate() {
    const asked = $state.snapshot(config);
    judging = true;
    risks = null;
    const r = await call('rule_risk', { id, config: asked });
    judging = false;
    if (r) risks = { ...r, rules: r.rules.map((x) => ({ ...x, is: JSON.stringify(asked.rules[x.index]) })) };
  }
  const judged = $derived.by(() => {
    if (!risks) return [];
    const now = config.rules.map((r) => JSON.stringify(r));
    return risks.rules
      .map((x) => ({ ...x, at: now[x.index] === x.is ? x.index : now.indexOf(x.is) }))
      .filter((x) => x.at >= 0);
  });
  // Your sets of rules, or the AI that writes one: what is open below the rules.
  let panel = $state('');
  const toggle = (k) => {
    panel = panel === k ? '' : k;
  };
  /** Puts a set behind the rules of this task. */
  function addSet(set, name) {
    config.rules.push(...copied(set, config));
    read = looser(set, config)
      ? ['These rules left archive links alone. In this task they do not, because that box below is not ticked.']
      : [];
    say(`${set.rules.length} rules from “${name}” added. Click Save to keep them.`);
    vies();
  }
  function addRule(r) {
    fresh = Math.min(fresh, config.rules.length);
    config.rules.push(r);
    panel = '';
    say('Rule added. Click Save to keep it.');
    vies();
  }
  // The examples go through the real rules while you change any of them.
  let failing = $state.raw([]);
  const outcome = (v) => {
    failing = v;
    failed = v.length;
  };
  $effect(() => {
    if (!config.rules.some((r) => r.on && r.examples?.length)) {
      untrack(() => outcome([]));
      return;
    }
    const asked = $state.snapshot({ rules: config.rules, protecting: config.protecting, archives: config.archives });
    let old = false;
    const h = setTimeout(
      () =>
        invoke('rule_examples', { wiki, config: asked }).then(
          (v) => {
            if (!old) outcome(v);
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
  let read = $state([]);
  const MODULE = 'The file has a module with program code. Read it under Program, and only turn it on if you trust it.';
  const NO_PROGRAM =
    'The file starts a program. For your safety that was not taken over; you can fill it in yourself under Program.';
  /** Adds what an AWB settings file sets to this task. What you filled in yourself stays. */
  async function fromAwb({ config: c, titles, everywhere, module, program, plugins }) {
    for (const k of ['rules', 'category_added', 'category_removed', 'cat_replace', 'files', 'unlink', 'templates'])
      config[k].push(...c[k]);
    config.fixes = [...new Set([...config.fixes, ...c.fixes])].filter((x) => fixes.some((f) => f.id === x));
    for (const k of ['need_rule', 'need_typo', 'need_remark', 'skip_no_links', 'skip_fixes', 'skip_space', 'skip_case'])
      config[k] ||= c[k];
    config.missing ||= c.missing;
    for (const k of ['prepend', 'append', 'summary']) if (!config[k].trim()) config[k] = c[k];
    if (!config.must_containing && !config.mag_not_containing)
      for (const k of ['must_containing', 'mag_not_containing', 'condition_regex', 'condition_case', 'condition_after'])
        config[k] = c[k];
    config.minor_edit ||= c.minor_edit;
    if (!config.module.trim()) {
      config.module = c.module;
      config.module_on = false;
    }
    const added = titles.length ? await call('list_paste', { id, text: titles.join('\n') }) : '';
    if (added) listed?.('titles');
    read = [
      `Rules read: ${c.rules.length}. Click Save to keep them.`,
      added && tm(added),
      everywhere &&
        c.rules.length &&
        config.protecting &&
        'AWB also changed text in templates, footnotes and link targets. To do that here too, untick the box below.',
      module && MODULE,
      program && NO_PROGRAM,
      plugins.length && `Settings of these plug-ins were not taken over: ${plugins.join(', ')}.`,
    ].filter(Boolean);
  }
  // A file chosen in the list of tasks.
  onMount(() => {
    if (incoming) {
      const f = incoming;
      taken?.();
      file(f);
    }
  });
  async function file(f) {
    if (!f) return;
    const r = await call('importfile', { text: await fileText(f) });
    if (!r) return;
    read = [];
    if (r.awb) {
      await known;
      await fromAwb(r.awb);
      say('AWB settings read.');
    } else if (r.config) {
      config = r.config;
      read = [r.module && MODULE, r.program && NO_PROGRAM].filter(Boolean);
      say(`Task '${r.name}' imported. Click Save to keep it.`);
    } else if (r.set) addSet(r.set, r.name);
    else {
      config.rules.push(...r.rules);
      say(
        `${r.rules.length} rules imported.${r.advanced ? ' The advanced rules in this file were not imported; recreate them under More.' : ''} Click Save to keep them.`,
      );
    }
    vies();
  }
</script>

{#snippet change(what, a, b)}<div class="change">
    <span class="muted">{what}</span><Diff rows={pagediff(a, b)} choice={false} />
  </div>{/snippet}
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="form" bind:this={form} oninput={vies}>
  <Fold
    heading="Find and replace"
    used={config.rules.filter((r) => r.on && (r.find || r.sub.length)).length}
    open={true}
  >
    <div>
      {#if config.rules.length > MANY}<p class="row">
          <label>Find a rule<input type="search" bind:value={wanted} oninput={(e) => e.stopPropagation()} /></label>
          <span class="muted">{visible.length} of {config.rules.length}</span>
        </p>{/if}
      <div class="rules">
        {#each visible as i (config.rules[i])}
          <RuleRow
            bind:r={config.rules[i]}
            nr={String(i + 1)}
            first={i === 0}
            fill={fill && i === 0}
            failing={failing.filter((f) => f.rule === i)}
            up={() => shift(i, -1)}
            dropped={() => {
              config.rules.splice(i, 1);
              if (i < fresh) fresh -= 1;
              vies();
            }}
            {vies}
          />
        {/each}
      </div>
      {#if visible.length < matching.length}<p>
          <button type="button" onclick={() => (most += 200)}>Show more</button>
        </p>{/if}
    </div>
    <p class="row">
      <button type="button" onclick={updated}>Add rule</button>
      <label class="file">
        Import rules or task<input
          type="file"
          accept=".xml,.json,.txt"
          onchange={(e) => {
            const f = e.currentTarget.files[0];
            e.currentTarget.value = '';
            file(f);
          }}
        />
      </label>
      {#if active && aiOn()}<button type="button" disabled={judging} onclick={estimate}>
          {judging ? 'Busy' : 'Estimate risks with AI'}
        </button>{/if}
      {#if aiOn()}<button type="button" aria-expanded={panel === 'ai'} onclick={() => toggle('ai')}>
          Have the AI write a rule
        </button>{/if}
      <button type="button" aria-expanded={panel === 'sets'} onclick={() => toggle('sets')}>Rule sets</button>
    </p>
    {#if panel === 'sets'}<RuleSets {config} add={addSet} />{:else if panel === 'ai' && aiOn()}<RuleWriter
        {id}
        {config}
        take={addRule}
      />{/if}
    <div role="status">
      {#if judging}<p class="muted">The rules are tried on pages from your list. Then the AI looks at the result.</p>
      {:else if risks}
        <p class="muted">
          {risks.looked
            ? `Tried on ${risks.looked} pages from your list.`
            : 'There are no pages in your list yet, so the AI only judged the rules themselves.'} Usage: {risks.usage}.
          An estimate by the AI can be wrong.
        </p>
        {#if risks.left_out}<p class="muted">Only the first 30 rules were judged.</p>{/if}
        {#if risks.comment}<p>{risks.comment}</p>{/if}
        {#each judged as x (x.index)}
          <section class="risk {x.risk}">
            <h4>Rule {x.at + 1}: <span class="mark">{RISK[x.risk]}</span></h4>
            <p>{x.explanation}</p>
            {#if risks.looked}<p class="muted">
                {!x.pages
                  ? 'Changed none of these pages.'
                  : `Changed ${x.pages} of ${risks.looked} pages. The AI looked at ${x.samples} changes and calls ${x.wrong.length} wrong.`}
              </p>{/if}
            {#each x.wrong as [a, b]}{@render change('Wrong on a page in your list', a, b)}{/each}
            {#if x.example}{@render change('Example of what can go wrong', x.example[0], x.example[1])}{/if}
            {#if x.safer}<p class="row">
                <span>
                  Safer: <code dir="ltr">{x.safer.find}</code> → <code dir="ltr">{x.safer.door || '∅'}</code>{x.safer
                    .regex
                    ? ' (regex)'
                    : ''}
                </span>
                <button
                  type="button"
                  onclick={() => {
                    config.rules[x.at] = x.safer;
                    vies();
                  }}
                >
                  Use this rule
                </button>
              </p>{/if}
          </section>
        {/each}
      {/if}
    </div>
    <div role="status">
      {#if read.length}<ul class="block">
          {#each read as x}<li>{x}</li>{/each}
        </ul>{/if}
    </div>
    <p class="muted">
      Regex knows $1, {'${name}'} and %%title%%. You can import an AWB settings file or a list of &lt;Typo&gt; rules. A minor
      rule on its own is no reason to edit a page.
    </p>
    <p class="muted">
      These words also work in categories, template values and fixed text: %%title%%, %%pagename%%, %%basepagename%%,
      %%subpagename%%, %%namespace%%, %%server%%, and %%key%% for a sort key such as "Einstein, Albert".
    </p>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.protecting} /> Leave templates, footnotes, link targets, files, quotes and
      URLs alone
    </label>
    <label class="checkrow"><input type="checkbox" bind:checked={config.archives} /> Leave archive links alone</label>
  </Fold>

  <Fold heading="Spelling list" used={!!config.typo_page.trim()}>
    <label>
      Wiki page with &lt;Typo&gt; rules<input
        bind:value={config.typo_page}
        onchange={typoInfo}
        placeholder="Leave empty to use no list"
      />
    </label>
    {#if config.typo_page.trim()}
      <p class="row">
        <button type="button" disabled={loading} onclick={typoLoad}>{typo ? 'Update' : 'Load'}</button>
        <span class="muted">{typo ? `${typo[0]} rules, updated on ${typo[1]}.` : 'Not loaded yet.'}</span>
      </p>
    {/if}
  </Fold>

  <Fold heading="Disambiguation pages" used={config.dp}>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.dp} /> Resolve links to disambiguation pages
    </label>
    {#if config.dp}
      {#if aiOn() || config.dp_ai}<label class="checkrow">
          <input type="checkbox" bind:checked={config.dp_ai} /> Let the AI propose a choice for each link
        </label>{/if}
      <label>
        Only these disambiguation pages, one per line<textarea
          rows="2"
          bind:value={dpOnly.v}
          placeholder="Leave empty for all"></textarea>
      </label>
      <p class="muted">
        You choose the right page yourself when reviewing. In step 1, get pages with "Links to a page" to finish one
        disambiguation page.
      </p>
    {/if}
  </Fold>

  <Fold heading="Standard corrections" used={config.fixes.length + config.dead_links + config.dead_links_plain}>
    <div class="checks">
      {#each fixes as f}
        <label class="checkrow">
          <input
            type="checkbox"
            checked={config.fixes.includes(f.id)}
            onchange={(e) => fix(f.id, e.currentTarget.checked)}
          />
          {tm(f.name)}{f.cosmetic ? ' (cosmetic)' : ''}
        </label>
      {/each}
    </div>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.dead_links} /> Add an archive link to dead links in citation templates (slower)
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.dead_links_plain} /> Replace dead plain external links with an archive link
      (slower)
    </label>
    {#if config.dead_links || config.dead_links_plain || config.gone_site}
      <label>
        Only links to this website, also if something still responds there<input
          bind:value={config.gone_site}
          spellcheck="false"
          placeholder="Leave empty for all"
        />
      </label>
      {#if config.gone_site}<label>
          Last year that the site was still good (optional)<input
            bind:value={config.gone_until}
            inputmode="numeric"
            maxlength="4"
          />
        </label>{/if}
    {/if}
  </Fold>

  {#if aiOn() || config.ai_instruction.trim()}<Fold heading="AI instruction" used={!!config.ai_instruction.trim()}>
      {#if made && fromParts(config.ai_instruction)}<Improve bind:value={config.ai_instruction} />{/if}
      <label>
        What should the AI do on each page?<textarea
          rows="3"
          bind:value={config.ai_instruction}
          placeholder="Leave empty to use no AI"></textarea>
      </label>
      <label class="checkrow">
        <input type="checkbox" bind:checked={config.ai_learn} /> Let the AI learn from what I rejected or edited in this task
      </label>
      <p class="muted">The AI returns separate replacements. You see every change before it is saved.</p>
    </Fold>{/if}

  <Fold heading="Templates and files" used={config.templates.length + lines(config.files)}>
    {#each config.templates as a, i}
      <div class="template">
        <label>
          Action<select bind:value={a.action} onchange={vies} aria-label="Template action {i + 1}">
            {#each ACTIONS as [k, n]}<option value={k}>{n}</option>{/each}
          </select>
        </label>
        <label>Template<input bind:value={a.template} aria-label="Template {i + 1}" /></label>
        {#if a.action.startsWith('param')}<label>
            Parameter<input bind:value={a.param} aria-label="Parameter {i + 1}" />
          </label>{/if}
        {#if !['param_dropped', 'remove', 'subst'].includes(a.action)}<label>
            {a.action.includes('rename') ? 'New name' : a.action === 'add' ? 'Parameters' : 'Value'}<input
              bind:value={a.value}
              placeholder={a.action === 'add' ? asis('class=stub|importance=low') : ''}
              aria-label="Value {i + 1}"
            />
          </label>{/if}
        <button
          type="button"
          onclick={() => {
            config.templates.splice(i, 1);
            vies();
          }}
          aria-label="Remove template action {i + 1}"
        >
          ×
        </button>
      </div>
    {/each}
    <p>
      <button
        type="button"
        onclick={() => {
          config.templates.push({ action: 'param_fill', template: '', param: '', value: '' });
          vies();
        }}
      >
        Add template action
      </button>
    </p>
    <p class="muted">
      As a value you can use data from Wikidata: %%wikidata:P569%% with link, %%wikidata:P569:text%% without link. If
      Wikidata has nothing, the action is skipped for that page. With a list from Quarry, %%quarry:column%% gives the
      value from that column, also in rules and categories.
    </p>
    <p class="muted">
      %%csv:column%% does the same with a table of your own. %%param:name%% gives the value of another parameter of the
      same template. If a template has other names, put them behind it with | between them.
    </p>
    <p class="muted">
      On a talk page, %%class%% gives the class of the article, if it is certain. %%class:estimate%% also uses an
      estimate by Wikimedia, only on the English Wikipedia.
    </p>
    <label>Replace files, per line "Old.jpg &gt; New.jpg"<textarea rows="2" bind:value={files.v}></textarea></label>
    <p class="muted">
      Leave the part after &gt; empty to remove a file. Write &lt;!-- there to put the file in a comment.
    </p>
  </Fold>

  <Fold heading="Links to a site" used={lines(config.unlink)}>
    <label>
      Remove links to these sites, one per line<textarea
        rows="2"
        bind:value={unlink.v}
        placeholder={asis('example.org')}></textarea>
    </label>
    <p class="muted">
      Footnotes and list items that only have such a link disappear as well. In running text, the words of the link
      stay.
    </p>
  </Fold>

  <Fold
    heading="Categories and fixed text"
    used={lines(config.category_added) +
      lines(config.category_removed) +
      lines(config.cat_replace) +
      !!config.prepend.trim() +
      !!config.append.trim()}
  >
    <div class="two">
      <label>Add, one per line<textarea rows="2" bind:value={added.v}></textarea></label>
      <label>Remove, one per line<textarea rows="2" bind:value={dropped.v}></textarea></label>
    </div>
    <label>Replace, per line "Old &gt; New"<textarea rows="2" bind:value={replace.v}></textarea></label>
    <p class="muted">
      You can also paste lines from a page where categories are discussed, such as "[[:Category:Old]] to
      [[:Category:New]]".
    </p>
    <div class="two">
      <label>Text at the start<textarea class="mono" rows="2" bind:value={config.prepend}></textarea></label>
      <label>Text at the end<textarea class="mono" rows="2" bind:value={config.append}></textarea></label>
    </div>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.append_in_text} /> Put the text at the end before the categories
    </label>
    <p class="muted">Behind | comes the sort key, for example "Writers|%%key%%".</p>
  </Fold>

  {#if !PHONE}<Fold heading="Program" used={!!config.program.trim() || (config.module_on && !!config.module.trim())}>
      <label>
        Program or script<input
          class="mono"
          bind:value={config.program}
          spellcheck="false"
          placeholder={asis('python')}
        />
      </label>
      <label>
        Arguments<input
          class="mono"
          bind:value={config.program_args}
          spellcheck="false"
          placeholder={'"C:\\scripts\\edit.py" "%%title%%"'}
        />
      </label>
      <p class="muted">
        For edits that rules cannot make. The program runs on your computer for each page, before the other steps. It
        gets the wikitext as input and prints the new wikitext. With %%file%% in the arguments it changes that file
        instead. A line "skip: reason" or "summary: text" in the error output skips the page or describes the edit.
      </p>
      <label>
        Module for AutoWikiBrowser (C# or Visual Basic)<textarea
          class="mono"
          rows={config.module ? 10 : 2}
          bind:value={config.module}
          spellcheck="false"
          placeholder={asis(
            'public string ProcessArticle(string ArticleText, string ArticleTitle, int wikiNamespace, out string Summary, out bool Skip)',
          )}></textarea>
      </label>
      <label class="checkrow">
        <input type="checkbox" bind:checked={config.module_on} disabled={!config.module.trim()} /> Run this module on every
        page
      </label>
      <p class="muted">
        A module can do everything on your computer that you can. Only turn it on if you know what it does. It works on
        Windows; elsewhere PowerShell has to be installed. For a module that uses WikiFunctions, start with a line such
        as "// reference: C:\AWB\WikiFunctions.dll".
      </p>
    </Fold>{/if}

  <Fold heading="Skip pages" used={skips}>
    <div class="two">
      <label>Only if the page contains this<input class="mono" bind:value={config.must_containing} /></label>
      <label>Not if the page contains this<input class="mono" bind:value={config.mag_not_containing} /></label>
    </div>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.condition_regex} /> These are regular expressions
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.condition_case} /> These texts are case sensitive
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.condition_after} /> Look for these texts in the result, not in the page
      as it was
    </label>
    <label>With one of these templates, one per line<textarea rows="3" bind:value={avoid.v}></textarea></label>
    <div class="three">
      <label>
        Edited by someone else in the last hours<input
          type="number"
          min="0"
          max="8760"
          bind:value={config.recent_hours}
        />
      </label>
      <label>Shorter than (characters)<input type="number" min="0" bind:value={config.min_chars} /></label>
      <label>Longer than (characters)<input type="number" min="0" bind:value={config.max_chars} /></label>
    </div>
    <p class="muted">Zero means no limit.</p>
    <label class="checkrow"><input type="checkbox" bind:checked={config.redirects_skip} /> Skip redirects</label>
    <label class="checkrow"><input type="checkbox" bind:checked={config.dp_skip} /> Skip disambiguation pages</label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.only_minor_skip} /> Skip if there are only minor or cosmetic changes
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.skip_fixes} /> Skip if there are only standard corrections
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.need_rule} /> Skip if find and replace changed nothing
    </label>
    {#if config.need_rule && !active}<p class="error">
        This task has no find and replace rules, so every page would be skipped.
      </p>{/if}
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.need_typo} /> Skip if the spelling list changed nothing
    </label>
    {#if config.need_typo && !config.typo_page.trim()}<p class="error">
        No spelling list is chosen, so every page would be skipped.
      </p>{/if}
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.skip_space} /> Skip if only spaces and line breaks change
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.skip_case} /> Skip if only capitals change
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.skip_no_links} /> Skip pages without links
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.need_remark} /> Skip pages in which Check text finds no mistakes
    </label>
    <label class="checkrow">
      <input type="checkbox" bind:checked={config.ignore_nobots} /> Also edit pages with {'{{nobots}}'} (only if you may)
    </label>
    <label>
      Pages that do not exist<select bind:value={config.missing} onchange={vies}>
        <option value="">Skip</option><option value="too">Create them too</option><option value="only">
          Only create pages, skip existing ones
        </option>
      </select>
    </label>
  </Fold>

  <Fold heading="Summary" open={true}>
    <label>Edit summary<input bind:value={config.summary} placeholder="%%actions%%" list="task-summaries" /></label>
    <datalist id="task-summaries">
      {#each summaries as x}<option value={x}></option>{/each}
    </datalist>
    <p class="muted">%%actions%% becomes the list of changes made.</p>
    <label class="checkrow"><input type="checkbox" bind:checked={config.minor_edit} /> Mark as minor edit</label>
  </Fold>
</div>

<div class="form">
  <Fold heading="Try out rules" open={true}>
    <div class="fetch">
      <label>Page title<TitleInput bind:value={test.title} {wiki} /></label>
      <button type="button" disabled={fetching || !test.title.trim() || test.title === 'Preview'} onclick={getText}>
        {fetching ? 'Busy' : 'Get the text of this page'}
      </button>
    </div>
    {#if first.length}<p class="muted">
        From your list: {#each first as t, n}{n ? ', ' : ''}<button
            type="button"
            class="link"
            onclick={() => {
              test.title = t;
              getText();
            }}
          >
            {t}
          </button>{/each}
      </p>{/if}
    <label>Example text<textarea class="mono" rows="4" bind:value={test.text}></textarea></label>
    <p><button type="button" onclick={attempt} disabled={!test.text}>Try out</button></p>
    {#if test.out}
      {#if test.out.text !== test.text}<Diff rows={pagediff(test.text, test.out.text)} />{/if}
      <p>
        {test.out.skip
          ? `Would be skipped: ${tm(test.out.skip)}.`
          : test.out.actions.length
            ? `Edit summary: ${test.out.summary}`
            : 'No change.'}
      </p>
      {#if test.out.hits}<p class="muted">{tm(test.out.hits)}</p>{/if}
      {#each test.out.notes as m}<p class="error">{tm(m)}</p>{/each}
    {/if}
    <p class="muted">Dead links, disambiguation pages and the AI instruction are not included here.</p>
  </Fold>
</div>

<style>
  .risk {
    margin-top: 10px;
    padding: 8px 14px 12px;
    border: 1px solid var(--edge);
    border-inline-start-width: 4px;
    border-radius: 6px;
  }
  .risk.medium {
    border-inline-start-color: var(--accent);
  }
  .risk.high {
    border-inline-start-color: var(--error);
  }
  .risk h4 {
    margin: 0;
    font-size: 15px;
  }
  .high .mark {
    color: var(--error);
  }
  .change {
    margin-top: 8px;
    font-size: 13px;
  }
  .form {
    padding: 0 20px;
    max-width: 1040px;
  }
  label {
    display: block;
    margin-top: 10px;
  }
  .checkrow {
    display: flex;
    margin-top: 7px;
  }
  .checks {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 420px), 1fr));
    column-gap: 20px;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    align-items: center;
  }
  .three {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 14px;
    align-items: end;
  }
  .template {
    display: flex;
    gap: 10px;
    align-items: end;
  }
  .template label {
    flex: 1;
    min-width: 0;
  }
  .fetch {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: end;
  }
  .fetch label {
    flex: 1 1 260px;
  }
  .rules {
    container-type: inline-size;
  }
  .form {
    container-type: inline-size;
  }
  @container (max-width: 560px) {
    .two,
    .three {
      grid-template-columns: 1fr;
      gap: 0;
    }
  }
</style>
