// The sums behind the map on which you choose coordinates, and how those get into a template.
export const SIZE = 256,
  MOST_ZOOM = 19;
const EDGE = 85.0511;
const between = (n, low, high) => Math.min(Math.max(n, low), high);

/** Where a place is on a map of the whole world at this zoom level, in pixels. */
export function project({ lat, lon }, z) {
  const s = Math.sin((between(lat, -EDGE, EDGE) * Math.PI) / 180),
    world = SIZE * 2 ** z;
  return { x: ((lon + 180) / 360) * world, y: (0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI)) * world };
}
export function unproject({ x, y }, z) {
  const world = SIZE * 2 ** z,
    lon = ((((x / world) % 1) + 1) % 1) * 360 - 180;
  return { lat: (Math.atan(Math.sinh(Math.PI * (1 - (2 * between(y, 0, world)) / world))) * 180) / Math.PI, lon };
}
/** The pieces of the map in a window of this size, and where they go. The world repeats itself from east to west. */
export function pieces(middle, z, width, height) {
  const c = project(middle, z),
    left = Math.round(c.x - width / 2),
    up = Math.round(c.y - height / 2),
    n = 2 ** z,
    out = [];
  for (let y = Math.max(0, Math.floor(up / SIZE)); y * SIZE < up + height && y < n; y++) {
    for (let x = Math.floor(left / SIZE); x * SIZE < left + width; x++)
      out.push({ key: `${z}/${x}/${y}`, z, x: ((x % n) + n) % n, y, left: x * SIZE - left, top: y * SIZE - up });
  }
  return out;
}
/** How many decimals a click is worth: about three pixels at this zoom level. */
export const decimals = (z) => between(Math.round(-Math.log10((3 * 360) / (SIZE * 2 ** z))), 0, 5);
/** The place as text, no more exact than the map was: [latitude, longitude]. */
export const rounded = ({ lat, lon }, z) =>
  [lat, lon].map((n) => n.toFixed(decimals(z)).replace(/^-(0(?:\.0+)?)$/, '$1'));

const PLAIN = /^\s*([-+]?\d{1,2}(?:\.\d+)?)\s*,\s*([-+]?\d{1,3}(?:\.\d+)?)\s*$/;
/** "51.05, 3.7253" as a place, with the zoom level that suits its decimals. Otherwise null. */
export function placeOf(text) {
  const m = PLAIN.exec(text ?? '');
  return m ? place(m[1], m[2]) : null;
}
function place(a, b) {
  const lat = Number(a),
    lon = Number(b);
  if (Math.abs(lat) > 90 || Math.abs(lon) > 180) return null;
  const n = Math.max(...[a, b].map((x) => String(x).split('.')[1]?.length ?? 0));
  return { lat, lon, zoom: [4, 7, 10, 13, 16][n] ?? 17 };
}

// {{coord}} has this name on most Wikipedias. Others, such as the German one, have templates of their own.
const COORD = /\{\{\s*coord\s*\|([^{}[\]]*)\}\}/i;
const NUMBER = /^\d+(?:\.\d+)?$/,
  SIGNED = /^[-+]?\d+(?:\.\d+)?$/;
/** The place in {{coord|51|3|N|3|43|E|display=title}}: where its parameters end, and whether they have letters. */
function read(inside) {
  const parts = inside.split('|'),
    p = parts.map((x) => x.trim()),
    ns = p.findIndex((x) => /^[NS]$/i.test(x));
  if (ns < 0) {
    // A third number would be something else than a place.
    if (!SIGNED.test(p[0] ?? '') || !SIGNED.test(p[1] ?? '') || SIGNED.test(p[2] ?? '')) return null;
    const at = place(p[0], p[1]);
    return at && { at, rest: parts.slice(2), letters: false };
  }
  const ew = p.findIndex((x, i) => i > ns && /^[EW]$/i.test(x));
  const sum = (from, to) => {
    const n = p.slice(from, to);
    return n.length > 0 && n.length < 4 && n.every((x) => NUMBER.test(x))
      ? n.reduce((s, x, i) => s + Number(x) / 60 ** i, 0)
      : NaN;
  };
  const a = sum(0, ns) * (/s/i.test(p[ns]) ? -1 : 1),
    b = ew < 0 ? NaN : sum(ns + 1, ew) * (/w/i.test(p[ew]) ? -1 : 1);
  const at = Number.isNaN(a + b) ? null : place(a, b);
  const exact = ns === 1 ? null : ([10, 13, 16][ns - 1] ?? 16);
  return at && { at: { ...at, zoom: exact ?? at.zoom }, rest: parts.slice(ew + 1), letters: true };
}
/** The place in a text with {{coord}}, or in "51.05, 3.72". */
export function found(text) {
  const m = COORD.exec(text ?? '');
  return m ? (read(m[1])?.at ?? null) : placeOf(text);
}
/** The same text with another place in {{coord}}. What else the template has stays. Null if the app does not understand it. */
export function replaced(text, [lat, lon]) {
  const m = COORD.exec(text ?? ''),
    r = m && read(m[1]);
  if (!r) return null;
  const size = (n) => n.replace('-', '');
  const now = r.letters
    ? [size(lat), lat.startsWith('-') ? 'S' : 'N', size(lon), lon.startsWith('-') ? 'W' : 'E']
    : [lat, lon];
  const at = m.index + m[0].indexOf('|') + 1;
  return text.slice(0, at) + [...now, ...r.rest].join('|') + text.slice(m.index + m[0].length - 2);
}

const LAT = /^(?:lat|latitude|lat_?deg|latd|breedtegraad|latitud|latitudine|breitengrad)$/i,
  LON = /^(?:lon|long|longitude|lon_?deg|longd|lengtegraad|longitud|longitudine|längengrad)$/i;
const BOTH =
  /^(?:coord|coords|coordinates|coordinate|coor|coordinaten|coördinaten|coordonnées|coordenadas|koordinaten|coordinates_wikidata)$/i;
/** Which parameters of a template hold a place: { lat, lon }, { both } or null. `names` are the parameters, `values` what is filled in. */
export function fields(names, values, wiki) {
  const lat = names.find((n) => LAT.test(n)),
    lon = names.find((n) => LON.test(n)),
    filled = (n) => (values[n] ?? '').trim();
  // With minutes and seconds in other parameters, a number with decimals would be wrong.
  const parts = names.some(
    (n) => /^(?:lat|lon|long)_?(?:m|min|s|sec|minutes|seconds|NS|EW|dir)$/i.test(n) && filled(n),
  );
  if (lat && lon && !parts && [lat, lon].every((n) => !filled(n) || SIGNED.test(filled(n)))) return { lat, lon };
  const both = names.find((n) => BOTH.test(n) && (found(filled(n)) || (!filled(n) && wiki === 'en.wikipedia.org')));
  return both ? { both } : null;
}
/** What the parameters become: [name, value] pairs. */
export function filled(at, values, text) {
  if (at.lat)
    return [
      [at.lat, text[0]],
      [at.lon, text[1]],
    ];
  const was = values[at.both] ?? '';
  return [
    [
      at.both,
      !was.trim() ? `{{coord|${text.join('|')}|display=inline,title}}` : (replaced(was, text) ?? text.join(', ')),
    ],
  ];
}
