import { hostOf, languageOf } from './wiki.js';
const PROJECTS = [
  'wikipedia',
  'wikivoyage',
  'wikibooks',
  'wikinews',
  'wikiquote',
  'wikisource',
  'wikiversity',
  'wiktionary',
];
/** The project of a wiki, such as wikivoyage: a translation comes from another language of the same one. '' if it has no languages. */
export function projectOf(wiki) {
  const host = hostOf(wiki);
  if (!host.endsWith('.org')) return 'wikipedia';
  return PROJECTS.find((p) => host.endsWith(`.${p}.org`)) ?? '';
}
/** The largest Wikipedias to translate from, each by its own name. Any other code can be typed. */
const LARGEST = [
  ['en', 'English'],
  ['de', 'Deutsch'],
  ['fr', 'Français'],
  ['es', 'Español'],
  ['it', 'Italiano'],
  ['nl', 'Nederlands'],
  ['pt', 'Português'],
  ['pl', 'Polski'],
  ['sv', 'Svenska'],
  ['ru', 'Русский'],
  ['ja', '日本語'],
  ['zh', '中文'],
  ['ar', 'العربية'],
  ['id', 'Bahasa Indonesia'],
  ['uk', 'Українська'],
  ['vi', 'Tiếng Việt'],
  ['fa', 'فارسی'],
  ['ca', 'Català'],
  ['tr', 'Türkçe'],
  ['cs', 'Čeština'],
  ['ko', '한국어'],
  ['fi', 'Suomi'],
  ['hu', 'Magyar'],
  ['ro', 'Română'],
  ['no', 'Norsk bokmål'],
  ['da', 'Dansk'],
  ['he', 'עברית'],
  ['sr', 'Српски'],
  ['hr', 'Hrvatski'],
  ['bg', 'Български'],
  ['sk', 'Slovenčina'],
  ['el', 'Ελληνικά'],
  ['hi', 'हिन्दी'],
  ['bn', 'বাংলা'],
  ['eu', 'Euskara'],
];
/** The languages to translate from for this wiki: all but its own. */
export function sourceLanguages(wiki) {
  const own = [hostOf(wiki).split('.')[0], languageOf(wiki)];
  return LARGEST.filter(([code]) => !own.includes(code));
}
/** What such an address looks like. */
export const exampleSource = (wiki) =>
  `https://${sourceLanguages(wiki)[0][0]}.${projectOf(wiki) || 'wikipedia'}.org/wiki/...`;
/** Some habits are only those of the Dutch Wikipedia. A test server counts as that one. */
export const isDutchWikipedia = (wiki) => hostOf(wiki) === 'nl.wikipedia.org' || !hostOf(wiki).endsWith('.org');
/** Where the German Wikipedia takes requests to import the history of a source. */
export const IMPORTS = 'Wikipedia:Importwünsche';
