<script>
  // What a new task should do. Every choice makes an ordinary task, in which you can still change everything.
  import { asis, tm } from './i18n.js';
  import { rule } from './newtask.js';
  import { compose } from './improve.js';
  import { nameOf, rulesOf } from './schedule.js';
  import { PHONE } from './phone.js';
  import { RECIPES } from './recipes.js';
  import { aiOn, call, say, shared } from './shared.svelte.js';
  import { hostOf } from './wiki.js';
  import Improve from './Improve.svelte';
  import RuleRow from './RuleRow.svelte';
  // `which`: the choice that is open, or 'all'. `make` gets the edits of the task, the step to begin with and perhaps a name.
  let { wiki, which = $bindable(), make, moved, software, cancel, file } = $props();
  const KINDS = [
    ['empty', 'Empty task', 'You choose the pages and the edits yourself.'],
    ['replace', 'Find and replace', 'Replace or remove text on many pages.'],
    ...(aiOn()
      ? [
          [
            'improve',
            'Improve articles with AI',
            'You tick what the AI should improve, such as spelling or long sentences.',
          ],
          ['ai', 'The AI, with an instruction of your own', 'You write what the AI should do on each page.'],
        ]
      : []),
    ...(PHONE
      ? []
      : [
          [
            'script',
            'A script on this computer',
            'The script gets the wikitext of each page as input, and prints the new wikitext.',
          ],
          [
            'versions',
            'Update software versions on Wikidata',
            'The app compares the latest articles of Tweakers, a Dutch website about software, with Wikidata.',
          ],
        ]),
  ];
  const kind = $derived(KINDS.find(([k]) => k === which));
  let instruction = $state(''),
    dead = $state(false),
    program = $state(''),
    args = $state(''),
    rules = $state([]);
  function choose(k) {
    if (k === 'empty') make(null, 'list');
    else if (k === 'versions') software();
    else {
      rules = [rule({})];
      instruction = k === 'improve' ? compose(['language', 'readability', 'neutrality', 'markup']) : '';
      which = k;
    }
  }
  async function replacing() {
    const all = rulesOf($state.snapshot(rules));
    if (!all.length) {
      say('Fill in what should happen on each page.', true);
      return;
    }
    const wrong = (await Promise.all(all.map((r) => call('rule_check', { rule: r })))).flat().filter(Boolean);
    if (wrong.length) say(wrong.join(' '), true);
    else make({ rules: all }, 'list', nameOf(all));
  }
  function done(e) {
    e.preventDefault();
    if (which === 'replace') {
      replacing();
      return;
    }
    if (which === 'script') make({ program, program_args: args }, 'list');
    else
      make(
        {
          ai_instruction: instruction,
          ...(which === 'improve' && { redirects_skip: true, dp_skip: true, dead_links: dead, dead_links_plain: dead }),
        },
        'list',
      );
  }
  const others = $derived(shared.inst.wikis.filter((w) => w.host !== hostOf('')));
</script>

<section>
  {#if kind}
    <h2>{kind[1]}</h2>
    <form onsubmit={done}>
      {#if which === 'replace'}
        <div>
          {#each rules as _, i}<RuleRow
              bind:r={rules[i]}
              nr={String(i + 1)}
              compact
              first={i === 0}
              up={() => {
                const [x] = rules.splice(i, 1);
                rules.splice(i - 1, 0, x);
              }}
              dropped={() => rules.splice(i, 1)}
              vies={() => {}}
            />{/each}
        </div>
        <p><button type="button" onclick={() => rules.push(rule({}))}>Add rule</button></p>
        <p class="muted">Leave "Replace with" empty to remove the text.</p>
      {:else if which === 'improve'}
        <Improve bind:value={instruction} />
        <label class="checkrow">
          <input type="checkbox" bind:checked={dead} /> Dead links: add an archived version (slower)
        </label>
        <details>
          <summary>What the AI gets to read</summary>
          <pre dir="ltr">{instruction}</pre>
        </details>
      {:else if which === 'ai'}<label>
          What should the AI do on each page?<textarea
            rows="4"
            bind:value={instruction}
            required
            {@attach (el) => el.focus()}></textarea>
        </label>
      {:else}
        <label>
          Program or script<input
            class="mono"
            bind:value={program}
            spellcheck="false"
            placeholder={asis('python')}
            required
            {@attach (el) => el.focus()}
          />
        </label>
        <label>
          Arguments<input
            class="mono"
            bind:value={args}
            spellcheck="false"
            placeholder={'"C:\\scripts\\edit.py" "%%title%%"'}
          />
        </label>
        <p class="muted">The script gets the wikitext of each page as input, and prints the new wikitext.</p>
      {/if}
      <p class="row">
        <button class="main" disabled={['improve', 'ai'].includes(which) && !instruction.trim()}>
          Make task
        </button><button type="button" onclick={() => (which = 'all')}>Cancel</button>
      </p>
    </form>
  {:else}
    <header>
      <h2>New task</h2>
      {@render file()}<button onclick={cancel}>Cancel</button>
    </header>
    <p>What do you want to do?</p>
    {#if others.length}<label class="wiki">
        Wiki<select value={wiki} onchange={(e) => moved(e.currentTarget.value)}>
          <option value="">{hostOf('')}</option>{#each others as w (w.host)}<option value={w.host}>
              {w.host}
            </option>{/each}
        </select>
      </label>{/if}
    <ul>
      {#each KINDS as [k, name, what] (k)}<li>
          <button onclick={() => choose(k)}><strong>{name}</strong><span class="muted">{what}</span></button>
        </li>{/each}
    </ul>
    <h3>Ready-made tasks</h3>
    <ul>
      {#each RECIPES as x (x.id)}<li>
          <button onclick={() => (which = x.id)}>
            <strong>{tm(x.name)}</strong><span class="muted">{tm(x.what)}</span>
          </button>
        </li>{/each}
    </ul>
  {/if}
</section>

<style>
  section {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 26px;
    border-top: 1px solid var(--edge);
  }
  section > * {
    max-width: 860px;
  }
  form {
    max-width: 640px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 16px;
  }
  header h2 {
    flex: 1;
  }
  h2 {
    font-size: 20px;
  }
  h3 {
    margin-top: 20px;
    font-size: 16px;
  }
  p {
    margin-top: 8px;
  }
  label {
    display: block;
    margin-top: 12px;
  }
  .checkrow {
    display: flex;
  }
  .wiki {
    max-width: 320px;
  }
  details {
    margin-top: 12px;
  }
  summary {
    cursor: pointer;
  }
  pre {
    margin: 6px 0 0;
    white-space: pre-wrap;
    font-size: 13px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 14px;
  }
  ul {
    list-style: none;
    margin: 12px 0 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr));
    gap: 8px;
  }
  li button {
    display: grid;
    align-content: start;
    gap: 2px;
    width: 100%;
    height: 100%;
    padding: 10px 14px;
    text-align: start;
  }
  li .muted {
    font-size: 14px;
    font-weight: 400;
  }
</style>
