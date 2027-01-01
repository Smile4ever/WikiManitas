// What the form of a scheduled task needs to know, without a screen.
import { replaceConfig } from './newtask.js';

/** Just a number is a query on Quarry. */
export const quarryOf = (s) => (/^\d+$/.test(s.trim()) ? `quarry:${s.trim()}` : s.trim());

/**
 * The plan for "Start now". A task that comes back keeps its times and also runs once now (`also`); any other runs only once.
 * In a new form nobody chose the time yet, as long as it is still that of `fresh`.
 */
export function startPlan(plan, fresh, change) {
  const same = ['every', 'time', 'hours', 'days'].every((k) => JSON.stringify(plan[k]) === JSON.stringify(fresh[k]));
  const also = plan.every !== 'once' && (change || !same);
  return { also, plan: also ? plan : { ...plan, every: 'once', now: true } };
}

/**
 * The rules to save. One without a text to find does nothing and goes, unless it is a group of subrules. A new rule about an address, a link or a template may change
 * those: otherwise they are protected and it would do nothing. What you chose yourself, and the rules that were there before, stay.
 */
export function rulesOf(rules, before = []) {
  return rules.filter((r) => r.find || r.sub?.length).map((r) => {
    const free = r.find && !r.regex && !r.protect && !before.some((x) => x.find === r.find) && !replaceConfig(r.find, '').protecting;
    return free ? { ...r, protect: 'no' } : r;
  });
}
export const nameOf = (rules) => { const r = rules.find((x) => x.find); return r ? `${r.find} → ${r.door}`.slice(0, 80) : ''; };

/** Can the rules of this task be changed in the form? Not the long one that the app made for a web address. */
export const simpleRules = (config, plan) => !!config?.rules.length && config.rules.length <= 10 && plan.source !== 'address' && !config.rules.some((r) => r.find.startsWith('(?<![\\w/?&]'));

/** A source as it is shown: without "quarry:", and not longer than a line. */
export function shownValue(plan) {
  if (plan.source === 'address') return plan.change ? `${plan.change.old} → ${plan.change.new}` : '';
  const s = (plan.value ?? '').replace(/^quarry:/, '');
  return s.length > 80 ? `${s.slice(0, 80)}…` : s;
}
