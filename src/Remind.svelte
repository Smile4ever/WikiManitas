<script>
  import { untrack } from 'svelte';
  import { call, say } from './shared.svelte.js';
  import { LOCALE } from './i18n.js';
  import { dateOf, dayAfter } from './remind.js';
  // A reminder with a page: a new one, or with `reminder` another day for one that is there. `saved` hears that it worked.
  let { wiki = '', title, reminder = null, close, saved = undefined } = $props();
  let when = $state('7'),
    own = $state(''),
    note = $state(untrack(() => reminder?.note ?? '')),
    busy = $state(false);
  const due = $derived(when === 'own' ? own : dayAfter(new Date(), when === 'month' ? when : Number(when)));
  async function save() {
    busy = true;
    const day = due,
      r = await call('reminder_save', { id: reminder?.id ?? null, wiki, title, note, due: day });
    busy = false;
    if (r === undefined) return;
    say(`Reminder set: ${dateOf(day).toLocaleDateString(LOCALE, { dateStyle: 'full' })}`);
    close();
    saved?.();
  }
</script>

<form
  aria-label="Remind me of {title}"
  onsubmit={(e) => {
    e.preventDefault();
    save();
  }}
>
  <label>
    Remind me<select bind:value={when}>
      <option value="7">In a week</option><option value="14">In two weeks</option><option value="month">
        In a month
      </option><option value="own">On another day</option>
    </select>
  </label>
  {#if when === 'own'}<label>
      Day<input type="date" bind:value={own} min={dayAfter(new Date(), 1)} required />
    </label>{/if}
  <label class="note">What for?<input bind:value={note} maxlength="300" placeholder="Optional" /></label>
  <p>
    <button class="main" disabled={busy || !due}>Save</button> <button type="button" onclick={close}>Cancel</button>
  </p>
  <p class="muted">You see it on the start screen from that day on, when WikiManitas is open.</p>
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 8px 12px;
    margin: 10px 0;
    padding: 10px 14px 12px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
    max-width: 620px;
  }
  label {
    flex: 1 1 150px;
  }
  .note {
    flex: 2 1 240px;
  }
  p {
    margin: 0;
    display: flex;
    gap: 8px;
  }
  .muted {
    flex-basis: 100%;
  }
</style>
