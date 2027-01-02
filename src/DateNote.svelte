<script>
  import { invoke } from '@tauri-apps/api/core';
  import { language } from './i18n.js';
  // What the app makes of a date that is not plain, such as -44 or 7th century, and the calendar if that matters.
  // `julian` is null as long as nobody chose: then it is the calendar that Wikidata would take. `wiki`: read it as in the language of that wiki.
  let { value, julian = $bindable(null), wiki = undefined, touch = () => {}, calendar = true } = $props();
  let r = $state.raw(null);
  $effect(() => {
    const args = { text: value, language, wiki };
    if (!value.trim()) {
      r = null;
      return;
    }
    let old = false;
    const h = setTimeout(
      () =>
        invoke('wd_time', args).then(
          (x) => {
            if (!old) r = x;
          },
          () => {},
        ),
      150,
    );
    return () => {
      old = true;
      clearTimeout(h);
    };
  });
</script>

{#if r?.text}<p class="muted" role="status">This is read as: <bdi>{r.text}</bdi></p>{/if}
{#if calendar && (r?.early || (julian && r))}<label class="checkrow">
    <input
      type="checkbox"
      checked={julian ?? r.julian}
      onchange={(e) => {
        julian = e.currentTarget.checked;
        touch();
      }}
    /> Julian calendar
  </label>{/if}

<style>
  p {
    margin: 0;
    font-size: 13px;
  }
</style>
