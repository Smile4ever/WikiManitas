<script>
  // What you did in the visual editor of the wiki. Its window can stay open while you look at something else in the app.
  import { invoke } from '@tauri-apps/api/core';
  import { tick, untrack } from 'svelte';
  import { language } from './i18n.js';
  import { say } from './shared.svelte.js';
  import { editVisually, visual } from './visual.svelte.js';
  // `mine` is the work in that editor if it is for this page. `cut`: you edit one section. `apply` puts a proposal in the text.
  let { mine, field, text, title, original, wiki, cut, apply } = $props();
  let clash = $state(false);
  /** You want to begin here, while the text for another page is still waiting. */
  let waiting = $state(false);
  // A new article can get another title in the meantime.
  let called = untrack(() => title);
  $effect(() => {
    const now = title;
    untrack(() => {
      if (original === undefined && visual.work?.key === `${wiki}|${called}`)
        Object.assign(visual.work, { key: `${wiki}|${now}`, title: now });
      called = now;
    });
  });
  /** Opens the visual editor, or shows it if it is open already. */
  export async function open() {
    if (visual.work) {
      if (visual.work.text === null) invoke('visual_show');
      if (!mine && visual.work.text === null)
        say(`The visual editor is still open for ${visual.work.title}. Finish there first.`, true);
      else if (!mine) waiting = true;
      return;
    }
    say('');
    try {
      if (!(await editVisually(wiki, title, text, language, 'Back to WikiManitas')))
        say('Nothing changed in the visual editor.');
      else if (!field?.isConnected)
        say(`Your text from the visual editor is ready. Open ${title} in the editor to use it.`);
    } catch (e) {
      say(e, true);
    }
  }
  /** Puts the text from the visual editor in yours, with what you typed here in the meantime. */
  async function takeOver(over = false) {
    const work = mine,
      now = text;
    const both =
      over || now === work.before
        ? work.text
        : await invoke('visual_merge', { before: work.before, now, visual: work.text });
    // Not while the screen is being updated, because this can show the whole page again.
    if (cut) await tick();
    // This runs again after the next change.
    if (visual.work !== work || text !== now || !field?.isConnected) return;
    if (both === null) {
      clash = true;
      return;
    }
    clash = false;
    visual.work = null;
    if (both !== now) apply({ text: both, summary: '', substantive: true }, now, 'visual');
  }
  /** There is text from the visual editor, or yours changed since. */
  export function take() {
    if (!clash) takeOver();
  }
</script>

{#if mine?.text === null}<p class="block">
    This page is open in the visual editor. <button class="link" onclick={() => invoke('visual_show')}>
      Show the window
    </button>
  </p>
{:else if mine && clash}<p class="block caution">
    You changed the same place here and in the visual editor. <button onclick={() => takeOver(true)}>
      Use the text from the visual editor
    </button>
    <button
      onclick={() => {
        visual.work = null;
        clash = false;
      }}
    >
      Keep the text here
    </button>
  </p>
{:else if waiting && visual.work && !mine}<p class="block caution">
    Your text from the visual editor is waiting. Open {visual.work.title} first.
    <button
      onclick={() => {
        visual.work = null;
        waiting = false;
      }}
    >
      Discard
    </button>
  </p>{/if}
