<script>
  // Toont per onderdeel hoe vaak je het goedkeurde, aanpaste of afkeurde.
  let { data, kop = 'Onderdeel' } = $props();
  const pct = (r) => { const n = r.goed + r.aangepast + r.afgekeurd + r.teruggedraaid; return { n, p: Math.round((100 * r.goed) / n) }; };
</script>

{#if data?.rijen.length}
  <table>
    <thead><tr><th scope="col">{kop}</th><th scope="col">Ongewijzigd goed</th><th scope="col">Aangepast</th><th scope="col">Afgekeurd</th><th scope="col">Teruggedraaid</th><th scope="col">Meteen goed</th></tr></thead>
    <tbody>{#each data.rijen as r}{@const x = pct(r)}
      <tr class:zwak={x.n >= 5 && x.p < 50}><th scope="row">{r.naam}</th><td>{r.goed}</td><td>{r.aangepast}</td><td>{r.afgekeurd}</td><td>{r.teruggedraaid}</td><td>{x.p}%{x.n >= 5 && x.p < 50 ? ', nakijken' : ''}</td></tr>
    {/each}</tbody>
  </table>
  <p class="zacht">Een pagina telt mee bij elk onderdeel dat er iets aan veranderde. Een afkeuring kan dus door een ander onderdeel komen.</p>
  {#if data.afkeuringen.length}
    <h3>Redenen van afkeuring</h3>
    <ul>{#each data.afkeuringen as [t, r]}<li><strong>{t}</strong>: {r}</li>{/each}</ul>
  {/if}
{:else}
  <p class="zacht">Nog geen beoordelingen. Keur enkele voorstellen goed of af om hier te zien wat goed werkt.</p>
{/if}

<style>
  table { border-collapse: collapse; background: var(--vlak); font-size: 14px; max-width: 980px; width: 100%; }
  th, td { text-align: start; padding: 6px 10px; border: 1px solid var(--rand); font-variant-numeric: tabular-nums; }
  tbody th { font-weight: 400; overflow-wrap: anywhere; }
  .zwak { background: var(--let-op); }
  p { margin-top: 8px; font-size: 14px; }
  h3 { font-size: 15px; margin: 18px 0 4px; }
  ul { margin: 0; padding-inline-start: 20px; }
</style>
