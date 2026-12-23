// The conversation with the AI about a page. It lives outside the screens, so that it stays when you
// switch tabs or views, and ends when you close the app.
const chats = $state({});
export function chatOf(wiki, title) {
  const key = `${wiki}|${title}`;
  chats[key] ??= { open: false, busy: false, draft: '', turns: [] };
  return chats[key];
}
/** Ctrl+Z and Ctrl+Y in the text also undo and redo the decision about the edit of the AI. */
export function follow(chat, text) {
  const edits = chat.turns.flatMap((t) => t.edits);
  const undone = edits.find((e) => e.state === 'applied' && e.before === text);
  if (undone) for (const e of edits) if (e.state === 'applied' && e.step >= undone.step) e.state = 'open';
  const redone = edits.find((e) => e.state === 'open' && e.after === text);
  if (redone) redone.state = 'applied';
}
