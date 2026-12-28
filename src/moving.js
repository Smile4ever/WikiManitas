import { call, say } from './shared.svelte.js';
import { chatMoved } from './chats.svelte.js';
import { retitled } from './tabs.svelte.js';
/** Moves a page on the wiki, or gives a page that is not there yet another title. What you have open of it goes along.
 *  Returns nothing if it failed; `title` is empty in test mode. */
export async function movePage(wiki, from, action) {
  const r = await call('page_move', { wiki, title: from, action });
  if (!r) return undefined;
  if (r.title) {
    await chatMoved(wiki, from, r.title).catch((e) => say(e, true));
    retitled(wiki, from, r.title);
  }
  say(r.message);
  return r;
}
