import { invoke } from '@tauri-apps/api/core';
import { singular, singularEnglish } from './singular.js';
// The ten most spoken languages (Ethnologue 2026), and those of the other large Wikipedias. The English text is the key.
export const LANGUAGES = [
  ['en', 'English'],
  ['nl', 'Nederlands'],
  ['de', 'Deutsch'],
  ['zh', '中文'],
  ['hi', 'हिन्दी'],
  ['es', 'Español'],
  ['ar', 'العربية'],
  ['fr', 'Français'],
  ['bn', 'বাংলা'],
  ['pt', 'Português'],
  ['id', 'Bahasa Indonesia'],
  ['ur', 'اردو'],
  ['ru', 'Русский'],
  ['ja', '日本語'],
  ['it', 'Italiano'],
  ['sv', 'Svenska'],
  ['pl', 'Polski'],
  ['uk', 'Українська'],
  ['vi', 'Tiếng Việt'],
  ['fa', 'فارسی'],
];
const LOCALES = {
  en: 'en-GB',
  nl: 'nl-BE',
  de: 'de-DE',
  zh: 'zh-CN',
  hi: 'hi-IN',
  es: 'es-ES',
  ar: 'ar',
  fr: 'fr-FR',
  bn: 'bn-BD',
  pt: 'pt-PT',
  id: 'id-ID',
  ur: 'ur-PK',
  ru: 'ru-RU',
  ja: 'ja-JP',
  it: 'it-IT',
  sv: 'sv-SE',
  pl: 'pl-PL',
  uk: 'uk-UA',
  vi: 'vi-VN',
  fa: 'fa-IR',
};
// Only the chosen language is loaded.
const FILES = import.meta.glob('./languages/*.json', { import: 'default' });
export let language = 'en';
export let LOCALE = 'en-GB';
let words = {};
let patterns = [];

const fill = (s, a) =>
  (language === 'nl' ? singular(s, a) : language === 'en' ? singularEnglish(s, a) : s).replace(
    /\{(\d+)\}/g,
    (_, i) => a[i] ?? '',
  );
/** Translates a text of the screens. Without a translation it stays English. */
export const t = (k, ...a) => fill(words[k] || k, a);
/** Text that ends up on Wikipedia in the language of the wiki, and is therefore not translated. */
export const nl = (s) => s;
/** Text for the AI, which is never translated. */
export const asis = (s) => s;
/** Translates a message from the core, which arrives with its values filled in: as a whole, or else per sentence. */
export function tm(s, depth = 0) {
  if (typeof s !== 'string' || !s || depth > 3) return s;
  if (language === 'en') return singularEnglish(s);
  if (words[s]) return words[s];
  for (const [r, k] of patterns) {
    const m = r.exec(s);
    if (m)
      return fill(
        words[k],
        m.slice(1).map((x) => tm(x, depth + 1)),
      );
  }
  const sentences = s.split(/(?<=[.!?:]) (?=\S)/);
  return sentences.length > 1 ? sentences.map((z) => tm(z, depth + 1)).join(' ') : s;
}
/** The same for a message of several parts, one per line, that each have their own translation. */
export const parts = (s) =>
  (s ?? '')
    .split('\n')
    .map((x) => tm(x))
    .join(' ');
/** Stores the language and loads the screens again. */
export async function chooseLanguage(k) {
  await invoke('save_settings', { updated: { language: k } });
  location.reload();
}
export async function loadLanguage() {
  const w = (await invoke('settings').catch(() => null))?.language;
  const own = (navigator.language || 'en').split('-')[0].toLowerCase();
  // Egyptian Arabic has no texts of its own.
  const system = own === 'arz' ? 'ar' : own;
  const known = (x) => LANGUAGES.some((y) => y[0] === x);
  language = known(w) ? w : known(system) ? system : 'en';
  LOCALE = LOCALES[language];
  document.documentElement.lang = language;
  document.documentElement.dir = ['ar', 'ur', 'fa'].includes(language) ? 'rtl' : 'ltr';
  await invoke('uilanguage', { language }).catch(() => {});
  if (language === 'en') return;
  words = await FILES[`./languages/${language}.json`]();
  // Longest fixed text first: the most specific pattern wins.
  patterns = Object.keys(words)
    .filter((k) => /\{\d+\}/.test(k) && /\p{L}{3}/u.test(k.replace(/\{\d+\}/g, '')))
    .sort((a, b) => b.replace(/\{\d+\}/g, '').length - a.replace(/\{\d+\}/g, '').length)
    .map((k) => [
      new RegExp(
        `^${k
          .split(/\{\d+\}/)
          .map((x) => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
          .join('([\\s\\S]*?)')}$`,
      ),
      k,
    ]);
}
