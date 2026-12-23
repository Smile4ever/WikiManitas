<script>
  import { LOKAAL } from './i18n.js';
  import { doe, stand, zeg } from './stand.svelte.js';
  let zoek = $state('');
  let rijen = $state([]);
  let zeker = $state('');
  const SOORT = { pagina: 'Bewerking', zin: 'Verouderde zin', vandalisme: 'Vandalisme', vertaling: 'Nieuw artikel', wikidata: 'Wikidata' };
  const laad = async () => (rijen = (await doe('logboek', { zoek })) ?? []);
  $effect(() => { zoek; const h = setTimeout(laad, 150); return () => clearTimeout(h); });
  async function terug(r) {
    const k = r.soort + r.id;
    if (zeker !== k) { zeker = k; return; }
    zeker = '';
    const m = await doe(r.soort === 'wikidata' ? 'wd_terug' : r.soort === 'zin' ? 'zin_terugdraaien' : 'pagina_terugdraaien', { id: r.id });
    if (m) zeg(m);
    await laad();
  }
</script>

<section>
  <h2>Logboek</h2>
  <p class="zacht">Alles wat je vanuit deze app publiceerde. Bewerkingen door IABot en berichten op overlegpagina's staan er niet in.</p>
  <label>Zoeken in titel of samenvatting<input bind:value={zoek} /></label>
  {#if rijen.length}
    <table><thead><tr><th scope="col">Tijd</th><th scope="col">Pagina</th><th scope="col">Samenvatting</th><th scope="col">Soort</th><th scope="col"><span class="verborgen">Acties</span></th></tr></thead><tbody>
      {#each rijen as r (r.soort + r.wiki + r.id)}<tr>
        <td class="tijd">{new Date(r.tijd).toLocaleString(LOKAAL, { dateStyle: 'short', timeStyle: 'short' })}</td>
        <td><button class="link" onclick={() => (/^Q\d+$/.test(r.titel) ? doe('open_bron', { taal: '', rev: 0, wikidata: r.titel }) : doe('open_wiki', { wiki: r.wiki, titel: r.titel, diff: r.rev || null }))}>{r.titel}</button>{#if r.wiki} <span class="zacht">{r.wiki}</span>{/if}</td><td>{r.samenvatting}</td><td>{SOORT[r.soort]}</td>
        <td>{#if r.teruggedraaid}Teruggedraaid{:else if ['pagina', 'zin', 'wikidata'].includes(r.soort) && r.rev}<button disabled={stand.inst?.proefmodus} onclick={() => terug(r)}>{zeker === r.soort + r.id ? 'Zeker terugdraaien' : 'Terugdraaien'}</button>{/if}</td>
      </tr>{/each}
    </tbody></table>
    {#if rijen.length === 500}<p class="zacht">Alleen de nieuwste 500. Zoek om oudere te vinden.</p>{/if}
  {:else}<p>{zoek ? 'Niets gevonden.' : 'Je publiceerde nog niets.'}</p>{/if}
</section>

<style>
  section { overflow-y: auto; flex: 1; padding: 18px 26px; border-top: 1px solid var(--rand); font-size: 14px; }
  h2 { font-size: 21px; }
  label { display: block; max-width: 420px; margin: 12px 0; }
  table { border-collapse: collapse; width: 100%; }
  th, td { text-align: start; vertical-align: top; padding: 6px 12px 6px 0; border-bottom: 1px solid var(--rand); overflow-wrap: anywhere; }
  th, td:nth-child(4) { white-space: nowrap; }
  .tijd { white-space: nowrap; font-variant-numeric: tabular-nums; }
  td:last-child { white-space: nowrap; }
</style>
