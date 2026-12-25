// The edit summary the tools propose for a page. It tells what changed compared with the page on the wiki,
// not every step on the way there. Summaries end up on Wikipedia, so nothing here is translated.

const pages = {};
/** What is known per page: the last proposal, and the proposal that belongs to each earlier text. */
export function memoOf(key, original) {
  const m = (pages[key] ??= { auto: '', cosmetic: false, original: null, states: new Map() });
  if (m.original !== original) { m.original = original; m.states = new Map([[original, { auto: '', cosmetic: false }]]); }
  return m;
}
/** A tool changed `before` into `r.text`. Returns the summary for the whole edit. */
export function afterStep(m, shown, before, what, r) {
  // What you typed yourself stays.
  if (shown.trim() && shown !== m.auto) return shown;
  const now = shown.trim() ? { auto: m.auto, cosmetic: m.cosmetic } : { auto: '', cosmetic: false };
  m.states.set(before, now);
  let next;
  if (r.text === m.original) next = { auto: '', cosmetic: false };
  // The AI saw all changes so far and describes them together. This only holds if you took over all its edits.
  else if (what === 'ai' || !now.auto) next = { auto: r.summary, cosmetic: what !== 'ai' && !r.substantive };
  // Spaces and the like are not worth mentioning next to a real change.
  else if (!r.substantive) next = now;
  else next = { auto: now.cosmetic ? r.summary : [...new Set([...now.auto.split('; '), r.summary])].filter(Boolean).join('; ').slice(0, 480), cosmetic: false };
  m.states.set(r.text, next);
  Object.assign(m, next);
  return next.auto;
}
/** Back at an earlier text, for example with Ctrl+Z: the summary goes back too. */
export function atText(m, shown, text) {
  const s = m.states.get(text);
  if (!s || shown !== m.auto) return shown;
  Object.assign(m, s);
  return s.auto;
}
/** An edit summary to read: links as their text, and the section it was about in front. */
export const plain = (s) => s.replace(/\/\*\s*(.*?)\s*\*\//g, (_, k) => (k ? `→ ${k}: ` : '')).replace(/\[\[(?:[^[\]|]*\|)?([^[\]]*)\]\]/g, '$1').replace(/:?\s*$/, '').trim();
/** The only section that changed, as the wiki writes it in a summary. Empty when it is the introduction, or more than one. */
export function sectionOf(was, is) {
  const cut = (t) => t.split(/^(?=(={2,6})[^=\n].*\1[ \t]*$)/m).filter((x) => !/^={2,6}$/.test(x));
  if (was === is) return '';
  const [a, b] = [cut(was), cut(is)], heading = (x) => /^(={2,6})[ \t]*(.+?)[ \t]*\1[ \t]*$/m.exec(x.split('\n', 1)[0])?.[2] ?? '';
  if (a.length !== b.length) return '';
  const changed = b.map((x, i) => i).filter((i) => a[i] !== b[i]);
  if (changed.length !== 1 || heading(a[changed[0]]) !== heading(b[changed[0]])) return '';
  return heading(b[changed[0]]).replace(/\[\[(?:[^[\]|]*\|)?([^[\]]*)\]\]/g, '$1').replace(/'{2,}|<[^>]*>/g, '').trim();
}

// Subject and first sentence of a message to somebody whose edit you reverted, in the language of the wiki.
const NOTES = {
  nl: ['Je wijziging in', (t) => `Hallo, bedankt voor je bijdrage aan [[${t}]]. Ik heb ze teruggedraaid omdat `],
  en: ['Your edit to', (t) => `Hello, thank you for your contribution to [[${t}]]. I reverted it because `],
  de: ['Deine Bearbeitung in', (t) => `Hallo, danke für deinen Beitrag zu [[${t}]]. Ich habe ihn zurückgesetzt, weil `],
  es: ['Tu edición en', (t) => `Hola, gracias por tu contribución a [[${t}]]. La he revertido porque `],
  it: ['La tua modifica a', (t) => `Ciao, grazie per il tuo contributo a [[${t}]]. L’ho annullato perché `],
  pt: ['A sua edição em', (t) => `Olá, agradeço a sua contribuição em [[${t}]]. Eu a reverti porque `],
  fr: ['Votre modification de', (t) => `Bonjour, merci pour votre contribution à [[${t}]]. Je l’ai annulée parce que `],
};
/** wiki: "de.wikipedia.org"; empty is the home wiki. Other languages get an English subject and no first sentence. */
export function noteAfterRevert(wiki, title) {
  const [subject, start] = NOTES[wiki ? wiki.split('.')[0] : 'nl'] ?? [NOTES.en[0], () => ''];
  return { heading: `${subject} ${title}`, text: start(title) };
}
