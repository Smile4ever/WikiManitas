import { invoke } from '@tauri-apps/api/core';
/** The page that is open in the visual editor. Kept outside the editor of the app, which goes away when you look at something else.
 *  `before` is the text it started with. Once you are done there, `text` has the new one, until it is in the draft.
 *  @type {{ work: { key: string, title: string, before: string, text: string | null } | null }} */
export const visual = $state({ work: null });
/** Waits until you are done. Returns true if there is a new text, false if you changed nothing, and throws if it does not work here. */
export async function editVisually(wiki, title, before, language, label) {
  visual.work = { key: `${wiki}|${title}`, title, before, text: null };
  let text = null;
  try {
    text = await invoke('visual_edit', { wiki, title, text: before, language, label });
  } finally {
    if (text === null || text === before) visual.work = null;
    else visual.work.text = text;
  }
  return !!visual.work;
}
