// Messages are written for several things at once. In Dutch this makes "1 pagina's bekeken" into "1 pagina bekeken".
const ONE = {
  "pagina's": 'pagina', "alinea's": 'alinea', secties: 'sectie', regels: 'regel', tekens: 'teken', beschrijvingen: 'beschrijving', titels: 'titel', zinnen: 'zin',
  voorstellen: 'voorstel', kandidaten: 'kandidaat', artikelen: 'artikel', wijzigingen: 'wijziging', bewerkingen: 'bewerking', verwijzingen: 'verwijzing', voetnoten: 'voetnoot',
  punten: 'punt', taken: 'taak', dagen: 'dag', rijen: 'rij', talen: 'taal', woorden: 'woord', links: 'link', afbeeldingen: 'afbeelding', 'categorieën': 'categorie', zoekopdrachten: 'zoekopdracht',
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
  if (subject) return out.replace(/^[^.,]*/, (x) => x.replace(/(?<= )(zijn|hebben|worden|wachten|passen|staan)(?= )/g, (v) => VERB[v]).replace(' artikel die nog niet bestaan', ' artikel dat nog niet bestaat'));
  return out.replace(/^Er zijn /, 'Er is ').replace(/^Er wachten /, 'Er wacht ');
}
