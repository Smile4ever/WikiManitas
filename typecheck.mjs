// Checks the types in the interface with svelte-check. The types are in comments (JSDoc); the code stays JavaScript.
// svelte-check also reads what a file imports, so it can't leave out a file by itself. That is why this script exists:
// it counts only what is in files that are not in unchecked.js.
// node typecheck.mjs         fails on a mistake in a checked file
// node typecheck.mjs all     also shows what is wrong in the files of unchecked.js
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { UNCHECKED } from './unchecked.js';

// Svelte advises a newer way to write some things. Those are not mistakes.
const advice = (x) => x.type === 'WARNING' && /_deprecated$/.test(x.code);

const program = join(dirname(createRequire(import.meta.url).resolve('svelte-check/package.json')), 'bin/svelte-check');
const r = spawnSync(process.execPath, [program, '--tsconfig', './jsconfig.json', '--output', 'machine-verbose'], {
  cwd: import.meta.dirname,
  encoding: 'utf8',
  maxBuffer: 64 * 1024 * 1024,
});
// Each line is a time, and then what was found as JSON or a word such as COMPLETED.
const lines = (r.stdout ?? '').split(/\r?\n/).map((l) => l.replace(/^\d+ /, ''));
if (!lines.some((l) => l.startsWith('COMPLETED'))) {
  console.error('svelte-check did not finish.', r.error ?? '', r.stdout, r.stderr);
  process.exit(1);
}
const found = lines
  .filter((l) => l.startsWith('{'))
  .map((l) => JSON.parse(l))
  .map((x) => ({ ...x, file: x.filename.replaceAll('\\', '/') }))
  .filter((x) => !advice(x));
const show = ({ file, start, type, message }) =>
  console.log(`${file}:${start.line + 1}:${start.character + 1} ${type.toLowerCase()}: ${message}`);

const later = found.filter((x) => UNCHECKED.includes(x.file)),
  wrong = found.filter((x) => !UNCHECKED.includes(x.file));
if (process.argv[2] === 'all') later.forEach(show);
wrong.forEach(show);
console.log(`Types: ${wrong.length} wrong. In the files of unchecked.js: ${later.length}.`);
process.exit(wrong.length ? 1 : 0);
