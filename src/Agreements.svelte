<script>
  import { asis } from './i18n.js';
  /** What the AI must keep to on each wiki. `i` are the settings of the screen; they are saved with the others. */
  let { i = $bindable(), home } = $props();
  const wikis = $derived([...new Set([home, ...i.wikis.map((w) => w.host)])]);
  let chosen = $state('');
  const wiki = $derived(wikis.includes(chosen) ? chosen : home);
  function change(text) {
    const { [wiki]: _, ...rest } = i.agreements;
    // In the order of the core, so that going back to what was there is no change.
    i.agreements = Object.fromEntries(
      Object.entries(text.trim() ? { ...rest, [wiki]: text } : rest).sort(([a], [b]) => (a < b ? -1 : 1)),
    );
  }
</script>

<label>
  Wiki<select value={wiki} onchange={(e) => (chosen = e.currentTarget.value)}>
    {#each wikis as h (h)}<option value={h}>{asis(i.agreements[h] ? `${h} ✓` : h)}</option>{/each}
  </select>
</label>
<label>
  Agreements, one per line<textarea
    rows="5"
    maxlength="4000"
    dir="auto"
    value={i.agreements[wiki] ?? ''}
    oninput={(e) => change(e.currentTarget.value)}
    placeholder="For example: Do not link the names of countries."></textarea>
</label>
<p class="muted">The AI gets them with every question about this wiki. It can still make mistakes, so keep checking.</p>
