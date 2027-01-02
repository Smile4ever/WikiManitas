// What a conversation is called in its tab and in the lists: the first question, short, with the page instead of its address.
import { bare } from './linkat.js';
const MOST = 40;
/** The page behind an address of a wiki; of another address the part that says something. */
function readable(address) {
  if (!URL.canParse(address)) return address;
  const u = new URL(address);
  let title = u.searchParams.get('title');
  if (!title && u.pathname.startsWith('/wiki/'))
    try {
      title = decodeURIComponent(u.pathname.slice(6));
    } catch {
      /* not a valid address: shown as it is */
    }
  return title?.replaceAll('_', ' ').trim() || address.replace(/^https?:\/\/(?:www\.)?/i, '').replace(/\/$/, '');
}
export function subject(question) {
  const s = question
    .replace(/https?:\/\/[^\s[\]<>"{}|]+/gi, (m) => {
      const url = bare(m);
      return readable(url) + m.slice(url.length);
    })
    .replace(/\s+/g, ' ')
    .trim();
  if (s.length <= MOST) return s;
  // Between two words, unless that leaves too little.
  const cut = s.slice(0, MOST + 1).lastIndexOf(' ');
  return `${s.slice(0, cut > MOST / 2 ? cut : MOST)}…`;
}
