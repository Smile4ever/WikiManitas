// Puts the build of `npm run quick` in place of the app that is open: `npm run restart`.
// It closes that app only when it says that it is doing nothing (src-tauri/src/status.rs), in the usual way, never by force.
//
//   --dry-run         only says what would happen
//   --close-unknown   also closes an app that cannot say whether it is busy, such as an older version. Look yourself first.
//   --all             closes every copy when more than one is open
//   --exe=<file>      starts this app instead of src-tauri/target/debug/wikimanitas
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, realpathSync, rmSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const FLAGS = ['--dry-run', '--close-unknown', '--all'];
/** How long the app may take to write its file after it started, and how far two clocks may differ, in seconds. */
const LATE = 120, EARLY = 3;
const WORK = {
  scheduled: 'a scheduled task', task: 'a task', sentences: 'a search for outdated sentences', five: 'a search for five small things', ai: 'a question to the AI',
  visual: 'the visual editor', saving: 'an edit that is being saved', other: 'other work',
};

export function options(args) {
  const wrong = args.find((a) => !FLAGS.includes(a) && !a.startsWith('--exe='));
  if (wrong) throw new Error(`Unknown option: ${wrong}`);
  const has = (f) => args.includes(f);
  return { dryRun: has('--dry-run'), closeUnknown: has('--close-unknown'), all: has('--all'), exe: args.find((a) => a.startsWith('--exe='))?.slice(6) || null };
}
/** The data folder of the app, as `opening.rs` finds it. */
export function dataFolder(env, system, home, identifier) {
  if (env.WIKIMANITAS_DATA) return env.WIKIMANITAS_DATA;
  const base = system === 'win32' ? env.APPDATA || join(home, 'AppData', 'Roaming') : system === 'darwin' ? join(home, 'Library', 'Application Support') : env.XDG_DATA_HOME || join(home, '.local', 'share');
  return join(base, identifier);
}
/** What the app wrote, or null when it is not complete. */
export function parse(text) {
  try {
    const s = JSON.parse(text);
    return Number.isInteger(s.pid) && Number.isFinite(s.started) && typeof s.busy === 'boolean' && Array.isArray(s.work) ? s : null;
  } catch { return null; }
}
/** Is this file about this process, and not about an earlier one with the same number? */
export const belongs = (status, process) => status.pid === process.pid && status.started >= process.started - EARLY && status.started <= process.started + LATE;
/** The copies that are open, each with its file if it has one. `stale`: the numbers of files without an app. */
export function match(processes, statuses) {
  const apps = processes.map((p) => ({ ...p, status: statuses.find((s) => belongs(s, p)) ?? null }));
  return { apps, stale: statuses.filter((s) => !apps.some((a) => a.status === s)).map((s) => s.pid) };
}
/** What should happen: `close` with the numbers of the processes, or `refuse` with the reason. */
export function decide(apps, { closeUnknown = false, all = false } = {}) {
  const called = (a) => `process ${a.pid}${a.status?.version ? `, version ${a.status.version}` : ''}${a.path ? `, ${a.path}` : ''}`;
  const busy = apps.filter((a) => a.status?.busy);
  if (busy.length) return { refuse: `WikiManitas is still working, so it stays open:\n${busy.map((a) => `- ${a.status.work.map((w) => WORK[w] ?? w).join(', ') || 'work'} (${called(a)})`).join('\n')}\nTry again when that is finished.` };
  const unknown = apps.filter((a) => !a.status);
  if (unknown.length && !closeUnknown) return { refuse: `This copy cannot say whether it is working. It is an older version, has another data folder or only just started:\n${unknown.map((a) => `- ${called(a)}`).join('\n')}\nLook in the app yourself. If nothing is running there, close it, or use --close-unknown.` };
  if (apps.length > 1 && !all) return { refuse: `WikiManitas is open more than once:\n${apps.map((a) => `- ${called(a)}`).join('\n')}\nClose the ones you do not need, or use --all to close all of them.` };
  return { close: apps.map((a) => a.pid) };
}

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
/** Asks again until there is an answer, or gives up and returns null. */
export async function until(ask, seconds, pause = 500) {
  for (const end = Date.now() + seconds * 1000; ;) {
    const r = await ask();
    if (r) return r;
    if (Date.now() > end) return null;
    await wait(pause);
  }
}

const powershell = (script) => execFileSync(join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe'), ['-NoProfile', '-NonInteractive', '-EncodedCommand', Buffer.from(`$ProgressPreference = 'SilentlyContinue'; $ErrorActionPreference = 'Stop'; ${script}`, 'utf16le').toString('base64')], { encoding: 'utf8', windowsHide: true });
/** Every copy that is open, also one whose program was renamed for a build. */
function running() {
  if (process.platform === 'win32') {
    const out = powershell(`[Console]::OutputEncoding = [Text.Encoding]::UTF8; ConvertTo-Json -Compress @(Get-CimInstance Win32_Process -Filter "Name LIKE 'wikimanitas%'" | ForEach-Object { @{ pid = $_.ProcessId; path = $_.ExecutablePath; started = ([DateTimeOffset]$_.CreationDate).ToUnixTimeSeconds() } })`);
    return JSON.parse(out.trim() || '[]');
  }
  const out = execFileSync('ps', ['-A', '-o', 'pid=,etime=,comm='], { encoding: 'utf8', maxBuffer: 1 << 26 });
  return processes(out, Math.floor(Date.now() / 1000));
}
/** The copies in the answer of `ps`, which says how long each one runs as [[days-]hours:]minutes:seconds. */
export function processes(out, now) {
  return out.split('\n').flatMap((line) => {
    const m = /^\s*(\d+)\s+(?:(\d+)-)?([\d:]+)\s+(.*?)\s*$/.exec(line);
    if (!m || !/^wikimanitas/i.test(m[4].split('/').pop())) return [];
    const seconds = m[3].split(':').reduce((n, x) => n * 60 + Number(x), 0) + Number(m[2] ?? 0) * 86400;
    return [{ pid: Number(m[1]), path: m[4], started: now - seconds }];
  });
}
// `close` sends the message of the cross. Tauri has hidden windows of its own beside those with this class.
const WINDOWS = `Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public static class Windows {
  delegate bool Each(IntPtr w, IntPtr x);
  [DllImport("user32")] static extern bool EnumWindows(Each f, IntPtr x);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr w, StringBuilder s, int n);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr w);
  [DllImport("user32")] static extern IntPtr SendMessageTimeout(IntPtr w, uint m, IntPtr a, IntPtr b, uint how, uint ms, out IntPtr r);
  [DllImport("user32")] static extern bool PostMessage(IntPtr w, uint m, IntPtr a, IntPtr b);
  public static int Find(uint wanted, bool close) {
    int n = 0;
    EnumWindows((w, x) => {
      uint pid; GetWindowThreadProcessId(w, out pid);
      var s = new StringBuilder(64); GetClassName(w, s, 64);
      if (pid != wanted || s.ToString() != "Tauri Window" || !IsWindowVisible(w)) return true;
      IntPtr r;
      if (close ? PostMessage(w, 0x10, IntPtr.Zero, IntPtr.Zero) : SendMessageTimeout(w, 0, IntPtr.Zero, IntPtr.Zero, 2, 2000, out r) != IntPtr.Zero) n++;
      return true;
    }, IntPtr.Zero);
    return n;
  }
}
'@
`;
/** How many windows of this process react, or got the message to close. */
const windows = (pid, close = false) => Number(powershell(`${WINDOWS}[Windows]::Find(${pid}, $${close})`));
function alive(pid) { try { process.kill(pid, 0); return true; } catch (e) { return e.code === 'EPERM'; } }

function statuses(folder) {
  let names = [];
  try { names = readdirSync(folder); } catch { /* no app of this version ran yet */ }
  return names.filter((n) => /^\d+\.json$/.test(n)).flatMap((n) => { try { return parse(readFileSync(join(folder, n), 'utf8')) ?? []; } catch { return []; } });
}

async function main() {
  const o = options(process.argv.slice(2)), win = process.platform === 'win32';
  const exe = resolve(o.exe ?? join(HERE, 'src-tauri', 'target', 'debug', `wikimanitas${win ? '.exe' : ''}`));
  if (!existsSync(exe)) throw new Error(`There is no build here: ${exe}\nFirst run: npm run quick`);
  const { identifier } = JSON.parse(readFileSync(join(HERE, 'src-tauri', 'tauri.conf.json'), 'utf8'));
  const folder = join(dataFolder(process.env, process.platform, homedir(), identifier), 'running');
  const { apps, stale } = match(running(), statuses(folder));
  const plan = decide(apps, o);
  if (plan.refuse) throw new Error(plan.refuse);
  if (plan.close.length && !win) throw new Error('On this system, close the app yourself. After that, npm run restart starts the new one.');
  if (o.dryRun) {
    console.log(plan.close.length ? `Would close process ${plan.close.join(', ')}, which is not working.` : 'WikiManitas is not open.');
    return console.log(`Would start: ${exe}`);
  }
  // Only of processes that are gone: another program can have the number by now, and that is no concern of ours.
  for (const pid of stale) if (!alive(pid)) rmSync(join(folder, `${pid}.json`), { force: true });
  for (const pid of plan.close) {
    if (!windows(pid, true) && alive(pid)) throw new Error(`No window of process ${pid} could be closed. Close the app yourself.`);
    console.log(`Closing WikiManitas (process ${pid})`);
  }
  // It can take a moment: the app installs an update when it ends. When work just began, it asks its question.
  if (!await until(() => !plan.close.some(alive), 30)) throw new Error('WikiManitas is still open. Look whether it asks you something. The new build was not started.');
  const child = spawn(exe, [], { cwd: dirname(exe), detached: true, stdio: 'ignore' });
  let failed = null;
  child.on('error', (e) => (failed = e));
  child.on('exit', (code) => (failed ??= new Error(`it ended right away (${code})`)));
  child.unref();
  const ready = () => failed || (statuses(folder).some((s) => s.pid === child.pid) && (!win || windows(child.pid) > 0));
  if (!await until(ready, 60) || failed) throw new Error(`The new build did not start well: ${failed?.message ?? 'no window that reacts after a minute'}`);
  console.log(`WikiManitas runs (process ${child.pid}): ${exe}`);
}

if (process.argv[1] && realpathSync(process.argv[1]) === realpathSync(fileURLToPath(import.meta.url)))
  main().catch((e) => { console.error(e.message); process.exitCode = 1; });
