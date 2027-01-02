// The alarms of extensions.
import { tell } from './webext-frames.js';
import { needs } from './webext-where.js';

// Alarms: extension -> name -> { alarm, timer }. They last as long as the background, which always stays loaded.
const alarms = new Map();
export const stopAlarms = (id) => {
  for (const a of alarms.get(id)?.values() ?? []) clearTimeout(a.timer);
  alarms.delete(id);
};
const MINUTE = 60000;
/**
 * @param {any} x
 * @param {string} name
 * @param {{ when?: number, delayInMinutes?: number, periodInMinutes?: number }} [options]
 */
function setAlarm(x, name, { when, delayInMinutes, periodInMinutes } = {}) {
  if (!alarms.has(x.id)) alarms.set(x.id, new Map());
  const mine = alarms.get(x.id),
    every = Number(periodInMinutes) || 0;
  if (!mine.has(name) && mine.size >= 100) throw new Error('Too many alarms');
  clearTimeout(mine.get(name)?.timer);
  const at = Number(when) || Date.now() + (Number(delayInMinutes ?? periodInMinutes) || 0) * MINUTE;
  // A browser does not go below half a minute for one that repeats either.
  const a = { alarm: { name, scheduledTime: at, ...(every && { periodInMinutes: Math.max(every, 0.5) }) } };
  const wait = () => {
    const left = a.alarm.scheduledTime - Date.now();
    // A timer cannot wait longer than 24 days.
    if (left > 2 ** 31 - 1) {
      a.timer = setTimeout(wait, 2 ** 31 - 1);
      return;
    }
    a.timer = setTimeout(
      () => {
        tell(x, 'alarms.onAlarm', [{ ...a.alarm }]);
        if (every) {
          a.alarm.scheduledTime = Date.now() + a.alarm.periodInMinutes * MINUTE;
          wait();
        } else mine.delete(name);
      },
      Math.max(0, left),
    );
  };
  mine.set(name, a);
  wait();
}
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const alarmsApi = {
  'alarms.create': async (x, [name, info]) => {
    needs(x, 'alarms');
    if (typeof name === 'string') setAlarm(x, name, info);
    else setAlarm(x, '', name);
  },
  'alarms.get': async (x, [name = '']) => alarms.get(x.id)?.get(name)?.alarm,
  'alarms.getAll': async (x) => [...(alarms.get(x.id)?.values() ?? [])].map((a) => a.alarm),
  'alarms.clear': async (x, [name = '']) => {
    const mine = alarms.get(x.id);
    clearTimeout(mine?.get(name)?.timer);
    return !!mine?.delete(name);
  },
  'alarms.clearAll': async (x) => {
    const some = alarms.has(x.id);
    stopAlarms(x.id);
    return some;
  },
};
