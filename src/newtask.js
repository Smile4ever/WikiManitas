import { call, say } from './shared.svelte.js';
import { open } from './tabs.svelte.js';
import { t as _t } from './i18n.js';

/** A rule as the core knows it, with only the differences given. */
export const rule = (r) => ({ find: '', door: '', regex: false, casesensitive: true, on: true, minor: false, once: false, problem_note: '', asif_contains: '', asif_not_contains: '', in_template: '', repeat: 1, after: false, sub: [], ...r });

/**
 * A task that replaces exactly this text. Addresses, links and templates are normally protected, so when it is about
 * those the protection goes off. Links to a web archive stay as they are.
 */
export const replaceConfig = (find, door) => ({ rules: [rule({ find, door })], protecting: !/:\/\/|\bwww\.|[\w-]\.[a-z]{2,}(\/|$)|[[\]{}|<>=]/i.test(find) });

/** Makes a task for bot edits with one rule, and opens it with a search for the pages filled in. */
export async function taskWith(wiki, name, r, search) {
  const id = await call('task_new', { wiki, name, config: null });
  const task = id === undefined ? undefined : (await call('tasks', { wiki }))?.find((x) => x.id === id);
  if (!task) return;
  const errors = await call('task_save', { id, name, config: { ...task.config, rules: [rule(r)] } });
  if (!errors) return;
  open('workbench', { task: id, step: 'list', search }, name, wiki);
  if (errors.length) say(errors.join(' '), true);
  else say(_t('A new task with this rule. Get the pages, and check each edit before you publish it.'));
}

const escaped = (s) => s.replace(/[\\^$.*+?()[\]{}|]/g, '\\$&');
/**
 * The rule that links the first mention of a page. "Mercury (planet)" is mentioned as "Mercury"; the first letter can be small in a sentence.
 * Not inside another link or a heading, and not on pages that link to it already or that are about it.
 */
export function linkRule(title) {
  const name = title.replace(/ \([^()]*\)$/, '');
  const loose = (s) => { const [a] = s; const [u, l] = [a.toUpperCase(), a.toLowerCase()]; return (u === l || u.length > 1 ? escaped(a) : `[${u}${l}]`) + escaped(s.slice(a.length)); };
  return {
    find: `(?m)(?<![\\p{L}\\p{N}-])${loose(name)}(?![\\p{L}\\p{N}-])(?![^\\[\\]\\n]*\\])(?!.*==\\s*$)`,
    door: name === title ? '[[$&]]' : `[[${title.replaceAll('$', '$$$$')}|$&]]`,
    regex: true, once: true,
    asif_not_contains: `\\[\\[\\s*${loose(title)}\\s*[|\\]#]|'''${loose(name)}'''`,
  };
}
/** Articles that mention this page without linking to it. */
export function linkSearch(title) {
  const plain = (s) => s.replaceAll('"', ' ');
  return `"${plain(title.replace(/ \([^()]*\)$/, ''))}" -linksto:"${plain(title)}"`;
}
export const linksTo = (wiki, title) => taskWith(wiki, `→ ${title}`.slice(0, 80), linkRule(title), linkSearch(title));
