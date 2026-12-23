<script>
  import { nl, vb } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import { stand, zeg, doe, voerUit } from './stand.svelte.js';
  import { open, staatOpen } from './tabs.svelte.js';
  import { paginadiff } from './paginadiff.js';
  import Hulpbalk from './Hulpbalk.svelte';
  import Verschil from './Verschil.svelte';
  let { tab } = $props();
  const TALEN = [['en', 'Engels'], ['de', 'Duits'], ['fr', 'Frans'], ['es', 'Spaans'], ['it', 'Italiaans']];
  const SNEL = ['Zoek betrouwbare bronnen over dit onderwerp.', 'Schrijf een eerste versie op basis van de bronnen.', 'Welke informatie ontbreekt nog?', 'Maak de tekst zakelijker en korter.'];
  let a = $state(null);
  let lijst = $state([]);
  let titel = $state('');
  let laden = $state(false);
  let zekerWeg = $state(null);
  let deel = $state(untrack(() => tab.s.deel ?? 'chat'));
  let vraag = $state(untrack(() => tab.s.vraag ?? ''));
  let bekeken = $state(null);
  let zekerOver = $state(false);
  let voorbeeld = $state('');
  let controle = $state([]);
  let bronUrl = $state('');
  let vert = $state({ invoer: '', taal: 'en' });
  let kladblok = $state(true);
  let samenvatting = $state('');
  let eigenSam = $state(false);
  let bezig = $state(false);
  let veld = $state();
  let balk = $state();
  let gesprek = $state();
  $effect(() => { const [d, v] = [deel, vraag]; untrack(() => { if (tab.s.id) tab.s = { id: tab.s.id, deel: d, vraag: v }; }); });

  async function laad() {
    if (!tab.s.id) { a = null; lijst = (await doe('artikelen')) ?? []; if (tab.s.titel) { const t = tab.s.titel; tab.s = {}; await begin(t); } return; }
    try { a = await invoke('artikel', { id: tab.s.id }); tab.naam = a.titel; bewaard = beeld(); }
    catch { tab.s = {}; await laad(); return; }
    await tick(); gesprek?.scrollTo(0, gesprek.scrollHeight);
  }
  onMount(() => { laad(); });
  async function begin(t, d = 'chat') {
    laden = true;
    const id = await doe('artikel_nieuw', { titel: t });
    laden = false;
    if (!id || staatOpen(id, tab.id)) return;
    deel = d; tab.s = { id, deel: d, vraag: '' };
    await laad();
    if (d === 'zelf') { deel = 'bronnen'; await tick(); veld?.focus(); }
  }
  async function weg(id) {
    if (zekerWeg !== id) { zekerWeg = id; return; }
    zekerWeg = null; await doe('artikel_weg', { id }); await laad();
  }

  // Bewaren gebeurt vanzelf; ook bij wisselen van tabblad.
  let bewaard = '';
  const beeld = () => (a ? JSON.stringify([a.titel, a.tekst, a.nagekeken]) : '');
  async function bewaar() {
    const nu = beeld();
    if (!a || nu === bewaard) return;
    bewaard = nu;
    await invoke('artikel_bewaar', { id: a.id, titel: a.titel, tekst: a.tekst, nagekeken: a.nagekeken }).catch((e) => zeg(e, true));
  }
  $effect(() => { beeld(); const h = setTimeout(bewaar, 400); return () => clearTimeout(h); });
  onDestroy(() => { bewaar(); });
  $effect(() => {
    if (!a) return;
    const [t, n] = [a.tekst, a.titel];
    let oud = false;
    const h = setTimeout(() => invoke('artikel_controle', { titel: n, tekst: t }).then((r) => { if (!oud) controle = r; }, () => {}), 350);
    return () => { oud = true; clearTimeout(h); };
  });
  // Elke wijziging maakt de controle ongedaan.
  const gewijzigd = () => { if (a.nagekeken) a.nagekeken = false; };
  let vorigeTekst = null;
  $effect(() => { const t = a?.tekst ?? null; untrack(() => { if (vorigeTekst !== null && t !== null && t !== vorigeTekst && a.nagekeken) gewijzigd(); vorigeTekst = t; }); });

  async function stuur(tekst = vraag) {
    if (stand.bezig || !tekst.trim()) return;
    await bewaar();
    if (await voerUit('artikel_chat', { id: a.id, vraag: tekst }, true)) {
      vraag = '';
      const n = await doe('artikel', { id: a.id });
      if (n) { a.berichten = n.berichten; const b = n.berichten.at(-1); if (b?.voorstel) bekijk(b); }
    }
    await tick(); gesprek?.scrollTo(0, gesprek.scrollHeight);
  }
  function bekijk(b) { bekeken = b; zekerOver = false; voorbeeld = ''; }
  async function besluit(b, over) {
    await bewaar();
    // Je typte verder sinds het voorstel: dan vraagt overnemen een tweede klik.
    if (over && b.basis !== a.tekst && !zekerOver) { zekerOver = true; return; }
    await doe('artikel_voorstel', { id: a.id, bericht: b.id, over });
    bekeken = null; zekerOver = false;
    if (over) vorigeTekst = null;
    await laad();
  }
  async function bron(url) {
    bezig = true;
    const r = await doe('artikel_bron', { id: a.id, url });
    bezig = false;
    if (!r) return false;
    zeg(r);
    const n = await doe('artikel', { id: a.id });
    if (n) a.bronnen = n.bronnen;
    return true;
  }
  const heeft = (url) => a.bronnen.some((b) => b.url === url);
  async function bronWeg(nr) {
    await bewaar();
    if ((await invoke('artikel_bron_weg', { id: a.id, nr }).then(() => true, (e) => zeg(e, true)))) a.bronnen = a.bronnen.filter((b) => b.nr !== nr);
  }
  async function voetnoot(nr) {
    bekeken = null; voorbeeld = '';
    await tick();
    const r = await doe('artikel_voetnoot', { id: a.id, nr, tekst: a.tekst });
    if (r) balk.voegIn(r);
  }
  async function vertaling(e) {
    e.preventDefault();
    if (stand.bezig) return;
    stand.bezig = true; stand.voortgang = null;
    let id;
    try { id = await invoke('vertaal_nieuw', { invoer: vert.invoer, taal: vert.taal, artikel: a.id }); zeg(''); } catch (x) { zeg(x, true); }
    stand.bezig = false; stand.voortgang = null;
    if (id) { await bewaar(); open('vertaling', { id }); }
  }
  async function zetIn(v) {
    await bewaar();
    const r = await doe('artikel_vertaling', { id: a.id, vertaling: v.id });
    if (r) { vorigeTekst = null; await laad(); zeg(r); }
  }
  async function opzet() { const r = await doe('artikel_opzet', { titel: a.titel, tekst: a.tekst }); if (r) a.tekst = r; }
  async function toonVoorbeeld() {
    if (voorbeeld) { voorbeeld = ''; return; }
    bekeken = null; bezig = true;
    const r = await doe('artikel_voorbeeld', { titel: a.titel, tekst: a.tekst });
    bezig = false;
    if (r) voorbeeld = `<style>body{font:15px/1.6 sans-serif;color:#202122;background:#fff;margin:16px;overflow-wrap:anywhere}a{color:#36c;text-decoration:none;pointer-events:none}a.new{color:#d73333}img{max-width:100%;height:auto}table{border-collapse:collapse}td,th{border:1px solid #a2a9b1;padding:4px 8px}.reference{font-size:.75em}</style>${r.replace(/(src(?:set)?=")\/\//g, '$1https://')}`;
  }
  const doel = $derived(!a ? '' : kladblok ? nl(`Gebruiker:${a.account}/${a.titel}`) : a.titel);
  const uitVertaling = $derived(a?.tekst.match(/\{\{Bronvermelding anderstalige Wikipedia\|taal=([^|}]+)\|titel=([^|}]+)/));
  // Samenvattingen komen op Wikipedia en blijven dus Nederlands.
  $effect(() => {
    if (!a || eigenSam) return;
    samenvatting = [nl('nieuw artikel'), uitVertaling ? nl(`deels vertaald vanaf [[:${uitVertaling[1]}:${uitVertaling[2]}]]`) : '', a.ai ? nl(`met hulp van AI, ${a.nagekeken ? 'volledig nagekeken' : 'nog niet volledig nagekeken'}`) : ''].filter(Boolean).join('; ');
  });
  async function plaats() {
    bezig = true;
    await bewaar();
    const r = await doe('artikel_plaatsen', { id: a.id, kladblok, samenvatting });
    bezig = false;
    if (r) { zeg(r); const n = await doe('artikel', { id: a.id }); if (n) a.geplaatst = n.geplaatst; }
  }
  const rijen = $derived(bekeken ? paginadiff(a.tekst, bekeken.voorstel) : []);
</script>

{#if a}
  <main>
    <div class="links">
      <div class="kop">
        <input class="titel" aria-label="Titel van het artikel" bind:value={a.titel} oninput={() => (tab.naam = a.titel || 'Nieuw artikel')} />
        <button onclick={opzet}>Opzet invoegen</button>
        <button aria-pressed={!!voorbeeld} disabled={bezig || !a.tekst.trim()} onclick={toonVoorbeeld}>{voorbeeld ? 'Verder schrijven' : 'Voorbeeld'}</button>
      </div>
      {#if a.bestaat && !a.geplaatst[a.titel]}<p class="blok letop">Er bestaat al een artikel met deze titel. <button class="link" onclick={() => doe('open_wiki', { titel: a.titel })}>Bekijken</button></p>{/if}
      {#if bekeken}
        <div class="voorstel">
          <p class="rij"><strong>Voorstel van de AI</strong><span class="ruimte"></span>
            <button class="hoofd" onclick={() => besluit(bekeken, true)}>{zekerOver ? 'Toch overnemen, mijn latere wijzigingen vervallen' : 'Overnemen'}</button><button onclick={() => besluit(bekeken, false)}>Niet overnemen</button><button onclick={() => (bekeken = null)}>Later beslissen</button></p>
          {#if bekeken.meldingen.length}<ul class="blok letop">{#each bekeken.meldingen as m}<li>{vb(m)}</li>{/each}</ul>{/if}
          <Verschil {rijen} />
        </div>
      {:else if voorbeeld}<iframe title="Voorbeeld van {a.titel}" sandbox="" srcdoc={voorbeeld}></iframe>
      {:else}
        <Hulpbalk bind:this={balk} {veld} bind:tekst={a.tekst} bind:samenvatting titel={a.titel} hulp ai={false} />
        <textarea class="mono" bind:this={veld} bind:value={a.tekst} aria-label="Tekst van het artikel" lang="nl" spellcheck="true" placeholder="Schrijf hier in wikitekst, of vraag rechts een voorstel."></textarea>
      {/if}
      {#if !bekeken && controle.length}<ul class="aandacht">{#each controle as m}<li>{vb(m)}</li>{/each}</ul>{/if}
    </div>

    <aside>
      <div class="stappen" role="group" aria-label="Hulpmiddelen">
        {#each [['chat', 'AI-chat'], ['bronnen', `Bronnen (${a.bronnen.length})`], ['vertaling', 'Vertaling']] as [k, n]}<button aria-current={deel === k ? 'true' : undefined} onclick={() => (deel = k)}>{n}</button>{/each}
      </div>
      {#if deel === 'chat'}
        <div class="gesprek" bind:this={gesprek}>
          <p class="zacht">Nlwiki heeft geen overeenstemming over AI-teksten: een artikel dat ermee geschreven is, kan verwijderd worden. De AI gebruikt alleen je bronnen. Kijk alles na en herschrijf waar nodig.</p>
          {#each a.berichten as b (b.id)}
            <div class="bericht" class:ik={b.rol === 'ik'}>
              <p class="tekst">{b.tekst}</p>
              {#if b.bronnen.length}<ul>{#each b.bronnen as x}<li><strong>{x.titel || x.url}</strong> {x.waarom}<br /><span class="zacht adres">{x.url}</span><br />{#if heeft(x.url)}<span class="zacht">Toegevoegd</span>{:else}<button class="klein" disabled={bezig} onclick={() => bron(x.url)}>Als bron toevoegen</button>{/if}</li>{/each}</ul>{/if}
              {#if b.voorstel}<p><button class="klein" aria-pressed={bekeken?.id === b.id} onclick={() => bekijk(b)}>Voorstel bekijken</button></p>
              {:else if b.status}<p class="zacht">{b.status === 'overgenomen' ? 'Overgenomen' : 'Niet overgenomen'}</p>{/if}
            </div>
          {/each}
          {#if !a.berichten.length}<div class="snel">{#each SNEL as t}<button disabled={stand.bezig} onclick={() => stuur(t)}>{t}</button>{/each}</div>{/if}
          {#if stand.bezig}<p class="zacht">AI denkt na</p>{/if}
        </div>
        <form class="invoer" onsubmit={(e) => { e.preventDefault(); stuur(); }}>
          <textarea rows="3" aria-label="Bericht aan de AI" placeholder="Vraag iets, of zeg wat er anders moet" bind:value={vraag} onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); stuur(); } }}></textarea>
          <button class="hoofd" disabled={stand.bezig || !vraag.trim()}>Versturen</button>
        </form>
      {:else if deel === 'bronnen'}
        <div class="gesprek">
          <form onsubmit={async (e) => { e.preventDefault(); if (await bron(bronUrl)) bronUrl = ''; }}>
            <label>Adres van een bron<input bind:value={bronUrl} required placeholder="https://" /></label>
            <p><button disabled={bezig || !bronUrl.trim()}>{bezig ? 'Bron lezen' : 'Toevoegen'}</button></p>
          </form>
          <p class="zacht">De app leest de pagina, zodat de AI ermee kan werken. Zet de cursor in je tekst en klik op Voetnoot om ernaar te verwijzen.</p>
          {#each a.bronnen as b (b.nr)}
            <div class="bron">
              <label>Bron {b.nr}<input aria-label="Titel van bron {b.nr}" bind:value={b.titel} onchange={() => doe('artikel_bron_zet', { id: a.id, nr: b.nr, titel: b.titel, uitgever: b.uitgever })} /></label>
              <label>Uitgever<input aria-label="Uitgever van bron {b.nr}" bind:value={b.uitgever} onchange={() => doe('artikel_bron_zet', { id: a.id, nr: b.nr, titel: b.titel, uitgever: b.uitgever })} /></label>
              <p class="zacht adres">{b.url}{#if !b.tekst}<br />Niet leesbaar voor de AI.{/if}</p>
              <p class="rij"><button class="klein" onclick={() => voetnoot(b.nr)}>Voetnoot</button><button class="klein" onclick={() => bronWeg(b.nr)}>Verwijderen</button></p>
            </div>
          {/each}
        </div>
      {:else}
        <div class="gesprek">
          <form onsubmit={vertaling}>
            <label>Adres of titel van een anderstalig artikel<input bind:value={vert.invoer} required placeholder="https://en.wikipedia.org/wiki/..." /></label>
            <label>Taal, als je een titel geeft<select bind:value={vert.taal}>{#each TALEN as [k, n]}<option value={k}>{n}</option>{/each}</select></label>
            <p><button disabled={stand.bezig || !vert.invoer.trim()}>Vertaling beginnen</button></p>
          </form>
          <p class="zacht">De vertaling opent in een eigen tabblad. Nagekeken secties zet je daarna hier in je tekst, met de verplichte bronvermelding.</p>
          {#each a.vertalingen as v (v.id)}
            <div class="bron"><button class="link" onclick={async () => { await bewaar(); open('vertaling', { id: v.id }, v.bron); }}>{v.bron}</button> ({v.taal})
              <p class="zacht">{v.totaal - v.open} van {v.totaal} secties nagekeken, {v.klaar} klaar om in te voegen.</p>
              <p><button class="klein" disabled={!v.klaar} onclick={() => zetIn(v)}>In het artikel zetten</button></p></div>
          {/each}
        </div>
      {/if}
    </aside>
  </main>
  <footer>
    <label class="vink"><input type="checkbox" bind:checked={a.nagekeken} disabled={!a.tekst.trim()} /> Hele tekst nagekeken met de bronnen</label>
    <label>Plaatsen als<select bind:value={kladblok}><option value={true}>Kladblok</option><option value={false}>Artikel</option></select></label>
    <label class="sam">Bewerkingssamenvatting<input bind:value={samenvatting} oninput={() => (eigenSam = true)} maxlength="480" /></label>
    <button class="hoofd" disabled={bezig || !a.tekst.trim() || !samenvatting.trim() || (!kladblok && !a.nagekeken)} onclick={plaats}>{a.geplaatst[doel] ? 'Bijwerken' : 'Plaatsen'}{stand.inst?.proefmodus ? ' (proef)' : ''}</button>
    {#if a.geplaatst[a.titel]}<button onclick={() => open('wikidata', { tekst: a.titel, rijen: [], toon: 'alles' })}>Koppelen op Wikidata</button>{/if}
    <span class="zacht">Wordt {doel}</span>
  </footer>
{:else if !tab.s.id}
  <section>
    <h2>Nieuw artikel</h2>
    <form onsubmit={(e) => { e.preventDefault(); begin(titel); }}>
      <!-- svelte-ignore a11y_autofocus -->
      <label>Waarover gaat het?<input bind:value={titel} required autofocus placeholder="Titel van het artikel" /></label>
      <p class="rij"><button class="hoofd" disabled={laden || !titel.trim()}>Beginnen met AI-chat</button><button type="button" disabled={laden || !titel.trim()} onclick={() => begin(titel, 'zelf')}>Zelf schrijven</button><button type="button" disabled={laden || !titel.trim()} onclick={() => begin(titel, 'vertaling')}>Vertalen</button></p>
    </form>
    <p class="zacht">Je kunt daarna alles combineren: het komt samen in één tekst.</p>
    {#if lijst.length}
      <h3>Je ontwerpen</h3>
      <ul>{#each lijst as x (x.id)}<li><button class="link" onclick={() => { if (!staatOpen(x.id, tab.id)) { tab.s = { id: x.id }; laad(); } }}>{x.titel}</button> {#if x.geplaatst}<span class="zacht">geplaatst</span>{/if} <button class="klein" onclick={() => weg(x.id)}>{zekerWeg === x.id ? 'Zeker verwijderen' : 'Verwijderen'}</button></li>{/each}</ul>
    {/if}
    <p><button class="link" onclick={() => open('vertaling')}>Losse vertalingen</button></p>
  </section>
{/if}

<style>
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) minmax(290px, 380px); border-top: 1px solid var(--rand); }
  .links { display: flex; flex-direction: column; min-height: 0; padding: 12px 16px; overflow-y: auto; }
  .kop { display: flex; gap: 8px; align-items: center; font-size: 14px; }
  .titel { flex: 1; font-size: 18px; font-weight: 650; min-width: 120px; }
  .links > textarea { flex: 1; min-height: 240px; margin-top: 10px; padding: 10px 13px; resize: none; }
  iframe { flex: 1; min-height: 300px; border: 1px solid var(--rand); border-radius: 7px; background: #fff; margin-top: 10px; }
  .voorstel { margin-top: 10px; }
  .aandacht { margin: 8px 0 0; padding-inline-start: 20px; font-size: 13px; color: var(--zacht); }
  .blok { margin-top: 10px; font-size: 14px; } ul.blok { padding-inline-start: 30px; }
  .rij { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; font-size: 14px; }
  .ruimte { flex: 1; }
  aside { display: flex; flex-direction: column; min-height: 0; border-inline-start: 1px solid var(--rand); font-size: 14px; }
  .stappen { display: flex; gap: 4px; padding: 10px 12px; border-bottom: 1px solid var(--rand); }
  .stappen button { padding: 5px 10px; } .stappen button[aria-current='true'] { background: var(--kies); border-color: var(--accent); font-weight: 600; }
  .gesprek { flex: 1; overflow-y: auto; padding: 10px 12px; }
  .gesprek p { margin-top: 7px; } .gesprek form label { display: block; margin-top: 6px; }
  .bericht { margin-top: 12px; padding: 8px 11px; border: 1px solid var(--rand); border-radius: 7px; }
  .bericht.ik { background: var(--kies); margin-inline-start: 28px; }
  .bericht .tekst { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; }
  .bericht ul { margin: 6px 0 0; padding-inline-start: 18px; } .bericht li + li { margin-top: 7px; }
  .adres { overflow-wrap: anywhere; font-size: 13px; }
  .snel { display: grid; gap: 6px; margin-top: 12px; } .snel button { text-align: start; }
  .invoer { padding: 10px 12px; border-top: 1px solid var(--rand); display: grid; gap: 7px; } .invoer textarea { resize: vertical; } .invoer button { justify-self: end; }
  .bron { margin-top: 12px; padding-top: 10px; border-top: 1px solid var(--rand); } .bron label { display: block; margin-top: 4px; }
  .klein { padding: 1px 9px; font-size: 13px; }
  footer { display: flex; flex-wrap: wrap; gap: 6px 14px; align-items: end; padding: 9px 16px 11px; border-top: 1px solid var(--rand); font-size: 14px; }
  footer .vink { padding-bottom: 7px; } .sam { flex: 1 1 260px; }
  section { overflow-y: auto; flex: 1; padding: 26px; border-top: 1px solid var(--rand); }
  section form { max-width: 560px; } section p { margin-top: 12px; }
  h2 { font-size: 21px; margin-bottom: 12px; } h3 { font-size: 16px; margin-top: 24px; }
  ul { margin: 6px 0; padding-inline-start: 20px; } li { margin-top: 5px; }
  @media (max-width: 900px) { main { grid-template-columns: minmax(0, 1fr) 280px; } }
</style>
