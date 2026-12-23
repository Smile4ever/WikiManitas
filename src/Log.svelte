<script>
  import { LOCALE } from './i18n.js';
  import { call, shared, say } from './shared.svelte.js';
  import Confirm from './Confirm.svelte';
  let find = $state('');
  let rows = $state([]);
  const KIND = { page: 'Edit', sentence: 'Outdated sentence', vandalism: 'Vandalism', translation: 'New article', wikidata: 'Wikidata' };
  const load = async () => (rows = (await call('log', { find })) ?? []);
  $effect(() => { find; const h = setTimeout(load, 150); return () => clearTimeout(h); });
  async function back(r) {
    const m = r.kind === 'vandalism' ? await call('vandal_undo', { wiki: r.wiki, rev: r.id }) : await call(r.kind === 'wikidata' ? 'wd_revert' : r.kind === 'sentence' ? 'sentence_revert' : 'page_revert', { id: r.id });
    if (m) say(m);
    await load();
  }
</script>

<section>
  <h2>Log</h2>
  <p class="muted">Everything you published from this app. Edits by IABot and messages on talk pages are not included.</p>
  <label>Search in title or summary<input bind:value={find} /></label>
  {#if rows.length}
    <table><thead><tr><th scope="col">Time</th><th scope="col">Page</th><th scope="col">Summary</th><th scope="col">Type</th><th scope="col"><span class="hidden">Actions</span></th></tr></thead><tbody>
      {#each rows as r (r.kind + r.wiki + r.id)}<tr>
        <td class="time">{new Date(r.time).toLocaleString(LOCALE, { dateStyle: 'short', timeStyle: 'short' })}</td>
        <td><button class="link" data-page={/^Q\d+$/.test(r.title) ? undefined : r.title} data-wiki={r.wiki} onclick={() => (/^Q\d+$/.test(r.title) ? call('open_source', { language: '', rev: 0, wikidata: r.title }) : call('open_wiki', { wiki: r.wiki, title: r.title, diff: r.rev || null }))}>{r.title}</button>{#if r.wiki} <span class="muted">{r.wiki}</span>{/if}</td><td>{r.summary}</td><td>{KIND[r.kind]}</td>
        <td>{#if r.reverted}Reverted{:else if ['page', 'sentence', 'wikidata', 'vandalism'].includes(r.kind) && r.rev}<Confirm label="Revert" yes={'Yes, revert'} disabled={shared.inst?.testmode} action={() => back(r)} />{/if}</td>
      </tr>{/each}
    </tbody></table>
    {#if rows.length === 500}<p class="muted">Only the latest 500. Search to find older ones.</p>{/if}
  {:else}<p>{find ? 'Nothing found.' : 'You have not published anything yet.'}</p>{/if}
</section>

<style>
  section { overflow-y: auto; flex: 1; padding: 18px 26px; border-top: 1px solid var(--edge); font-size: 14px; }
  h2 { font-size: 21px; }
  label { display: block; max-width: 420px; margin: 12px 0; }
  table { border-collapse: collapse; width: 100%; }
  th, td { text-align: start; vertical-align: top; padding: 6px 12px 6px 0; border-bottom: 1px solid var(--edge); overflow-wrap: anywhere; }
  th, td:nth-child(4) { white-space: nowrap; }
  .time { white-space: nowrap; font-variant-numeric: tabular-nums; }
  td:last-child { white-space: nowrap; }
</style>
