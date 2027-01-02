<script>
  import { meaning } from './diff.js';
  // Choose what is meant for each link to a disambiguation page. '' = leave it, '-' = remove the link.
  let { links, choice = $bindable(), fixed } = $props();
  let own = $state({});
</script>

<fieldset disabled={fixed}>
  <legend>Links to disambiguation pages</legend>
  {#each links as l, i}
    <div class="link">
      <p>{l.context}</p>
      <div class="row">
        <label>
          <span class="hidden">Intended page for {l.label}, link {i + 1}</span>
          <select
            aria-label="Intended page {i + 1}"
            value={own[i] !== undefined ? '+' : choice[i]}
            onchange={(e) => {
              const v = e.currentTarget.value;
              if (v === '+') {
                own[i] = '';
                choice[i] = '';
              } else {
                delete own[i];
                choice[i] = v;
              }
            }}
          >
            <option value="">Leave as is: {l.target}</option>
            {#each l.choices as k}<option value={k.title}>{meaning(k)}</option>{/each}
            <option value="-">Remove link</option>
            <option value="+">Other page</option>
          </select>
        </label>
        {#if own[i] !== undefined}<input
            aria-label="Other page {i + 1}"
            placeholder="Page title"
            bind:value={own[i]}
            oninput={() => (choice[i] = own[i].trim())}
          />{/if}
      </div>
      {#if l.chosen}<p class="muted">AI proposal: {l.chosen}{l.reason ? `. ${l.reason}` : ''}</p>{/if}
    </div>
  {/each}
</fieldset>

<style>
  fieldset {
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--surface);
    padding: 4px 14px 12px;
    margin: 12px 0 0;
    min-width: 0;
  }
  legend {
    font-weight: 600;
    font-size: 14px;
    padding: 0 4px;
  }
  .link + .link {
    border-top: 1px solid var(--edge);
    margin-top: 10px;
    padding-top: 8px;
  }
  p {
    font-size: 14px;
  }
  .row {
    display: flex;
    gap: 8px;
    margin-top: 5px;
  }
  label {
    flex: 1;
    min-width: 0;
  }
</style>
