/** A link of a script that wants to put a template on top of a page: its address for editing has the template itself as `preload`, such as "Nuweg|Reason".
 *  On the wiki, that script fills in the page and sends it by itself. Here it becomes { title, top }, for the editor of the app: you publish it.
 *  Anything else gives null, also an ordinary `preload`, which is the name of a page. origin: "https://nl.wikipedia.org". */
export function templateLink(href, origin) {
  let u;
  try {
    u = new URL(href, origin);
  } catch {
    return null;
  }
  if (u.origin !== origin || u.searchParams.get('action') !== 'edit') return null;
  const title = (u.searchParams.get('title') ?? '').replace(/_/g, ' ').trim(),
    top = (u.searchParams.get('preload') ?? '').trim();
  // No page can have this sign in its name.
  return title && /^[^|{}[\]<>\n]{1,100}\|[^{}<>\n]{1,300}$/.test(top) ? { title, top } : null;
}
/** Is this template already in the text? */
export function hasTemplate(text, top) {
  const name = top
    .split('|')[0]
    .trim()
    .replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    .replace(/[ _]+/g, '[ _]+');
  return new RegExp(`\\{\\{\\s*${name}\\s*[|}]`, 'i').test(text);
}
