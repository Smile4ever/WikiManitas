// Scripts and styles that an extension puts in a page itself, now or from now on.
import { senderOf, tabOf, target } from './webext-tabs.js';
import { GONE, deliver, expectAnswer, frames, later, others, send } from './webext-frames.js';
import { fileOf, has, needs, pageAddress } from './webext-where.js';
import { fits, globs } from './pattern.js';
import { save, storage } from './webext-storage.js';

/** The page in a tab, if the extension may put something in it. */
export function pageIn(x, id) {
  tabOf(id);
  const found = [...frames].find(
    ([, f]) => f.kind === 'content' && !f.act && !f.scroll && f.tab === id && f.xs.some((y) => y.id === x.id),
  );
  if (!found) throw new Error('There is no preview in this tab');
  if (!has(x, 'activeTab') && !x.page.hosts.some((p) => fits(p, found[1].url)))
    throw new Error('Missing host permission for the tab');
  return found;
}
/** Runs files or the text of a function in a page: the preview in a tab, or the frame `at`. */
function inject(x, tab, what, at = pageIn(x, tab)) {
  const [w, f] = at;
  return new Promise((good, bad) => {
    const id = expectAnswer({ good: (value) => good([{ frameId: 0, result: value ?? null }]), bad, to: w, slot: 0 });
    later(f, () => {
      f.live.add(x.id);
      send(w, { wikimanitas: 0, run: { id, slot: x.page.slot, ...what } });
    });
  });
}
function dress(
  x,
  tab,
  /** @type {Record<string, any>} */ { css, code, file, files },
  off = false,
  at = pageIn(x, tab),
) {
  const [w, f] = at,
    text = css ?? code,
    slot = x.page.slot;
  const all =
    text === undefined
      ? [].concat(files ?? file ?? []).map((n) => ({ href: pageAddress(x, fileOf(n)) }))
      : [{ text: String(text) }];
  for (const one of all) later(f, () => send(w, { wikimanitas: 0, dress: { slot, off, ...one } }));
}
/** Scripts that an extension chose for pages itself, with `userScripts` or `scripting`. They stay until it takes them away or is updated. */
export async function registered(x, f, w) {
  if (x.page.userscript || !(has(x, 'scripting') || has(x, 'userScripts')) || !x.page.hosts.some((p) => fits(p, f.url)))
    return;
  const { scripts, talk } = await storage(x),
    some = (list, test) => (list ?? []).some((p) => test(p, f.url));
  const out = (s) => some(s.excludeMatches, fits) || some(s.excludeGlobs, globs);
  for (const s of scripts.content)
    if (some(s.matches, fits) && !out(s)) {
      if (s.css?.length) dress(x, f.tab, { files: s.css }, false, [w, f]);
      if (s.js?.length) await inject(x, f.tab, { files: s.js.map(fileOf) }, [w, f]);
    }
  // Here a glob is another way to choose a page, not one more condition.
  for (const s of scripts.user)
    if ((some(s.matches, fits) || some(s.includeGlobs, globs)) && !out(s))
      await inject(x, f.tab, userRun(x, s.js, talk), [w, f]).catch((e) => console.error(x.name, s.id, e));
}
const userRun = (x, js, talk) => ({
  talk,
  user: []
    .concat(js ?? [])
    .map((s) => (s.code !== undefined ? { code: String(s.code) } : { href: pageAddress(x, fileOf(s.file)) })),
});
/** The functions to keep such a list, which are the same for both kinds. */
const keeping = (kind, permission) => {
  const change = async (x, next) => {
    needs(x, permission);
    const d = await storage(x),
      list = next(d.scripts[kind]);
    d.scripts = { ...d.scripts, [kind]: list };
    await save(x, d);
  };
  const check = (s) => {
    if (typeof s?.id !== 'string' || !s.id || s.id.startsWith('_')) throw new Error('Every script needs an id');
    if (!s.matches?.length && !s.includeGlobs?.length)
      throw new Error(`Script ${s.id} does not say on which pages it works`);
    return s;
  };
  return {
    add: (x, [list = []]) =>
      change(x, (old) => {
        const ids = new Set(old.map((s) => s.id));
        for (const s of list) {
          if (ids.has(check(s).id)) throw new Error(`Duplicate script ID '${s.id}'`);
          ids.add(s.id);
        }
        return [...old, ...list];
      }),
    list: async (x, [q]) => {
      needs(x, permission);
      const all = (await storage(x)).scripts[kind];
      return q?.ids ? all.filter((s) => q.ids.includes(s.id)) : all;
    },
    update: (x, [list = []]) =>
      change(x, (old) => {
        for (const s of list) if (!old.some((o) => o.id === s.id)) throw new Error(`Nonexistent script ID '${s.id}'`);
        return old.map((o) => check({ ...o, ...list.find((s) => s.id === o.id) }));
      }),
    remove: (x, [q]) => change(x, (old) => (q?.ids ? old.filter((s) => !q.ids.includes(s.id)) : [])),
  };
};
const contentScripts = keeping('content', 'scripting'),
  userScripts = keeping('user', 'userScripts');
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const scriptsApi = {
  'tabs.executeScript': async (x, args, f) => {
    const [t, { file, code } = {}] = target(args, f);
    // The value of a piece of code is only known when it is one expression.
    if (file === undefined) await inject(x, t.id, { func: `function () {\n${code}\n}` });
    else await inject(x, t.id, { files: [fileOf(file)] });
    return [null];
  },
  'tabs.insertCSS': async (x, args, f) => {
    const [t, what = {}] = target(args, f);
    dress(x, t.id, what);
  },
  'tabs.removeCSS': async (x, args, f) => {
    const [t, what = {}] = target(args, f);
    dress(x, t.id, what, true);
  },
  'scripting.executeScript': (x, [{ target: to, files, func, args } = {}]) => {
    needs(x, 'scripting');
    return inject(x, to?.tabId, func ? { func: String(func), args } : { files: [].concat(files ?? []).map(fileOf) });
  },
  'scripting.insertCSS': async (x, [{ target: to, ...what } = {}]) => {
    needs(x, 'scripting');
    dress(x, to?.tabId, what);
  },
  'scripting.removeCSS': async (x, [{ target: to, ...what } = {}]) => {
    needs(x, 'scripting');
    dress(x, to?.tabId, what, true);
  },
  'scripting.registerContentScripts': contentScripts.add,
  'scripting.getRegisteredContentScripts': contentScripts.list,
  'scripting.updateContentScripts': contentScripts.update,
  'scripting.unregisterContentScripts': contentScripts.remove,
  'userScripts.register': userScripts.add,
  'userScripts.getScripts': userScripts.list,
  'userScripts.update': userScripts.update,
  'userScripts.unregister': userScripts.remove,
  // All user scripts of an extension share one world, so its settings count for all of them.
  'userScripts.configureWorld': async (x, [{ messaging } = {}]) => {
    needs(x, 'userScripts');
    const d = await storage(x);
    d.talk = !!messaging;
    await save(x, d);
  },
  'userScripts.resetWorldConfiguration': async (x) => {
    needs(x, 'userScripts');
    const d = await storage(x);
    d.talk = false;
    await save(x, d);
  },
  'userScripts.getWorldConfigurations': async (x) => {
    needs(x, 'userScripts');
    const { talk } = await storage(x);
    return talk ? [{ worldId: '', messaging: true }] : [];
  },
  'userScripts.execute': async (x, [{ js, target: to } = {}]) => {
    needs(x, 'userScripts');
    return inject(x, to?.tabId, userRun(x, js, (await storage(x)).talk));
  },
  'userScripts.message': async (x, [message], f, w) => {
    if (!(await storage(x)).talk) throw new Error(GONE);
    return deliver(
      x,
      others(x, ['background', 'options'], w),
      message,
      { ...senderOf(x, f), userScriptWorldId: '' },
      true,
    );
  },
};
