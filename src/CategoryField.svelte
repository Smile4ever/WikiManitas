<script>
  import TitleInput from './TitleInput.svelte';
  // For a new article without a category. `add` gets the name and returns whether it worked.
  let { wiki = '', add } = $props();
  let name = $state('');
  let busy = $state(false);
  async function submit(e) {
    e.preventDefault();
    if (busy || !name.trim()) return;
    busy = true;
    try {
      if (await add(name)) name = '';
    } finally {
      busy = false;
    }
  }
</script>

<form class="block caution" onsubmit={submit}>
  <label>
    Every new article needs a category<TitleInput
      bind:value={name}
      {wiki}
      space={14}
      dir="auto"
      placeholder="Name of the category"
    />
  </label>
  <button disabled={busy || !name.trim()}>Add</button>
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
    margin-top: 10px;
    font-size: 14px;
    flex: none;
  }
  label {
    flex: 1 1 220px;
    max-width: 420px;
  }
</style>
