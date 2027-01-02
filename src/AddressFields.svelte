<script>
  // The old and the new web address, for a task that replaces it. What is valid is checked by the core.
  let { change = $bindable(), disabled = false, focus = false } = $props();
</script>

<label>
  Old address<input
    class="mono"
    dir="ltr"
    inputmode="url"
    spellcheck="false"
    placeholder="http://"
    bind:value={change.old}
    required
    {disabled}
    {@attach (el) => {
      if (focus) el.focus();
    }}
  />
</label>
<label>
  New address<input
    class="mono"
    dir="ltr"
    inputmode="url"
    spellcheck="false"
    placeholder="https://"
    bind:value={change.new}
    required
    {disabled}
  />
</label>
<label class="checkrow">
  <input type="checkbox" bind:checked={change.variants} {disabled} /> Also with http or https, with or without www. and with
  or without a slash at the end
</label>
<label class="checkrow">
  <input type="checkbox" bind:checked={change.starts} {disabled} /> Also longer addresses that start with this: what comes
  after it stays
</label>
<p class="muted">Links to a web archive stay as they are.</p>

<style>
  label {
    margin-top: 9px;
  }
  label:not(.checkrow) {
    display: block;
  }
  p {
    margin-top: 8px;
  }
</style>
