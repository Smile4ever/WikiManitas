// Reads the simple Markdown an AI writes: headings, lists, bold, italics, code, links and [[links to pages]].
// Returns plain data, never HTML, so that nothing from the AI can run in the window.
const INLINE = /\[\[:?(?<page>[^[\]|{}<>\n]+)(?:\|(?<name>[^[\]\n]+))?\]\]|\*\*(?<bold>[^\n]+?)\*\*|`(?<code>[^`\n]+)`|\[(?<label>[^\]\n]+)\]\((?<url>https?:\/\/(?:[^\s()]|\([^\s()]*\))+)\)|(?<bare>https?:\/\/(?:[^\s()<>\]]|\([^\s()]*\))*(?:[^\s()<>\].,;:!?'"*]|\([^\s()]*\)))|(?<![\p{L}\p{N}*])\*(?<italic>[^\s*](?:[^*\n]*[^\s*])?)\*(?![\p{L}\p{N}*])/gu;
export function inline(s) {
  const out = [];
  let from = 0;
  for (const m of s.matchAll(INLINE)) {
    if (m.index > from) out.push({ kind: 'text', text: s.slice(from, m.index) });
    const g = m.groups;
    if (g.page) out.push({ kind: 'page', title: g.page.trim(), text: g.name ?? g.page });
    else if (g.bold) out.push({ kind: 'bold', parts: inline(g.bold) });
    else if (g.italic) out.push({ kind: 'italic', parts: inline(g.italic) });
    else if (g.code) out.push({ kind: 'code', text: g.code });
    else out.push({ kind: 'link', text: g.label ?? g.bare, url: g.url ?? g.bare });
    from = m.index + m[0].length;
  }
  if (from < s.length) out.push({ kind: 'text', text: s.slice(from) });
  return out;
}
/** Blocks: { kind: 'heading' | 'text', parts } or { kind: 'list', ordered, start, items: [{ depth, parts }] }. */
export function blocks(s) {
  const out = [];
  let open = null; // the block that a next line may continue
  for (const line of s.split(/\r?\n/)) {
    const heading = /^\s*#{1,6}\s+(.+?)\s*#*$/.exec(line), item = /^(\s*)(?:[-*•]|(\d+)[.)])\s+(.+)$/.exec(line);
    if (!line.trim()) { if (open?.kind !== 'list') open = null; else open.gap = true; }
    else if (heading) { out.push({ kind: 'heading', raw: heading[1] }); open = null; }
    else if (item) {
      const depth = Math.min(3, Math.floor(item[1].replace(/\t/g, '  ').length / 2)), ordered = !!item[2];
      if (open?.kind !== 'list' || (open.ordered !== ordered && !depth)) out.push((open = { kind: 'list', ordered, start: Number(item[2] ?? 1), items: [] }));
      open.items.push({ depth, raw: item[3] }); open.gap = false;
    } else if (open?.kind === 'list' && (!open.gap || /^\s{2,}/.test(line))) open.items.at(-1).raw += ` ${line.trim()}`;
    else if (open?.kind === 'text') open.raw += `\n${line.trim()}`;
    else out.push((open = { kind: 'text', raw: line.trim() }));
  }
  return out.map((b) => b.kind === 'list' ? { kind: b.kind, ordered: b.ordered, start: b.start, items: b.items.map((i) => ({ depth: i.depth, parts: inline(i.raw) })) } : { kind: b.kind, parts: inline(b.raw) });
}
