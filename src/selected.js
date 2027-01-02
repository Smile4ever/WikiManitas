// What the menu for selected text does with that text.
/** One line, without the spaces around it. A long text stops between two words, unless that leaves too little. */
function short(text, most) {
  const s = text.replace(/\s+/g, ' ').trim();
  if (s.length <= most) return s;
  const cut = s.slice(0, most + 1).lastIndexOf(' ');
  return s.slice(0, cut > most / 2 ? cut : most);
}
/** What to search for. The wiki refuses a search of more than 300 characters. */
export const searchFor = (text) => short(text, 200);
/** The text for "Find" in a rule: exactly what was selected, or nothing if it is more than one line, or too long to search for. */
export function findIn(text) {
  const s = text.trim();
  return s.length > 250 || /[\n\r\t]/.test(s) ? '' : s;
}
/** The beginning of a question to the AI about this text. */
export function quoted(text, most = 2000) {
  const s = text
    .replace(/[^\S\n]+/g, ' ')
    .replace(/ ?\n\s*/g, '\n')
    .trim();
  return `"${
    s.length > most
      ? `${s
          .slice(0, most)
          .replace(/[\uD800-\uDBFF]$/, '')
          .trimEnd()}…`
      : s
  }"\n\n`;
}
/** What a wiki is called: "Wikipedia" in every language, and otherwise the project or the address. */
export function projectOf(host) {
  if (host === 'commons.wikimedia.org') return 'Wikimedia Commons';
  if (host === 'www.mediawiki.org') return 'MediaWiki';
  const name =
    /(?:^|\.)(wikipedia|wikidata|wiktionary|wikibooks|wikinews|wikiquote|wikisource|wikiversity|wikivoyage|wikifunctions)\.org$/.exec(
      host,
    )?.[1];
  return name ? name[0].toUpperCase() + name.slice(1) : host;
}
