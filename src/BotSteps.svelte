<script>
  import { call, shared } from './shared.svelte.js';
  import Grants, { askNames, nameOf } from './Grants.svelte';
  // `app` is the name of the app behind the @; empty for a new password.
  let { app = '' } = $props();
  $effect(() => askNames(shared.inst?.api_url ?? ''));
</script>

<p><strong>You don't need a bot.</strong> <span>This is a separate password only for this app.</span></p>
<ol>
  <li>
    <button type="button" class="link" onclick={() => call('open_address', { what: 'botpasswords', source: app })}>
      Open the page on Wikipedia
    </button>. <span>If Wikipedia asks for your normal password there, that is right. Never enter it in this app.</span>
  </li>
  <li>
    <span>Tick these two:</span>
    <Grants only={['editpage', 'createeditmovepage']} />
    <span>And these, if you want to use them:</span>
    <Grants
      only={[
        'viewmywatchlist',
        'editmywatchlist',
        'echo-read-notifications',
        'editprotected',
        'patrol',
        'rollback',
        'highvolume',
      ]}
    />
  </li>
  <li>
    Click "{nameOf('create')}" at the bottom. If that button is not there, this password exists already: tick "{nameOf(
      'resetpassword',
    )}" and click "{nameOf('update')}".
  </li>
  <li>
    Copy all the text that Wikipedia then shows, and paste it in one of the fields below. Both are then filled in.
  </li>
</ol>

<style>
  p,
  ol {
    font-size: 14px;
  }
  p {
    margin-top: 10px;
  }
  ol {
    margin: 8px 0 0;
    padding-inline-start: 22px;
  }
  ol > li {
    margin-bottom: 8px;
  }
</style>
