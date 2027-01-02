import { invoke } from '@tauri-apps/api/core';
import { tm } from './i18n.js';
import { chosen, isSingle, keysOf, shownKeys, usualLetter } from './keys.js';
/**
 * A wiki the user added: `WikiChoice` in src-tauri/src/db.rs.
 * @typedef {object} WikiChoice
 * @property {string} host
 * @property {string} language
 * @property {boolean} bot the user confirmed that the bot may work here
 * @property {string[]} cat names of the namespace for categories, the local one first
 * @property {string[]} file the same for files
 */
/**
 * The settings, as the command `settings` gives them. What each one is for is in `Settings` in src-tauri/src/db.rs.
 * @typedef {object} Settings
 * @property {string[]} categories
 * @property {number} depth
 * @property {number} max_articles
 * @property {string[]} words
 * @property {Record<string, { categories: string[], depth: number, words: string[] }>} sentences
 * @property {number} per_round
 * @property {string} model
 * @property {number} searches
 * @property {string} api_url
 * @property {string} user
 * @property {boolean} botflag
 * @property {string} mainuser
 * @property {string[]} accounts
 * @property {string} oauth_client
 * @property {boolean} welcomed
 * @property {string} risk_url
 * @property {string} wikidata_query
 * @property {string} language
 * @property {WikiChoice[]} wikis
 * @property {boolean} updates
 * @property {boolean} auto_update
 * @property {boolean} testmode
 * @property {number} pause
 * @property {string} watch
 * @property {boolean} name_app
 * @property {boolean} stopswitch
 * @property {boolean} letters
 * @property {Record<string, string[]>} shortcuts
 * @property {boolean} awake
 * @property {boolean} colours
 * @property {boolean} vertical_tabs
 * @property {boolean} versions_daily
 * @property {boolean} extensions_update
 * @property {string[]} toolbar
 * @property {string[]} toolbar_off
 * @property {string[]} start_parts
 * @property {string[]} start_off
 * @property {string} dump_path
 * @property {number} price_in
 * @property {number} price_out
 * @property {number} max_tokens
 * @property {number} max_cost
 * @property {boolean} ai_learn
 * @property {string} ai_route
 * @property {string} claude_path
 * @property {string} codex_path
 * @property {string} copilot_path
 * @property {string} ollama_url
 * @property {boolean} openrouter_search
 * @property {Record<string, string>} agreements
 * @property {boolean} fallback_api
 */
/**
 * `Account` in src-tauri/src/accounts.rs.
 * @typedef {object} Account
 * @property {string} login what you log in with, such as Name@app
 * @property {string} name
 * @property {boolean} browser logged in through the browser, without a bot password
 * @property {boolean} hand in use for edits by hand
 * @property {boolean} bot in use for bot edits
 * @property {boolean} robot its name says it is a bot
 */
/** @typedef {{ text: string, ready: number, total: number }} Progress how far a long task is */
/** @typedef {{ version: string, step: string, tried: boolean }} Update a newer version; `version` is empty if there is none */
/**
 * The scheduled task that runs now.
 * @typedef {object} Scheduled
 * @property {number} id
 * @property {string} name
 * @property {number} task
 * @property {number} done
 * @property {number} total
 * @property {Progress | null} progress
 */
/**
 * @typedef {object} Shared
 * @property {boolean} busy a long command runs
 * @property {boolean} stopped
 * @property {boolean} paused
 * @property {Progress | null} progress
 * @property {string} text the status line
 * @property {boolean} error whether that line is an error
 * @property {Settings | null} inst the settings; null until they are loaded
 * @property {number} saving how many pages are being saved
 * @property {{ id: number, text: string }[]} failed pages that could not be saved
 * @property {{ task: number, what: string, source: string } | null} quarry the query that runs on Quarry for a task
 * @property {Update | null} update
 * @property {Account[]} accounts
 * @property {Record<string, string>} logins per account: 'ok', 'busy' or what went wrong
 * @property {boolean} customizing the toolbar is being changed
 * @property {boolean} arranging the start screen is being changed
 * @property {number | null} versions how many new versions of software wait
 * @property {Scheduled | null} scheduled
 * @property {number | null} working the task that `busy` is about
 * @property {((loggedIn: boolean) => void) | null} login closes the login that is open, with whether it worked
 * @property {Record<string, string[] | null>} missing per account: the grants it does not have; null while the app asks
 */
/**
 * Shared state of the window: one running task, one status line.
 * @type {Shared}
 */
export const shared = $state({
  busy: false,
  stopped: false,
  paused: false,
  progress: null,
  text: '',
  error: false,
  inst: null,
  saving: 0,
  failed: [],
  quarry: null,
  update: null,
  accounts: [],
  logins: {},
  customizing: false,
  arranging: false,
  versions: null,
  scheduled: null,
  working: null,
  login: null,
  missing: {},
});
export function say(text, error = false) {
  shared.text = tm(String(text));
  shared.error = error;
  if (error) loginNeeded(text);
}
/** Opens the login over the screen, unless there is an account already. True once there is one. */
export function askLogin() {
  if (shared.accounts.length) return Promise.resolve(true);
  if (shared.login || !shared.inst?.welcomed) return Promise.resolve(false);
  return new Promise((r) => (shared.login = r));
}
// What the core says when something needs an account and there is none.
const NO_ACCOUNT =
  /First log in with your (Wikipedia|bot) account|Log in with your account in Settings first|^Log in first\./;
/** After such a message you can log in right there. Nothing is done again by itself. */
async function loginNeeded(text) {
  if (!shared.accounts.length && NO_ACCOUNT.test(String(text)) && (await askLogin()))
    say('You are logged in. Now click the button again.');
}
/** False when you chose to work without AI: then nothing that uses it is on the screen. The core refuses it too. */
export const aiOn = () => shared.inst?.ai_route !== 'none';
export async function loadInst() {
  shared.inst = await invoke('settings');
}
/** Tries to log in, and remembers per account: 'ok', 'busy' or what went wrong. */
export async function checkAccount(login) {
  shared.logins[login] = 'busy';
  try {
    await invoke('account_check', { login });
    shared.logins[login] = 'ok';
  } catch (e) {
    shared.logins[login] = String(e);
  }
}
/** What the wiki does not allow this login yet, as names of grants; null while the app asks. `again` after you changed that. */
export async function checkMissing(login, again = false) {
  shared.missing[login] ??= null;
  try {
    shared.missing[login] = await invoke('account_missing', { login, again });
  } catch {
    shared.missing[login] = [];
  }
}
/** The accounts, and whether those in use are logged in. */
export async function loadAccounts() {
  shared.accounts = await invoke('accounts');
  shared.logins = {};
  shared.missing = {};
  await Promise.all(shared.accounts.filter((a) => a.hand || a.bot).map((a) => checkAccount(a.login)));
}
/**
 * Runs a long command with progress. Returns true if it succeeded.
 * @param {string} cmd
 * @param {Record<string, any>} [args]
 * @param {boolean} [quiet] leave the status line alone
 */
export async function runCommand(cmd, args = {}, quiet = false) {
  if (shared.busy) return false;
  shared.busy = true;
  shared.stopped = false;
  shared.paused = false;
  shared.progress = null;
  const since = Date.now();
  if (!quiet) say('');
  let result;
  try {
    result = await invoke(cmd, args);
    if (!quiet) say(result);
    return true;
  } catch (e) {
    result = e;
    say(e, true);
    return false;
  } finally {
    shared.busy = false;
    shared.paused = false;
    shared.progress = null;
    if (Date.now() - since > 5000 && !shared.stopped) {
      ring();
      notify('WikiManitas', tm(String(result ?? '')));
    }
  }
}
/** A notification of the system that something is finished, unless you switched that off. The core leaves it out while you are in the app. */
export function notify(title, text) {
  if (localStorage.getItem('notify') !== '0') invoke('notify', { title, text }).catch(() => {});
}
/** Two short tones, if you asked for them in Settings. Not after something quick that you were waiting for. */
function ring() {
  if (localStorage.getItem('sound') !== '1') return;
  try {
    const c = new AudioContext();
    [660, 880].forEach((f, n) => {
      const o = c.createOscillator(),
        g = c.createGain();
      o.frequency.value = f;
      g.gain.value = 0.08;
      o.connect(g).connect(c.destination);
      o.start(n * 0.18);
      o.stop(n * 0.18 + 0.15);
      o.onended = () => {
        if (n) c.close();
      };
    });
  } catch {
    /* no sound on this computer */
  }
}
/** This page needs no more attention: take it out of the list of failed saves. */
export function settled(id) {
  if (shared.failed.some((x) => x.id === id)) shared.failed = shared.failed.filter((x) => x.id !== id);
}
/**
 * Saves a page in the background. What fails stays on the screen, also when the next save succeeds.
 * @param {string} cmd
 * @param {{ id: number, title: string }} page
 * @param {Record<string, any>} [args]
 */
export async function saving(cmd, page, args = {}) {
  shared.saving++;
  try {
    const r = await invoke(cmd, { id: page.id, ...args });
    settled(page.id);
    say(r);
  } catch (e) {
    const text = String(e);
    settled(page.id);
    shared.failed.push({ id: page.id, text: text.startsWith(page.title) ? text : `${page.title}: ${text}` });
    say('');
    loginNeeded(text);
  }
  shared.saving--;
}
/**
 * Short command: errors go to the status line, and then there is no answer.
 * @param {string} cmd
 * @param {Record<string, any>} [args]
 * @returns {Promise<any>}
 */
export async function call(cmd, args = {}) {
  try {
    return await invoke(cmd, args);
  } catch (e) {
    say(e, true);
    return undefined;
  }
}
/** Is there a new version? `now` also asks when you switched off the daily look, and passes on what went wrong. */
export async function checkUpdate(now = false) {
  try {
    shared.update = await invoke('update_check', { now });
  } catch (e) {
    if (now) throw e;
  }
}
/** How many new versions of software wait. `look` first looks for more, if you asked for that and the last time is a day ago. */
export async function countVersions(look = false) {
  try {
    shared.versions = await invoke('versions_daily', { look });
  } catch {
    /* Tries again in ten minutes. */
  }
}
/** Puts the focus on the chosen row of a list, so that the arrow keys go on from there. */
export const focusRow = () =>
  /** @type {HTMLElement | null} */ (document.querySelector('.row[aria-current=true]'))?.focus();
/** Digit key regardless of the layout: on azerty, Ctrl+1 otherwise gives another character. */
export const digit = (e) => Number(/^(?:Digit|Numpad)([1-9])$/.exec(e.code)?.[1] ?? 0);
const keys = $derived(chosen(shared.inst?.shortcuts, { rtl: document.documentElement.dir === 'rtl' }));
/** The keys of an action in keys.js, which the user can change. */
export const keysFor = (id) => keys[id];
export const isKey = (e, id) => keys[id].includes(keysOf(e));
/** A tooltip with the key behind it, such as "New tab (Ctrl+T)". */
export const withKey = (text, id) => (keys[id].length ? `${text} (${shownKeys(keys[id][0])})` : text);
export const isApproveKey = (e) => !e.repeat && isKey(e, 'approveany');
/** Ctrl+S keeps your changes in the app; it never publishes. */
export const isSaveKey = (e) => !e.repeat && isKey(e, 'save');
/** What a key does, as the usual letter for it, whatever key the user chose. Other keys by their name, such as "arrowup". */
export const keyName = (e) => usualLetter(keys, e);
/** Single letters can be switched off in Settings. */
export const letter = (e, which) => {
  const k = keyName(e);
  return !e.repeat && k.length === 1 && ((shared.inst?.letters ?? true) || !isSingle(keysOf(e))) && which.includes(k);
};
export const inField = (e) => e.ctrlKey || e.metaKey || e.altKey || /INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
