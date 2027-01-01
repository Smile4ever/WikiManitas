import { test } from 'node:test';
import assert from 'node:assert/strict';
import { answerable, archiveNames, archiveOf, arrange, begin, byYear, clean, find, headerOf, inOrder, isHeader, keyOf, newest, news, openFirst, targetOf, topicHtml } from '../src/talk.js';

const said = (author, time, html = '', more = {}) => ({ id: `c-${author}-${time}`, author, time, html, depth: 1, elsewhere: '', ...more });
const A = { id: 'a', heading: 'Cup', intro: '', items: [said('An', '2026-05-01'), said('Bo', '2026-05-09', '<p>Très hot</p>', { depth: 2 })] };
const B = { id: 'b', heading: 'Tea', intro: '', items: [said('Cy', '2026-05-05'), { heading: 'Vote', level: 3, id: 'v', html: '' }, said('An', '2026-05-06')] };
const TOP = { id: 't', heading: '', intro: '<div>Header</div>', items: [] };
const C = { id: 'c', heading: 'Empty', intro: '<p>x</p>', items: [] };
const ALL = [TOP, B, A, C];
const LABELS = { reply: 'Reply', fresh: 'New', nobody: 'Not signed', elsewhere: 'On another page' };

test('the last activity comes first, and the top of the page stays at the top', () => {
  assert.deepEqual(arrange(ALL).map((t) => t.id), ['t', 'a', 'b', 'c']);
  assert.deepEqual(arrange(ALL, { order: 'page' }).map((t) => t.id), ['t', 'b', 'a', 'c']);
  // Without times, as on a wiki without DiscussionTools, the lowest topic is the newest.
  const bare = [1, 2].map((id) => ({ id, heading: `${id}`, items: [said('An', '')] }));
  assert.deepEqual(arrange(bare).map((t) => t.id), [2, 1]);
});
test('what is above the first heading is a header, unless people talk there', () => {
  assert.equal(headerOf(ALL), TOP);
  const talk = { ...TOP, items: [said('An', '2026-05-01')] };
  assert.equal(headerOf([talk, A]), undefined);
  assert.deepEqual([TOP, talk, C].map(isHeader), [true, false, false]);
  // Only a style or nothing at all gives no empty box.
  for (const intro of ['', '<style data-x="1">.a{color:red}</style>\n']) assert.equal(headerOf([{ ...TOP, intro }]), undefined);
  assert.ok(headerOf([{ ...TOP, intro: '<img src="x.png">' }]));
});
test('the three topics with the latest activity are open at first', () => {
  const D = { id: 'd', heading: 'Milk', intro: '', items: [said('Di', '2026-04-01')] };
  assert.deepEqual(openFirst([TOP, D, B, A, C]), ['a', 'b', 'd']);
  assert.deepEqual(openFirst([TOP, A]), ['a']);
});
test('searching looks at subjects, names and text', () => {
  const ids = (text) => arrange(ALL, { text }).map((t) => t.id);
  assert.deepEqual([ids('tres'), ids('cy'), ids('vote'), ids('header')], [['a'], ['b'], ['b'], ['t']]);
});
test('new is what others wrote since your last visit', () => {
  assert.equal(newest(ALL), '2026-05-09');
  assert.equal(news(A, '2026-05-02', 'An'), 1);
  assert.equal(news(B, '2026-05-02', 'An'), 1);
  assert.equal(news(B, null, 'An'), 0);
  assert.deepEqual(arrange(ALL, { only: true, since: '2026-05-08', own: 'An' }).map((t) => t.id), ['a']);
});
test('a draft finds its comment again', () => {
  const x = A.items[1];
  assert.deepEqual(find(ALL, keyOf(A, x)), { t: A, x });
  assert.deepEqual(find(ALL, keyOf(C)), { t: C });
  assert.equal(find([B], keyOf(A, x)), null);
  const bare = { ...A, items: [{ ...x, id: '', stamp: '10:00' }] };
  assert.equal(find([bare], keyOf(bare, bare.items[0])).x.author, 'Bo');
  assert.deepEqual(targetOf(bare, bare.items[0]), { id: '', heading: 'Cup', author: 'Bo', stamp: '10:00' });
  assert.deepEqual(targetOf(C), { id: '', heading: 'Empty', author: '', stamp: '' });
});
test('only signed comments of this page can be answered', () => {
  const t = { heading: 'x', items: [said('', ''), said('An', '1', '', { elsewhere: 'Talk:B' }), said('Bo', '1')] };
  assert.deepEqual(answerable(t).map((x) => x.author), ['Bo']);
  const html = topicHtml(t, { words: LABELS });
  assert.deepEqual([...html.matchAll(/data-reply="(\d)"/g)].map((m) => m[1]), ['2']);
  assert.ok(html.includes('Not signed') && html.includes('On another page: Talk:B'));
  assert.ok(!topicHtml(t, { words: LABELS, canReply: false }).includes('data-reply'));
});
test('names and subjects are text, and depth and order are kept', () => {
  const t = { heading: 'x', items: [said('<b onclick="x">', '2', 'hi', { depth: 3 }), { heading: '<script>', level: 3, html: '' }] };
  const html = topicHtml(t, { words: LABELS, since: '1', own: 'An', language: 'ar' });
  assert.ok(!html.includes('<b onclick') && !html.includes('<script>'));
  assert.ok(html.includes('--d:2') && html.includes('dir="rtl"') && html.includes('<i>New</i>'));
});
test('links of the wiki, without the data of the parser', () => {
  assert.equal(clean(`<a rel="mw:WikiLink" href="./User:An" data-mw='{"a":"b"}' id="x">An</a> href="./x"`), '<a rel="mw:WikiLink" href="/wiki/User:An" id="x">An</a> href="./x"');
  assert.equal(begin({ html: '<p>One&nbsp;&amp; <b>two</b></p>' }), 'One & two');
  assert.equal(begin({ html: 'abcdef' }, 3), 'abc…');
});
test('archives', () => {
  assert.equal(archiveOf('Talk:Coffee/Archive 3'), 'Talk:Coffee');
  assert.equal(archiveOf('Overleg gebruiker:An/Archief/2020'), 'Overleg gebruiker:An');
  assert.equal(archiveOf('ノート:コーヒー/過去ログ1'), 'ノート:コーヒー');
  assert.equal(archiveOf('Talk:Coffee/GA1'), '');
  assert.equal(archiveOf('Talk:Archive'), '');
  assert.deepEqual(inOrder(['A 10', 'A 2']), ['A 2', 'A 10']);
});

test('archives by year follow the names that are there', () => {
  const t = 'Overleg gebruiker:An', names = (subs, l = 'nl') => archiveNames(t, subs.map((x) => `${t}/${x}`), l);
  assert.deepEqual(names(['Archief', 'ArchiefDeel1', 'ArchiefDeel5', 'Kladblok']), { name: 'Archief %%year%%', list: `${t}/Archief` });
  assert.deepEqual(names(['Archief/2019', 'Archief/2020', 'Archief/2020-05']), { name: 'Archief/%%year%%', list: '' });
  assert.deepEqual(names([], 'de'), { name: 'Archiv %%year%%', list: '' });
  assert.equal(names(['Kladblok'], 'fi').name, 'Archive %%year%%');
  for (const l of ['nl', 'pl', 'id', 'vi', 'ur', 'bn', 'hi', 'zh', 'fa']) assert.equal(archiveOf(`${t}/${names([], l).name}`), t, l);
});
test('topics per year, without this year and without a date', () => {
  const all = [{ heading: 'A', year: 2025 }, { heading: 'B', year: null }, { heading: 'C', year: 2024 }, { heading: 'D', year: 2027 }, { heading: 'E', year: 2025 }];
  assert.deepEqual(byYear(all, 2027).map((y) => [y.year, y.topics.map((x) => x.n)]), [[2024, [2]], [2025, [0, 4]]]);
});
