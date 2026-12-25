// What the screens put on a wiki themselves: edit summaries, image links and the page to ask for a block.
// All in the language of the wiki, so nothing here goes through the translation of the app.

/** {0} and {1} are the parts that change. The summaries of the rules are in src-tauri/src/rules/phrases.rs. */
const PHRASES = {
  nl: { unlinked: 'link {0} weg', solved: 'doorverwijslinks: {0}', restored: 'versie van {0} door {1} teruggezet', undid: 'bewerking van {0} door {1} ongedaan gemaakt' },
  en: { unlinked: 'unlinked {0}', solved: 'disambiguated: {0}', restored: 'restored the version of {0} by {1}', undid: 'undid the edit of {0} by {1}' },
  de: { unlinked: 'Link {0} entfernt', solved: 'Begriffsklärungslinks aufgelöst: {0}', restored: 'Version vom {0} von {1} wiederhergestellt', undid: 'Bearbeitung vom {0} von {1} rückgängig gemacht' },
  fr: { unlinked: 'lien {0} retiré', solved: 'homonymies résolues : {0}', restored: 'rétablissement de la version du {0} par {1}', undid: 'annulation de la modification du {0} par {1}' },
  es: { unlinked: 'enlace {0} eliminado', solved: 'desambiguación: {0}', restored: 'restaurada la versión del {0} de {1}', undid: 'deshecha la edición del {0} de {1}' },
  it: { unlinked: 'rimosso wikilink {0}', solved: 'disambiguazione: {0}', restored: 'ripristinata la versione del {0} di {1}', undid: 'annullata la modifica del {0} di {1}' },
  pt: { unlinked: 'ligação {0} removida', solved: 'desambiguação: {0}', restored: 'restaurada a versão de {0} de {1}', undid: 'desfeita a edição de {0} de {1}' },
  pl: { unlinked: 'usunięto link {0}', solved: 'ujednoznacznienie: {0}', restored: 'przywrócono wersję {1} ({0})', undid: 'anulowano edycję {1} ({0})' },
  sv: { unlinked: 'tog bort länken {0}', solved: 'förgreningslänkar: {0}', restored: 'återställde versionen från {0} av {1}', undid: 'gjorde redigeringen från {0} av {1} ogjord' },
  ru: { unlinked: 'удалена ссылка {0}', solved: 'разрешение неоднозначностей: {0}', restored: 'восстановлена версия {1} ({0})', undid: 'отмена правки {1} ({0})' },
  ja: { unlinked: '{0} へのリンクを解除', solved: '曖昧さ回避リンクを修正: {0}', restored: '{1} による {0} の版に復元', undid: '{1} による {0} の編集を取り消し' },
  zh: { unlinked: '移除链接 {0}', solved: '消歧义: {0}', restored: '恢复{1}于{0}的版本', undid: '撤销{1}于{0}的编辑' },
  ar: { unlinked: 'إزالة وصلة {0}', solved: 'فك وصلات التوضيح: {0}', restored: 'استعادة نسخة {1} ({0})', undid: 'التراجع عن تعديل {1} ({0})' },
  id: { unlinked: 'menghapus pranala {0}', solved: 'disambiguasi: {0}', restored: 'mengembalikan versi {0} oleh {1}', undid: 'membatalkan suntingan {0} oleh {1}' },
};
/** A summary in this language; English where the app does not know the language. */
export const phrase = (language, what, ...values) => (PHRASES[language] ?? PHRASES.en)[what].replace(/\{(\d)\}/g, (_, n) => values[n]);
/** Date and time for such a summary. Wikipedia in Arabic uses the digits 0 to 9. */
export const momentIn = (language, time) => new Date(time).toLocaleString(!PHRASES[language] ? 'en' : language === 'ar' ? 'ar-u-nu-latn' : language, { dateStyle: 'medium', timeStyle: 'short' });

// The namespace and the word for a small image at the side, as most articles have them. Every wiki also knows File and thumb.
const IMAGE = {
  nl: ['Bestand', 'mini'], de: ['Datei', 'mini'], fr: ['Fichier', 'vignette'], es: ['Archivo', 'miniatura'], pt: ['Ficheiro', 'miniaturadaimagem'], pl: ['Plik', 'thumb'],
  sv: ['Fil', 'mini'], ru: ['Файл', 'thumb'], ja: ['ファイル', 'thumb'], ar: ['ملف', 'تصغير'], id: ['Berkas', 'jmpl'],
};
export function imageLink(language, name, caption) {
  const [space, small] = IMAGE[language] ?? ['File', 'thumb'];
  return `[[${space}:${name}|${small}${caption ? `|${caption}` : ''}]]`;
}

// Where you ask administrators to block a vandal: the links of Wikidata item Q10817957, plus the general request page in Polish and Swedish.
const BLOCK_PAGES = {
  'en.wikipedia.org': 'Wikipedia:Administrator intervention against vandalism',
  'simple.wikipedia.org': 'Wikipedia:Vandalism in progress',
  'de.wikipedia.org': 'Wikipedia:Vandalismusmeldung',
  'fr.wikipedia.org': 'Wikipédia:Vandalisme en cours',
  'es.wikipedia.org': 'Wikipedia:Vandalismo en curso',
  'it.wikipedia.org': 'Wikipedia:Vandalismi in corso',
  'pt.wikipedia.org': 'Wikipédia:Pedidos/Notificações de vandalismo',
  'pl.wikipedia.org': 'Wikipedia:Prośby do administratorów',
  'sv.wikipedia.org': 'Wikipedia:Begäran om åtgärder',
  'ru.wikipedia.org': 'Википедия:Запросы к администраторам/Быстрые',
  'ja.wikipedia.org': 'Wikipedia:管理者伝言板/投稿ブロック',
  'zh.wikipedia.org': 'Wikipedia:当前的破坏',
  'ar.wikipedia.org': 'ويكيبيديا:إخطار الإداريين/منع',
  'id.wikipedia.org': 'Wikipedia:Intervensi pengurus terhadap vandalisme',
  'ca.wikipedia.org': 'Viquipèdia:Observatori del vandalisme',
  'no.wikipedia.org': 'Wikipedia:Pågående vandalisme',
  'commons.wikimedia.org': "Commons:Administrators' noticeboard/Vandalism",
};
/** The page to ask for a block, or '' if the app does not know it. A test server counts as the Dutch Wikipedia. */
export function blockPage(host, withoutAccount) {
  if (host === 'nl.wikipedia.org' || !host.endsWith('.org')) return `Wikipedia:Verzoekpagina voor moderatoren/${withoutAccount ? 'TABlok' : 'RegBlok'}`;
  return BLOCK_PAGES[host] ?? '';
}
