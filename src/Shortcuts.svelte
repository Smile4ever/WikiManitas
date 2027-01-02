<script>
  import { asis, tm } from './i18n.js';
  import { PHONE } from './phone.js';
  import { ACTIONS, isSingle, MAC, shownKeys } from './keys.js';
  import { keysFor } from './shared.svelte.js';
  import { open } from './tabs.svelte.js';
  import { view } from './Settings.svelte';
  let { letters, close } = $props();
  // The keys you can change come from keys.js. These stay as they are.
  const here = (s) => (MAC ? s.replaceAll(asis('Ctrl'), asis('Cmd')) : s);
  const FIXED = {
    all: [
      [here('Ctrl+1–9'), 'To that tab'],
      ['Ctrl+Tab, Ctrl+Shift+Tab', 'Next or previous tab'],
      [here('Ctrl+Shift+Page Up, Page Down'), 'Move tab'],
      [here('Ctrl++, Ctrl+-, Ctrl+0'), 'Zoom in, zoom out, normal size'],
      ['F1, ?', 'This overview'],
      ['Esc', 'Leave an input field'],
    ],
    work: [['Alt+1–5', 'List, Edits, Run, Review, Insight']],
    review: [
      ['↑, ↓', 'Previous or next'],
      [here('Ctrl+Z'), 'Put back what you just rejected'],
    ],
    text: [
      ['[[, {{', 'Suggests titles while you type'],
      [here('Ctrl+Z'), 'Undo'],
    ],
  };
  const GROUPS = [
    ['all', 'Everywhere'],
    ['work', 'Tasks'],
    ['review', 'Review'],
    ['text', 'In the text'],
    ['letters', 'Single letters'],
  ];
  const groups = $derived(
    GROUPS.map(([group, name]) => {
      const own = ACTIONS.filter((a) => a.group === group && !(PHONE && a.id === 'newwindow')).map((a) => [
        keysFor(a.id)
          .filter((k) => letters || !isSingle(k))
          .map((k) => shownKeys(k))
          .join(', '),
        tm(a.name),
      ]);
      return [group, name, [...own.filter(([k]) => k), ...(FIXED[group] ?? [])]];
    }).filter((g) => g[2].length),
  );
  function change() {
    view.section = 'keys';
    open('settings');
    close();
  }
</script>

<section aria-label="Shortcuts">
  {#each groups as [group, name, rows] (group)}
    <div>
      <h2>{name}</h2>
      <dl class:wide={group === 'letters'}>
        {#each rows as [k, w]}<dt><kbd>{k}</kbd></dt>
          <dd>{w}</dd>{/each}
      </dl>
    </div>
  {/each}
  {#if !PHONE}<p><button onclick={change}>Change shortcuts</button></p>{/if}
</section>

<style>
  section {
    display: flex;
    flex-wrap: wrap;
    gap: 14px 40px;
    padding: 12px 16px 16px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
  h2 {
    font-size: 14px;
    margin-bottom: 4px;
  }
  dl {
    display: grid;
    grid-template-columns: max-content auto;
    gap: 3px 12px;
    margin: 0;
  }
  .wide {
    grid-template-columns: repeat(2, max-content auto);
  }
  dd {
    margin: 0;
  }
  p {
    margin: 0;
    flex-basis: 100%;
  }
  kbd {
    font: inherit;
    font-weight: 600;
  }
</style>
