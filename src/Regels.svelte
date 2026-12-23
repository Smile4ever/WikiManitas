<script>
  import { vb } from './i18n.js';
  import { onMount } from 'svelte';
  import { doe, zeg } from './stand.svelte.js';
  import { diff } from './diff.js';
  import RegelRij from './RegelRij.svelte';
  let { config = $bindable(), vies, wiki = '' } = $props();
  let fixes = $state([]);
  let test = $state({ titel: 'Voorbeeld', tekst: '', uit: null });
  onMount(async () => { typoInfo(); fixes = ((await doe('fixes')) ?? []).filter((f) => !wiki || f.overal); });

  const lijst = (veld) => ({ get v() { return config[veld].join('\n'); }, set v(s) { config[veld] = s.split('\n'); vies(); } });
  const erbij = lijst('cat_erbij'), weg = lijst('cat_weg'), vervang = lijst('cat_vervang'), bestanden = lijst('bestanden'), mijden = lijst('sla_sjablonen_over'), dpAlleen = lijst('dp_alleen');
  const ACTIES = [['param_vul', 'Parameter invullen als die leeg is'], ['param_zet', 'Parameter altijd instellen'], ['param_hernoem', 'Parameter hernoemen'], ['param_weg', 'Parameter verwijderen'], ['hernoem', 'Sjabloon hernoemen'], ['verwijder', 'Sjabloon verwijderen']];
  let typo = $state(null);
  let laden = $state(false);
  async function typoInfo() { typo = config.typo_pagina.trim() ? await doe('typo_info', { wiki, titel: config.typo_pagina }) : null; }
  async function typoLaden() { laden = true; const r = await doe('typo_laden', { wiki, titel: config.typo_pagina }); if (r) zeg(r); laden = false; await typoInfo(); }
  const nieuw = () => { config.regels.push({ zoek: '', door: '', regex: false, hoofdletters: true, aan: true, klein: false, notitie: '', als_bevat: '', als_niet_bevat: '', in_sjabloon: '', herhaal: 1, sub: [] }); vies(); };
  const schuif = (i, d) => { const [r] = config.regels.splice(i, 1); config.regels.splice(i + d, 0, r); vies(); };
  function fix(id, aan) { config.fixes = aan ? [...config.fixes, id] : config.fixes.filter((x) => x !== id); vies(); }
  async function probeer() {
    test.uit = (await doe('proef', { wiki, config: $state.snapshot(config), titel: test.titel, tekst: test.tekst })) ?? null;
  }
  async function bestand(e) {
    const f = e.target.files[0]; e.target.value = '';
    if (!f) return;
    const r = await doe('importeer', { tekst: await f.text() });
    if (!r) return;
    if (r.config) { config = r.config; zeg(`Taak '${r.naam}' ingelezen. Klik op Opslaan om ze te bewaren.`); }
    else { config.regels.push(...r.regels); zeg(`${r.regels.length} regels ingelezen.${r.geavanceerd ? ' De geavanceerde regels uit dit bestand zijn niet overgenomen; maak die opnieuw onder Meer.' : ''} Klik op Opslaan om ze te bewaren.`); }
    vies();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="form" oninput={vies}>
  <fieldset>
    <legend>Zoeken en vervangen</legend>
    <div>
    {#each config.regels as _, i}
      <RegelRij bind:r={config.regels[i]} nr={String(i + 1)} eerste={i === 0} omhoog={() => schuif(i, -1)} weg={() => { config.regels.splice(i, 1); vies(); }} {vies} />
    {/each}
    </div>
    <p class="rij">
      <button type="button" onclick={nieuw}>Regel toevoegen</button>
      <label class="bestand">Regels of taak importeren<input type="file" accept=".xml,.json,.txt" onchange={bestand} /></label>
    </p>
    <p class="zacht">Regex kent $1, {'${naam}'} en %%title%%. Je kunt een AWB-instellingenbestand of een lijst met &lt;Typo&gt;-regels importeren. Een kleine regel is op zichzelf geen reden om een pagina te bewerken.</p>
    <label class="vink"><input type="checkbox" bind:checked={config.beschermen} /> Sjablonen, voetnoten, linkdoelen, bestanden, citaten en URL's niet aanraken</label>
  </fieldset>

  <fieldset>
    <legend>Spellinglijst</legend>
    <label>Wikipagina met &lt;Typo&gt;-regels<input bind:value={config.typo_pagina} onchange={typoInfo} placeholder="Leeg laten om geen lijst te gebruiken" /></label>
    {#if config.typo_pagina.trim()}
      <p class="rij"><button type="button" disabled={laden} onclick={typoLaden}>{typo ? 'Bijwerken' : 'Laden'}</button> <span class="zacht">{typo ? `${typo[0]} regels, bijgewerkt op ${typo[1]}.` : 'Nog niet geladen.'}</span></p>
    {/if}
  </fieldset>

  <fieldset>
    <legend>Doorverwijspagina's</legend>
    <label class="vink"><input type="checkbox" bind:checked={config.dp} /> Links naar doorverwijspagina's laten oplossen</label>
    {#if config.dp}
      <label class="vink"><input type="checkbox" bind:checked={config.dp_ai} /> Laat de AI per link een keuze voorstellen</label>
      <label>Alleen deze doorverwijspagina's, één per regel<textarea rows="2" bind:value={dpAlleen.v} placeholder="Leeg laten voor allemaal"></textarea></label>
      <p class="zacht">Je kiest bij het beoordelen zelf de juiste pagina. Haal bij stap 1 pagina's op met "Links naar een pagina" om één doorverwijspagina af te werken.</p>
    {/if}
  </fieldset>

  <fieldset>
    <legend>Vaste correcties</legend>
    {#each fixes as f}
      <label class="vink"><input type="checkbox" checked={config.fixes.includes(f.id)} onchange={(e) => fix(f.id, e.target.checked)} /> {vb(f.naam)}{f.cosmetisch ? ' (cosmetisch)' : ''}</label>
    {/each}
    {#if !wiki}<label class="vink"><input type="checkbox" bind:checked={config.dode_links} /> Dode links in {'{{Citeer web}}'} aanvullen met een archieflink (trager)</label>
    <label class="vink"><input type="checkbox" bind:checked={config.dode_links_kaal} /> Dode gewone externe links vervangen door een archieflink (trager)</label>
    {:else}<p class="zacht">Correcties voor Nederlandse tekst en sjablonen staan hier niet, want dit is {wiki}. Voor dode links kun je er IABot gebruiken.</p>{/if}
  </fieldset>

  <fieldset>
    <legend>AI-opdracht</legend>
    <label>Wat moet de AI op elke pagina doen?<textarea rows="3" bind:value={config.ai_opdracht} placeholder="Leeg laten om geen AI te gebruiken"></textarea></label>
    <label class="vink"><input type="checkbox" bind:checked={config.ai_leren} /> Laat de AI leren uit wat ik in deze taak afkeurde of aanpaste</label>
    <p class="zacht">De AI geeft losse vervangingen terug. Je ziet elke wijziging voor ze wordt opgeslagen.</p>
  </fieldset>

  <fieldset>
    <legend>Sjablonen en bestanden</legend>
    {#each config.sjablonen as a, i}
      <div class="sjabloon">
        <label>Actie<select bind:value={a.actie} onchange={vies} aria-label="Sjabloonactie {i + 1}">{#each ACTIES as [k, n]}<option value={k}>{n}</option>{/each}</select></label>
        <label>Sjabloon<input bind:value={a.sjabloon} aria-label="Sjabloon {i + 1}" /></label>
        {#if a.actie.startsWith('param')}<label>Parameter<input bind:value={a.param} aria-label="Parameter {i + 1}" /></label>{/if}
        {#if !['param_weg', 'verwijder'].includes(a.actie)}<label>{a.actie.includes('hernoem') ? 'Nieuwe naam' : 'Waarde'}<input bind:value={a.waarde} aria-label="Waarde {i + 1}" /></label>{/if}
        <button type="button" onclick={() => { config.sjablonen.splice(i, 1); vies(); }} aria-label="Sjabloonactie {i + 1} verwijderen">×</button>
      </div>
    {/each}
    <p><button type="button" onclick={() => { config.sjablonen.push({ actie: 'param_vul', sjabloon: '', param: '', waarde: '' }); vies(); }}>Sjabloonactie toevoegen</button></p>
    <p class="zacht">Als waarde kun je gegevens van Wikidata gebruiken: %%wikidata:P569%% met link, %%wikidata:P569:tekst%% zonder link. Weet Wikidata niets, dan vervalt de actie voor die pagina.</p>
    <label>Bestanden vervangen, per regel "Oud.jpg &gt; Nieuw.jpg"<textarea rows="2" bind:value={bestanden.v}></textarea></label>
    <p class="zacht">Laat het deel na &gt; leeg om een bestand te verwijderen.</p>
  </fieldset>

  <fieldset>
    <legend>Categorieën en vaste tekst</legend>
    <div class="twee">
      <label>Toevoegen, één per regel<textarea rows="2" bind:value={erbij.v}></textarea></label>
      <label>Verwijderen, één per regel<textarea rows="2" bind:value={weg.v}></textarea></label>
    </div>
    <label>Vervangen, per regel "Oud &gt; Nieuw"<textarea rows="2" bind:value={vervang.v}></textarea></label>
    <div class="twee">
      <label>Tekst vooraan<textarea class="mono" rows="2" bind:value={config.vooraan}></textarea></label>
      <label>Tekst achteraan<textarea class="mono" rows="2" bind:value={config.achteraan}></textarea></label>
    </div>
  </fieldset>

  <fieldset>
    <legend>Pagina's overslaan</legend>
    <div class="twee">
      <label>Alleen als de pagina dit bevat<input class="mono" bind:value={config.moet_bevatten} /></label>
      <label>Niet als de pagina dit bevat<input class="mono" bind:value={config.mag_niet_bevatten} /></label>
    </div>
    <label class="vink"><input type="checkbox" bind:checked={config.voorwaarde_regex} /> Dit zijn reguliere expressies</label>
    <label>Met een van deze sjablonen, één per regel<textarea rows="3" bind:value={mijden.v}></textarea></label>
    <div class="drie">
      <label>Door iemand anders bewerkt in de laatste uren<input type="number" min="0" max="8760" bind:value={config.recent_uren} /></label>
      <label>Korter dan (tekens)<input type="number" min="0" bind:value={config.min_tekens} /></label>
      <label>Langer dan (tekens)<input type="number" min="0" bind:value={config.max_tekens} /></label>
    </div>
    <p class="zacht">Nul betekent geen grens.</p>
    <label class="vink"><input type="checkbox" bind:checked={config.doorverwijzingen_overslaan} /> Doorverwijzingen overslaan</label>
    <label class="vink"><input type="checkbox" bind:checked={config.alleen_klein_overslaan} /> Overslaan als er alleen kleine of cosmetische wijzigingen zijn</label>
  </fieldset>

  <fieldset>
    <legend>Samenvatting</legend>
    <label>Bewerkingssamenvatting<input bind:value={config.samenvatting} placeholder="%%acties%%" /></label>
    <p class="zacht">%%acties%% wordt de lijst met uitgevoerde wijzigingen.</p>
    <label class="vink"><input type="checkbox" bind:checked={config.kleine_wijziging} /> Als kleine wijziging markeren</label>
  </fieldset>
</div>

<div class="form">
  <fieldset>
    <legend>Regels uitproberen</legend>
    <label>Paginatitel<input bind:value={test.titel} /></label>
    <label>Voorbeeldtekst<textarea class="mono" rows="4" bind:value={test.tekst}></textarea></label>
    <p><button type="button" onclick={probeer} disabled={!test.tekst}>Uitproberen</button></p>
    {#if test.uit}
      <p class="blok mono uit">{#each diff(test.tekst, test.uit.tekst).nieuw as s}{#if s.w}<ins>{s.t}</ins>{:else}{s.t}{/if}{/each}</p>
      <p>{test.uit.overslaan ? `Zou worden overgeslagen: ${test.uit.overslaan}.` : test.uit.acties.length ? test.uit.samenvatting : 'Geen wijziging.'}</p>
      {#each test.uit.meldingen as m}<p class="fout">{vb(m)}</p>{/each}
    {/if}
    <p class="zacht">Dode links, doorverwijspagina's en de AI-opdracht doen hier niet mee.</p>
  </fieldset>
</div>

<style>
  .form { padding: 0 20px; max-width: 1040px; }
  fieldset { border: 0; border-bottom: 1px solid var(--rand); padding: 14px 0 18px; margin: 0; min-width: 0; }
  legend { font-weight: 650; font-size: 16px; padding: 0; float: left; width: 100%; margin-bottom: 6px; }
  legend + * { clear: both; }
  label { display: block; margin-top: 10px; }
  .vink { display: flex; margin-top: 7px; }
  .twee { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
  p { margin-top: 8px; font-size: 14px; }
  .rij { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; }
  .bestand { margin: 0; display: flex; gap: 8px; align-items: center; }
  .bestand input { width: auto; border: 0; background: none; padding: 0; }
  .drie { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
  .sjabloon { display: flex; gap: 10px; align-items: end; }
  .sjabloon label { flex: 1; min-width: 0; }
  .uit { white-space: pre-wrap; overflow-wrap: anywhere; }
  ins { background: var(--bij); }
</style>
