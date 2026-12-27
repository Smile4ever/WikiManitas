// What neither the build nor the screen shows at once: a component that uses a name nobody declares, and a call to the
// core that forgets an argument. Both only fail when somebody presses the button.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { parse } from 'acorn';
import { walk } from 'zimmerframe';
import { compile, compileModule } from 'svelte/compiler';

const files = (dir, end) => readdirSync(dir, { recursive: true }).map(String).filter((f) => end.test(f));
/** The scripts of the interface as plain JavaScript, per file. */
const scripts = files('src', /\.(svelte|js)$/).map((filename) => {
  const text = readFileSync(`src/${filename}`, 'utf8');
  const code = filename.endsWith('.svelte') ? compile(text, { filename, runes: true }).js.code : filename.endsWith('.svelte.js') ? compileModule(text, { filename }).js.code : text;
  return [filename, parse(code, { ecmaVersion: 'latest', sourceType: 'module' })];
});

const BROWSER = 'window document localStorage sessionStorage location getSelection getComputedStyle innerWidth innerHeight requestAnimationFrame cancelAnimationFrame matchMedia addEventListener removeEventListener dispatchEvent devicePixelRatio Audio AudioContext CSS DOMParser DOMRect Element FileReader HTMLElement Highlight Image IntersectionObserver KeyboardEvent MutationObserver Node NodeFilter Option Range ResizeObserver arguments undefined'.split(' ');
const known = new Set([...Object.getOwnPropertyNames(globalThis), ...BROWSER]);

test('every name a component uses is declared', () => {
  const lost = [];
  for (const [file, tree] of scripts) {
    const declared = new Set(), used = new Set();
    const declare = (n) => {
      if (n?.type === 'Identifier') declared.add(n.name);
      else if (n?.type === 'ObjectPattern') n.properties.forEach((x) => declare(x.value ?? x.argument));
      else if (n?.type === 'ArrayPattern') n.elements.forEach(declare);
      else if (n) declare(n.left ?? n.argument);
    };
    walk(tree, null, {
      _(n, { next, path }) {
        const up = path.at(-1);
        if (n.type === 'VariableDeclarator' || n.type === 'ClassDeclaration') declare(n.id);
        else if (n.type.includes('Function')) { declare(n.id); n.params.forEach(declare); }
        else if (n.type === 'CatchClause') declare(n.param);
        else if (/^Import.*Specifier$/.test(n.type)) declare(n.local);
        else if (n.type === 'Identifier') {
          const name = up.type === 'MemberExpression' ? up.property === n && !up.computed : up.key === n && !up.computed && !up.shorthand;
          if (!name && !/^(Labeled|Break|Continue)|Specifier$|^MetaProperty/.test(up.type)) used.add(n.name);
        }
        next();
      },
    });
    for (const x of used) if (!declared.has(x) && !known.has(x)) lost.push(`${file}: ${x}`);
  }
  assert.deepEqual(lost, []);
});

/** The arguments each command of the core cannot do without. What Tauri fills in itself is not among them. */
function commands() {
  const all = {};
  for (const f of files('src-tauri/src', /\.rs$/)) {
    for (const m of readFileSync(`src-tauri/src/${f}`, 'utf8').matchAll(/#\[tauri::command[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)\s*(?:<[^>]*>)?\(([^]*?)\)\s*(?:->|\{)/g)) {
      const args = m[2].replace(/\/\/.*/g, '').split(/,(?![^<(]*[>)])/).map((x) => /^\s*(?:mut\s+)?_?(\w+)\s*:\s*([^]*)/.exec(x)).filter(Boolean);
      all[m[1]] = args.filter(([, , type]) => !/^(?:tauri::)?(?:\w+::)*(?:State|AppHandle|Window|Webview|WebviewWindow|Option)\b/.test(type)).map(([, name]) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase()));
    }
  }
  return all;
}
test('every call to the core has the arguments it needs', () => {
  const all = commands(), wrong = [];
  let seen = 0;
  for (const [file, tree] of scripts) {
    walk(tree, null, {
      CallExpression(n, { next }) {
        next();
        const [command, args] = n.arguments;
        if (!['invoke', 'call'].includes(n.callee.name) || typeof command?.value !== 'string') return;
        if (!all[command.value]) { wrong.push(`${file}: ${command.value} does not exist`); return; }
        if (args && (args.type !== 'ObjectExpression' || args.properties.some((p) => p.type === 'SpreadElement'))) return;
        seen++;
        const given = (args?.properties ?? []).map((p) => p.key.name ?? p.key.value);
        for (const x of all[command.value]) if (!given.includes(x)) wrong.push(`${file}: ${command.value} without ${x}`);
      },
    });
  }
  assert.deepEqual(wrong, []);
  assert.ok(seen > 200, `only ${seen} calls found`);
});
