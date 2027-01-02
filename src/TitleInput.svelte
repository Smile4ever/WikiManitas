<script module>
  let count = 0;
</script>

<script>
  import { invoke } from '@tauri-apps/api/core';
  import { untrack } from 'svelte';
  // A field for a title, which suggests existing pages while you type. With `space` only those of one namespace, without its name.
  // `several`: titles with | between them; the suggestions are for the last one.
  let { value = $bindable(''), wiki = '', space = 0, several = false, input = $bindable(), ...rest } = $props();
  const id = `titles-${++count}`;
  let found = $state.raw([]);
  let last = untrack(() => value);
  const cut = (v) => {
    const i = several ? v.lastIndexOf('|') + 1 : 0;
    return [v.slice(0, i) + (i ? ' ' : ''), v.slice(i).trim()];
  };
  $effect(() => {
    const [before, text] = cut(value);
    // A chosen suggestion and an address need no suggestions.
    if (value === last || text.length < 2 || /^https?:|^quarry:/.test(text) || untrack(() => found).includes(value))
      return;
    last = value;
    let old = false;
    const h = setTimeout(
      () =>
        invoke('title_find', { wiki, text, space }).then(
          (r) => {
            if (!old) found = r.map((t) => before + t);
          },
          () => {},
        ),
      220,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
</script>

<input {...rest} bind:value bind:this={input} list={id} autocomplete="off" />
<datalist {id}>
  {#each found as t}<option value={t}></option>{/each}
</datalist>
