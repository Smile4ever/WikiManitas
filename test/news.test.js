// node --test test/news.test.js
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { linked, newer, unseen, versions } from '../src/news.js';
import { blocks } from '../src/markdown.js';
import { SUMMARY } from '../src/newsummary.js';

const TEXT = '# Changelog\n\nIntro.\n\n## 0.22.0 (not released yet)\n\n### Added\n\n- New. [More](docs/manual/log.md#x).\n\n## 0.21.0 (2026-12-31)\n\n- Old.\n\n## Notes\n\nNo version.\n\n## 0.9.0 (2026-12-01)\n';
test('reads the versions, also one that is not released yet', () => {
  const v = versions(TEXT);
  assert.deepEqual(v.map((x) => [x.version, x.date]), [['0.22.0', ''], ['0.21.0', '2026-12-31'], ['0.9.0', '2026-12-01']]);
  assert.equal(v[1].text, '- Old.');
  assert.match(v[0].text, /\(https:\/\/github\.com\/Smile4ever\/WikiManitas\/blob\/main\/docs\/manual\/log\.md#x\)/);
});
test('which versions are new to you', () => {
  const v = versions(TEXT);
  assert.deepEqual(unseen(v, '0.9.0'), ['0.22.0', '0.21.0']);
  assert.deepEqual(unseen(v, '0.22.0'), []);
  assert.deepEqual(unseen(v, ''), ['0.22.0']);
  assert.ok(newer('0.10.0', '0.9.9') && !newer('0.9.0', '0.9.0') && !newer('1.0.0-beta', '0.9.0') && !newer('1.0.0', undefined));
});
test('leaves addresses alone, and opens nothing but the web', () => {
  assert.equal(linked('[a](https://x.org/b) [c](#d)'), '[a](https://x.org/b) [c](#d)');
  assert.equal(blocks('[a](javascript:x)')[0].parts[0].kind, 'text');
});
test('every link in the real changelog can be opened', () => {
  const v = versions(readFileSync('CHANGELOG.md', 'utf8').replace(/\r/g, ''));
  assert.ok(v.length > 8 && v.every((x) => x.text));
  assert.ok(v.every((x) => !/\]\((?!https:\/\/)[^)]*\.md/.test(x.text)));
});
test('the summary is about the newest version with something new', () => {
  const minor = (v) => v.split('.').slice(0, 2).join('.');
  assert.equal(minor(SUMMARY.version), minor(JSON.parse(readFileSync('package.json', 'utf8')).version), 'write new sentences in src/newsummary.js');
  assert.ok(versions(readFileSync('CHANGELOG.md', 'utf8')).some((v) => v.version === SUMMARY.version));
  assert.ok(SUMMARY.lines.length && SUMMARY.lines.length <= 5);
});
