// The edit summary the tools propose for a page. It tells what changed compared with the page on the wiki,
// not every step on the way there. Summaries end up on Wikipedia, so nothing here is translated.

import { headings } from './section.js';

/** Ends the summary of an edit with text of the AI; the same on every wiki. The core has it in rules/summary.rs. */
const TAG = '#AI';
export const untagged = (s) => s.replace(/(^|\s+)#AI(?=\s|$)/g, '').trim();
export const tagged = (s) =>
  /(^|\s)#AI(?=\s|$)/.test(s)
    ? s
    : `${s
        .trim()
        .slice(0, 480 - TAG.length - 1)
        .trim()} ${TAG}`.trim();

const pages = {};
const EMPTY = { auto: '', ai: false, steps: [] };
/** The steps of one edit that begins with this text of the page on the wiki. */
export const newMemo = (original) => ({ ...EMPTY, original, states: new Map([[original, EMPTY]]) });
/** What is known per page: the steps so far with the proposal they give, and those that belong to each earlier text. */
export function memoOf(key, original) {
  const m = (pages[key] ??= { ...EMPTY, original: null, states: new Map() });
  if (m.original !== original) {
    m.original = original;
    m.words = null;
    m.states = new Map([[original, EMPTY]]);
  }
  return m;
}

const WORD = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Thai}]|[\p{L}\p{M}\p{N}]+|[^\s]/gu;
/** How often each word and each sign is in a text. */
function count(text) {
  const n = new Map();
  for (const [w] of text.matchAll(WORD)) n.set(w, (n.get(w) ?? 0) + 1);
  return n;
}
/** What `b` has more of than `a`: [word, how many, whether `a` does not have it at all]. */
const more = (a, b) =>
  [...b].filter(([w, n]) => n > (a.get(w) ?? 0)).map(([w, n]) => [w, n - (a.get(w) ?? 0), !a.has(w)]);
/** One step: what it says, and which words it added and removed. */
function stepOf(before, after, says, minor) {
  const [a, b] = [count(before), count(after)];
  return { says, minor, added: more(a, b), gone: more(b, a) };
}
/** Is some of these words still in `left`? Words that were new with the step say more than "the" or a comma. */
function remains(words, left) {
  const own = words.filter((w) => w[2]);
  return (own.length ? own : words).some(([w]) => left.get(w) > 0);
}
const take = (words, left) => {
  for (const [w, n] of words) if (left.has(w)) left.set(w, left.get(w) - n);
};
/** The steps that you still see when you compare `text` with the page on the wiki. What a later step undid or replaced is not there. */
function visible(m, text) {
  if (text === m.original || !m.steps.length) return [];
  const was = (m.words ??= count(m.original)),
    is = count(text);
  const [added, gone] = [more(was, is), more(is, was)].map((l) => new Map(l.map(([w, n]) => [w, n])));
  const kept = [],
    replaced = new Map();
  // The last step first: a word that two steps added belongs to the last one.
  for (const s of m.steps.toReversed()) {
    // Without words of its own it only moved something, or changed spaces. If a later step replaced what this one wrote, only that one counts.
    const stays =
      !(s.added.length + s.gone.length) ||
      remains(s.added, added) ||
      (remains(s.gone, gone) && !remains(s.added, replaced));
    if (stays) {
      kept.unshift(s);
      for (const [w] of s.gone) replaced.set(w, 1);
    }
    take(s.added, added);
    take(s.gone, gone);
  }
  return kept;
}
/** The summary that belongs to `text`. Spaces and the like are not worth mentioning next to a real change. */
function describe(m, text, ai) {
  const all = visible(m, text).filter((s) => s.says),
    real = all.filter((s) => !s.minor);
  const says = [...new Set((real.length ? real : all.slice(0, 1)).flatMap((s) => s.says.split('; ')))]
    .join('; ')
    .slice(0, 480);
  return ai ? tagged(says) : says;
}
const stateOf = ({ auto, ai, steps }) => ({ auto, ai, steps });

/** A tool changed `before` into `r.text`. Returns the summary for the whole edit. */
export function afterStep(m, shown, before, what, r) {
  const ai = r.text !== m.original && (m.ai || what === 'ai' || what === 'edit' || what === 'insert');
  // What you typed yourself stays; only the hashtag comes or goes.
  if (shown.trim() && shown !== m.auto) {
    if (!m.states.has(before)) m.states.set(before, stateOf(m));
    m.states.set(r.text, { ...stateOf(m), ai });
    const was = m.ai;
    m.ai = ai;
    return ai ? tagged(shown) : was ? untagged(shown) : shown;
  }
  // You emptied the field: what was in it does not come back.
  if (!shown.trim()) Object.assign(m, { auto: '', steps: [] });
  m.states.set(before, stateOf(m));
  const says = untagged(r.summary);
  // The AI saw all changes so far and describes them together. This only holds if you took over all its edits.
  m.steps =
    r.text === m.original
      ? []
      : what === 'ai'
        ? [stepOf(m.original, r.text, says, false)]
        : [...m.steps, stepOf(before, r.text, says, !r.substantive)];
  m.ai = ai;
  m.auto = describe(m, r.text, ai);
  m.states.set(r.text, stateOf(m));
  return m.auto;
}
/** The text is now `text`. Back at an earlier one, for example with Ctrl+Z, the summary goes back too; what you undid by hand is no longer in it. */
export function atText(m, shown, text) {
  const s = m.states.get(text);
  if (shown !== m.auto) {
    if (!s) return shown;
    const was = m.ai;
    m.ai = s.ai;
    return was && !s.ai ? untagged(shown) : shown;
  }
  if (s) Object.assign(m, s);
  else if (m.steps.length) m.auto = describe(m, text, m.ai);
  return m.auto;
}
/** The steps to keep with a draft, so that the summary can still change along after the app was closed. */
export const stepsFor = (m, shown) => (m.steps.length && shown === m.auto ? { ai: m.ai, steps: m.steps } : undefined);
/** `over`: these steps take the place of what is known already. */
export function recall(m, shown, kept, over = false) {
  if (kept?.steps?.length && (over || !m.steps.length))
    Object.assign(m, { auto: shown, ai: !!kept.ai, steps: kept.steps });
}
/** What a task proposed is the first step: the summary goes on from there. */
export function began(m, text, summary) {
  if (text === m.original) return;
  Object.assign(m, {
    auto: summary,
    ai: summary === tagged(summary),
    steps: [stepOf(m.original, text, untagged(summary), false)],
  });
  m.states.set(text, stateOf(m));
}
/** An edit summary to read: links as their text, and the section it was about in front. */
export const plain = (s) =>
  s
    .replace(/\/\*\s*(.*?)\s*\*\//g, (_, k) => (k ? `→ ${k}: ` : ''))
    .replace(/\[\[(?:[^[\]|]*\|)?([^[\]]*)\]\]/g, '$1')
    .replace(/:?\s*$/, '')
    .trim();
/** The only section that changed, as the wiki writes it in a summary. Empty when it is the introduction, or more than one. */
export function sectionOf(was, is) {
  if (was === is) return '';
  const cut = (t) => {
    const all = headings(t);
    return [
      { text: t.slice(0, all[0]?.at ?? t.length), name: '' },
      ...all.map((h, i) => ({ text: t.slice(h.at, all[i + 1]?.at ?? t.length), name: h.name })),
    ];
  };
  const [a, b] = [cut(was), cut(is)];
  if (a.length !== b.length) return '';
  const changed = b.map((x, i) => i).filter((i) => a[i].text !== b[i].text);
  return changed.length === 1 && a[changed[0]].name === b[changed[0]].name ? anchor(b[changed[0]].name) : '';
}
/** The name of a section as in a summary: without links and markup. */
export const anchor = (name) =>
  name
    .replace(/\[\[(?:[^[\]|]*\|)?([^[\]]*)\]\]/g, '$1')
    .replace(/'{2,}|<[^>]*>/g, '')
    .trim();

// Subject and first sentence of a message to somebody whose edit you reverted, in the language of the wiki.
// The sentence stops where you give the reason.
const NOTES = {
  nl: [
    (t) => `Je wijziging in ${t}`,
    (t) => `Hallo, bedankt voor je bijdrage aan [[${t}]]. Ik heb ze teruggedraaid omdat `,
  ],
  en: [(t) => `Your edit to ${t}`, (t) => `Hello, thank you for your contribution to [[${t}]]. I reverted it because `],
  de: [
    (t) => `Deine Bearbeitung in ${t}`,
    (t) => `Hallo, danke für deinen Beitrag zu [[${t}]]. Ich habe ihn zurückgesetzt, weil `,
  ],
  es: [(t) => `Tu edición en ${t}`, (t) => `Hola, gracias por tu contribución a [[${t}]]. La he revertido porque `],
  it: [(t) => `La tua modifica a ${t}`, (t) => `Ciao, grazie per il tuo contributo a [[${t}]]. L’ho annullato perché `],
  pt: [(t) => `A sua edição em ${t}`, (t) => `Olá, agradeço a sua contribuição em [[${t}]]. Eu a reverti porque `],
  fr: [
    (t) => `Votre modification de ${t}`,
    (t) => `Bonjour, merci pour votre contribution à [[${t}]]. Je l’ai annulée parce que `,
  ],
  pl: [
    (t) => `Twoja edycja strony ${t}`,
    (t) => `Cześć, dziękuję za edycję strony [[${t}]]. Została ona wycofana, ponieważ `,
  ],
  sv: [
    (t) => `Din redigering av ${t}`,
    (t) => `Hej, tack för ditt bidrag till [[${t}]]. Jag har återställt det eftersom `,
  ],
  ru: [
    (t) => `Ваша правка на странице ${t}`,
    (t) => `Здравствуйте! Спасибо за вашу правку на странице [[${t}]]. Она была отменена, потому что `,
  ],
  ja: [
    (t) => `「${t}」の編集について`,
    (t) => `こんにちは。[[${t}]]への投稿ありがとうございます。編集を差し戻しました。理由は次のとおりです：`,
  ],
  zh: [(t) => `您对${t}的编辑`, (t) => `您好，感谢您对[[${t}]]的贡献。我撤销了该编辑，原因是：`],
  ar: [(t) => `تعديلك في ${t}`, (t) => `مرحبًا، شكرًا على مساهمتك في [[${t}]]. جرى التراجع عن التعديل للسبب التالي: `],
  id: [
    (t) => `Suntingan Anda di ${t}`,
    (t) => `Halo, terima kasih atas kontribusi Anda di [[${t}]]. Saya membatalkannya karena `,
  ],
};
/** language: that of the wiki, such as "de". A language that is not here gets an English subject and no first sentence. */
export function noteAfterRevert(language, title) {
  const [subject, start] = NOTES[language] ?? [NOTES.en[0], () => ''];
  return { heading: subject(title), text: start(title) };
}
