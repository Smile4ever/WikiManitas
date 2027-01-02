/**
 * The rules of a set, for a task. A rule that went by the protection of its own task keeps that protection, also where
 * this task does something else. A rule for one template never went by it.
 */
export function copied(set, config) {
  const same = set.protecting === config.protecting;
  return set.rules.map((r) =>
    same || r.protect || r.in_template.trim() ? r : { ...r, protect: set.protecting ? 'yes' : 'no' },
  );
}
/** Whether these rules can change archive links here, and could not in the task they come from: that is one choice for the whole task. */
export const looser = (set, config) => set.archives && !config.archives;
/** The set that already has this name. */
export const called = (sets, name) => sets.find((s) => s.name.toLowerCase() === name.trim().toLowerCase());
