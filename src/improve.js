// The instruction for "Improve articles with AI": made from the parts that you tick, and read back from the text of the task.
const BEGIN = 'Improve this article. Do only the work in this list, and leave everything else as it is:';
const END =
  'Do not add facts that are not in the article, unless a point above asks you to look for sources. Do not change what is good enough: if nothing in the list needs work, give no edits.';
const MORE = 'Also do this:';
/** What the AI can do, with the text for each part. The names of the parts are in Improve.svelte. */
export const PARTS = {
  language: 'Correct mistakes in spelling, grammar and punctuation. Leave quotes, names and titles alone.',
  readability:
    'Rewrite sentences that an ordinary reader does not understand, or that are much too long, without changing what they say.',
  neutrality: 'Make promotional or judging wording neutral. Leave opinions that the text attributes to somebody.',
  outdated:
    'Replace vague words for time, such as "currently" and "recently", by the year or date that the article itself gives. If the article gives none, leave the sentence alone.',
  introduction:
    'If the introduction leaves out the most important things in the article, add them briefly, using only what the article says.',
  links:
    'Link the first mention of subjects that help the reader to understand the article. Do not link common words, and link nothing twice.',
  markup: 'Repair mistakes in the wikitext, such as tags, brackets or templates that are not closed.',
  sources:
    'Search the web for reliable sources for at most three statements without a footnote, the most important first, and add them as footnotes.',
};
export function compose(parts, more = '') {
  const list = Object.keys(PARTS)
    .filter((k) => parts.includes(k))
    .map((k) => `- ${PARTS[k]}`);
  return [
    ...(list.length ? [[BEGIN, ...list].join('\n'), END] : []),
    ...(more.trim() ? [`${MORE}\n${more.trim()}`] : []),
  ].join('\n\n');
}
/** The parts in an instruction, or null if it was not made here or was changed since. */
export function partsOf(text) {
  if (!text.startsWith(BEGIN)) return null;
  const at = text.indexOf(`\n\n${MORE}\n`);
  const more = at < 0 ? '' : text.slice(at + MORE.length + 3);
  const lines = (at < 0 ? text : text.slice(0, at)).split('\n');
  const parts = Object.keys(PARTS).filter((k) => lines.includes(`- ${PARTS[k]}`));
  return compose(parts, more) === text ? { parts, more } : null;
}
/** Can the parts be chosen in a form? Not once you changed the instruction yourself. */
export const fromParts = (text) => !text.trim() || text.startsWith(`${MORE}\n`) || !!partsOf(text);
