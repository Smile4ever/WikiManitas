<script>
  import { sourceLanguages } from './sourcelanguages.js';
  /** The language to translate from: one of the largest Wikipedias, or any other code. */
  let { value = $bindable(), wiki = '', label } = $props();
  const options = $derived(sourceLanguages(wiki));
  let typed = $state(false);
  // An idea can fill in a language that is not in the list.
  const other = $derived(typed || (!!value && !options.some((x) => x[0] === value)));
  function choose(e) {
    typed = e.currentTarget.value === '+';
    value = typed ? '' : e.currentTarget.value;
  }
</script>

<label>
  {label}<select value={other ? '+' : value} onchange={choose}>
    {#each options as [code, name]}<option value={code} lang={code}>{name}</option>{/each}<option value="+">
      Another language
    </option>
  </select>
</label>
{#if other}<label>
    Language code<input bind:value placeholder="cs" autocomplete="off" spellcheck="false" maxlength="12" />
  </label>{/if}
