// The conversations with the AI: one per page, and one per tab with AI chat. They live outside the screens, so that
// they stay when you switch tabs or views, and end when you close the app.
import { invoke } from '@tauri-apps/api/core';
const chats = $state({});
/** `name` is the title of the page, or the number of a conversation of its own. */
export function chatOf(wiki, name) {
  const key = `${wiki}|${name}`;
  chats[key] ??= { key, open: false, busy: false, draft: '', turns: [] };
  return chats[key];
}
/** The AI is looking at something, for the conversation with this key. */
export function looksAt({ chat, seen }) {
  const turn = chats[chat]?.turns.at(-1);
  if (turn?.waiting) turn.now = seen;
}
export const stopChat = (chat) => invoke('chat_stop', { chat: chat.key });
/** What the AI proposed next to its edits, as the screen keeps it. */
export const proposalsOf = (r) => r.proposals.map((p) => ({ ...p, state: 'open' }));
/** The conversation so far, in the words of the core. */
export const said = (chat) => chat.turns.map((t) => ({
  editor: t.question, you: t.answer,
  your_edits: t.edits.map((e) => ({ old: e.old, updated: e.updated, decision: e.state === 'open' ? 'undecided' : e.state })),
  your_proposals: t.proposals.map(({ kind, page, heading, text, instruction, name, state }) => ({ kind, page, heading, text, instruction, name, decision: state === 'open' ? 'undecided' : state })),
}));
/** Asks something. `send` calls the core; what comes back goes to `answered`. A question that fails goes back to the input. */
export async function askIn(chat, question, send, answered) {
  const conversation = said(chat);
  chat.turns.push({ question, answer: '', message: '', edits: [], proposals: [], seen: [], notes: [], result: '', summary: '', waiting: true });
  // Through the list, so that the screen sees the changes.
  const turn = chat.turns.at(-1);
  if (chat.draft.trim() === question) chat.draft = '';
  chat.open = chat.busy = true;
  const r = await send(conversation);
  chat.busy = turn.waiting = false;
  if (!r) { chat.turns = chat.turns.filter((t) => t !== turn); chat.draft ||= question; return; }
  Object.assign(turn, { answer: r.answer, proposals: proposalsOf(r), seen: r.seen });
  answered(turn, r);
}
/** Ctrl+Z and Ctrl+Y in the text also undo and redo the decision about the edit of the AI. */
export function follow(chat, text) {
  const edits = chat.turns.flatMap((t) => t.edits);
  const undone = edits.find((e) => e.state === 'applied' && e.before === text);
  if (undone) for (const e of edits) if (e.state === 'applied' && e.step >= undone.step) e.state = 'open';
  const redone = edits.find((e) => e.state === 'open' && e.after === text);
  if (redone) redone.state = 'applied';
}
