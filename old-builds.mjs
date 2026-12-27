// Removes old builds: `src-tauri/target` in other copies of WikiManitas in the temporary folder of the
// computer. npm runs this after a build that worked (`postquick` and `postrelease` in package.json).
// It also removes the renamed older apps in the `target` of this copy.
// `node old-builds.mjs --dry-run` only says what would go.
//
// Only what Cargo made goes, the copy of the code stays. A build stays when it is this one, when something
// happened in it in the last hour (another build may be busy), or when its app is still open.
import { closeSync, existsSync, openSync, readFileSync, readdirSync, realpathSync, statSync } from 'node:fs';
import { rename, rm } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const HOUR = 60 * 60 * 1000;
const DEPTH = 5; // how many folders below the temporary folder a copy can be
const SKIP = /^(node_modules|target|\.git|wikimanitas-(e2e|real)-.*)$/;
const dryRun = process.argv.includes('--dry-run');
const temp = realpathSync.native(tmpdir());
const here = realpathSync.native(dirname(fileURLToPath(import.meta.url)));

const isOurs = folder => {
  try { return JSON.parse(readFileSync(join(folder, 'package.json'), 'utf8')).name === 'wikimanitas'; } catch { return false; }
};

// Links are not followed: `isDirectory` is false for them.
function* copies(folder, depth) {
  let entries;
  try { entries = readdirSync(folder, { withFileTypes: true }); } catch { return; }
  if (entries.some(e => e.name === 'src-tauri' && e.isDirectory()) && isOurs(folder)) { yield folder; return; }
  if (!depth) return;
  for (const e of entries) if (e.isDirectory() && !SKIP.test(e.name)) yield* copies(join(folder, e.name), depth - 1);
}

// Cargo adds and removes files in these folders all the time while it builds.
function lastUsed(target) {
  let last = 0;
  const look = path => { try { last = Math.max(last, statSync(path).mtimeMs); } catch { /* not there */ } };
  look(target);
  for (const e of readdirSync(target, { withFileTypes: true })) {
    if (!e.isDirectory()) continue;
    for (const part of ['', 'deps', 'incremental', '.fingerprint', 'build']) look(join(target, e.name, part));
  }
  return last;
}

// Windows refuses to open a program for writing while it runs. Renaming its folder does work, so that says nothing.
function isRunning(target) {
  if (process.platform !== 'win32')
    return execFileSync('ps', ['-A', '-o', 'args='], { encoding: 'utf8', maxBuffer: 1 << 26 }).includes(target);
  for (const kind of readdirSync(target, { withFileTypes: true })) {
    if (!kind.isDirectory()) continue;
    for (const name of readdirSync(join(target, kind.name))) {
      if (!name.endsWith('.exe')) continue;
      try { closeSync(openSync(join(target, kind.name, name), 'r+')); } catch { return true; }
    }
  }
  return false;
}

async function clean(copy) {
  const target = join(copy, 'src-tauri', 'target');
  const leaving = join(copy, 'src-tauri', 'target-old');
  if (!dryRun) await rm(leaving, { recursive: true, force: true, maxRetries: 3 }); // left by a run that was stopped
  if (!['CACHEDIR.TAG', '.rustc_info.json'].some(f => existsSync(join(target, f)))) return; // not made by Cargo
  if (Date.now() - lastUsed(target) < HOUR) return console.log(`Kept, used in the last hour: ${target}`);
  if (isRunning(target)) return console.log(`Kept, in use: ${target}`);
  if (dryRun) return console.log(`Would remove: ${target}`);
  try { await rename(target, leaving); } catch { return console.log(`Kept, in use: ${target}`); }
  await rm(leaving, { recursive: true, force: true, maxRetries: 3 });
  console.log(`Removed old build: ${target}`);
}

// Windows can't overwrite an app that is open, so it is renamed to `wikimanitas-old….exe` before a build.
async function cleanRenamed(target) {
  for (const kind of ['debug', 'release']) {
    let names;
    try { names = readdirSync(join(target, kind)); } catch { continue; }
    for (const name of names.filter(n => /^wikimanitas-old.*\.exe$/.test(n))) {
      const file = join(target, kind, name);
      if (dryRun) { console.log(`Would remove, unless it is in use: ${file}`); continue; }
      try { await rm(file); console.log(`Removed old build: ${file}`); } catch { console.log(`Kept, in use: ${file}`); }
    }
  }
}

// The build itself worked, so a problem here is only reported.
await cleanRenamed(join(here, 'src-tauri', 'target'));
for (const copy of copies(temp, DEPTH)) {
  if (copy === here) continue;
  try { await clean(copy); } catch (e) { console.warn(`Could not clean up ${copy}: ${e.message}`); }
}
