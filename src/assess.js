/** Marks an article in the list as all right without a change, and goes to the next one that still needs a look. */
export function allRight(s, title) {
  const n = s.rows.findIndex((r) => r.title === title);
  if (n < 0) return;
  s.rows[n].fine = true;
  // After the last one, go on with what was left open earlier in the list.
  const next = [...s.rows.slice(n + 1), ...s.rows.slice(0, n)].find((r) => !r.fine && !r.reason);
  s.chosen = (next ?? s.rows[n]).title;
}
const measured = (r) => JSON.stringify(r.points.filter((p) => !p.ai).map((p) => [p.kind, p.text, p.quote]));
/** An article that was checked again. The AI was not asked again, so its points stay; "all right" stays as long as nothing else was found. */
export function checkedAgain(old, updated) {
  if (!old || updated.reason) return updated;
  return { ...updated, fine: !!old.fine && measured(old) === measured(updated), points: [...old.points.filter((p) => p.ai), ...updated.points] };
}
