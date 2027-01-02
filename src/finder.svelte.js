// What you look for in the text field. Toolbar.svelte marks what is found, and FindBar.svelte shows the fields and buttons.
import { hitsIn, patternOf } from './findreplace.js';

export class Finder {
  open = $state(false);
  find = $state('');
  /** What takes its place. */
  door = $state('');
  regex = $state(false);
  /** Upper and lower case count. */
  exact = $state(false);
  /** A task with this rule is being made. */
  making = $state(false);
  #where;
  /** Null if you look for nothing, undefined if what you look for is not a valid regular expression. */
  pattern = $derived.by(() => (this.open && this.find ? patternOf(this.find, this.regex, this.exact) : null));
  hits = $derived.by(() => {
    if (!this.pattern) return [];
    const { text, part } = this.#where();
    return hitsIn(text, this.pattern, part);
  });
  /** `where` gives { text, part }: the text, and the part of it that counts. */
  constructor(where) {
    this.#where = where;
  }
}
