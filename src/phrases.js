// What the screens put on a wiki themselves: edit summaries, image links and the page to ask for a block.
// All in the language of the wiki, so nothing here goes through the translation of the app.

/** {0} and {1} are the parts that change. The summaries of the rules are in src-tauri/src/rules/phrases.rs. */
const PHRASES = {
  nl: {
    unlinked: 'link {0} weg',
    solved: 'doorverwijslinks: {0}',
    restored: 'versie van {0} door {1} teruggezet',
    undid: 'bewerking van {0} door {1} ongedaan gemaakt',
  },
  en: {
    unlinked: 'unlinked {0}',
    solved: 'disambiguated: {0}',
    restored: 'restored the version of {0} by {1}',
    undid: 'undid the edit of {0} by {1}',
  },
  de: {
    unlinked: 'Link {0} entfernt',
    solved: 'Begriffsklärungslinks aufgelöst: {0}',
    restored: 'Version vom {0} von {1} wiederhergestellt',
    undid: 'Bearbeitung vom {0} von {1} rückgängig gemacht',
  },
  fr: {
    unlinked: 'lien {0} retiré',
    solved: 'homonymies résolues : {0}',
    restored: 'rétablissement de la version du {0} par {1}',
    undid: 'annulation de la modification du {0} par {1}',
  },
  es: {
    unlinked: 'enlace {0} eliminado',
    solved: 'desambiguación: {0}',
    restored: 'restaurada la versión del {0} de {1}',
    undid: 'deshecha la edición del {0} de {1}',
  },
  it: {
    unlinked: 'rimosso wikilink {0}',
    solved: 'disambiguazione: {0}',
    restored: 'ripristinata la versione del {0} di {1}',
    undid: 'annullata la modifica del {0} di {1}',
  },
  pt: {
    unlinked: 'ligação {0} removida',
    solved: 'desambiguação: {0}',
    restored: 'restaurada a versão de {0} de {1}',
    undid: 'desfeita a edição de {0} de {1}',
  },
  pl: {
    unlinked: 'usunięto link {0}',
    solved: 'ujednoznacznienie: {0}',
    restored: 'przywrócono wersję {1} ({0})',
    undid: 'anulowano edycję {1} ({0})',
  },
  sv: {
    unlinked: 'tog bort länken {0}',
    solved: 'förgreningslänkar: {0}',
    restored: 'återställde versionen från {0} av {1}',
    undid: 'gjorde redigeringen från {0} av {1} ogjord',
  },
  ru: {
    unlinked: 'удалена ссылка {0}',
    solved: 'разрешение неоднозначностей: {0}',
    restored: 'восстановлена версия {1} ({0})',
    undid: 'отмена правки {1} ({0})',
  },
  ja: {
    unlinked: '{0} へのリンクを解除',
    solved: '曖昧さ回避リンクを修正: {0}',
    restored: '{1} による {0} の版に復元',
    undid: '{1} による {0} の編集を取り消し',
  },
  zh: { unlinked: '移除链接 {0}', solved: '消歧义: {0}', restored: '恢复{1}于{0}的版本', undid: '撤销{1}于{0}的编辑' },
  ar: {
    unlinked: 'إزالة وصلة {0}',
    solved: 'فك وصلات التوضيح: {0}',
    restored: 'استعادة نسخة {1} ({0})',
    undid: 'التراجع عن تعديل {1} ({0})',
  },
  id: {
    unlinked: 'menghapus pranala {0}',
    solved: 'disambiguasi: {0}',
    restored: 'mengembalikan versi {0} oleh {1}',
    undid: 'membatalkan suntingan {0} oleh {1}',
  },
  uk: {
    unlinked: 'посилання {0} вилучено',
    solved: 'розв’язано неоднозначності: {0}',
    restored: 'відновлено версію {1} ({0})',
    undid: 'скасовано редагування {1} ({0})',
  },
  ca: {
    unlinked: 'enllaç {0} eliminat',
    solved: 'desambiguació: {0}',
    restored: 'restaurada la versió del {0} de {1}',
    undid: 'desfeta l’edició del {0} de {1}',
  },
  cs: {
    unlinked: 'odstraněn odkaz {0}',
    solved: 'rozcestníky vyřešeny: {0}',
    restored: 'obnovena verze od {1} ({0})',
    undid: 'zrušena editace od {1} ({0})',
  },
  fi: {
    unlinked: 'poistettu linkki {0}',
    solved: 'täsmennetty linkkejä: {0}',
    restored: 'palautettu versio {0}, {1}',
    undid: 'kumottu muokkaus {0}, {1}',
  },
  hu: {
    unlinked: 'hivatkozás törölve: {0}',
    solved: 'egyértelműsítés: {0}',
    restored: 'visszaállítva {1} változata ({0})',
    undid: 'visszavonva {1} szerkesztése ({0})',
  },
  tr: {
    unlinked: '{0} bağlantısı kaldırıldı',
    solved: 'anlam ayrımı: {0}',
    restored: '{1} tarafından yapılan sürüme dönüldü ({0})',
    undid: '{1} tarafından yapılan değişiklik geri alındı ({0})',
  },
  ko: {
    unlinked: '링크 제거: {0}',
    solved: '동음이의 링크 수정: {0}',
    restored: '{1}의 {0} 판으로 복구',
    undid: '{1}의 {0} 편집을 되돌림',
  },
  fa: {
    unlinked: 'حذف پیوند {0}',
    solved: 'ابهام‌زدایی: {0}',
    restored: 'بازگردانی به نسخه {1} ({0})',
    undid: 'خنثی‌سازی ویرایش {1} ({0})',
  },
  vi: {
    unlinked: 'bỏ liên kết {0}',
    solved: 'định hướng: {0}',
    restored: 'khôi phục phiên bản {0} của {1}',
    undid: 'hoàn tác sửa đổi {0} của {1}',
  },
  ro: {
    unlinked: 'legătură eliminată: {0}',
    solved: 'dezambiguizare: {0}',
    restored: 'restaurată versiunea din {0} de {1}',
    undid: 'anulată modificarea din {0} de {1}',
  },
  nb: {
    unlinked: 'fjernet lenken {0}',
    solved: 'pekerlenker rettet: {0}',
    restored: 'gjenopprettet versjonen fra {0} av {1}',
    undid: 'omgjorde redigeringen fra {0} av {1}',
  },
  da: {
    unlinked: 'fjernede linket {0}',
    solved: 'flertydige links rettet: {0}',
    restored: 'gendannede versionen fra {0} af {1}',
    undid: 'fjernede redigeringen fra {0} af {1}',
  },
  he: {
    unlinked: 'הסרת הקישור {0}',
    solved: 'פירושונים: {0}',
    restored: 'שחזור לגרסה של {1} ({0})',
    undid: 'ביטול העריכה של {1} ({0})',
  },
  el: {
    unlinked: 'αφαίρεση συνδέσμου {0}',
    solved: 'αποσαφήνιση: {0}',
    restored: 'επαναφορά έκδοσης {0} από {1}',
    undid: 'αναίρεση επεξεργασίας {0} από {1}',
  },
  bg: {
    unlinked: 'премахната препратка {0}',
    solved: 'пояснителни препратки: {0}',
    restored: 'възстановена версия на {1} ({0})',
    undid: 'отменена редакция на {1} ({0})',
  },
  sk: {
    unlinked: 'odstránený odkaz {0}',
    solved: 'rozlišovacie odkazy vyriešené: {0}',
    restored: 'obnovená verzia od {1} ({0})',
    undid: 'zrušená úprava od {1} ({0})',
  },
  sr: {
    unlinked: 'уклоњена веза {0}',
    solved: 'вишезначне везе: {0}',
    restored: 'враћена верзија корисника {1} ({0})',
    undid: 'поништена измена корисника {1} ({0})',
  },
  hr: {
    unlinked: 'uklonjena poveznica {0}',
    solved: 'višeznačne poveznice: {0}',
    restored: 'vraćena inačica suradnika {1} ({0})',
    undid: 'uklonjena izmjena suradnika {1} ({0})',
  },
  sl: {
    unlinked: 'odstranjena povezava {0}',
    solved: 'razločitev: {0}',
    restored: 'obnovljena redakcija uporabnika {1} ({0})',
    undid: 'razveljavljeno urejanje uporabnika {1} ({0})',
  },
  lt: {
    unlinked: 'pašalinta nuoroda {0}',
    solved: 'nuorodos į nuorodinius puslapius: {0}',
    restored: 'atkurta naudotojo {1} versija ({0})',
    undid: 'atšauktas naudotojo {1} keitimas ({0})',
  },
  lv: {
    unlinked: 'noņemta saite {0}',
    solved: 'nozīmju atdalīšana: {0}',
    restored: 'atjaunota dalībnieka {1} versija ({0})',
    undid: 'atcelts dalībnieka {1} labojums ({0})',
  },
  et: {
    unlinked: 'eemaldatud link {0}',
    solved: 'täpsustatud lingid: {0}',
    restored: 'taastatud versioon: {0}, {1}',
    undid: 'tühistatud muudatus: {0}, {1}',
  },
  gl: {
    unlinked: 'eliminada a ligazón {0}',
    solved: 'homónimos: {0}',
    restored: 'restaurada a versión do {0} de {1}',
    undid: 'desfeita a edición do {0} de {1}',
  },
  eu: {
    unlinked: '{0} esteka kenduta',
    solved: 'argipenak: {0}',
    restored: 'bertsioa leheneratuta: {0}, {1}',
    undid: 'aldaketa deseginda: {0}, {1}',
  },
  eo: {
    unlinked: 'forigita ligilo {0}',
    solved: 'apartigilaj ligiloj: {0}',
    restored: 'restarigita versio de {1} ({0})',
    undid: 'malfarita redakto de {1} ({0})',
  },
  af: {
    unlinked: 'skakel {0} verwyder',
    solved: 'dubbelsinnige skakels: {0}',
    restored: 'weergawe van {0} deur {1} herstel',
    undid: 'wysiging van {0} deur {1} ongedaan gemaak',
  },
  ms: {
    unlinked: 'membuang pautan {0}',
    solved: 'nyahkekaburan: {0}',
    restored: 'memulihkan versi {0} oleh {1}',
    undid: 'membatalkan suntingan {0} oleh {1}',
  },
  hi: {
    unlinked: 'कड़ी {0} हटाई',
    solved: 'बहुविकल्पी कड़ियाँ: {0}',
    restored: '{1} का अवतरण पुनर्स्थापित किया ({0})',
    undid: '{1} का संपादन पूर्ववत किया ({0})',
  },
  bn: {
    unlinked: 'সংযোগ {0} অপসারণ',
    solved: 'দ্ব্যর্থতা নিরসন: {0}',
    restored: '{1}-এর সংস্করণ পুনরুদ্ধার ({0})',
    undid: '{1}-এর সম্পাদনা বাতিল ({0})',
  },
  th: {
    unlinked: 'ลบลิงก์ {0}',
    solved: 'แก้ความกำกวม: {0}',
    restored: 'กู้คืนรุ่นของ {1} ({0})',
    undid: 'ย้อนการแก้ไขของ {1} ({0})',
  },
  be: {
    unlinked: 'прыбрана спасылка {0}',
    solved: 'неадназначнасці: {0}',
    restored: 'адноўлена версія {1} ({0})',
    undid: 'адменена праўка {1} ({0})',
  },
  mk: {
    unlinked: 'отстранета врска {0}',
    solved: 'појаснување: {0}',
    restored: 'вратена верзијата на {1} ({0})',
    undid: 'откажано уредувањето на {1} ({0})',
  },
  sq: {
    unlinked: 'u hoq lidhja {0}',
    solved: 'kthjellime: {0}',
    restored: 'u rikthye versioni i {0} nga {1}',
    undid: 'u zhbë redaktimi i {0} nga {1}',
  },
  az: {
    unlinked: '{0} keçidi silindi',
    solved: 'dəqiqləşdirmə: {0}',
    restored: '{1} tərəfindən edilmiş versiya bərpa edildi ({0})',
    undid: '{1} tərəfindən edilmiş redaktə geri qaytarıldı ({0})',
  },
  hy: {
    unlinked: 'հեռացվել է {0} հղումը',
    solved: 'բազմիմաստ հղումներ՝ {0}',
    restored: 'վերականգնվել է {1} մասնակցի տարբերակը ({0})',
    undid: 'հետ է շրջվել {1} մասնակցի խմբագրումը ({0})',
  },
  ka: {
    unlinked: 'წაიშალა ბმული {0}',
    solved: 'მრავალმნიშვნელოვანი ბმულები: {0}',
    restored: 'აღდგა {1}-ის ვერსია ({0})',
    undid: 'გაუქმდა {1}-ის ცვლილება ({0})',
  },
};
// Per language what `wording` of the backend knows: which language stands in for it, and the texts of the user.
const CHOSEN = {};
/** From now on, summaries in this language use what the backend said about it. */
export function useWording(language, { standard, lines }) {
  const own = Object.keys(PHRASES.en)
    .map((what) => [what, lines.find((l) => l.english === PHRASES.en[what])?.own])
    .filter((x) => x[1]);
  CHOSEN[language] = { standard, own: Object.fromEntries(own) };
}
/** The language that stands in for this one. Norwegian has more than one code. */
const known = (language) =>
  CHOSEN[language]?.standard ?? (['no', 'nn'].includes(language) ? 'nb' : PHRASES[language] ? language : 'en');
/** What the app has itself in a language for one of the English texts above; '' for any other text. */
export function standardPhrase(language, english) {
  const what = Object.keys(PHRASES.en).find((k) => PHRASES.en[k] === english);
  return what ? (PHRASES[language] ?? PHRASES.en)[what] : '';
}
/** A summary in this language: your own text, that of the app, or English where the app does not know the language. */
export const phrase = (language, what, ...values) =>
  (CHOSEN[language]?.own[what] ?? PHRASES[known(language)][what]).replace(/\{(\d)\}/g, (_, n) => values[n]);
/** Not every code of a wiki is a language code: zh-classical gives an error. */
function computerKnows(language) {
  try {
    return Intl.DateTimeFormat.supportedLocalesOf(language).length > 0;
  } catch {
    return false;
  }
}
/** Date and time for such a summary, in the language of its text. Your own text in a language that the computer does not know gets 2026-05-01 12:00. */
export function momentIn(language, time) {
  const own = Object.keys(CHOSEN[language]?.own ?? {}).length;
  const l = own ? (computerKnows(language) ? language : 'sv') : known(language);
  return new Date(time).toLocaleString(l.startsWith('ar') ? 'ar-u-nu-latn' : l, {
    dateStyle: l === 'sv' && own ? 'short' : 'medium',
    timeStyle: 'short',
  });
}

// The namespace and the word for a small image at the side, as most articles have them. Every wiki also knows File and thumb.
const IMAGE = {
  nl: ['Bestand', 'mini'],
  de: ['Datei', 'mini'],
  fr: ['Fichier', 'vignette'],
  es: ['Archivo', 'miniatura'],
  pt: ['Ficheiro', 'miniaturadaimagem'],
  pl: ['Plik', 'thumb'],
  sv: ['Fil', 'mini'],
  ru: ['Файл', 'thumb'],
  ja: ['ファイル', 'thumb'],
  ar: ['ملف', 'تصغير'],
  id: ['Berkas', 'jmpl'],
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
  if (host === 'nl.wikipedia.org' || !host.endsWith('.org'))
    return `Wikipedia:Verzoekpagina voor moderatoren/${withoutAccount ? 'TABlok' : 'RegBlok'}`;
  return BLOCK_PAGES[host] ?? '';
}
