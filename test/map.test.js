import test from 'node:test';
import assert from 'node:assert/strict';
import { project, unproject, pieces, decimals, rounded, placeOf, found, replaced, fields, filled } from '../src/map.js';

const near = (a, b, n = 1e-6) => assert.ok(Math.abs(a - b) < n, `${a} ${b}`);

test('a place goes to the map and back', () => {
  for (const at of [{ lat: 51.0536, lon: 3.7253 }, { lat: -33.86, lon: 151.21 }, { lat: 0, lon: 0 }, { lat: 64.1, lon: -179.9 }]) for (const z of [0, 7, 19]) {
    const r = unproject(project(at, z), z);
    near(r.lat, at.lat); near(r.lon, at.lon);
  }
  assert.deepEqual(project({ lat: 0, lon: 0 }, 0), { x: 128, y: 128 });
  near(unproject({ x: 256 + 128, y: 128 }, 0).lon, 0);
  assert.ok(Number.isFinite(project({ lat: 90, lon: 0 }, 3).y));
});
test('the pieces fill the window and exist', () => {
  const p = pieces({ lat: 51, lon: 179.9 }, 4, 600, 300);
  assert.ok(p.every((t) => t.x >= 0 && t.x < 16 && t.y >= 0 && t.y < 16));
  assert.ok(Math.min(...p.map((t) => t.left)) <= 0 && Math.max(...p.map((t) => t.left + 256)) >= 600);
  assert.ok(p.some((t) => t.x === 0) && p.some((t) => t.x === 15));
  assert.equal(new Set(p.map((t) => t.key)).size, p.length);
  // The same piece as on the site of OpenStreetMap.
  assert.ok(pieces({ lat: 51.05, lon: 3.72 }, 4, 10, 10).some((t) => t.x === 8 && t.y === 5));
});
test('no more decimals than the map shows', () => {
  assert.deepEqual([0, 2, 4, 10, 13, 16, 19].map(decimals), [0, 0, 1, 2, 3, 4, 5]);
  assert.deepEqual(rounded({ lat: 51.05361, lon: -3.72529 }, 13), ['51.054', '-3.725']);
  assert.deepEqual(rounded({ lat: -0.00001, lon: 10 }, 10), ['0.00', '10.00']);
});
test('a place that is filled in', () => {
  assert.deepEqual(placeOf('51.0536, 3.7253'), { lat: 51.0536, lon: 3.7253, zoom: 16 });
  assert.deepEqual(placeOf('-33,151')?.zoom, 4);
  for (const s of ['', 'London', '51.05', '91, 0', '0, 181', '51,0536, 3,72']) assert.equal(placeOf(s), null, s);
});
test('coord in every form keeps the rest', () => {
  near(found('{{coord|51|30|N|0|7.5|W|display=title}}').lat, 51.5);
  near(found('{{Coord|33|51|35|S|151|12|E}}').lat, -33.859722, 1e-5);
  near(found('{{coord|43.65|N|79.38|W}}').lon, -79.38);
  const to = ['51.5055', '-0.0754'];
  for (const [a, b] of [
    ['{{coord|51|30|N|0|7|W|type:landmark|display=inline,title}}', '{{coord|51.5055|N|0.0754|W|type:landmark|display=inline,title}}'],
    ['{{Coord|51.5|-0.07|display=title}} (centre)', '{{Coord|51.5055|-0.0754|display=title}} (centre)'],
    ['{{coord|51.5|-0.07}}', '{{coord|51.5055|-0.0754}}'],
  ]) assert.equal(replaced(a, to), b);
  for (const s of ['{{coord|display=title}}', '{{coord|51|30|0|7}}', '{{coord|51|{{{x}}}}}', '{{coord|missing|UK}}', 'London', '{{coord|51|N|3}}']) assert.equal(replaced(s, to), null, s);
});
test('the parameters of an infobox', () => {
  assert.deepEqual(fields(['name', 'latitude', 'longitude'], {}, 'nl.wikipedia.org'), { lat: 'latitude', lon: 'longitude' });
  assert.equal(fields(['lat_d', 'name'], {}, 'en.wikipedia.org'), null);
  assert.equal(fields(['lat', 'lat_m', 'long'], { lat: '51', lat_m: '30' }, ''), null);
  assert.equal(fields(['lat', 'long'], { lat: '51° N' }, ''), null);
  assert.deepEqual(fields(['coordinates'], {}, 'en.wikipedia.org'), { both: 'coordinates' });
  // The app does not know how another wiki writes it, unless there is an example.
  assert.equal(fields(['coordinates'], {}, 'fr.wikipedia.org'), null);
  assert.deepEqual(fields(['coordinates'], { coordinates: '{{coord|1|2}}' }, 'fr.wikipedia.org'), { both: 'coordinates' });
  assert.equal(fields(['coordinates'], { coordinates: 'see map' }, 'en.wikipedia.org'), null);
  assert.deepEqual(filled({ both: 'c' }, {}, ['1', '2']), [['c', '{{coord|1|2|display=inline,title}}']]);
  assert.deepEqual(filled({ both: 'c' }, { c: '3.0, 4.0' }, ['1', '2']), [['c', '1, 2']]);
  assert.deepEqual(filled({ lat: 'a', lon: 'b' }, {}, ['1', '2']), [['a', '1'], ['b', '2']]);
});
