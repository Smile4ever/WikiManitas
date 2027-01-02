import { invoke } from '@tauri-apps/api/core';
/**
 * The edits you thanked somebody for, for each wiki. You can do that once for each edit.
 * @type {Record<string, number[]>}
 */
const lists = $state({});
export const isThanked = (wiki, rev) => !!lists[wiki]?.includes(rev);
export const loadThanks = (wiki) =>
  invoke('thanked', { wiki }).then(
    (l) => {
      lists[wiki] = l;
    },
    () => {},
  );
