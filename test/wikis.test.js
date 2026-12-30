import test from 'node:test';
import assert from 'node:assert/strict';
import { wikipedias, projects } from '../src/wikis.js';

test('every Wikipedia has a name in every language of the screens', () => {
  for (const l of ['en-GB', 'nl-BE', 'de-DE', 'zh-CN', 'hi-IN', 'es-ES', 'ar', 'fr-FR', 'bn-BD', 'pt-PT', 'id-ID', 'ur-PK', 'ru-RU', 'ja-JP', 'it-IT', 'sv-SE', 'pl-PL', 'uk-UA', 'vi-VN', 'fa-IR']) {
    const list = wikipedias(l);
    assert.ok(list.length > 300);
    assert.equal(new Set(list.map((w) => w[0])).size, list.length);
    for (const [host, name] of list) assert.ok(name && name !== host.split('.')[0], `${l} ${host}`);
  }
});

test('the names are those of the language, not of the code', () => {
  const nl = Object.fromEntries(wikipedias('nl-BE')), en = Object.fromEntries(wikipedias('en-GB'));
  assert.equal(nl['fr.wikipedia.org'], 'Français (Frans)');
  assert.equal(nl['nl.wikipedia.org'], 'Nederlands');
  assert.equal(nl['ka.wikipedia.org'], 'ქართული (Georgisch)');
  assert.match(nl['li.wikipedia.org'], /^Limburgs/);
  assert.equal(en['als.wikipedia.org'], 'Alemannisch (Swiss German)');
  assert.equal(en['simple.wikipedia.org'], 'Simple English');
  assert.equal(en['zh-yue.wikipedia.org'], '粵語 (Cantonese)');
  assert.ok(projects.some((p) => p[0] === 'commons.wikimedia.org'));
});

test('a language that the webview does not know gets its English name', () => {
  const real = Intl.DisplayNames;
  Intl.DisplayNames = class { of(code) { return code; } };
  try {
    const names = Object.fromEntries(wikipedias('nl-BE'));
    assert.match(names['ab.wikipedia.org'], /\(Abkhazian\)$/);
    assert.match(names['bh.wikipedia.org'], /\(Bhojpuri\)$/);
  } finally { Intl.DisplayNames = real; }
});
