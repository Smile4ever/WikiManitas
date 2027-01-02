// Reads and writes TemplateData, the documentation of the parameters of a template. It is JSON on the page of the template
// or on a subpage. What people wrote there stays as it is, in the same order; the app only adds what is missing.
const BLOCK = /<templatedata\s*>([^]*?)<\/templatedata\s*>/i;
/** The documentation in a text: its place, and what is in it. `data` is null if that is not valid JSON. */
export function readData(text) {
  const m = BLOCK.exec(text ?? '');
  if (!m) return null;
  let data = null;
  try {
    data = m[1].trim() ? JSON.parse(m[1]) : {};
  } catch {
    /* stays null */
  }
  if (typeof data !== 'object' || Array.isArray(data)) data = null;
  return { from: m.index, until: m.index + m[0].length, data };
}
/** Names and other names that are documented. */
export const documented = (data) =>
  new Set(Object.entries(data?.params ?? {}).flatMap(([n, p]) => [n, ...(p?.aliases ?? [])]));
/** Parameters in the code that still need an explanation. */
export function unexplained(data, names) {
  const done = new Set(
    Object.entries(data?.params ?? {}).flatMap(([n, p]) =>
      p?.description || p?.inherits || p?.deprecated ? [n, ...(p.aliases ?? [])] : (p?.aliases ?? []),
    ),
  );
  return names.filter((n) => !done.has(n));
}
/** Adds the parameters `fields` of the code, and what the AI `said` about them, where nothing is filled in yet. */
export function complete(data, fields, said = null) {
  const out = JSON.parse(JSON.stringify(data ?? {})),
    known = documented(out);
  const params = (out.params ??= {}),
    order = Array.isArray(out.paramOrder) ? out.paramOrder : data?.params ? null : (out.paramOrder = []);
  for (const f of fields) {
    if (known.has(f.name)) continue;
    // Code in the fallback says nothing to whoever fills in the template.
    params[f.name] = f.fallback && !/[{<[\n]/.test(f.fallback) ? { default: f.fallback } : {};
    order?.push(f.name);
  }
  for (const p of said?.parameters ?? []) {
    const old = params[p.name];
    if (!old) continue;
    const { label, description, type, ...rest } = old;
    const add = {
      label: label ?? p.label,
      description: description ?? p.description,
      type: type ?? p.kind,
      ...rest,
      example: rest.example ?? p.example,
    };
    // Somebody who documented a parameter also decided whether it matters.
    if (!known.has(p.name) && p.suggested) add.suggested = true;
    params[p.name] = Object.fromEntries(
      Object.entries(add).filter(([k, v]) => k in old || (v !== undefined && v !== '')),
    );
  }
  if (!data?.params) out.format ??= fields.length > 5 ? 'block' : 'inline';
  return out.description || !said?.template ? out : { ...out, description: said.template };
}
/** Where the documentation goes in the text of a template page, and what comes there: [from, until, text]. */
export function placeData(text, data) {
  const block = `<templatedata>\n${JSON.stringify(data, null, '\t')}\n</templatedata>`,
    now = readData(text);
  if (now) return [now.from, now.until, block];
  // Outside <noinclude> it would end up in every article.
  const end = text.toLowerCase().lastIndexOf('</noinclude>');
  if (end < 0) return [text.length, text.length, `<noinclude>\n${block}\n</noinclude>`];
  return [end, end, `${text[end - 1] === '\n' ? '' : '\n'}${block}\n`];
}
