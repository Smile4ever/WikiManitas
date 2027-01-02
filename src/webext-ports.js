// Connections between two parts of an extension that stay open: `runtime.connect` and `tabs.connect`.
import { frames, inTab, later, others, send } from './webext-frames.js';
import { senderOf } from './webext-tabs.js';

// Connections: id -> { slot, from, to }. What comes from one side goes to the other.
export const ports = new Map();
/** One window is gone or closed its side. */
export function leave(id, p, w) {
  if (p.from !== w && !p.to.delete(w)) return;
  const end = (to) => {
    if (frames.has(to)) send(to, { wikimanitas: p.slot, port: id, end: true });
  };
  if (p.from === w) {
    ports.delete(id);
    p.to.forEach(end);
  } else if (!p.to.size) {
    ports.delete(id);
    end(p.from);
  }
}
export function onPort(x, { port: id, open, message, end }, f, w) {
  const slot = x.page.slot;
  if (typeof id !== 'string' || !id.startsWith(`${slot}-`)) return;
  if (open) {
    if (ports.has(id)) return;
    const to = typeof open.tab === 'number' ? inTab(x, open.tab, w)[0] : others(x, ['background', 'options'], w);
    if (!to.length) {
      send(w, { wikimanitas: slot, port: id, end: true });
      return;
    }
    ports.set(id, { slot, from: w, to: new Set(to.map(([y]) => y)) });
    for (const [y, g] of to)
      later(g, () =>
        send(y, { wikimanitas: slot, port: id, open: { name: String(open.name ?? ''), sender: senderOf(x, f) } }),
      );
    return;
  }
  const p = ports.get(id);
  if (!p || p.slot !== slot || (p.from !== w && !p.to.has(w))) return;
  if (end) {
    leave(id, p, w);
    return;
  }
  for (const y of p.from === w ? p.to : [p.from])
    later(frames.get(y), () => send(y, { wikimanitas: slot, port: id, message }));
}
