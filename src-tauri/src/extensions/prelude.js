// What an extension sees. Runs before its own scripts, in an engine without files, internet or Tauri.
// `given` is { id, manifest, messages, language, storage, app }; storage is null without that permission.
(given) => {
  const { parse, stringify } = JSON;
  const listeners = {}, log = [];
  let stored = given.storage ? { ...given.storage } : null, changed = false;
  const fail = (code, message) => Object.assign(new Error(message), { code });
  const event = (name) => ({
    addListener(f) {
      if (typeof f !== 'function') throw fail('invalid', `${name} needs a function`);
      if (listeners[name]) throw fail('invalid', `${name} has a listener already`);
      listeners[name] = f;
    },
    removeListener(f) { if (listeners[name] === f) delete listeners[name]; },
    hasListener: (f) => listeners[name] === f,
  });
  const copy = (x) => (x === undefined ? null : parse(stringify(x) ?? 'null'));
  const say = (kind) => (...a) => {
    const text = a.map((x) => { try { return typeof x === 'string' ? x : x instanceof Error ? `${x}` : stringify(x) ?? String(x); } catch { return String(x); } }).join(' ');
    log.push(`${kind}${text.slice(0, 500)}`);
    if (log.length > 200) log.shift();
  };
  /** The functions of storage.local, only with the permission for it. */
  const store = (f) => async (x) => {
    if (!stored) throw fail('permission', 'This needs the permission "storage"');
    return f(x);
  };
  const local = {
    get: store((keys) => {
      if (keys === undefined || keys === null) return copy(stored);
      const wanted = typeof keys === 'string' ? [keys] : Array.isArray(keys) ? keys : Object.keys(keys), out = {};
      for (const k of wanted) {
        if (Object.hasOwn(stored, k)) out[k] = copy(stored[k]);
        else if (!Array.isArray(keys) && typeof keys === 'object') out[k] = keys[k];
      }
      return out;
    }),
    set: store((items) => { for (const k of Object.keys(items)) stored[k] = copy(items[k]); changed = true; }),
    remove: store((keys) => { for (const k of [].concat(keys)) delete stored[k]; changed = true; }),
    clear: store(() => { stored = {}; changed = true; }),
  };
  const messages = Object.fromEntries(Object.entries(given.messages).map(([k, v]) => [k.toLowerCase(), v]));
  const i18n = {
    getUILanguage: () => given.language,
    getMessage(name, values = []) {
      const m = messages[String(name).toLowerCase()], list = [].concat(values);
      const numbers = (s) => s.replace(/\$(\d)/g, (_, n) => list[n - 1] ?? '');
      return numbers(String(m?.message ?? '').replace(/\$([\w@]+)\$/g, (all, k) => {
        const p = Object.entries(m.placeholders ?? {}).find(([x]) => x.toLowerCase() === k.toLowerCase());
        return p ? String(p[1].content) : all;
      }));
    },
  };
  const runtime = { id: given.id, getManifest: () => copy(given.manifest), onInstalled: event('runtime.onInstalled') };
  const web = Object.freeze({ runtime, i18n, storage: { local } });
  const fixed = (name, value) => Object.defineProperty(globalThis, name, { value });
  fixed('browser', web);
  fixed('chrome', web);
  fixed('wikimanitas', Object.freeze({ version: { app: given.app, api: 1 }, commands: { onRun: event('commands.onRun') }, checks: { onRun: event('checks.onRun') } }));
  fixed('console', { log: say(''), info: say(''), debug: say(''), warn: say('Warning: '), error: say('Error: ') });
  return async (name, data) => {
    const out = { heard: !!listeners[name], result: null };
    try {
      if (out.heard) out.result = copy(await listeners[name](data));
    } catch (e) {
      out.error = String(e?.message ?? e).slice(0, 500);
      say('Error: ')(`${e}${e?.stack ? `\n${e.stack}` : ''}`);
    }
    return stringify({ ...out, log, storage: changed ? stored : null });
  };
}
