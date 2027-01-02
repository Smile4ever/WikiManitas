// The conversations with the AI: one per page, and one per tab with AI chat. They live outside the screens, so that
// they stay when you switch tabs or views. The database keeps them, with their proposals, until you delete them; after that they are in the trash for 30 days.
import { invoke } from '@tauri-apps/api/core';
import { say } from './shared.svelte.js';
import { hostOf } from './wiki.js';
import { dealtWith } from './pointed.js';
import { subject } from './subject.js';
/**
 * A question and its answer. `edits` and `proposals` are what the AI wants to change; their `state` is 'open' until you decide.
 * @typedef {object} Turn
 * @property {string} question
 * @property {string} answer
 * @property {string} message
 * @property {any[]} edits
 * @property {any[]} proposals
 * @property {any[]} seen what the AI looked at
 * @property {any[]} notes
 * @property {string} result
 * @property {string} summary
 * @property {boolean} waiting there is no answer yet
 * @property {any} [now] what the AI is looking at
 * @property {any} [by]
 * @property {{ was: string, now: string } | null} [newSummary] another edit summary that the AI wrote, until the editor took it over
 */
/**
 * @typedef {object} Chat
 * @property {string} key
 * @property {string} wiki
 * @property {string} name the title of the page, or the number of a conversation of its own
 * @property {boolean} page it is about a page
 * @property {any} about the change it is about, if there is one
 * @property {boolean} open
 * @property {boolean} busy
 * @property {string} draft
 * @property {Turn[]} turns
 * @property {boolean} loaded what was kept has been read
 * @property {number} [since] when the last question was asked
 * @property {boolean} [begun] the editor decided whether it is open from the start
 * @property {number} [step] how many edits of the AI were applied
 */
/** @type {Record<string, Chat>} */
const chats = $state({});
/** Per conversation: when what was kept has been read. */
const read = new Map();
/** `name` is the title of the page, or with `own` the number of a conversation of its own, about a change in `about`. */
/** @returns {Chat} */
export function chatOf(wiki, name, own = false, about = null) {
  const host = hostOf(wiki),
    key = `${host}|${name}`;
  if (!chats[key]) {
    chats[key] = {
      key,
      wiki: host,
      name,
      page: !own,
      about,
      open: false,
      busy: false,
      draft: '',
      turns: [],
      loaded: false,
    };
    read.set(key, load(chats[key]));
  }
  return chats[key];
}
/** A new conversation that begins with this text in the input field. Gives its number. */
export function beginChat(wiki, draft) {
  const name = crypto.randomUUID();
  chatOf(wiki, name, true).draft = draft;
  return name;
}
/** The conversation about the app itself, behind "AI, help me!". It goes with you to every tab, and is gone when you close the app. */
export function helpChat() {
  chats.help ??= {
    key: 'help',
    wiki: '',
    name: 'help',
    page: false,
    about: null,
    open: false,
    busy: false,
    draft: '',
    turns: [],
    loaded: true,
  };
  return chats.help;
}
/** The points of a page that were put to the AI, and whether its edits took care of them. */
export const pointsIn = (wiki, name) => dealtWith(chats[`${hostOf(wiki)}|${name}`]?.turns ?? []);
const undecided = (chat) =>
  chat.turns.reduce((n, t) => n + [...t.edits, ...t.proposals].filter((x) => x.state === 'open').length, 0);
export const hasOpen = (chat) => undecided(chat) > 0;
async function load(chat) {
  let last = '';
  try {
    const kept = await invoke('chat_load', { key: chat.key });
    if (kept) {
      chat.turns = JSON.parse(kept);
      last = kept;
    }
    // Something is still waiting for you: show it right away.
    if (hasOpen(chat)) chat.open = true;
  } catch (e) {
    say(e, true);
    return;
  } // what could not be read is not overwritten
  chat.loaded = true;
  // From now on every answer and every decision is saved.
  $effect.root(() => {
    $effect(() => {
      const turns = forKeeping(chat),
        open = undecided(chat);
      if (turns === last) return;
      const h = setTimeout(() => {
        last = turns;
        const { key, wiki, name, page, about } = chat;
        const title = page ? name : (about?.page ?? subject(chat.turns[0]?.question ?? ''));
        const r = turns
          ? invoke('chat_save', {
              conversation: { key, wiki, name, page, title, about: about ? JSON.stringify(about) : '', turns, open },
            })
          : invoke('chat_delete', { key, trash: true });
        r.catch((e) => say(e, true));
      }, 300);
      return () => clearTimeout(h);
    });
  });
}
/** The answers as text; empty if there are none. The steps for Ctrl+Z hold the whole page and only work until you close the app. */
function forKeeping(chat) {
  const turns = chat.turns.filter((t) => !t.waiting);
  return turns.length
    ? JSON.stringify(turns.map((t) => ({ ...t, edits: t.edits.map(({ before, after, step, ...e }) => e) })))
    : '';
}
/** Deletes a conversation, also where it is open. It goes to the trash, unless it lives on elsewhere. */
export async function forget(key, trash = true) {
  const chat = chats[key];
  if (chat?.busy) await stopChat(chat);
  if (chat) chat.turns = [];
  await invoke('chat_delete', { key, trash });
}
/** Takes a conversation out of the trash, also where its place is open. What was there goes into the trash. */
export async function restore(id) {
  const key = await invoke('chat_restore', { id }),
    chat = chats[key];
  if (!chat) return;
  if (chat.busy) await stopChat(chat);
  chat.turns = JSON.parse((await invoke('chat_load', { key })) ?? '[]');
  if (hasOpen(chat)) chat.open = true;
}
/** A page has another title now: its conversation goes along, unless there is one under the new title. */
export async function chatMoved(wiki, from, to) {
  const was = chatOf(wiki, from),
    now = chatOf(wiki, to);
  await Promise.all([read.get(was.key), read.get(now.key)]);
  if (!was.turns.length || was.busy || now.turns.length || !now.loaded) return;
  now.turns = $state.snapshot(was.turns);
  now.open = was.open;
  await forget(was.key, false);
}
/** Questions about a new article that the AI is still answering, per article. They stay when you go to another tab. */
export const waiting = $state({});
/** The AI is looking at something, for the conversation with this key or about this new article. */
export function looksAt({ chat, article, seen }) {
  if (waiting[article]) waiting[article].now = seen;
  const turn = chats[chat]?.turns.at(-1);
  if (turn?.waiting) turn.now = seen;
}
export const stopChat = (chat) => invoke('chat_stop', { chat: chat.key });
/** What the AI proposed next to its edits, as the screen keeps it. */
export const proposalsOf = (r) => r.proposals.map((p) => ({ ...p, state: 'open' }));
/** The conversation so far, in the words of the core. */
export const said = (chat) =>
  chat.turns.map((t) => ({
    editor: t.question,
    you: t.answer,
    ...(t.notes?.length && { app_notes: [...t.notes] }),
    your_edits: t.edits.map((e) => ({
      old: e.old,
      updated: e.updated,
      decision: e.state === 'open' ? 'undecided' : e.state,
    })),
    your_proposals: t.proposals.map(
      ({
        kind,
        task,
        page,
        to,
        heading,
        text,
        instruction,
        name,
        find,
        replace,
        source,
        value,
        every,
        time,
        date,
        days,
        hours,
        state,
      }) => ({
        kind,
        task,
        page,
        new_title: to,
        heading,
        text,
        instruction,
        name,
        find,
        replace,
        source,
        value,
        every,
        time,
        date,
        days,
        hours,
        decision: state === 'open' ? 'undecided' : state,
      }),
    ),
  }));
/** Asks something. `send` calls the core; what comes back goes to `answered`. A question that fails goes back to the input. */
export async function askIn(chat, question, send, answered) {
  chat.open = chat.busy = true;
  chat.since = Date.now();
  // The earlier answers belong to the question, so they have to be there first.
  await read.get(chat.key);
  const conversation = said(chat);
  chat.turns.push({
    question,
    answer: '',
    message: '',
    edits: [],
    proposals: [],
    seen: [],
    notes: [],
    result: '',
    summary: '',
    waiting: true,
  });
  // Through the list, so that the screen sees the changes.
  const turn = chat.turns.at(-1);
  if (chat.draft.trim() === question) chat.draft = '';
  const r = await send(conversation);
  chat.busy = turn.waiting = false;
  if (!r) {
    chat.turns = chat.turns.filter((t) => t !== turn);
    chat.draft ||= question;
    return;
  }
  Object.assign(turn, { answer: r.answer, proposals: proposalsOf(r), seen: r.seen, by: r.by });
  answered(turn, r);
}
/** Ctrl+Z and Ctrl+Y in the text also undo and redo the decision about the edit of the AI. */
export function follow(chat, text) {
  const edits = chat.turns.flatMap((t) => t.edits);
  const undone = edits.find((e) => e.state === 'applied' && e.before === text);
  if (undone) for (const e of edits) if (e.state === 'applied' && e.step >= undone.step) e.state = 'open';
  const redone = edits.find((e) => e.state === 'open' && e.after === text);
  if (redone) redone.state = 'applied';
  // Applied before the app was closed, but you started over since: then you can choose again.
  for (const e of edits)
    if (
      e.state === 'applied' &&
      e.before === undefined &&
      e.old &&
      text.includes(e.old) &&
      !(e.updated && text.includes(e.updated))
    )
      e.state = 'open';
}
