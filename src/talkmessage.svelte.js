// A new message on your own talk page: looked up after logging in, and every ten minutes while the window is in view.
import { invoke } from '@tauri-apps/api/core';
import { overlay } from './overlay.svelte.js';
import { say, shared } from './shared.svelte.js';
import { tabs } from './tabs.svelte.js';

/** `message` is { title, who, what, wiki }, or null. */
export const talk = $state({ message: null });
/** Keeps looking, for as long as the component that calls this is there. */
export function lookForMessages() {
  const hand = $derived(shared.accounts.find((a) => a.hand && shared.logins[a.login] === 'ok')?.login);
  $effect(() => {
    if (!hand) {
      talk.message = null;
      return;
    }
    let old = false;
    const ask = () => {
      if (!document.hidden)
        invoke('message', { wikis: [...new Set(['', ...tabs.list.map((t) => t.wiki)])] }).then(
          (m) => {
            if (!old) talk.message = m;
          },
          () => {},
        );
    };
    ask();
    const h = setInterval(ask, 600_000);
    return () => {
      old = true;
      clearInterval(h);
    };
  });
}
export async function readMessage() {
  try {
    await invoke('message_read', { wiki: talk.message.wiki });
    talk.message = null;
    overlay.panel = '';
  } catch (e) {
    say(e, true);
  }
}
