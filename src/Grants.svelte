<script module>
  import { invoke } from '@tauri-apps/api/core';
  import { asis, language } from './i18n.js';
  // What the grants and buttons are called in English. The wiki tells what they are called in your language.
  const ENGLISH = {
    editpage: asis('Edit existing pages'),
    createeditmovepage: asis('Create, edit, and move pages'),
    editprotected: asis('Edit protected pages'),
    viewmywatchlist: asis('View your watchlist'),
    editmywatchlist: asis('Edit your watchlist'),
    'echo-read-notifications': asis('Read my notifications'),
    patrol: asis('Patrol changes to pages'),
    rollback: asis('Rollback changes to pages'),
    highvolume: asis('High-volume (bot) access'),
    create: asis('Create'),
    update: asis('Update'),
    resetpassword: asis('Reset the password'),
  };
  let names = $state.raw({ app: {}, wiki: {} });
  let asked = '';
  /** Asks the wiki once. Without an answer the English names stay. */
  export function askNames(api) {
    if (asked === api) return;
    asked = api;
    names = { app: {}, wiki: {} };
    invoke('grant_names', { language }).then(
      (r) => {
        if (asked === api) names = r;
      },
      () => {
        if (asked === api) asked = '';
      },
    );
  }
  /** The name on the page: in the language of the app and, if that is another one, also in that of the wiki. */
  export function nameOf(k) {
    const own = names.app[k] ?? names.wiki[k] ?? ENGLISH[k],
      there = names.wiki[k] ?? own;
    return own === there ? own : `${own} / ${there}`;
  }
</script>

<script>
  // The same list is in grants.rs.
  const WHAT = {
    editpage: 'Edit pages',
    createeditmovepage: 'Create and rename pages',
    editprotected: 'Edit protected pages',
    viewmywatchlist: 'See your watchlist',
    editmywatchlist: 'Change your watchlist',
    'echo-read-notifications': 'Read your notifications',
    patrol: 'Mark changes as patrolled',
    rollback: 'Revert vandalism in one go',
    highvolume: 'Many edits with a bot account',
  };
  /** With `named`, also what each is called on the page where you tick it. */
  let { only, named = true } = $props();
</script>

<ul>
  {#each only as k (k)}<li>
      {#if named}<strong><bdi>{nameOf(k)}</bdi></strong> <span class="muted">{WHAT[k]}</span>{:else}{WHAT[k]}{/if}
    </li>{/each}
</ul>

<style>
  ul {
    margin: 4px 0 8px;
    padding-inline-start: 20px;
  }
  li {
    margin: 2px 0;
  }
  .muted {
    font-size: 13px;
    margin-inline-start: 4px;
  }
</style>
