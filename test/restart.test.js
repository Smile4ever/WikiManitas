// node --test test/restart.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { join } from 'node:path';
import { belongs, dataFolder, decide, match, options, parse, processes, until } from '../restart.mjs';

const file = (pid, started, work = []) => ({ pid, exe: 'x', version: '0.22.0', started, busy: work.length > 0, work });
const app = (pid, started) => ({ pid, path: `C:\\${pid}\\wikimanitas.exe`, started });
const plan = (apps, files, o) => decide(match(apps, files).apps, o);

test('closes an app that does nothing, and nothing when none is open', () => {
  assert.deepEqual(plan([app(5, 100)], [file(5, 101)]), { close: [5] });
  assert.deepEqual(plan([], []), { close: [] });
});
test('never closes an app that is working', () => {
  const r = plan([app(5, 100)], [file(5, 101, ['task', 'ai'])], { closeUnknown: true, all: true });
  assert.equal(r.close, undefined);
  assert.match(r.refuse, /a task, a question to the AI/);
  // A newer app can have work that this script does not know.
  assert.match(plan([app(5, 100)], [file(5, 101, ['dream'])]).refuse, /dream/);
});
test('an older version cannot say it, so only with a flag', () => {
  assert.match(plan([app(5, 100)], []).refuse, /older version/);
  assert.deepEqual(plan([app(5, 100)], [], { closeUnknown: true }), { close: [5] });
});
test('a file of another process with the same number does not count', () => {
  assert.ok(belongs(file(5, 100), app(5, 101)) && belongs(file(5, 130), app(5, 100)));
  const old = match([app(5, 5000)], [file(5, 100), file(8, 100)]);
  assert.equal(old.apps[0].status, null);
  assert.deepEqual(old.stale, [5, 8]);
  assert.ok(decide(old.apps).refuse);
});
test('more than one copy', () => {
  const two = [app(5, 100), app(6, 200)], files = [file(5, 101), file(6, 201)];
  assert.match(plan(two, files).refuse, /more than once/);
  assert.deepEqual(plan(two, files, { all: true }), { close: [5, 6] });
  assert.match(plan(two, [files[0], file(6, 201, ['five'])], { all: true }).refuse, /process 6/);
  assert.match(plan(two, [files[0]], { all: true }).refuse, /cannot say/);
});
test('a file that is not complete does not count', () => {
  assert.equal(parse('{"pid":5,'), null);
  assert.equal(parse('{"pid":5,"started":1,"work":[]}'), null);
  assert.equal(parse('null'), null);
  assert.deepEqual(parse(JSON.stringify(file(5, 1))), file(5, 1));
});
test('the data folder and the options', () => {
  assert.equal(dataFolder({ WIKIMANITAS_DATA: 'here' }, 'win32', 'h', 'id'), 'here');
  assert.equal(dataFolder({ APPDATA: 'roaming' }, 'win32', 'h', 'id'), join('roaming', 'id'));
  assert.equal(dataFolder({}, 'linux', 'h', 'id'), join('h', '.local', 'share', 'id'));
  assert.deepEqual(options(['--dry-run', '--exe=a b']), { dryRun: true, closeUnknown: false, all: false, exe: 'a b' });
  assert.throws(() => options(['--force']), /Unknown option/);
});
test('the processes of Linux and macOS', () => {
  const out = '  12       02:05 /opt/wikimanitas\n  13 1-01:00:00 /Applications/WikiManitas.app/Contents/MacOS/wikimanitas\n  14       00:01 /usr/bin/node\n';
  assert.deepEqual(processes(out, 100000).map((p) => [p.pid, p.started]), [[12, 99875], [13, 10000]]);
});
test('gives up after a while', async () => {
  let n = 0;
  assert.equal(await until(() => ++n > 2, 5, 1), true);
  assert.equal(await until(() => false, 0, 1), null);
});
