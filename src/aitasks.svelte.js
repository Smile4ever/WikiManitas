// Tasks from a proposal of the AI: made, opened and started, by your click or, if you allow it, by the AI itself.
import { call, say } from './shared.svelte.js';
import { open } from './tabs.svelte.js';
import { replaceConfig } from './newtask.js';
import { PHONE } from './phone.js';
import { VALUES } from './Plan.svelte';
/** Whether the AI may have tasks made, opened and started when you ask for that. Only your click on the box changes it. */
export const allowed = $state({ on: !PHONE && localStorage.getItem('ai-tasks') === '1' });
export function allow(on) {
  allowed.on = on;
  localStorage.setItem('ai-tasks', on ? '1' : '');
}

const nameOf = (p) => p.name.trim() || `${p.find} → ${p.replace}`.slice(0, 80);
/** Makes the task for find and replace, with its times. Gives the number of its schedule. */
export function startReplace(wiki, p, publish = false) {
  const { find, replace, source, value, every, time, date, days, hours, pages } = $state.snapshot(p),
    now = every === 'now';
  const plan = {
    every: now ? 'once' : every,
    now,
    time,
    date,
    days,
    hours,
    pages: pages || 0,
    publish,
    again: false,
    source,
    value: VALUES[source] ? value : '',
  };
  return call('schedule_save', {
    task: null,
    wiki,
    name: nameOf(p),
    config: replaceConfig(find, replace),
    plan,
    software: false,
  });
}
/** The task of a schedule, to open it. */
const taskOf = async (schedule) => (await call('schedules'))?.find((r) => r.id === schedule)?.task;
/** Makes the same task without starting it. Where its pages come from is filled in under "Run". */
async function makeReplace(wiki, p) {
  const id = await call('task_new', { wiki, name: nameOf(p), config: replaceConfig(p.find, p.replace) });
  if (id !== undefined)
    open('workbench', { task: id, step: 'run', came: { task: id, kind: p.source, value: p.value } }, nameOf(p), wiki);
  return id !== undefined;
}
/** Makes a task with the pages of a list, and opens it. */
export async function makeList(wiki, p) {
  const name = p.name || p.titles[0];
  const id = await call('task_new', { wiki, name, config: null });
  const r = id === undefined ? undefined : await call('list_paste', { id, text: p.titles.join('\n') });
  if (!r) return false;
  open('workbench', { task: id, step: 'list' }, name, wiki);
  say(r);
  return true;
}
export const openTask = (wiki, p, step = 'run') => open('workbench', { task: p.task, step }, p.name, wiki);
/**
 * Starts a task that is there already. `self`: the AI does it, so not one that publishes by itself or runs a program. The plan is
 * read again for that, because you can have changed it in the meantime.
 */
export async function startTask(wiki, p, self = false) {
  const rows = await call('schedules');
  if (!rows) return false;
  const r = rows.find((x) => x.task === p.task);
  if (self && (p.click || r?.plan.publish || r?.by === 'script')) return false;
  // With the AI, each page adds to your usage: the same limit as in a new form.
  const done = r
    ? await call('schedule_now', { id: r.id })
    : await call('schedule_save', {
        task: p.task,
        wiki,
        name: p.name,
        config: null,
        plan: { every: 'once', now: true, pages: p.ai ? 25 : 0, publish: false, again: false, source: '', value: '' },
        software: false,
      });
  return done !== undefined;
}

/** Carries out what the AI marked, after an answer to a question that you asked with the box ticked. What fails waits for your click. */
export async function carryOut(wiki, proposals) {
  const marked = proposals.filter((p) => p.do && p.state === 'open');
  for (const p of marked) {
    if (!allowed.on) return;
    const start = p.do === 'start';
    let done = false;
    if (p.kind === 'task') {
      done = !start || (await startTask(wiki, p, true));
      if (done && marked.length === 1) openTask(wiki, p);
    } else if (p.kind === 'list') done = await makeList(wiki, p);
    else if (p.kind === 'replace' && !start) done = await makeReplace(wiki, p);
    else if (p.kind === 'replace') {
      const id = await startReplace(wiki, p);
      done = id !== undefined;
      // With more than one, you stay in the conversation.
      const task = done && marked.length === 1 ? await taskOf(id) : undefined;
      if (task) openTask(wiki, { task, name: nameOf(p) });
    }
    if (done) {
      p.auto = true;
      p.state = p.kind === 'replace' && start ? 'scheduled' : p.kind === 'task' && start ? 'started' : 'opened';
    }
  }
}
