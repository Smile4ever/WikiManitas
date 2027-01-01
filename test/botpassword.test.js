// node --test test/botpassword.test.js
import test from 'node:test';
import assert from 'node:assert/strict';
import { isBotPassword, mistake, read } from '../src/botpassword.js';

const P = '0k3v9q1m7tbr5n8c2w6u4s0a1d9e7g3h';
// The message botpasswords-newpassword of MediaWiki: $1 is Name@app, $2 the password, $3 the name and $4 app@password.
const PAGES = {
  en: 'The new password to log in with <strong>$1</strong> is <strong>$2</strong>. <em>Please record this for future reference.</em> <br> (For old bots which require the login name to be the same as the eventual username, you can also use <strong>$3</strong> as username and <strong>$4</strong> as password.)',
  nl: 'Het nieuwe wachtwoord om aan te melden met <strong>$1</strong> is <strong>$2</strong>. <em>Bewaar dit goed voor toekomstig gebruik.</em> <br> (Voor oude robots die vereisen dat de loginnaam hetzelfde is als de eventuele gebruikersnaam, kan ook <strong>$3</strong> als gebruikersnaam en <strong>$4</strong> als wachtwoord worden gebruikt.)',
  es: 'La contraseña nueva para acceder con <strong>$1</strong> es <strong>$2</strong>. <em>Guarda esta información para su consulta futura.</em> <br> (En caso de robots antiguos, también puedes utilizar <strong>$3</strong> como nombre de usuario y <strong>$4</strong> como contraseña.)',
  id: 'Kata sandi baru untuk masuk log dengan <strong>$1</strong> adalah <strong>$2</strong>. <em>Catatlah kata sandi ini untuk referensi ke depan.</em> <br> (Untuk bot lama, dapat menggunakan <strong>$3</strong> sebagai nama pengguna dan <strong>$4</strong> sebagai kata sandi.)',
  ru: 'Новый пароль для входа под <strong>$1</strong> — <strong>$2</strong>. <em>Запишите его для последующего использования.</em> <br /> (Для старых ботов вы можете также использовать <strong>$3</strong> как имя участника и <strong>$4</strong> в качестве пароля.)',
  ar: 'كلمة السر الجديدة لتسجيل الدخول ب <strong>$1</strong> هي <strong>$2</strong>. <em>من فضلك سجل هذه كمرجع في المستقبل .</em><br> (للبوتات القديمة، يمكنك أيضا استخدام <strong>$3</strong> كاسم مستخدم و <strong>$4</strong> ككلمة سر.)',
  ur: '<strong>$1</strong> کے کھاتے میں داخل ہونے کے لیے نیا پاس ورڈ <strong>$2</strong> ہے۔ <br> (آپ <strong>$3</strong> کو صارف نام اور <strong>$4</strong> کو پاس ورڈ کے طور پر استعمال کر سکتے ہیں۔)',
  hi: '<strong>$1</strong> के साथ लॉगिन करने के लिए आपका नया पासवर्ड <strong>$2</strong> है। <br> (आप <strong>$3</strong> का उपयोग अपने सदस्य नाम के रूप में और <strong>$4</strong> का उपयोग अपने पासवर्ड के रूप में कर सकते हैं।)',
  // No spaces around the names; not the words of MediaWiki.
  ja: '<strong>$1</strong>でログインするための新しいパスワードは<strong>$2</strong>です。<br>（古いボットでは、利用者名に<strong>$3</strong>、パスワードに<strong>$4</strong>も使えます。）',
};
const page = (s, name, app) => s.replace(/\$(\d)/g, (_, n) => [`${name}@${app}`, P, name, `${app}@${P}`][n - 1]);
const plain = (h) => h.replace(/<br ?\/?>/g, '\n').replace(/<[^>]*>/g, '');

test('the whole page, in several languages and with several names', () => {
  for (const [language, s] of Object.entries(PAGES)) for (const name of ['Jan', 'Jan de Vries', 'Łucja 2', 'Иван Петров', '山田', 'محمد']) for (const app of ['WikiManitas', 'my app']) {
    const html = page(s, name, app), good = { login: `${name}@${app}`, password: P };
    assert.deepEqual(read(plain(html)), good, `${language} ${good.login}`);
    assert.deepEqual(read(plain(html), html), good, `${language} ${good.login} in bold`);
  }
});
test('the whole page with what is around it', () => {
  const text = `Bot password created\n\nThe bot password for bot name "WikiManitas" of user "Jan de Vries" was created.\n\n${plain(page(PAGES.en, 'Jan de Vries', 'WikiManitas'))}\n\nReturn to Bot passwords.`;
  assert.deepEqual(read(text), { login: 'Jan de Vries@WikiManitas', password: P });
  assert.deepEqual(read(text.replace(/\n/g, '\r\n').replace(/ de /g, '\u00a0de ')), { login: 'Jan de Vries@WikiManitas', password: P });
});
test('a name in bold with special characters', () => {
  const html = page(PAGES.en, 'R&amp;D &#39;x', 'WikiManitas').replaceAll('<strong>', '<strong style="color: red">');
  assert.equal(read(plain(html), html).login, "R&D 'x@WikiManitas");
});
test('pieces that somebody copied or kept', () => {
  const good = { login: 'Jan de Vries@WikiManitas', password: P };
  for (const s of [`Jan de Vries@WikiManitas\n${P}`, `Jan de Vries@WikiManitas\t${P}`, `Username: Jan de Vries@WikiManitas\nPassword: ${P}`, `${P}\nJan de Vries@WikiManitas`, `Gebruikersnaam：Jan de Vries@WikiManitas ${P}`]) assert.deepEqual(read(s), good, s);
  assert.deepEqual(read(`The new password to log in with Jan@WikiManitas is ${P}.`), { login: 'Jan@WikiManitas', password: P });
});
test('the form for old programs becomes the ordinary one', () => {
  for (const s of [`Jan\nWikiManitas@${P}`, `Username: Jan\nPassword: WikiManitas@${P}`, `Jan\tWikiManitas@${P}`]) assert.deepEqual(read(s), { login: 'Jan@WikiManitas', password: P }, s);
  // Without a name both parts still belong together.
  assert.deepEqual(read(`WikiManitas@${P}`), { login: '', password: `WikiManitas@${P}` });
});
test('only the password, or something else', () => {
  assert.deepEqual(read(` ${P}\n`), { login: '', password: P });
  for (const s of ['', 'Jan@WikiManitas', 'my normal password', P.slice(1), P.toUpperCase(), `${P} ${P.replace('0', '1')}`]) assert.equal(read(s), null, s);
});
test('a normal name or password is noticed before it is sent', () => {
  assert.equal(mistake('Jan@WikiManitas', P), '');
  assert.equal(mistake(' Jan ', ` WikiManitas@${P} `), '');
  assert.equal(mistake('Jan', 'Secret123'), 'name');
  assert.equal(mistake('Jan', P), 'name');
  assert.equal(mistake('jan@example.org', 'Secret123'), 'password');
  assert.equal(mistake('Jan@WikiManitas', 'a@b'), 'password');
  assert.ok(isBotPassword(P) && !isBotPassword('Secret123'));
});
