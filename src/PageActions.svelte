<script>
  import { call, say, shared } from './shared.svelte.js';
  import { movePage } from './moving.js';
  import Confirm from './Confirm.svelte';
  // Move, delete or protect one page. The wiki decides whether your account may do that.
  let { title, wiki = '', close } = $props();
  let a = $state({
    what: 'move',
    reason: '',
    to: '',
    talk: true,
    no_redirect: false,
    edit: 'autoconfirmed',
    moving: 'autoconfirmed',
    expiry: null,
  });
  let busy = $state(false);
  const LEVELS = [
    ['all', 'Everybody'],
    ['autoconfirmed', 'Autoconfirmed users'],
    ['sysop', 'Administrators'],
  ];
  const YES = { move: 'Yes, move this page', delete: 'Yes, delete this page', protect: 'Yes, change the protection' };
  async function go() {
    busy = true;
    const action = { ...$state.snapshot(a), expiry: a.expiry ?? '' };
    if (a.what === 'move') {
      if (await movePage(wiki, title, action)) close();
      busy = false;
      return;
    }
    const r = await call('page_action', { wiki, title, action });
    busy = false;
    if (r) {
      say(r);
      close();
    }
  }
</script>

<section aria-label="Move, delete or protect">
  <label>
    Action<select bind:value={a.what}>
      <option value="move">Move</option><option value="delete">Delete</option><option value="protect">Protect</option>
    </select>
  </label>
  {#if a.what === 'move'}
    <label>New title<input bind:value={a.to} /></label>
    <label class="checkrow"><input type="checkbox" bind:checked={a.talk} /> Move the talk page too</label>
    <label class="checkrow"><input type="checkbox" bind:checked={a.no_redirect} /> Leave no redirect behind</label>
  {:else if a.what === 'protect'}
    <div class="two">
      <label>
        Who may edit<select bind:value={a.edit}>
          {#each LEVELS as [k, n]}<option value={k}>{n}</option>{/each}
        </select>
      </label>
      <label>
        Who may move<select bind:value={a.moving}>
          {#each LEVELS as [k, n]}<option value={k}>{n}</option>{/each}
        </select>
      </label>
    </div>
    <label>
      How long<select bind:value={a.expiry}>
        <option value={null} disabled>Choose</option><option value="1 week">1 week</option><option value="1 month">
          1 month
        </option><option value="3 months">3 months</option><option value="1 year">1 year</option><option value="">
          Forever
        </option>
      </select>
    </label>
    <p class="muted">This replaces the current protection.</p>
  {/if}
  <label>
    Reason for the log<input
      placeholder={a.what === 'move' ? 'Optional' : undefined}
      bind:value={a.reason}
      maxlength="400"
    />
  </label>
  <p class="muted">
    {shared.inst?.testmode
      ? 'Test mode is on: nothing changes on the wiki.'
      : 'This happens on the wiki right away, with your account for edits by hand. Deleting and protecting need the rights of an administrator.'}
  </p>
  <p class="row">
    {#key a.what}<Confirm
        label="Carry out"
        yes={YES[a.what]}
        disabled={busy ||
          (a.what !== 'move' && !a.reason.trim()) ||
          (a.what === 'move' && !a.to.trim()) ||
          (a.what === 'protect' && a.expiry === null)}
        action={go}
      />{/key}<button type="button" onclick={close}>Close</button>
  </p>
</section>

<style>
  section {
    flex: none;
    margin: 10px 0;
    padding: 8px 14px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
    max-width: 620px;
  }
  label {
    display: block;
    margin-top: 8px;
  }
  .checkrow {
    display: flex;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }
  p {
    margin-top: 9px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
