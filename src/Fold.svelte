<script>
  import { untrack } from 'svelte';
  // A part of a long form that folds. `used` is how many settings in it are in use, or true; what is in use starts unfolded.
  /** @type {{ heading: string, used?: number | boolean, open?: boolean, children: import('svelte').Snippet }} */
  let { heading, used = 0, open = false, children } = $props();
  const begin = untrack(() => open || !!used);
</script>

<details open={begin}>
  <summary>
    <h3>{heading}</h3>
    {#if used}<span class="used">{Number(used) > 1 ? `In use: ${used}` : 'In use'}</span>{/if}
  </summary>
  <div role="group" aria-label={heading}>{@render children()}</div>
</details>

<style>
  details {
    border-bottom: 1px solid var(--edge);
  }
  summary {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 11px 0;
    cursor: pointer;
    list-style: none;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary::before {
    content: '';
    flex: none;
    width: 7px;
    height: 7px;
    margin-inline: 3px 4px;
    border: solid var(--muted);
    border-width: 0 2px 2px 0;
    rotate: -45deg;
  }
  :global([dir='rtl']) summary::before {
    rotate: 135deg;
  }
  details[open] > summary::before {
    rotate: 45deg;
    translate: 0 -2px;
  }
  summary:hover h3 {
    text-decoration: underline;
  }
  h3 {
    font-size: 16px;
    font-weight: 650;
  }
  .used {
    padding: 1px 9px;
    border-radius: 9px;
    background: var(--choose);
    font-size: 13px;
  }
  div {
    padding-block: 0 18px;
    padding-inline: 18px 0;
  }
</style>
