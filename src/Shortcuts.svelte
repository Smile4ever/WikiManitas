<script>
  let { letters } = $props();
  const GROUPS = [
    ['Everywhere', [['Ctrl+T', 'New tab'], ['Ctrl+W', 'Close tab'], ['Ctrl+1–9', 'To that tab'], ['Ctrl+Tab', 'Next tab'], ['Ctrl+S', 'Save changes, without publishing'], ['F5, Ctrl+R', 'Refresh tab'], ['Ctrl+Shift+Page Up, Page Down', 'Move tab'], ['Ctrl+Shift+T', 'Reopen closed tab'], ['F1, ?', 'This overview'], ['Esc', 'Leave an input field']]],
    ['Bot edits', [['Alt+1–4', 'List, Edits, Review, Insight'], ['F5', 'Calculate proposals']]],
    ['Review', [['Ctrl+Enter', 'Approve, also while typing'], ['Arrow up, down', 'Previous or next'], ['Ctrl+F', 'Search in the text you are editing']]],
  ];
  const LETTERS = [['G', 'Approve'], ['B', 'Edit'], ['A', 'Reject'], ['V', 'Preview'], ['D', 'Difference (single page)'], ['J, K', 'Next, previous'], ['T', 'Revert (vandalism)'], ['O', 'All right (vandalism)']];
</script>

<section aria-label="Shortcuts">
  {#each letters ? [...GROUPS, ['Single letters', LETTERS]] : GROUPS as [name, rows]}
    <div><h2>{name}</h2><dl class:wide={rows === LETTERS}>{#each rows as [k, w]}<dt><kbd>{k}</kbd></dt><dd>{w}</dd>{/each}</dl></div>
  {/each}
</section>

<style>
  section { display: flex; flex-wrap: wrap; gap: 14px 40px; padding: 12px 16px 16px; border-top: 1px solid var(--edge); font-size: 14px; }
  h2 { font-size: 14px; margin-bottom: 4px; }
  dl { display: grid; grid-template-columns: max-content auto; gap: 3px 12px; margin: 0; }
  .wide { grid-template-columns: repeat(2, max-content auto); }
  dd { margin: 0; }
  kbd { font: inherit; font-weight: 600; }
</style>
