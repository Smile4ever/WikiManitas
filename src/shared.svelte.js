import { invoke } from '@tauri-apps/api/core';
import { tm } from './i18n.js';
// Shared state of the window: one running task, one status line.
export const shared = $state({ busy: false, progress: null, text: '', error: false, inst: null, saving: 0, quarry: null });
export function say(text, error = false) { shared.text = tm(String(text)); shared.error = error; }
export async function loadInst() { shared.inst = await invoke('settings'); }
/** Runs a long command with progress. Returns true if it succeeded. */
export async function runCommand(cmd, args = {}, quiet = false) {
  if (shared.busy) return false;
  shared.busy = true; shared.progress = null;
  if (!quiet) say('');
  try { const r = await invoke(cmd, args); if (!quiet) say(r); return true; }
  catch (e) { say(e, true); return false; }
  finally { shared.busy = false; shared.progress = null; }
}
/** Short command: errors go to the status line. */
export async function call(cmd, args = {}) {
  try { return await invoke(cmd, args); } catch (e) { say(e, true); return undefined; }
}
/** Digit key regardless of the layout: on azerty, Ctrl+1 otherwise gives another character. */
export const digit = (e) => Number(/^(?:Digit|Numpad)([1-9])$/.exec(e.code)?.[1] ?? 0);
export const isApproveKey = (e) => (e.ctrlKey || e.metaKey) && !e.altKey && e.key === 'Enter' && !e.repeat;
/** Single letters can be switched off in Settings. */
export const letter = (e, which) => !e.repeat && e.key.length === 1 && (shared.inst?.letters ?? true) && which.includes(e.key.toLowerCase());
export const inField = (e) => e.ctrlKey || e.metaKey || e.altKey || /INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
