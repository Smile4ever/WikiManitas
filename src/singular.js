// Messages are written for several things at once. This makes "1 pagina's bekeken" into "1 pagina bekeken", and "1 pages" into "1 page".
const ONE = {
  "pagina's": 'pagina',
  "alinea's": 'alinea',
  secties: 'sectie',
  versies: 'versie',
  regels: 'regel',
  tekens: 'teken',
  beschrijvingen: 'beschrijving',
  titels: 'titel',
  zinnen: 'zin',
  voorstellen: 'voorstel',
  kandidaten: 'kandidaat',
  artikelen: 'artikel',
  wijzigingen: 'wijziging',
  bewerkingen: 'bewerking',
  verwijzingen: 'verwijzing',
  voetnoten: 'voetnoot',
  punten: 'punt',
  taken: 'taak',
  dagen: 'dag',
  rijen: 'rij',
  talen: 'taal',
  woorden: 'woord',
  links: 'link',
  afbeeldingen: 'afbeelding',
  categorieën: 'categorie',
  zoekopdrachten: 'zoekopdracht',
  treffers: 'treffer',
  onderwerpen: 'onderwerp',
};
const VERB = { zijn: 'is', hebben: 'heeft', worden: 'wordt', wachten: 'wacht', passen: 'past', staan: 'staat' };
/** Adapts the text of a message, before its values are filled in, to the values that are 1. */
export function singular(s, a) {
  let subject = false;
  const out = s.replace(/\{(\d+)\}( nieuwe)? ([\p{L}']+)/gu, (all, i, adjective = '', noun, at) => {
    if (String(a[i]).trim() !== '1' || !Object.hasOwn(ONE, noun)) return all;
    if (!at || /^ (zijn|hebben|worden|wachten) /.test(s.slice(at + all.length))) subject = true;
    return `{${i}}${adjective} ${ONE[noun]}`;
  });
  if (out === s) return s;
  // The verb goes along when the number is the subject, up to the end of that sentence or a comma.
  if (subject)
    return out.replace(/^[^.,]*/, (x) =>
      x
        .replace(/(?<= )(zijn|hebben|worden|wachten|passen|staan)(?= )/g, (v) => VERB[v])
        .replace(' artikel die nog niet bestaan', ' artikel dat nog niet bestaat'),
    );
  return out.replace(/^Er zijn /, 'Er is ').replace(/^Er wachten /, 'Er wacht ');
}

const NOUNS = new Set(
  (
    'articles candidates categories changes characters days descriptions edits footnotes hits hours images items languages links minutes pages paragraphs parameters points proposals references results rows rules searches ' +
    'seconds sections sentences tasks times titles tokens topics versions words'
  ).split(' '),
);
const VERBS = { are: 'is', have: 'has', were: 'was', fit: 'fits' };
const single = (w) => (w === 'searches' ? 'search' : w.endsWith('ies') ? `${w.slice(0, -3)}y` : w.slice(0, -1));
/** The same for English, also for a message of the core that already has its values in it. */
export const singularEnglish = (s, a = []) =>
  s.replace(
    /(\{(\d+)\}|(?<![\d.,:]|\d[ \u00a0])1) ((?:new|finished|other|table) )?([a-z]+)(?![\w'’-])(?:( no longer)? (are|have|were|fit)\b)?/g,
    (all, number, i, adjective = '', noun, not = '', verb) =>
      (i !== undefined && String(a[i]).trim() !== '1') || !NOUNS.has(noun)
        ? all
        : `${number} ${adjective}${single(noun)}${verb ? `${not} ${VERBS[verb]}` : ''}`,
  );
