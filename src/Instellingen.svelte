<script>
  import { LOKAAL, TALEN, vb } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  let { inst, zeg, opgeslagen } = $props();
  let i = $state(untrack(() => $state.snapshot(inst)));
  let cats = $state(untrack(() => inst.categorieen.join('\n')));
  let woorden = $state(untrack(() => inst.woorden.join('\n')));
  let geheim = $state({ anthropic: '', wikipedia: '', wikipedia_hoofd: '' });
  let status = $state({});
  let bezig = $state(false);
  const regels = (s) => s.split('\n').map((x) => x.trim()).filter(Boolean);
  const ververs = async () => (status = await invoke('geheim_status'));
  let claude = $state({ bezig: false, fout: '', s: null });
  async function zoekClaude() {
    claude = { bezig: true, fout: '', s: null };
    try { claude = { bezig: false, fout: '', s: await invoke('claude_status', { pad: i.claude_pad }) }; }
    catch (e) { claude = { bezig: false, fout: String(e), s: null }; }
  }
  let verbruik = $state([]);
  let opslag = $state(null);
  const haalOpslag = async () => (opslag = await invoke('opslag'));
  const getal = (n) => Number(n).toLocaleString(LOKAAL);
  onMount(() => { haalOpslag().catch((e) => zeg(e, true)); invoke('verbruik').then((r) => (verbruik = r)).catch((e) => zeg(e, true)); ververs().catch((e) => zeg(e, true)); zoekClaude(); });

  async function bewaar() {
    for (const naam of ['anthropic', 'wikipedia', 'wikipedia_hoofd'])
      if (geheim[naam]) { await invoke('geheim_zet', { naam, waarde: geheim[naam] }); geheim[naam] = ''; }
    await invoke('bewaar_instellingen', { nieuw: { ...$state.snapshot(i), categorieen: regels(cats), woorden: regels(woorden) } });
    if (i.taal !== inst.taal) return location.reload();
    await Promise.all([ververs(), opgeslagen()]);
  }
  async function doe(f) {
    bezig = true;
    try { zeg(await f()); } catch (e) { zeg(e, true); }
    bezig = false;
  }
  const wis = (naam) => doe(async () => { await invoke('geheim_zet', { naam, waarde: '' }); await ververs(); return 'Gewist.'; });
</script>

{#snippet geheimVeld(naam, label)}
  <label>{label}
    <input type="password" autocomplete="off" bind:value={geheim[naam]} placeholder={status[naam] ? 'Opgeslagen; vul in om te vervangen' : 'Nog niet ingevuld'} />
  </label>
  {#if status[naam]}<p><button type="button" class="link" onclick={() => wis(naam)}>Opgeslagen waarde wissen</button></p>{/if}
{/snippet}

<form onsubmit={(e) => { e.preventDefault(); doe(async () => { await bewaar(); return 'Instellingen opgeslagen.'; }); }}>
  <label>Taal van de app
    <select bind:value={i.taal}><option value="">Taal van het systeem</option>{#each TALEN as [k, n]}<option value={k} lang={k}>{n}</option>{/each}</select>
  </label>
  <fieldset>
    <legend>Publiceren</legend>
    <label class="vink"><input type="checkbox" bind:checked={i.proefmodus} /> Proefmodus: goedgekeurde voorstellen niet publiceren</label>
    <label class="vink"><input type="checkbox" bind:checked={i.botvlag} /> Bewerkingen als botbewerking markeren</label>
    <p class="zacht">Zet dit alleen aan als je bottoestemming ook dit soort bewerkingen dekt.</p>
    <label>Minste aantal seconden tussen twee bewerkingen<input type="number" min="0" max="300" bind:value={i.pauze} required /></label>
    <label class="vink"><input type="checkbox" bind:checked={i.noodrem} /> Stoppen met opslaan bij een nieuw bericht op mijn overlegpagina</label>
    <label class="vink"><input type="checkbox" bind:checked={i.letters} /> Losse letters als sneltoets (G keurt goed, A keurt af)</label>
  </fieldset>
  <fieldset>
    <legend>Botaccount</legend>
    <label>Botgebruikersnaam<input bind:value={i.gebruiker} placeholder="Gebruiker@wikimanitas" autocomplete="off" /></label>
    {@render geheimVeld('wikipedia', 'Botwachtwoord')}
    <p class="zacht">Maak dit aan via Speciaal:BotWachtwoorden, met alleen het recht om bestaande pagina's te bewerken.</p>
    <button type="button" disabled={bezig} onclick={() => doe(async () => { await bewaar(); return invoke('test_wiki'); })}>Opslaan en aanmelding testen</button>
    <label>API-adres<input bind:value={i.api_url} /></label>
  </fieldset>
  <fieldset>
    <legend>Hoofdaccount</legend>
    <p class="zacht">Voor wat je met de hand doet: vandalismebestrijding en losse pagina's. Zonder hoofdaccount gebruikt de app je botaccount, zonder botvlag.</p>
    <label>Gebruikersnaam van het hoofdaccount<input bind:value={i.hoofdgebruiker} placeholder="Gebruiker@wikimanitas" autocomplete="off" /></label>
    {@render geheimVeld('wikipedia_hoofd', 'Botwachtwoord van het hoofdaccount')}
    <p class="zacht">Ook dit maak je via Speciaal:BotWachtwoorden, niet je gewone wachtwoord. Geef het recht om pagina's te bewerken en aan te maken; dat laatste is nodig voor berichten op een nieuwe overlegpagina.</p>
    <button type="button" disabled={bezig || !i.hoofdgebruiker} onclick={() => doe(async () => { await bewaar(); return invoke('test_hoofd'); })}>Opslaan en hoofdaccount testen</button>
    <label>Adres van de risicodienst (Lift Wing)<input bind:value={i.risico_url} required /></label>
    <label>Adres van de zoekdienst van Wikidata<input bind:value={i.wikidata_query} required /></label>
  </fieldset>
  {#if i.wikis.length}
    <fieldset>
      <legend>Andere wiki's</legend>
      <p class="zacht">Je accounts werken op alle wiki's van Wikimedia. Toestemming voor een bot geldt per wiki: vraag ze eerst daar aan.</p>
      {#each i.wikis as w, n (w.host)}<p class="wiki"><strong>{w.host}</strong><label class="vink"><input type="checkbox" bind:checked={w.bot} aria-label="Bot heeft toestemming op {w.host}" /> Mijn bot heeft hier toestemming</label><button type="button" class="link" onclick={() => i.wikis.splice(n, 1)}>Weghalen</button></p>{/each}
    </fieldset>
  {/if}
  <fieldset>
    <legend>Verouderde zinnen</legend>
    <label>Categorieën, één per regel<textarea rows="3" bind:value={cats}></textarea></label>
    <div class="twee">
      <label>Niveaus subcategorieën<input type="number" min="0" max="5" bind:value={i.diepte} required /></label>
      <label>Maximaal aantal artikelen<input type="number" min="1" max="50000" bind:value={i.max_artikelen} required /></label>
    </div>
    <label>Signaalwoorden, één per regel<textarea rows="6" bind:value={woorden}></textarea></label>
    <p class="zacht">Zinnen zoals "zal in 2009" en "anno 2010" vindt de toepassing altijd.</p>
  </fieldset>
  <fieldset>
    <legend>AI</legend>
    <label class="vink"><input type="radio" value="claude_code" bind:group={i.ai_route} /> Claude Code op deze computer, met je eigen aanmelding</label>
    <label class="vink"><input type="radio" value="api" bind:group={i.ai_route} /> Anthropic API, met je eigen sleutel of API-tegoed</label>
    {#if i.ai_route === 'claude_code'}
      <p role="status">
        {#if claude.bezig}<span class="zacht">Claude Code zoeken</span>
        {:else if claude.fout}<span class="fout">{vb(claude.fout)}</span>
        {:else if claude.s?.aangemeld}{claude.s.versie}, aangemeld via {claude.s.methode}.
        {:else if claude.s}<span class="fout">{claude.s.versie} is niet aangemeld. Voer in een terminal uit: claude auth login</span>{/if}
        <button type="button" class="link" onclick={zoekClaude}>Opnieuw controleren</button>
      </p>
      {#if claude.s?.sleutel_in_omgeving}<p class="fout">ANTHROPIC_API_KEY staat in je omgeving. Claude Code gebruikt dan die sleutel in plaats van je abonnement.</p>{/if}
      <label>Pad naar Claude Code<input bind:value={i.claude_pad} placeholder="Leeg laten om automatisch te zoeken" autocomplete="off" onchange={zoekClaude} /></label>
      <label class="vink"><input type="checkbox" bind:checked={i.terugval_api} /> Bij een bereikte limiet verdergaan via de API (betaald of uit je tegoed)</label>
    {/if}
    {#if i.ai_route === 'api' || i.terugval_api}{@render geheimVeld('anthropic', 'Anthropic API-sleutel')}{/if}
    <label>Model<input bind:value={i.model} required /></label>
    <div class="twee">
      <label>Zinnen per ronde<input type="number" min="1" max="100" bind:value={i.per_ronde} required /></label>
      <label>Zoekopdrachten per zin<input type="number" min="0" max="10" bind:value={i.zoekopdrachten} required /></label>
    </div>
    <label class="vink"><input type="checkbox" bind:checked={i.ai_leren} /> Bij verouderde zinnen leren uit wat ik afkeurde of aanpaste</label>
  </fieldset>
  <fieldset>
    <legend>AI-verbruik</legend>
    {#if verbruik.length}
      <p>Deze maand:</p>
      <ul>{#each verbruik as v}<li>{v.route}: {getal(v.tokens)} tokens, {getal(v.zoek)} zoekopdrachten{v.kosten ? `, $${v.kosten.toLocaleString(LOKAAL, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}` : ''}</li>{/each}</ul>
    {:else}<p class="zacht">Deze maand nog geen AI-verbruik.</p>{/if}
    <div class="twee">
      <label>Hoogstens tokens per ronde<input type="number" min="0" step="1000" bind:value={i.max_tokens} required /></label>
      <label>Hoogstens dollar per ronde<input type="number" min="0" step="any" bind:value={i.max_kosten} required /></label>
    </div>
    <p class="zacht">Nul betekent geen grens. De app controleert na elke pagina of zin, dus de laatste kan er net over gaan.</p>
    <div class="twee">
      <label>API-prijs per miljoen tokens invoer ($)<input type="number" min="0" step="any" bind:value={i.prijs_in} required /></label>
      <label>API-prijs per miljoen tokens uitvoer ($)<input type="number" min="0" step="any" bind:value={i.prijs_uit} required /></label>
    </div>
    <p class="zacht">Neem de prijs van je model over van de prijspagina van Anthropic. Claude Code geeft zelf een bedrag door; met een abonnement is dat een omgerekende waarde, geen factuur.</p>
  </fieldset>
  <fieldset>
    <legend>Opslag</legend>
    {#if opslag}<p>De database is {(opslag[0] / 1048576).toLocaleString(LOKAAL, { maximumFractionDigits: 1 })} MB. {opslag[1] ? `${getal(opslag[1])} afgehandelde pagina's van meer dan 30 dagen oud bewaren nog hun volledige tekst.` : 'Er is niets op te ruimen.'}</p>{/if}
    {#if opslag?.[1]}<button type="button" disabled={bezig} onclick={() => doe(async () => { const r = await invoke('opslag_opruimen'); await haalOpslag(); return r; })}>Oude teksten wissen</button>
      <p class="zacht">Het logboek en terugdraaien blijven werken. Je ziet dan alleen het verschil niet meer in de app.</p>{/if}
  </fieldset>
  <p><button class="hoofd" disabled={bezig}>Opslaan</button></p>
</form>

<style>
  .wiki { display: flex; flex-wrap: wrap; gap: 4px 18px; align-items: baseline; }
  form { overflow-y: auto; flex: 1; padding: 8px 26px 30px; border-top: 1px solid var(--rand); }
  form > * { max-width: 640px; }
  fieldset { border: 0; border-bottom: 1px solid var(--rand); padding: 14px 0 20px; margin: 0; }
  legend { font-weight: 650; font-size: 17px; padding: 0; float: left; width: 100%; margin-bottom: 4px; }
  legend + * { clear: both; }
  label { display: block; margin-top: 12px; }
  .vink { display: flex; gap: 9px; align-items: center; }
  .twee { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  p { margin-top: 6px; font-size: 14px; }
  ul { margin: 4px 0; padding-inline-start: 20px; font-size: 14px; }
  form > p { margin-top: 18px; }
  fieldset > button { margin-top: 10px; }
</style>
