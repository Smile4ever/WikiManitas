/** What a trial says about saving the rest automatically: '' (no trial), 'old', 'open', 'look' or 'good'. Edits you did not save yet were not in it either. */
export function verdict(trial, dirty = false) {
  if (!trial) return '';
  if (trial.old || dirty) return 'old';
  if (trial.open.length) return 'open';
  return trial.changed + trial.wrong ? 'look' : 'good';
}
/** How many pages of the trial you reviewed, and how many there are. */
export const reviewed = (t) => {
  const done = t.right + t.changed + t.wrong;
  return [done, done + t.open.length];
};
