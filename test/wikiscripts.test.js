// The file that runs the scripts of somebody's own common.js, with a page and a MediaWiki that are only just enough.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const code = readFileSync(new URL('../src-tauri/src/extensions/wikiscripts.js', import.meta.url), 'utf8');
/** Runs these scripts, and gives what they wrote in `said`, and what MediaWiki itself was asked for. */
async function run(files, { names = {}, pages = [], start = [] }) {
  const said = [], asked = [], wrong = [], styles = [];
  const window = { said, mw: { loader: { load: (n) => asked.push(n), getScript: (n) => { asked.push(n); return Promise.resolve(); }, using: async () => {} } } };
  window.window = window;
  const document = { createElement: () => ({}), head: { append: (e) => styles.push(e.textContent) }, querySelector: () => null };
  const all = Object.fromEntries(Object.entries(files).map(([key, text]) => [key, { key, text, css: key.endsWith('.css') }]));
  await Function('window', 'document', 'console', `return (${code}\n)`)(window, document, { error: (...a) => wrong.push(a[0]) })({ files: all, names, pages, start });
  return { said, asked, wrong, styles, window };
}
test('runs what was chosen, once', async () => {
  const r = await run({ a: 'said.push("a")', b: 'said.push("b"); importScript("User:X/a.js")' }, { names: { 'User:X/a.js': 'a' }, start: ['a', 'b', 'a'] });
  assert.deepEqual(r.said, ['a', 'b']);
});
test('a mistake in one does not stop the others', async () => {
  const r = await run({ a: 'throw new Error("no")', b: 'this is not a script', c: 'said.push("c")' }, { start: ['a', 'b', 'c'] });
  assert.deepEqual(r.said, ['c']); assert.deepEqual(r.wrong, ['a', 'b']);
});
test('a script finds another one in each usual way, and a stylesheet too', async () => {
  const r = await run({ a: 'mw.loader.load("//x/b.js"); mw.loader.getScript("//x/c.js").then(() => said.push("then")); importStylesheet("User:X/d.css"); mw.loader.load("mediawiki.util")', b: 'said.push("b")', c: 'said.push("c")', 'd.css': 'p{}' },
    { names: { '//x/b.js': 'b', '//x/c.js': 'c', 'User:X/d.css': 'd.css' }, start: ['a'] });
  await new Promise((done) => setTimeout(done));
  assert.deepEqual(r.said, ['b', 'c', 'then']); assert.deepEqual(r.styles, ['p{}']); assert.deepEqual(r.asked, ['mediawiki.util']);
});
test('what was not taken over is not fetched from elsewhere', async () => {
  const r = await run({ a: 'mw.loader.load("https://example.org/x.js"); importScript("User:X/gone.js"); said.push("on")' }, { start: ['a'] });
  assert.deepEqual(r.asked, []); assert.deepEqual(r.said, ['on']);
});
test('your own page decides, and when it fails its scripts come all the same', async () => {
  const names = { 'User:X/a.js': 'a' }, files = { a: 'said.push("a")' };
  const page = (text) => ({ key: 'p', text, loads: ['a'] });
  assert.deepEqual((await run(files, { names, pages: [page('if (false) importScript("User:X/a.js")')] })).said, []);
  assert.deepEqual((await run(files, { names, pages: [page('undefined_name()')] })).said, ['a']);
});
test('names of one script stay out of another, but what it puts in the window is shared', async () => {
  const r = await run({ a: 'var mine = 1; window.ours = 2', b: 'said.push(typeof mine, ours)' }, { start: ['a', 'b'] });
  assert.deepEqual(r.said, ['undefined', 2]);
});
