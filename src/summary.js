// The edit summary the tools propose for a page. It tells what changed compared with the page on the wiki,
// not every step on the way there. Summaries end up on Wikipedia, so nothing here is translated.

import { headings } from './section.js';

/** Ends the summary of an edit with text of the AI; the same on every wiki. The core has it in rules/summary.rs. */
const TAG = '#AI';
export const untagged = (s) => s.replace(/(^|\s+)#AI(?=\s|$)/g, '').trim();
export const tagged = (s) => (/(^|\s)#AI(?=\s|$)/.test(s) ? s : `${s.trim().slice(0, 480 - TAG.length - 1).trim()} ${TAG}`.trim());

const pages = {};
/** What is known per page: the last proposal, and the proposal that belongs to each earlier text. */
export function memoOf(key, original) {
  const m = (pages[key] ??= { auto: '', cosmetic: false, ai: false, original: null, states: new Map() });
  if (m.original !== original) { m.original = original; m.states = new Map([[original, { auto: '', cosmetic: false, ai: false }]]); }
  return m;
}
/** A tool changed `before` into `r.text`. Returns the summary for the whole edit. */
export function afterStep(m, shown, before, what, r) {
  const ai = r.text !== m.original && (m.ai || what === 'ai' || what === 'edit' || what === 'insert');
  // What you typed yourself stays; only the hashtag comes or goes.
  if (shown.trim() && shown !== m.auto) {
    if (!m.states.has(before)) m.states.set(before, { auto: m.auto, cosmetic: m.cosmetic, ai: m.ai });
    m.states.set(r.text, { auto: m.auto, cosmetic: m.cosmetic, ai });
    const was = m.ai;
    m.ai = ai;
    return ai ? tagged(shown) : was ? untagged(shown) : shown;
  }
  const now = shown.trim() ? { auto: m.auto, cosmetic: m.cosmetic, ai: m.ai } : { auto: '', cosmetic: false, ai: m.ai };
  m.states.set(before, now);
  const [had, summary] = [untagged(now.auto), untagged(r.summary)];
  let next;
  if (r.text === m.original) next = { auto: '', cosmetic: false };
  // The AI saw all changes so far and describes them together. This only holds if you took over all its edits.
  else if (what === 'ai' || !had) next = { auto: summary, cosmetic: what !== 'ai' && !r.substantive };
  // Spaces and the like are not worth mentioning next to a real change.
  else if (!r.substantive) next = { ...now, auto: had };
  else next = { auto: now.cosmetic ? summary : [...new Set([...had.split('; '), summary])].filter(Boolean).join('; ').slice(0, 480), cosmetic: false };
  next = { ...next, auto: ai ? tagged(next.auto) : next.auto, ai };
  m.states.set(r.text, next);
  Object.assign(m, next);
  return next.auto;
}
/** Back at an earlier text, for example with Ctrl+Z: the summary goes back too. */
export function atText(m, shown, text) {
  const s = m.states.get(text);
  if (!s) return shown;
  if (shown !== m.auto) {
    const was = m.ai;
    m.ai = s.ai;
    return was && !s.ai ? untagged(shown) : shown;
  }
  Object.assign(m, s);
  return s.auto;
}
/** An edit summary to read: links as their text, and the section it was about in front. */
export const plain = (s) => s.replace(/\/\*\s*(.*?)\s*\*\//g, (_, k) => (k ? `→ ${k}: ` : '')).replace(/\[\[(?:[^[\]|]*\|)?([^[\]]*)\]\]/g, '$1').replace(/:?\s*$/, '').trim();
/** The only section that changed, as the wiki writes it in a summary. Empty when it is the introduction, or more than one. */
export function sectionOf(was, is) {
  if (was === is) return '';
  const cut = (t) => { const all = headings(t); return [{ text: t.slice(0, all[0]?.at ?? t.length), name: '' }, ...all.map((h, i) => ({ text: t.slice(h.at, all[i + 1]?.at ?? t.length), name: h.name }))]; };
  const [a, b] = [cut(was), cut(is)];
  if (a.length !== b.length) return '';
  const changed = b.map((x, i) => i).filter((i) => a[i].text !== b[i].text);
  return changed.length === 1 && a[changed[0]].name === b[changed[0]].name ? anchor(b[changed[0]].name) : '';
}
/** The name of a section as in a summary: without links and markup. */
export const anchor = (name) => name.replace(/\[\[(?:[^[\]|]*\|)?([^[\]]*)\]\]/g, '$1').replace(/'{2,}|<[^>]*>/g, '').trim();

// Subject and first sentence of a message to somebody whose edit you reverted, in the language of the wiki.
// The sentence stops where you give the reason.
const NOTES = {
  nl: [(t) => `Je wijziging in ${t}`, (t) => `Hallo, bedankt voor je bijdrage aan [[${t}]]. Ik heb ze teruggedraaid omdat `],
  en: [(t) => `Your edit to ${t}`, (t) => `Hello, thank you for your contribution to [[${t}]]. I reverted it because `],
  de: [(t) => `Deine Bearbeitung in ${t}`, (t) => `Hallo, danke für deinen Beitrag zu [[${t}]]. Ich habe ihn zurückgesetzt, weil `],
  es: [(t) => `Tu edición en ${t}`, (t) => `Hola, gracias por tu contribución a [[${t}]]. La he revertido porque `],
  it: [(t) => `La tua modifica a ${t}`, (t) => `Ciao, grazie per il tuo contributo a [[${t}]]. L’ho annullato perché `],
  pt: [(t) => `A sua edição em ${t}`, (t) => `Olá, agradeço a sua contribuição em [[${t}]]. Eu a reverti porque `],
  fr: [(t) => `Votre modification de ${t}`, (t) => `Bonjour, merci pour votre contribution à [[${t}]]. Je l’ai annulée parce que `],
  pl: [(t) => `Twoja edycja strony ${t}`, (t) => `Cześć, dziękuję za edycję strony [[${t}]]. Została ona wycofana, ponieważ `],
  sv: [(t) => `Din redigering av ${t}`, (t) => `Hej, tack för ditt bidrag till [[${t}]]. Jag har återställt det eftersom `],
  ru: [(t) => `Ваша правка на странице ${t}`, (t) => `Здравствуйте! Спасибо за вашу правку на странице [[${t}]]. Она была отменена, потому что `],
  ja: [(t) => `「${t}」の編集について`, (t) => `こんにちは。[[${t}]]への投稿ありがとうございます。編集を差し戻しました。理由は次のとおりです：`],
  zh: [(t) => `您对${t}的编辑`, (t) => `您好，感谢您对[[${t}]]的贡献。我撤销了该编辑，原因是：`],
  ar: [(t) => `تعديلك في ${t}`, (t) => `مرحبًا، شكرًا على مساهمتك في [[${t}]]. جرى التراجع عن التعديل للسبب التالي: `],
  id: [(t) => `Suntingan Anda di ${t}`, (t) => `Halo, terima kasih atas kontribusi Anda di [[${t}]]. Saya membatalkannya karena `],
};
/** language: that of the wiki, such as "de". A language that is not here gets an English subject and no first sentence. */
export function noteAfterRevert(language, title) {
  const [subject, start] = NOTES[language] ?? [NOTES.en[0], () => ''];
  return { heading: subject(title), text: start(title) };
}
