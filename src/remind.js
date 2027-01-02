// Days for a reminder, as the core keeps them: "2027-01-08", on the calendar of this computer.
const two = (n) => String(n).padStart(2, '0');
export const dayOf = (d) => `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
/** The day after this much time: a number of days, or 'month' for the same day of the next month, or its last day. */
export function dayAfter(from, much) {
  const [y, m, d] = [from.getFullYear(), from.getMonth(), from.getDate()];
  return dayOf(
    much === 'month' ? new Date(y, m + 1, Math.min(d, new Date(y, m + 2, 0).getDate())) : new Date(y, m, d + much),
  );
}
/** Noon, so that the day is the same in every time zone that the text is shown in. */
export const dateOf = (day) => new Date(`${day}T12:00:00`);
/** What to tell now: reminders whose day has come and that were not told since the app started. Postponed ones count again. */
export function toTell(all, told) {
  const now = all.filter((r) => r.now && !told.has(`${r.id} ${r.due}`));
  now.forEach((r) => told.add(`${r.id} ${r.due}`));
  return now;
}
