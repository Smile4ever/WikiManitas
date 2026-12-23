<script>
  // Kiest per link naar een doorverwijspagina wat bedoeld is. '' = laten staan, '-' = link weghalen.
  let { links, keuze = $bindable(), vast } = $props();
  let eigen = $state({});
</script>

<fieldset disabled={vast}>
  <legend>Links naar doorverwijspagina's</legend>
  {#each links as l, i}
    <div class="link">
      <p>{l.context}</p>
      <div class="rij">
        <label><span class="verborgen">Bedoelde pagina voor {l.label}, link {i + 1}</span>
          <select aria-label="Bedoelde pagina {i + 1}" value={eigen[i] !== undefined ? '+' : keuze[i]} onchange={(e) => {
            const v = e.target.value;
            if (v === '+') { eigen[i] = ''; keuze[i] = ''; } else { delete eigen[i]; keuze[i] = v; }
          }}>
            <option value="">Laten staan: {l.doel}</option>
            {#each l.keuzes as k}<option value={k.titel}>{k.titel}{k.uitleg && k.uitleg !== k.titel ? `: ${k.uitleg}` : ''}</option>{/each}
            <option value="-">Link weghalen</option>
            <option value="+">Andere pagina</option>
          </select>
        </label>
        {#if eigen[i] !== undefined}<input aria-label="Andere pagina {i + 1}" placeholder="Paginatitel" bind:value={eigen[i]} oninput={() => (keuze[i] = eigen[i].trim())} />{/if}
      </div>
      {#if l.gekozen}<p class="zacht">Voorstel van de AI: {l.gekozen}{l.reden ? `. ${l.reden}` : ''}</p>{/if}
    </div>
  {/each}
</fieldset>

<style>
  fieldset { border: 1px solid var(--rand); border-radius: 7px; background: var(--vlak); padding: 4px 14px 12px; margin: 12px 0 0; min-width: 0; }
  legend { font-weight: 600; font-size: 14px; padding: 0 4px; }
  .link + .link { border-top: 1px solid var(--rand); margin-top: 10px; padding-top: 8px; }
  p { font-size: 14px; }
  .rij { display: flex; gap: 8px; margin-top: 5px; }
  label { flex: 1; min-width: 0; }
</style>
