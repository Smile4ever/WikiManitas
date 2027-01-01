// What an extension for pages gets as `browser` and `chrome`. Runs in the frame of the extension or of the page.
// Everything that does something is a message to the app: see src/webext.svelte.js, which also checks the permissions.
(given) => {
  // A page of an extension can be in a frame of a page, and that one in the app.
  const app = top, slot = given.slot, waiting = new Map(), events = {};
  let last = 0, lastError;
  const copy = (v) => (v === undefined ? undefined : JSON.parse(JSON.stringify(v)));
  const post = (m) => app.postMessage({ wikimanitas: slot, ...m }, '*');
  /** As in Chrome: with a function as the last argument, that gets the answer, and `runtime.lastError` says what went wrong. */
  const either = (f) => (...args) => {
    const back = typeof args.at(-1) === 'function' ? args.pop() : null, answer = f(...args);
    if (!back) return answer;
    answer.then((v) => back(v), (e) => { lastError = { message: String(e?.message ?? e) }; try { back(); } finally { lastError = undefined; } });
  };
  /** Asks the app something. What cannot be copied is an error here already. */
  const ask = (name) => either((...args) => new Promise((good, bad) => {
    const id = ++last;
    waiting.set(id, [good, bad]);
    try { post({ call: name, id, args: copy(args) }); } catch (e) { waiting.delete(id); bad(e); }
  }));
  const event = (name) => {
    const all = (events[name] = new Set());
    return { addListener: (f) => { all.add(f); }, removeListener: (f) => { all.delete(f); }, hasListener: (f) => all.has(f) };
  };
  const quiet = either(async () => {});
  const fire = (name, ...args) => { for (const f of [...(events[name] ?? [])]) { try { f(...args); } catch (x) { console.error(x); } } };
  /** A connection between two parts of the extension. */
  const ports = new Map();
  function port(id, name, sender) {
    const p = {
      name, sender, onMessage: event(`${id} message`), onDisconnect: event(`${id} end`),
      postMessage(m) { if (!ports.has(id)) throw new Error('Attempt to postMessage on disconnected port'); post({ port: id, message: copy(m) }); },
      disconnect() { if (ports.delete(id)) post({ port: id, end: true }); },
    };
    ports.set(id, p);
    return p;
  }
  function connect(info, tab) {
    const id = `${slot}-${Math.random().toString(36).slice(2)}${Date.now()}`, name = info?.name ?? '', p = port(id, name);
    post({ port: id, open: { name, tab } });
    return p;
  }
  function onPort({ port: id, open, message, end }) {
    if (open) {
      // Nobody listens here: the other side has to know.
      if (events['runtime.onConnect'].size) fire('runtime.onConnect', port(id, open.name, open.sender)); else post({ port: id, end: true });
    } else if (ports.has(id)) {
      const p = ports.get(id);
      if (end) { ports.delete(id); fire(`${id} end`, p); } else fire(`${id} message`, message, p);
    }
  }
  /** The answer of the first listener that has one: with sendResponse, or as a promise. */
  function deliver({ deliver: id, message, sender, user }) {
    let done = false;
    const answer = (m) => { if (!done) { done = true; post({ answer: id, ...m }); } };
    const good = (value) => answer({ value: copy(value) });
    const bad = (e) => answer({ error: String(e?.message ?? e) });
    const all = [...events[user ? 'runtime.onUserScriptMessage' : 'runtime.onMessage']];
    let later = false;
    for (const f of all) {
      try {
        const r = f(message, sender, good);
        if (typeof r?.then === 'function') { later = true; r.then(good, bad); } else if (r === true) later = true;
      } catch (e) { console.error(e); bad(e); }
    }
    if (!all.length) bad('Could not establish connection. Receiving end does not exist.');
    else if (!later) good();
  }
  addEventListener('message', (e) => {
    const m = e.data;
    if (e.source !== app || m?.wikimanitas !== slot) return;
    // Meant for the app and the functions here, not for the extension itself.
    e.stopImmediatePropagation();
    if (m.deliver) deliver(m);
    else if (m.port) onPort(m);
    else if (m.event) {
      if (m.event === 'storage.onChanged') { const [changes, where] = m.args; fire(`storage.${where}.onChanged`, changes); if (where === 'local') learn(changes); }
      if (m.event === 'contextMenus.onClicked') own.get(m.args[0].menuItemId)?.(...m.args);
      fire(m.event, ...m.args);
    }
    else if (waiting.has(m.reply)) {
      const [good, bad] = waiting.get(m.reply);
      waiting.delete(m.reply);
      if (m.error === undefined) good(m.value); else bad(new Error(m.error));
    }
  });
  // An address without a site is that of a page of the extension itself.
  const full = (u) => (typeof u !== 'string' || /^([a-z][\w+.-]*:|\/\/)/i.test(u) ? u : new URL(u, location.href.startsWith(root) ? location.href : root).href);
  const whole = (name) => (...args) => ask(name)(...args.map((a) => (a && typeof a === 'object' && a.url ? { ...a, url: Array.isArray(a.url) ? a.url.map(full) : full(a.url) } : a)));
  const some = (names, f) => Object.fromEntries(names.map((n) => [n, f(n)]));
  // What a user script stored: its functions for that have to answer right away.
  const values = given.manifest.userscript ? { ...given.stored } : null;
  const messages = Object.fromEntries(Object.entries(given.messages).map(([k, v]) => [k.toLowerCase(), v]));
  const area = (name) => ({
    get: either((keys) => ask('storage.get')(name, keys ?? null)), set: either((items) => ask('storage.set')(name, items)), remove: either((keys) => ask('storage.remove')(name, keys)), clear: either(() => ask('storage.clear')(name)),
    getKeys: either(async () => Object.keys(await ask('storage.get')(name, null))),
    getBytesInUse: either(async (keys) => { const d = await ask('storage.get')(name, keys ?? null); return Object.entries(d).reduce((n, [k, v]) => n + k.length + JSON.stringify(v).length, 0); }),
    setAccessLevel: quiet, onChanged: event(`storage.${name}.onChanged`),
  });
  // What a menu item does itself (`onclick`), by id.
  const own = new Map();
  // Where the last right-click was. The frame around the page takes the same number from the event.
  let under = {};
  addEventListener('contextmenu', (e) => { under = { id: Math.round(e.timeStamp), element: e.target }; }, true);
  let made = 0, instead = null;
  const contextMenus = {
    create({ onclick, ...item } = {}, back) {
      const id = item.id ?? `${slot}-${++made}`;
      if (onclick) own.set(id, onclick); else own.delete(id);
      const done = ask('contextMenus.create')({ ...item, id });
      if (back) done.then(() => back(), (e) => { lastError = e; try { back(); } finally { lastError = undefined; } }); else done.catch((e) => console.error(e));
      return id;
    },
    update: either((id, { onclick, ...item }) => { if (onclick) own.set(id, onclick); return ask('contextMenus.update')(id, item); }),
    remove: either((id) => { own.delete(id); return ask('contextMenus.remove')(id); }),
    removeAll: either(() => { own.clear(); return ask('contextMenus.removeAll')(); }),
    refresh: ask('contextMenus.refresh'),
    // For the right-click that is going on: see below.
    overrideContext: (what) => { instead = what ?? {}; },
    getTargetElement: (id) => (id === under.id ? under.element : null), onClicked: event('contextMenus.onClicked'), onShown: event('contextMenus.onShown'), onHidden: event('contextMenus.onHidden'),
  };
  /** The text of a function, also of one written as `{ func() {} }`. */
  const source = (f) => String(f).replace(/^(async\s+)?(?!function\b|async\b)([\w$]+\s*\()/, '$1function $2');
  // A picture for a button goes to the app as an address with the picture itself in it, one after the other.
  let painting = Promise.resolve();
  const drawn = new Map();
  const nearest = (v) => { const all = Object.entries(v).map(([n, p]) => [Number(n) >= 32 ? Number(n) : 1e4 - n, p]); return all.sort((a, b) => a[0] - b[0])[0]?.[1]; };
  async function picture({ path, imageData } = {}) {
    if (imageData && !(imageData instanceof ImageData)) imageData = nearest(imageData);
    if (imageData) { const c = document.createElement('canvas'); c.width = imageData.width; c.height = imageData.height; c.getContext('2d').putImageData(imageData, 0, 0); return c.toDataURL(); }
    if (path && typeof path === 'object') path = nearest(path);
    if (!path || path.startsWith('data:image/')) return path || null;
    const { href } = new URL(path, root);
    if (!drawn.has(href)) {
      const r = await real(href);
      if (!r.ok || !href.startsWith(root)) throw new Error(`Failed to load the icon ${path}`);
      const b = await r.blob();
      drawn.set(href, await new Promise((good, bad) => { const f = new FileReader(); f.onload = () => good(f.result); f.onerror = bad; f.readAsDataURL(b); }));
    }
    return drawn.get(href);
  }
  const painted = (name, how = {}) => (painting = painting.catch(() => {}).then(async () => ask(name)({ icon: await picture(how), tabId: how.tabId })));
  const action = {
    ...some(['setTitle', 'getTitle', 'setBadgeText', 'getBadgeText', 'setBadgeBackgroundColor', 'setPopup', 'getPopup', 'enable', 'disable', 'isEnabled', 'openPopup'], (n) => ask(`action.${n}`)),
    setIcon: either((how) => painted('action.setIcon', how)), setBadgeTextColor: quiet, onClicked: event('action.onClicked'),
  };
  // The address of the extension itself: the frame around a page has another host.
  const root = document.currentScript.src.replace(/^(\w+:\/\/(?:wmext\.)?)[^/]*\/.*$/, `$1x${slot}.localhost/`);
  /** The window of the background, for a page of the same extension. */
  const background = () => {
    const path = new URL(given.manifest.background?.page ?? '_background.html', root).pathname;
    for (let n = 0; n < app.length; n++) { try { if (app[n].location.href.startsWith(root) && app[n].location.pathname === path) return app[n]; } catch { /* a frame of something else */ } }
    return null;
  };
  /** The language of a text, as far as its letters tell; otherwise that of the page. */
  const languageOf = (text) => {
    const by = { ja: /[\u3040-\u30ff]/, ko: /[\uac00-\ud7af]/, zh: /[\u4e00-\u9fff]/, ru: /[\u0400-\u04ff]/, el: /[\u0370-\u03ff]/, he: /[\u0590-\u05ff]/, ar: /[\u0600-\u06ff]/, hi: /[\u0900-\u097f]/, bn: /[\u0980-\u09ff]/, th: /[\u0e00-\u0e7f]/ };
    const here = document.documentElement.lang, found = Object.keys(by).find((k) => by[k].test(text));
    const language = by[here]?.test(text) || !found ? here || 'und' : found;
    return { isReliable: !!found, languages: language === 'und' ? [] : [{ language, percentage: 100 }] };
  };
  const asks = (p) => [...(given.manifest.permissions ?? []), ...(given.manifest.optional_permissions ?? [])].includes(p);
  const web = {
    runtime: {
      id: given.id,
      getManifest: () => structuredClone(given.manifest),
      getURL: (path) => root + String(path).replace(/^\//, ''),
      get lastError() { return lastError; },
      sendMessage: either((...a) => ask('runtime.sendMessage')(typeof a[0] === 'string' && a.length > 1 ? a[1] : a[0])),
      connect: (...a) => connect(a.at(-1)),
      getPlatformInfo: either(async () => ({ os: /win/i.test(navigator.platform) ? 'win' : /mac/i.test(navigator.platform) ? 'mac' : 'linux', arch: 'x86-64' })),
      getBrowserInfo: either(async () => ({ name: 'WikiManitas', vendor: '', version: given.app, buildID: '' })),
      setUninstallURL: quiet,
      getBackgroundPage: either(async () => background()),
      openOptionsPage: ask('runtime.openOptionsPage'),
      ...some(['onMessage', 'onInstalled', 'onStartup', 'onConnect', 'onSuspend', 'onUpdateAvailable', 'onMessageExternal', 'onConnectExternal', 'onUserScriptMessage', 'onUserScriptConnect'], (n) => event(`runtime.${n}`)),
    },
    i18n: {
      getUILanguage: () => given.language,
      getAcceptLanguages: either(async () => [given.language]),
      detectLanguage: either(async (text) => languageOf(String(text))),
      getMessage(name, values = []) {
        const right = ['ar', 'fa', 'ur', 'he'].includes(given.language);
        const fixed = { '@@extension_id': `x${slot}.localhost`, '@@ui_locale': given.language, '@@bidi_dir': right ? 'rtl' : 'ltr', '@@bidi_reversed_dir': right ? 'ltr' : 'rtl', '@@bidi_start_edge': right ? 'right' : 'left', '@@bidi_end_edge': right ? 'left' : 'right' };
        if (Object.hasOwn(fixed, name)) return fixed[name];
        const m = messages[String(name).toLowerCase()], list = [].concat(values);
        const numbers = (s) => s.replace(/\$(\d)/g, (_, n) => list[n - 1] ?? '');
        return numbers(String(m?.message ?? '').replace(/\$([\w@]+)\$/g, (all, k) => {
          const p = Object.entries(m.placeholders ?? {}).find(([x]) => x.toLowerCase() === k.toLowerCase());
          return p ? String(p[1].content) : all;
        }));
      },
    },
    storage: { local: area('local'), sync: area('sync'), session: area('session'), managed: { ...area('managed'), get: either(async () => ({})) }, onChanged: event('storage.onChanged') },
    tabs: {
      create: whole('tabs.create'), update: whole('tabs.update'),
      ...some(['query', 'get', 'getCurrent', 'move', 'duplicate', 'reload', 'remove', 'sendMessage', 'executeScript', 'insertCSS', 'removeCSS', 'captureVisibleTab', 'captureTab', 'detectLanguage'], (n) => ask(`tabs.${n}`)),
      // A page always has its own size.
      getZoom: either(async () => 1), setZoom: quiet, getZoomSettings: either(async () => ({ mode: 'disabled', scope: 'per-tab', defaultZoomFactor: 1 })), setZoomSettings: quiet, onZoomChange: event('tabs.onZoomChange'),
      // Only the tab in view is a screen here: the others take next to no memory.
      ...some(['discard', 'warmup'], () => quiet),
      ...some(['onCreated', 'onUpdated', 'onActivated', 'onRemoved', 'onMoved', 'onReplaced', 'onAttached', 'onDetached', 'onHighlighted'], (n) => event(`tabs.${n}`)),
      connect: (tab, info) => connect(info, tab), TAB_ID_NONE: -1,
    },
    windows: { create: whole('windows.create'), ...some(['get', 'getCurrent', 'getLastFocused', 'getAll'], (n) => ask(`windows.${n}`)), update: quiet, ...some(['onCreated', 'onRemoved', 'onFocusChanged'], (n) => event(`windows.${n}`)), WINDOW_ID_NONE: -1, WINDOW_ID_CURRENT: -2 },
    scripting: {
      executeScript: either(({ func, ...how } = {}) => ask('scripting.executeScript')(func ? { ...how, func: source(func) } : how)),
      ...some(['insertCSS', 'removeCSS', 'registerContentScripts', 'getRegisteredContentScripts', 'updateContentScripts', 'unregisterContentScripts'], (n) => ask(`scripting.${n}`)),
    },
    alarms: { ...some(['create', 'get', 'getAll', 'clear', 'clearAll'], (n) => ask(`alarms.${n}`)), onAlarm: event('alarms.onAlarm') },
    notifications: { create: either((...a) => ask('notifications.create')(a.at(-1), a.length > 1 ? a[0] : '')), clear: either(async () => true), getAll: either(async () => ({})), ...some(['onClicked', 'onClosed', 'onButtonClicked', 'onShown'], (n) => event(`notifications.${n}`)) },
    commands: { getAll: either(async () => Object.entries(given.manifest.commands ?? {}).map(([name, c]) => ({ name, description: c.description ?? '', shortcut: c.suggested_key?.default ?? '' }))), onCommand: event('commands.onCommand') },
    // Nothing is given afterwards: this says whether it is there already.
    permissions: { contains: ask('permissions.contains'), request: ask('permissions.contains'), getAll: ask('permissions.getAll'), remove: either(async () => false), onAdded: event('permissions.onAdded'), onRemoved: event('permissions.onRemoved') },
    action, contextMenus, menus: contextMenus,
    management: { getSelf: either(async () => ({ id: given.id, name: given.manifest.name, version: given.manifest.version, type: 'extension', enabled: true, installType: 'normal', mayDisable: true })) },
    sidebarAction: { ...some(['open', 'close', 'toggle', 'isOpen', 'setTitle', 'getTitle', 'setPanel', 'getPanel'], (n) => ask(`sidebarAction.${n}`)), setIcon: either((how) => painted('sidebarAction.setIcon', how)) },
    ...(asks('cookies') && { cookies: { ...some(['get', 'getAll', 'set', 'remove'], (n) => ask(`cookies.${n}`)), getAllCookieStores: either(async () => [{ id: 'firefox-default', incognito: false, tabIds: [] }]), onChanged: event('cookies.onChanged') } }),
    ...(asks('search') && { search: { ...some(['search', 'query'], (n) => ask(`search.${n}`)), get: either(async () => []) } }),
    ...(asks('sessions') && { sessions: { ...some(['getRecentlyClosed', 'restore'], (n) => ask(`sessions.${n}`)), onChanged: event('sessions.onChanged'), MAX_SESSION_RESULTS: 25 } }),
    ...(asks('theme') && { theme: { getCurrent: ask('theme.getCurrent'), onUpdated: event('theme.onUpdated') } }),
    ...(asks('webNavigation') && { webNavigation: some(['onBeforeNavigate', 'onCommitted', 'onDOMContentLoaded', 'onCompleted', 'onErrorOccurred', 'onCreatedNavigationTarget', 'onHistoryStateUpdated', 'onReferenceFragmentUpdated'], (n) => event(`webNavigation.${n}`)) }),
    // Without containers and with one place for a new tab.
    ...(asks('contextualIdentities') && { contextualIdentities: { query: either(async () => []), get: either(async () => { throw new Error('Invalid contextual identity'); }), ...some(['onCreated', 'onRemoved', 'onUpdated'], (n) => event(`contextualIdentities.${n}`)) } }),
    ...(asks('browserSettings') && { browserSettings: { newTabPosition: { get: either(async () => ({ value: 'afterCurrent', levelOfControl: 'not_controllable' })), set: either(async () => false), clear: either(async () => false), onChange: event('browserSettings.newTabPosition.onChange') } } }),
    // As in a browser, it is only there with the permission.
    ...(asks('userScripts') && { userScripts: some(['register', 'getScripts', 'update', 'unregister', 'execute', 'configureWorld', 'resetWorldConfiguration', 'getWorldConfigurations'], (n) => ask(`userScripts.${n}`)) }),
    // The name of Manifest V2.
    ...(given.manifest.manifest_version === 2 && { browserAction: action }),
    // Without a way to change a request, there is nothing to do for those that only do that. The rest of them works.
    ...((asks('webRequest') || asks('webRequestBlocking')) && { webRequest: { ...some(['onBeforeRequest', 'onBeforeSendHeaders', 'onSendHeaders', 'onHeadersReceived', 'onAuthRequired', 'onResponseStarted', 'onBeforeRedirect', 'onCompleted', 'onErrorOccurred'], (n) => event(`webRequest.${n}`)), handlerBehaviorChanged: quiet } }),
    ...((asks('declarativeNetRequest') || asks('declarativeNetRequestWithHostAccess')) && { declarativeNetRequest: { ...some(['updateDynamicRules', 'updateSessionRules', 'updateEnabledRulesets'], () => quiet), ...some(['getDynamicRules', 'getSessionRules', 'getEnabledRulesets'], () => either(async () => [])) } }),
    ...(given.manifest.omnibox && { omnibox: { setDefaultSuggestion() {}, ...some(['onInputStarted', 'onInputChanged', 'onInputEntered', 'onInputCancelled'], (n) => event(`omnibox.${n}`)) } }),
    // The name in Chrome for the panel.
    ...(asks('sidePanel') && { sidePanel: { open: ask('sidebarAction.open'), setOptions: either(async ({ path } = {}) => (path ? ask('sidebarAction.setPanel')({ panel: path }) : undefined)), getOptions: either(async () => ({ enabled: true })), setPanelBehavior: quiet, getPanelBehavior: either(async () => ({ openPanelOnActionClick: false })) } }),
    extension: { getBackgroundPage: background, getURL: (path) => root + String(path).replace(/^\//, ''), isAllowedIncognitoAccess: either(async () => false), isAllowedFileSchemeAccess: either(async () => false), inIncognitoContext: false },
    // Not in the app. Asking gives an error, and the app says so.
    bookmarks: { create: ask('bookmarks.create'), getTree: ask('bookmarks.getTree'), ...some(['get', 'search', 'getSubTree', 'getChildren', 'getRecent'], () => either(async () => [])), ...some(['remove', 'removeTree'], () => quiet), ...some(['onCreated', 'onRemoved', 'onChanged', 'onMoved'], (n) => event(`bookmarks.${n}`)) },
    downloads: { download: ask('downloads.download') },
  };
  // The internet, through the app: it goes only to the addresses that the extension asked for. With `credentials: 'include'` the cookies
  // of the extension itself go along, never those of the app.
  // In a page, `fetch` itself can be that of an extension: see shell.js.
  const real = window.wikimanitasFetch ?? fetch.bind(window), TOO = [204, 205, 304];
  const inside = (url) => url.startsWith(root) || /^(data|blob):/.test(url);
  const packed = (b) => { let s = ''; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode(...b.subarray(i, i + 32768)); return btoa(s); };
  const net = {
    async fetch(input, init) {
      const q = new Request(input, init);
      // On a page of the wiki, its own files are at another address.
      if (inside(q.url)) return real(q.mode === 'same-origin' ? new Request(q, { mode: 'cors' }) : input, q.mode === 'same-origin' ? undefined : init);
      const body = packed(new Uint8Array(await q.arrayBuffer()));
      const stop = new Promise((_, bad) => { const f = () => bad(q.signal.reason); if (q.signal.aborted) f(); else q.signal.addEventListener('abort', f); });
      const a = await Promise.race([ask('net.fetch')({ url: q.url, method: q.method, headers: [...q.headers], body, redirect: q.redirect, cookies: q.credentials === 'include' }).catch((e) => { throw new TypeError(e.message); }), stop]);
      const bytes = Uint8Array.from(atob(a.body), (c) => c.charCodeAt(0));
      // A few sites have numbers of their own, such as 999.
      const usual = a.status >= 200 && a.status < 600;
      const r = new Response(TOO.includes(a.status) ? null : bytes, { status: usual ? a.status : 500, headers: a.headers });
      Object.defineProperties(r, { ...(!usual && { status: { value: a.status } }), url: { value: a.url }, redirected: { value: a.url !== q.url } });
      return r;
    },
    // The same for older code. It always answers later: `open` with false is not possible.
    XMLHttpRequest: class extends EventTarget {
      static UNSENT = 0; static OPENED = 1; static HEADERS_RECEIVED = 2; static LOADING = 3; static DONE = 4;
      UNSENT = 0; OPENED = 1; HEADERS_RECEIVED = 2; LOADING = 3; DONE = 4;
      readyState = 0; status = 0; statusText = ''; responseType = ''; response = ''; responseURL = ''; timeout = 0; withCredentials = false; upload = new EventTarget();
      #how; #headers = []; #answer; #stop; #type;
      #say(name) { const e = new ProgressEvent(name); this[`on${name}`]?.(e); this.dispatchEvent(e); }
      #state(n) { this.readyState = n; this.#say('readystatechange'); }
      get responseText() { return this.responseType === '' || this.responseType === 'text' ? this.response : ''; }
      get responseXML() { try { return new DOMParser().parseFromString(this.responseText, 'text/xml'); } catch { return null; } }
      open(method, url, later = true) { if (!later) throw new DOMException('Only asynchronous requests work here', 'InvalidAccessError'); this.#how = { method, url }; this.#headers = []; this.#answer = null; this.status = 0; this.#state(1); }
      setRequestHeader(k, v) { this.#headers.push([k, v]); }
      overrideMimeType(type) { this.#type = type; }
      getResponseHeader(k) { return this.#answer?.headers.get(k) ?? null; }
      getAllResponseHeaders() { return [...(this.#answer?.headers ?? [])].map(([k, v]) => `${k}: ${v}\r\n`).join(''); }
      abort() { this.#stop?.abort(); }
      async send(body) {
        const stop = (this.#stop = new AbortController());
        let late = false;
        const timer = this.timeout ? setTimeout(() => { late = true; stop.abort(); }, this.timeout) : 0;
        this.#say('loadstart');
        let end = 'load';
        try {
          const { method, url } = this.#how, r = await net.fetch(url, { method, headers: this.#headers, signal: stop.signal, credentials: this.withCredentials ? 'include' : 'same-origin', ...(!/^(get|head)$/i.test(method) && { body }) });
          this.#answer = r; this.status = r.status; this.statusText = r.statusText; this.responseURL = r.url;
          this.#state(2);
          const kind = this.responseType, bytes = await r.arrayBuffer(), type = this.#type ?? r.headers.get('content-type') ?? '';
          const text = () => { try { return new TextDecoder(/charset="?([\w-]+)/i.exec(type)?.[1] ?? 'utf-8').decode(bytes); } catch { return new TextDecoder().decode(bytes); } };
          if (kind === 'arraybuffer') this.response = bytes;
          else if (kind === 'blob') this.response = new Blob([bytes], { type });
          else if (kind === 'json') { try { this.response = JSON.parse(text()); } catch { this.response = null; } }
          else if (kind === 'document') this.response = new DOMParser().parseFromString(text(), /xml/.test(type) && !/html/.test(type) ? 'text/xml' : 'text/html');
          else this.response = text();
        } catch { end = late ? 'timeout' : stop.signal.aborted ? 'abort' : 'error'; this.status = 0; }
        clearTimeout(timer);
        this.#state(4); this.#say(end); this.#say('loadend');
      }
    },
  };
  // A page of the extension itself: say when its scripts are there, and send links to other sites to the browser.
  if (location.href.startsWith(root)) {
    Object.assign(window, net);
    window.close = () => { ask('window.close')().catch(() => {}); };
    window.open = (url) => { if (url) ask('tabs.create')({ url: new URL(url, location.href).href }).catch((e) => console.error(e)); return null; };
    // Where it is and what it is called, for its tab. First of all: a frame inside a page is new to the app.
    let told;
    const at = (hello) => { const now = JSON.stringify([location.href, document.title]); if (now !== told || hello) { told = now; post({ at: location.href.slice(root.length), title: document.title, hello }); } };
    at(true);
    for (const n of ['pushState', 'replaceState']) { const was = history[n]; history[n] = function (...a) { const r = was.apply(this, a); at(); return r; }; }
    for (const n of ['hashchange', 'popstate', 'load']) addEventListener(n, () => at());
    new MutationObserver(() => at()).observe(document, { subtree: true, childList: true });
    // A right-click for which the extension asked another menu with `menus.overrideContext`.
    addEventListener('contextmenu', (e) => {
      const what = instead;
      instead = null;
      if (!what || e.defaultPrevented) return;
      e.preventDefault();
      post({ over: copy(what), x: e.clientX, y: e.clientY, target: Math.round(e.timeStamp) });
    });
    addEventListener('load', () => {
      post({ ready: true });
      // For a popup, which is as large as what is in it.
      if (!document.body) return;
      const size = () => { const b = document.body, s = getComputedStyle(b); post({ size: [b.offsetWidth + parseFloat(s.marginLeft) + parseFloat(s.marginRight), document.documentElement.offsetHeight] }); };
      new ResizeObserver(size).observe(document.body);
      size();
    });
    const follow = (e) => {
      const a = e.button > 1 || e.defaultPrevented ? null : e.target.closest?.('a[href]');
      if (!a || !/^(https?|wmext):/.test(a.href) || a.hasAttribute('download')) return;
      const behind = e.button === 1 || e.ctrlKey || e.metaKey;
      if (a.href.startsWith(root) && a.target !== '_blank' && !behind) return;
      e.preventDefault();
      ask('tabs.create')({ url: a.href, active: !behind }).catch((x) => console.error(x));
    };
    addEventListener('click', follow);
    addEventListener('auxclick', follow);
    // The app does not see a click here, which closes what floats over the screen. Before the scripts of the extension, which can keep a click for themselves.
    addEventListener('pointerdown', (e) => { if (e.isTrusted) post({ press: true }); }, true);
    // The app does not see the keys that are pressed here. Those of extensions do work.
    addEventListener('keydown', (e) => {
      if (e.defaultPrevented || !(e.ctrlKey || e.altKey || e.metaKey || /^F\d/.test(e.key))) return;
      // The app does something else with these than a browser: F5 would load the whole app again.
      if (/^F[15]$/.test(e.key) || ((e.ctrlKey || e.metaKey) && !e.altKey && (/^([ntrwp]|Tab)$/i.test(e.key) || /^Digit[1-9]/.test(e.code)))) e.preventDefault();
      if (!e.repeat) post({ keys: { code: e.code, key: e.key, ctrlKey: e.ctrlKey, altKey: e.altKey, shiftKey: e.shiftKey, metaKey: e.metaKey } });
    });
  }
  function learn(changes) { if (values) for (const [k, c] of Object.entries(changes)) { if ('newValue' in c) values[k] = c.newValue; else delete values[k]; } }
  const grants = given.manifest.userscript;
  if (!grants) return location.href.startsWith(root) ? web : { globals: { browser: web, chrome: web, ...net }, message: ask('userScripts.message') };
  // A user script has no `browser`, but what it asked for with @grant, as GM.notification and as GM_notification.
  const { name, version } = given.manifest;
  // GM_getValue answers right away, GM.getValue later.
  const now = {
    getValue: (k, or) => (Object.hasOwn(values, k) ? copy(values[k]) : or),
    setValue: (k, v) => { values[k] = copy(v); web.storage.local.set({ [k]: v }).catch((e) => console.error(e)); },
    deleteValue: (k) => { delete values[k]; web.storage.local.remove([k]).catch((e) => console.error(e)); },
    listValues: () => Object.keys(values),
  };
  /** The request of Greasemonkey, with functions for what comes back. */
  const request = (how) => {
    const x = new net.XMLHttpRequest(), kind = how.responseType ?? '';
    const answer = () => ({ readyState: x.readyState, status: x.status, statusText: x.statusText, finalUrl: x.responseURL, responseHeaders: x.getAllResponseHeaders(), response: x.response, responseText: x.responseText, context: how.context });
    for (const n of ['load', 'error', 'abort', 'timeout', 'loadend', 'readystatechange']) x.addEventListener(n, () => how[`on${n}`]?.(answer()));
    x.open(how.method ?? 'GET', new URL(how.url, document.baseURI).href);
    for (const [k, v] of Object.entries(how.headers ?? {})) x.setRequestHeader(k, v);
    x.responseType = kind; x.timeout = how.timeout ?? 0;
    const done = new Promise((good, bad) => { x.addEventListener('load', () => good(answer())); for (const n of ['error', 'abort', 'timeout']) x.addEventListener(n, () => bad(new Error(n))); });
    done.catch(() => {});
    x.send(how.data);
    return { done, abort: () => x.abort() };
  };
  const resource = (n) => { const r = given.resources?.[n]; if (!r) throw new Error(`There is no @resource ${n}`); return r; };
  const text = (n) => new TextDecoder().decode(Uint8Array.from(atob(resource(n).body), (c) => c.charCodeAt(0)));
  const address = (n) => { const { kind, body } = resource(n); return `data:${kind};base64,${body}`; };
  Object.assign(now, { getResourceText: text, getResourceURL: address });
  const gm = {
    getResourceText: async (n) => text(n), getResourceURL: address, getResourceUrl: async (n) => address(n),
    xmlhttpRequest: (how) => ({ abort: request(how).abort }),
    xmlHttpRequest: (how) => { const r = request(how); return Object.assign(r.done, { abort: r.abort }); },
    log: (...a) => console.log(...a),
    // A frame may not use the clipboard itself, but copying a selection works after a click or a key.
    setClipboard: (text) => { const t = document.createElement('textarea'); t.value = text; t.style.cssText = 'position:fixed;opacity:0'; document.body.append(t); t.select(); document.execCommand('copy'); t.remove(); },
    registerMenuCommand: (title, onclick) => contextMenus.create({ title: String(title), contexts: ['all'], onclick }),
    unregisterMenuCommand: (id) => { contextMenus.remove(id).catch(() => {}); },
    notification: (a, title) => web.notifications.create(typeof a === 'object' ? { title: a.title ?? name, message: a.text } : { title: title ?? name, message: a }),
    openInTab: (url, how) => web.tabs.create({ url, active: typeof how === 'object' ? !!how.active : how === false }),
    addStyle: (css) => { const s = document.createElement('style'); s.textContent = css; document.head.append(s); return s; },
    getValue: async (k, or) => now.getValue(k, or),
    setValue: (k, v) => { values[k] = copy(v); return web.storage.local.set({ [k]: v }); },
    deleteValue: (k) => { delete values[k]; return web.storage.local.remove([k]); },
    listValues: async () => now.listValues(),
  };
  const info = { script: { name, version }, scriptHandler: 'WikiManitas' }, globals = { GM: { info }, GM_info: info };
  for (const g of grants.map((x) => x.replace(/^GM[._]/, ''))) if (Object.hasOwn(gm, g)) { globals.GM[g] = gm[g]; globals[`GM_${g}`] = now[g] ?? gm[g]; }
  if (grants.includes('unsafeWindow')) globals.unsafeWindow = window;
  if (grants.includes('window.close')) globals.close = () => { ask('window.close')(); };
  // The scripts of your own pages on a wiki: see wikiscripts.rs.
  if (grants.includes('internet')) Object.assign(globals, net);
  return { globals };
}
