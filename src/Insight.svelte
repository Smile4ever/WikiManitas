<script>
  // Shows for each part how often you approved, adjusted or rejected it.
  let { data, heading = 'Part' } = $props();
  const pct = (r) => {
    const n = r.good + r.adjusted + r.rejected + r.reverted;
    return { n, p: Math.round((100 * r.good) / n) };
  };
</script>

{#if data?.rows.length}
  <div class="scroll">
    <table>
      <thead>
        <tr>
          <th scope="col">{heading}</th><th scope="col">Unchanged</th><th scope="col">Edited</th><th scope="col">
            Rejected
          </th><th scope="col">Reverted</th><th scope="col">Right at once</th>
        </tr>
      </thead>
      <tbody>
        {#each data.rows as r}{@const x = pct(r)}
          <tr class:weak={x.n >= 5 && x.p < 50}>
            <th scope="row">{r.name}</th><td>{r.good}</td><td>{r.adjusted}</td><td>{r.rejected}</td><td>
              {r.reverted}
            </td><td>{x.p}%{x.n >= 5 && x.p < 50 ? ', check' : ''}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <p class="muted">
    A page counts for every part that changed something in it. A rejection may therefore be due to another part.
  </p>
  {#if data.rejections.length}
    <h3>Reasons for rejecting</h3>
    <ul>
      {#each data.rejections as [t, r]}<li><strong>{t}</strong>: {r}</li>{/each}
    </ul>
  {/if}
{:else}
  <p class="muted">No reviews yet. Approve or reject some proposals to see here what works well.</p>
{/if}

<style>
  table {
    border-collapse: collapse;
    background: var(--surface);
    font-size: 14px;
    max-width: 980px;
    width: 100%;
  }
  th,
  td {
    text-align: start;
    padding: 6px 10px;
    border: 1px solid var(--edge);
    font-variant-numeric: tabular-nums;
  }
  tbody th {
    font-weight: 400;
    overflow-wrap: anywhere;
  }
  .scroll {
    overflow-x: auto;
  }
  .weak {
    background: var(--warning);
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  h3 {
    font-size: 15px;
    margin: 18px 0 4px;
  }
  ul {
    margin: 0;
    padding-inline-start: 20px;
  }
</style>
