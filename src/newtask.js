import { call, say } from './shared.svelte.js';
import { open } from './tabs.svelte.js';
import { t as _t } from './i18n.js';

/** A rule as the core knows it, with only the differences given. */
export const rule = (r) => ({
  find: '',
  door: '',
  regex: false,
  casesensitive: true,
  on: true,
  minor: false,
  once: false,
  problem_note: '',
  asif_contains: '',
  asif_not_contains: '',
  in_template: '',
  protect: '',
  repeat: 1,
  after: false,
  sub: [],
  ...r,
});

/**
 * A task that replaces exactly this text. Addresses, links and templates are normally protected, so when it is about
 * those the protection goes off. Links to a web archive stay as they are.
 */
export const replaceConfig = (find, door) => ({
  rules: [rule({ find, door })],
  protecting: !/:\/\/|\bwww\.|[\w-]\.[a-z]{2,}(\/|$)|[[\]{}|<>=]/i.test(find),
});

/**
 * Makes a task with one rule, and opens it with a search for the pages filled in.
 * With `fill` it opens at the rule, where you still have to say what comes instead. `more` is what else the task needs.
 * @param {string} wiki
 * @param {string} name
 * @param {Record<string, any>} r the rule
 * @param {string} search
 * @param {{ fill?: boolean, [more: string]: any }} [options]
 */
export async function taskWith(wiki, name, r, search, { fill = false, ...more } = {}) {
  const id = await call('task_new', { wiki, name, config: null });
  const task = id === undefined ? undefined : (await call('tasks', { wiki }))?.find((x) => x.id === id);
  if (!task) return;
  const errors = await call('task_save', { id, name, config: { ...task.config, ...more, rules: [rule(r)] } });
  if (!errors) return;
  open('workbench', fill ? { task: id, step: 'rules', search, fill } : { task: id, step: 'list', search }, name, wiki);
  if (errors.length) say(errors.join(' '), true);
  else if (!fill) say(_t('A new task with this rule. Get the pages, and check each edit before you publish it.'));
}

/** The search for pages with exactly this text. */
export const searchText = (find) => `insource:"${find.replaceAll('"', ' ').trim()}"`;
/** A task to replace this text. An empty "Replace with" removes the text, so the rule is off until you fill that in or switch it on yourself. */
export function replaceEverywhere(wiki, find) {
  const {
    rules: [r],
    protecting,
  } = replaceConfig(find, '');
  return taskWith(wiki, `${find} → …`.slice(0, 80), { ...r, on: false }, searchText(find), { fill: true, protecting });
}

const escaped = (s) => s.replace(/[\\^$.*+?()[\]{}|]/g, '\\$&');
/**
 * The rule that links the first mention of a page. "Mercury (planet)" is mentioned as "Mercury"; the first letter can be small in a sentence.
 * Not inside another link or a heading, and not on pages that link to it already or that are about it.
 */
export function linkRule(title) {
  const name = title.replace(/ \([^()]*\)$/, '');
  const loose = (s) => {
    const [a] = s;
    const [u, l] = [a.toUpperCase(), a.toLowerCase()];
    return (u === l || u.length > 1 ? escaped(a) : `[${u}${l}]`) + escaped(s.slice(a.length));
  };
  return {
    find: `(?m)(?<![\\p{L}\\p{N}-])${loose(name)}(?![\\p{L}\\p{N}-])(?![^\\[\\]\\n]*\\])(?!.*==\\s*$)`,
    door: name === title ? '[[$&]]' : `[[${title.replaceAll('$', '$$$$')}|$&]]`,
    regex: true,
    once: true,
    asif_not_contains: `\\[\\[\\s*${loose(title)}\\s*[|\\]#]|'''${loose(name)}'''`,
  };
}
/** Articles that mention this page without linking to it. */
export function linkSearch(title) {
  const plain = (s) => s.replaceAll('"', ' ');
  return `"${plain(title.replace(/ \([^()]*\)$/, ''))}" -linksto:"${plain(title)}"`;
}
export const linksTo = (wiki, title) => taskWith(wiki, `→ ${title}`.slice(0, 80), linkRule(title), linkSearch(title));
