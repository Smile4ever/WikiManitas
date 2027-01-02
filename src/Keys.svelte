<script>
  // The screen in Settings where you choose your own shortcuts. The actions and the rules for keys are in keys.js.
  import { tm } from './i18n.js';
  import { ACTIONS, chosen, keysOf, owner, refused, shownKeys, usual, withKeys } from './keys.js';
  // `own`: what you changed; `change` stores it.
  let { own = {}, letters, busy, change } = $props();
  const env = { rtl: document.documentElement.dir === 'rtl' };
  const GROUPS = [
    ['all', 'Everywhere'],
    ['work', 'Tasks'],
    ['review', 'Review'],
    ['text', 'In the text'],
    ['letters', 'Single letters'],
  ];
  const WHY = {
    fixed: 'WikiManitas uses this key for something that cannot be changed.',
    system: 'Your system or a text field needs this key.',
    single: 'Choose one key here, without Ctrl or Alt.',
    types: 'On many keyboards this types a character.',
    modifier: 'Use Ctrl or Alt together with another key, or a function key such as F8.',
    unknown: 'This key cannot be a shortcut.',
  };
  const now = $derived(chosen(own, env));
  // The key that waits for your choice { id, n }, and what was wrong with the one you pressed { id, text }.
  let waiting = $state.raw(null),
    wrong = $state.raw(null);
  const waits = (id, n) => waiting?.id === id && waiting.n === n;
  const taken = (id, keys) => {
    const a = owner(own, id, keys, env);
    return a && `${shownKeys(keys)} is already used for: ${tm(a.name)}. Change or switch off that one first.`;
  };
  // The buttons stay on while it is saved, so that the keyboard does not lose its place.
  const store = (next) => {
    if (!busy) change($state.snapshot(next));
  };
  function press(e, a, n) {
    if (!waits(a.id, n)) return;
    // With Tab you leave the button; what you chose stays.
    if (e.key === 'Tab') return;
    e.preventDefault();
    e.stopPropagation();
    if (e.repeat) return;
    if (e.key === 'Escape') {
      waiting = null;
      wrong = null;
      return;
    }
    // Still on the way to a combination.
    if (/^(Control|Shift|Alt|AltGraph|Meta|CapsLock|NumLock|OS)$/.test(e.key)) return;
    const keys = keysOf(e),
      no = refused(a.id, keys, env);
    const text = no ? WHY[no] : taken(a.id, keys);
    if (text) {
      wrong = { id: a.id, text: no && keys ? `${shownKeys(keys)}: ${text}` : text };
      return;
    }
    waiting = null;
    wrong = null;
    const list = [...now[a.id]];
    list[n] = keys;
    store(withKeys(own, a.id, [...new Set(list)], env));
  }
  function start(a, n) {
    wrong = null;
    waiting = waits(a.id, n) ? null : { id: a.id, n };
  }
  function reset(a) {
    waiting = null;
    const text = usual(a, env)
      .map((k) => taken(a.id, k))
      .find(Boolean);
    wrong = text ? { id: a.id, text } : null;
    if (!text) store(withKeys(own, a.id, usual(a, env), env));
  }
  function off(a) {
    waiting = null;
    wrong = null;
    store(withKeys(own, a.id, [], env));
  }
</script>

<p class="muted">
  Click a key and press the new one, or Esc to leave it. Keys that are not here, such as those for copying and undoing,
  stay as they are.
</p>
{#each GROUPS as [group, name] (group)}
  <h3 id="keys-{group}">{name}</h3>
  {#if group === 'letters' && !letters}<p class="muted">Single letters are switched off now, under General.</p>{/if}
  <ul aria-labelledby="keys-{group}">
    {#each ACTIONS.filter((a) => a.group === group) as a (a.id)}
      {@const what = tm(a.name)}
      <li data-action={a.id}>
        <span id="key-{a.id}">{what}</span>
        <span class="keys">
          {#each now[a.id].length ? now[a.id] : [''] as k, n}<button
              type="button"
              class:waiting={waits(a.id, n)}
              aria-pressed={waits(a.id, n)}
              aria-label="{what}: {k ? shownKeys(k) : 'No key'}"
              onclick={() => start(a, n)}
              onkeydown={(e) => press(e, a, n)}
              onkeyup={(e) => {
                if (e.key === ' ' && waits(a.id, n)) e.preventDefault();
              }}
              onblur={() => {
                if (waits(a.id, n)) waiting = null;
              }}
            >
              {waits(a.id, n) ? 'Press a key' : k ? shownKeys(k) : 'No key'}
            </button>{/each}
        </span>
        <span class="more">
          {#if now[a.id].length}<button type="button" class="link" aria-describedby="key-{a.id}" onclick={() => off(a)}>
              Switch off
            </button>{/if}{#if own[a.id]}<button
              type="button"
              class="link"
              aria-describedby="key-{a.id}"
              onclick={() => reset(a)}
            >
              Usual key
            </button>{/if}
        </span>
        {#if wrong?.id === a.id}<span class="wrong" role="alert">{wrong.text}</span>{/if}
      </li>
    {/each}
  </ul>
{/each}
{#if Object.keys(own).length}<p>
    <button
      type="button"
      disabled={busy}
      onclick={() => {
        waiting = null;
        wrong = null;
        store({});
      }}
    >
      All usual keys again
    </button>
  </p>{/if}

<style>
  h3 {
    font-size: 15px;
    margin: 18px 0 2px;
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    font-size: 14px;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 190px) minmax(0, 170px);
    gap: 2px 12px;
    align-items: center;
    padding: 4px 0;
    border-bottom: 1px solid var(--edge);
  }
  .keys,
  .more {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
  }
  .keys button {
    min-width: 44px;
    padding: 3px 9px;
    font-weight: 600;
  }
  .waiting {
    background: var(--choose);
  }
  .wrong {
    grid-column: 1 / -1;
    color: var(--error);
  }
  @container screen (max-width: 700px) {
    li {
      grid-template-columns: minmax(0, 1fr) auto;
    }
    .more {
      grid-column: 1 / -1;
    }
  }
</style>
