// The part of WebDriver that e2e.py uses, for Windows: on top of WebView2's debugging port, so without tauri-driver.
import { copyFileSync, existsSync } from 'node:fs';
import http from 'node:http';
import { execFileSync, spawn } from 'node:child_process';
import { dirname, join } from 'node:path';

// Each run of e2e.py has its own ports, so that several can run at the same time.
const [LISTEN, PORT] = [Number(process.argv[2] ?? 4444), Number(process.argv[3] ?? 9444)];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let app = null, current = '', links = {}, said = '';
const windows = () => fetch(`http://127.0.0.1:${PORT}/json`).then((r) => r.json()).then((l) => l.filter((x) => x.type === 'page')).catch(() => []);

/** Sends commands of the DevTools protocol to a window. */
async function connect(w) {
  if (links[w.id]) return links[w.id];
  const ws = new WebSocket(w.webSocketDebuggerUrl), waiting = {};
  await new Promise((r, f) => { ws.onopen = r; ws.onerror = f; });
  let id = 0;
  ws.onmessage = (m) => { const d = JSON.parse(m.data); waiting[d.id]?.(d); delete waiting[d.id]; };
  return (links[w.id] = (method, params = {}) => new Promise((r) => { waiting[++id] = r; ws.send(JSON.stringify({ id, method, params })); setTimeout(() => r({}), 20000); }));
}
const size = (send, width, height) => send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
async function visible() { const l = await windows(); return connect(l.find((x) => x.id === current) ?? l[0]); }
async function stop() {
  if (app && app.exitCode === null) { const gone = new Promise((r) => app.once('exit', r)); app.kill(); await gone; await sleep(700); }
  app = null; links = {};
}
const DEBUG = `--remote-debugging-port=${PORT}`;
let program = process.env.APP_BIN;
// At GitHub everything runs as administrator, and then WebView2 ignores the arguments in the environment. It does take them
// from a policy of the computer, by the name of the program. So each port has a copy with its own name. Never on a computer of your own.
if (process.env.GITHUB_ACTIONS) {
  const name = `wikimanitas-${PORT}.exe`;
  program = join(dirname(program), name);
  if (!existsSync(program)) copyFileSync(process.env.APP_BIN, program);
  execFileSync('reg', ['add', 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments', '/v', name, '/d', DEBUG, '/f'], { stdio: 'ignore' });
}
/** What there is to see of an app without a window to talk to: whether it stopped, what it said, and how its WebView was started. */
function why() {
  let views = '';
  try { views = execFileSync('powershell', ['-NoProfile', '-Command', "Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object CommandLine -notmatch '--type=' | ForEach-Object CommandLine"], { encoding: 'utf8', timeout: 20000 }); } catch (e) { views = String(e.message); }
  return `Exit code: ${app.exitCode}. Said: ${said.trim() || 'nothing'}. WebView: ${views.trim().slice(0, 1500) || 'none'}`;
}
async function start(args = []) {
  await stop();
  app = spawn(program, args, { env: { ...process.env, WEBVIEW2_USER_DATA_FOLDER: `${process.env.WIKIMANITAS_DATA}-webview`, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: DEBUG }, stdio: ['ignore', 'ignore', 'pipe'] });
  said = '';
  app.stderr.on('data', (d) => (said = (said + d).slice(-1500)));
  let l = [];
  for (let i = 0; i < 80 && !l.length; i++) { await sleep(200); l = await windows(); }
  if (!l.length) throw new Error(`The app did not start. ${why()}`);
  current = l[0].id;
  const send = await connect(l[0]);
  await size(send, 1200, 800);
  for (let i = 0; i < 60; i++) {
    if ((await send('Runtime.evaluate', { expression: 'document.querySelectorAll("button").length > 1', returnByValue: true })).result?.result?.value) return;
    await sleep(150);
  }
}
async function answer(method, path, b) {
  if (path === '/status') return { ready: true };
  if (path === '/session') { await start(b.capabilities?.alwaysMatch?.['tauri:options']?.args); return { sessionId: 'x' }; }
  if (path === '/session/x') { await stop(); return null; }
  if (path.endsWith('/execute/sync')) {
    const r = await (await visible())('Runtime.evaluate', { expression: `(function(){${b.script}\n}).apply(null,${JSON.stringify(b.args)})`, returnByValue: true });
    if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description);
    return r.result?.result?.value;
  }
  // Real clicks and keys, which also reach a frame that is closed off. One mouse and one keyboard, one after the other.
  if (path.endsWith('/actions')) {
    const send = await visible(), names = ['left', 'middle', 'right'];
    for (const source of b.actions) {
      let [x, y, down, count] = [0, 0, -1, 0];
      for (const a of source.actions) {
        const buttons = down < 0 ? 0 : [1, 4, 2][down], at = { x, y, button: names[a.button] };
        if (a.type === 'pause') await sleep(a.duration);
        else if (a.type === 'pointerMove') { [x, y] = [a.x, a.y]; count = 0; await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: names[down] ?? 'none', buttons }); }
        else if (a.type === 'pointerDown') { down = a.button; count++; await send('Input.dispatchMouseEvent', { type: 'mousePressed', ...at, buttons: [1, 4, 2][down], clickCount: count }); }
        else if (a.type === 'pointerUp') { down = -1; await send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...at, buttons: 0, clickCount: count }); }
        // Only Delete, for now.
        else await send('Input.dispatchKeyEvent', { type: a.type, key: 'Delete', code: 'Delete', windowsVirtualKeyCode: 46 });
      }
    }
    return null;
  }
  if (path.endsWith('/screenshot')) return (await (await visible())('Page.captureScreenshot')).result.data;
  if (path.endsWith('/window/handles')) return (await windows()).map((x) => x.id);
  if (path.endsWith('/window/rect')) { await size(await visible(), b.width, b.height); return {}; }
  if (path.endsWith('/window')) {
    if (method === 'POST') current = b.handle;
    else if (method === 'DELETE') await fetch(`http://127.0.0.1:${PORT}/json/close/${current}`);
    return current;
  }
  throw new Error(`Unknown command: ${method} ${path}`);
}

http.createServer((q, r) => {
  let body = '';
  q.on('data', (d) => (body += d));
  q.on('end', async () => {
    let [code, value] = [200, null];
    try { value = (await answer(q.method, q.url, body ? JSON.parse(body) : {})) ?? null; } catch (e) { [code, value] = [500, { error: 'unknown error', message: String(e?.message ?? e) }]; }
    r.writeHead(code, { 'content-type': 'application/json' });
    r.end(JSON.stringify({ value }));
  });
}).listen(LISTEN, '127.0.0.1');
