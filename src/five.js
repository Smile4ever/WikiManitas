/** The text with one small improvement, or null if you did not decide yet. `choice` is the meaning you chose or the line you typed. */
export function improved(x, choice) {
  if (x.kind === 'orphan' || x.kind === 'deadlink') return x.updated;
  if (!choice?.trim()) return null;
  if (x.kind === 'markup') {
    const i = x.old.indexOf(x.line), line = choice.replace(/\r?\n/g, ' ').trimEnd();
    return i < 0 || line === x.line ? null : x.old.slice(0, i) + line + x.old.slice(i + x.line.length);
  }
  if (x.kind !== 'meaning') return null;
  // The same link can be in the text more than once.
  let i = -1;
  for (let n = 0; n <= x.nr; n++) if ((i = x.old.indexOf(x.raw, i + 1)) < 0) return null;
  return x.old.slice(0, i) + (choice === x.label ? `[[${choice}]]` : `[[${choice}|${x.label}]]`) + x.old.slice(i + x.raw.length);
}
