// The wikis to choose from on the start screen.
/** All open Wikipedias as code, name in the language itself and English name, from the site matrix of Wikimedia (December 2026). A newer one can still be typed. */
const WIKIPEDIAS = `
  ab|аԥсшәа|Abkhazian, ace|Acèh|Acehnese, ady|адыгабзэ|Adyghe, af|Afrikaans|Afrikaans, als|Alemannisch|Swiss German,
  alt|алтай тил|Southern Altai, am|አማርኛ|Amharic, ami|Pangcah|Amis, an|aragonés|Aragonese, ang|Ænglisc|Old English, ann|Obolo|Obolo,
  anp|अंगिका|Angika, ar|العربية|Arabic, arc|ܐܪܡܝܐ|Aramaic, ary|الدارجة|Moroccan Arabic, arz|مصرى|Egyptian Arabic, as|অসমীয়া|Assamese,
  ast|asturianu|Asturian, atj|Atikamekw|Atikamekw, av|авар|Avaric, avk|Kotava|Kotava, awa|अवधी|Awadhi, ay|Aymar aru|Aymara,
  az|azərbaycanca|Azerbaijani, azb|تۆرکجه|South Azerbaijani, ba|башҡортса|Bashkir, ban|Basa Bali|Balinese, bar|Boarisch|Bavarian,
  bat-smg|žemaitėška|Samogitian, bbc|Batak Toba|Batak Toba, bcl|Bikol Central|Bikol, bdr|Bajau Sama|West Coast Bajau,
  be|беларуская|Belarusian, be-tarask|беларуская (тарашкевіца)|Taraškievica, bew|Betawi|Betawi, bg|български|Bulgarian,
  bh|भोजपुरी|Bhojpuri, bi|Bislama|Bislama, bjn|Banjar|Banjar, blk|ပအိုဝ်ႏဘာႏသာႏ|Pa'O, bm|bamanankan|Bambara, bn|বাংলা|Bangla,
  bo|བོད་ཡིག|Tibetan, bol|bòo pìkkà|Bole, bpy|বিষ্ণুপ্রিয়া মণিপুরী|Bishnupriya, br|brezhoneg|Breton, bs|bosanski|Bosnian,
  btm|Batak Mandailing|Batak Mandailing, bug|Basa Ugi|Buginese, bxr|буряад|Buriat, ca|català|Catalan,
  cbk-zam|Chavacano de Zamboanga|Chavacano, cdo|閩東語 / Mìng-dĕ̤ng-ngṳ̄|Mindong, ce|нохчийн|Chechen, ceb|Cebuano|Cebuano, ch|Chamoru|Chamorro,
  chr|ᏣᎳᎩ|Cherokee, chy|Tsetsêhestâhese|Cheyenne, ckb|کوردی|Central Kurdish, co|corsu|Corsican, crh|qırımtatarca|Crimean Tatar,
  cs|čeština|Czech, csb|kaszëbsczi|Kashubian, cu|словѣньскъ / ⰔⰎⰑⰂⰡⰐⰠⰔⰍⰟ|Church Slavic, cv|чӑвашла|Chuvash, cy|Cymraeg|Welsh,
  da|dansk|Danish, dag|dagbanli|Dagbani, de|Deutsch|German, dga|Dagaare|Southern Dagaare, din|Thuɔŋjäŋ|Dinka, diq|Zazaki|Zaza,
  dsb|dolnoserbski|Lower Sorbian, dtp|Kadazandusun|Central Dusun, dty|डोटेली|Doteli, dv|ދިވެހިބަސް|Divehi, dz|ཇོང་ཁ|Dzongkha, ee|eʋegbe|Ewe,
  el|Ελληνικά|Greek, eml|emiliàn e rumagnòl|Emiliano-Romagnolo, en|English|English, eo|Esperanto|Esperanto, es|español|Spanish,
  et|eesti|Estonian, eu|euskara|Basque, ext|estremeñu|Extremaduran, fa|فارسی|Persian, fat|mfantse|Fanti, ff|Fulfulde|Fulah, fi|suomi|Finnish,
  fiu-vro|võro|Võro, fj|Na Vosa Vakaviti|Fijian, fo|føroyskt|Faroese, fon|fɔ̀ngbè|Fon, fr|français|French, frp|arpetan|Arpitan,
  frr|Nordfriisk|Northern Frisian, fur|furlan|Friulian, fy|Frysk|Western Frisian, ga|Gaeilge|Irish, gag|Gagauz|Gagauz, gan|贛語|Gan Chinese,
  gcr|kriyòl gwiyannen|Guianan Creole, gd|Gàidhlig|Scottish Gaelic, gl|galego|Galician, glk|گیلکی|Gilaki, gn|Avañe'ẽ|Guarani,
  gom|गोंयची कोंकणी / Gõychi Konknni|Konkani, gor|Bahasa Hulontalo|Gorontalo, got|𐌲𐌿𐍄𐌹𐍃𐌺|Gothic, gpe|Ghanaian Pidgin|Ghanaian Pidgin,
  gu|ગુજરાતી|Gujarati, guc|wayuunaiki|Wayuu, gur|farefare|Frafra, guw|gungbe|Gun, gv|Gaelg|Manx, ha|Hausa|Hausa,
  hak|客家語 / Hak-kâ-ngî|Hakka Chinese, haw|Hawaiʻi|Hawaiian, he|עברית|Hebrew, hi|हिन्दी|Hindi, hif|Fiji Hindi|Fiji Hindi,
  hr|hrvatski|Croatian, hsb|hornjoserbsce|Upper Sorbian, ht|Kreyòl ayisyen|Haitian Creole, hu|magyar|Hungarian, hy|հայերեն|Armenian,
  hyw|Արեւմտահայերէն|Western Armenian, ia|interlingua|Interlingua, iba|Jaku Iban|Iban, id|Bahasa Indonesia|Indonesian,
  ie|Interlingue|Interlingue, ig|Igbo|Igbo, igl|Igala|Igala, ik|Iñupiatun|Inupiaq, ilo|Ilokano|Iloko, inh|гӀалгӀай|Ingush, io|Ido|Ido,
  is|íslenska|Icelandic, isv|medžuslovjansky|Interslavic, it|italiano|Italian, iu|ᐃᓄᒃᑎᑐᑦ / inuktitut|Inuktitut, ja|日本語|Japanese,
  jam|Patois|Jamaican Creole English, jbo|la .lojban.|Lojban, jv|Jawa|Javanese, ka|ქართული|Georgian, kaa|Qaraqalpaqsha|Kara-Kalpak,
  kab|Taqbaylit|Kabyle, kai|Karai-karai|Karekare, kaj|Jju|Jju, kbd|адыгэбзэ|Kabardian, kbp|Kabɩyɛ|Kabiye, kcg|Tyap|Tyap, kg|Kongo|Kongo,
  kge|Kumoring|Komering, ki|Gĩkũyũ|Kikuyu, kk|қазақша|Kazakh, km|ភាសាខ្មែរ|Khmer, kn|ಕನ್ನಡ|Kannada, knc|Yerwa Kanuri|Kanuri, ko|한국어|Korean,
  koi|перем коми|Komi-Permyak, krc|къарачай-малкъар|Karachay-Balkar, ks|کٲشُر|Kashmiri, ksh|Ripoarisch|Colognian, ku|kurdî|Kurdish,
  kus|Kʋsaal|Kusaal, kv|коми|Komi, kw|kernowek|Cornish, ky|кыргызча|Kyrgyz, la|Latina|Latin, lad|Ladino|Ladino,
  lb|Lëtzebuergesch|Luxembourgish, lbe|лакку|Lak, lez|лезги|Lezghian, lfn|Lingua Franca Nova|Lingua Franca Nova, lg|Luganda|Ganda,
  li|Limburgs|Limburgish, lij|Ligure|Ligurian, lld|Ladin|Ladin, lmo|lombard|Lombard, ln|lingála|Lingala, lo|ລາວ|Lao, lt|lietuvių|Lithuanian,
  ltg|latgaļu|Latgalian, lv|latviešu|Latvian, mad|Madhurâ|Madurese, mag|मगही|Magahi, mai|मैथिली|Maithili, map-bms|Basa Banyumasan|Banyumasan,
  mdf|мокшень|Moksha, mg|Malagasy|Malagasy, mhr|олык марий|Mari, mi|Māori|Māori, min|Minangkabau|Minangkabau, mk|македонски|Macedonian,
  ml|മലയാളം|Malayalam, mn|монгол|Mongolian, mni|ꯃꯤꯇꯩ ꯂꯣꯟ|Manipuri, mnw|ဘာသာမန်|Mon, mos|moore|Mossi, mr|मराठी|Marathi,
  mrj|кырык мары|Western Mari, ms|Bahasa Melayu|Malay, mt|Malti|Maltese, mwl|Mirandés|Mirandese, my|မြန်မာဘာသာ|Burmese, myv|эрзянь|Erzya,
  mzn|مازِرونی|Mazanderani, nah|Nāhuatl|Nahuatl, nap|Napulitano|Neapolitan, nds|Plattdüütsch|Low German, nds-nl|Nedersaksies|West Low German,
  ne|नेपाली|Nepali, new|नेपाल भाषा|Newari, nia|Li Niha|Nias, nl|Nederlands|Dutch, nn|norsk nynorsk|Norwegian Nynorsk, no|norsk|Norwegian,
  nov|Novial|Novial, nqo|ߒߞߏ|N’Ko, nr|isiNdebele seSewula|South Ndebele, nrm|Nouormand|Norman, nso|Sesotho sa Leboa|Northern Sotho,
  nup|Nupe|Nupe, nv|Diné bizaad|Navajo, ny|Chi-Chewa|Nyanja, oc|occitan|Occitan, olo|livvinkarjala|Livvi-Karelian, om|Oromoo|Oromo,
  or|ଓଡ଼ିଆ|Odia, os|ирон|Ossetic, pa|ਪੰਜਾਬੀ|Punjabi, pag|Pangasinan|Pangasinan, pam|Kapampangan|Pampanga, pap|Papiamentu|Papiamento,
  pcd|Picard|Picard, pcm|Naijá|Nigerian Pidgin, pdc|Deitsch|Pennsylvania German, pfl|Pälzisch|Palatine German, pi|पालि|Pali,
  pl|polski|Polish, pms|Piemontèis|Piedmontese, pnb|پنجابی|Western Panjabi, pnt|Ποντιακά|Pontic, ppl|Nawat|Nawat, ps|پښتو|Pashto,
  pt|português|Portuguese, pwn|pinayuanan|Paiwan, qu|Runa Simi|Quechua, rki|ရခိုင်|Arakanese, rm|rumantsch|Romansh, rmy|romani čhib|Romany,
  rn|ikirundi|Rundi, ro|română|Romanian, roa-rup|armãneashti|Aromanian, roa-tara|tarandíne|Tarantino, rsk|руски|Pannonian Rusyn,
  ru|русский|Russian, rue|русиньскый|Rusyn, rw|Ikinyarwanda|Kinyarwanda, sa|संस्कृतम्|Sanskrit, sah|саха тыла|Yakut, sat|ᱥᱟᱱᱛᱟᱲᱤ|Santali,
  sc|sardu|Sardinian, scn|sicilianu|Sicilian, sco|Scots|Scots, sd|سنڌي|Sindhi, se|davvisámegiella|Northern Sami, sg|Sängö|Sango,
  sh|srpskohrvatski / српскохрватски|Serbo-Croatian, shi|Taclḥit|Tachelhit, shn|တႆး|Shan, si|සිංහල|Sinhala,
  simple|Simple English|Simple English, sk|slovenčina|Slovak, skr|سرائیکی|Saraiki, sl|slovenščina|Slovenian, sm|Gagana Samoa|Samoan,
  smn|anarâškielâ|Inari Sami, sn|chiShona|Shona, so|Soomaaliga|Somali, sq|shqip|Albanian, sr|српски / srpski|Serbian,
  srn|Sranantongo|Sranan Tongo, ss|SiSwati|Swati, st|Sesotho|Southern Sotho, stq|Seeltersk|Saterland Frisian, su|Sunda|Sundanese,
  sv|svenska|Swedish, sw|Kiswahili|Swahili, syl|ꠍꠤꠟꠐꠤ|Sylheti, szl|ślůnski|Silesian, szy|Sakizaya|Sakizaya, ta|தமிழ்|Tamil, tay|Tayal|Atayal,
  tcy|ತುಳು|Tulu, tdd|ᥖᥭᥰ ᥖᥬᥲ ᥑᥨᥒᥰ|Tai Nuea, te|తెలుగు|Telugu, tet|tetun|Tetum, tg|тоҷикӣ|Tajik, th|ไทย|Thai, ti|ትግርኛ|Tigrinya, tig|ትግሬ|Tigre,
  tk|Türkmençe|Turkmen, tl|Tagalog|Filipino, tly|tolışi|Talysh, tn|Setswana|Tswana, to|lea faka-Tonga|Tongan, tok|toki pona|Toki Pona,
  tpi|Tok Pisin|Tok Pisin, tr|Türkçe|Turkish, trv|Seediq|Taroko, ts|Xitsonga|Tsonga, tt|татарча / tatarça|Tatar, tum|chiTumbuka|Tumbuka,
  tw|Twi|Twi, ty|reo tahiti|Tahitian, tyv|тыва дыл|Tuvinian, udm|удмурт|Udmurt, ug|ئۇيغۇرچە / Uyghurche|Uyghur, uk|українська|Ukrainian,
  ur|اردو|Urdu, uz|oʻzbekcha / ўзбекча|Uzbek, ve|Tshivenda|Venda, vec|vèneto|Venetian, vep|vepsän kel’|Veps, vi|Tiếng Việt|Vietnamese,
  vls|West-Vlams|West Flemish, vo|Volapük|Volapük, wa|walon|Walloon, war|Winaray|Waray, wo|Wolof|Wolof, wuu|吴语|Wu Chinese, xal|хальмг|Kalmyk,
  xh|isiXhosa|Xhosa, xmf|მარგალური|Mingrelian, yi|ייִדיש|Yiddish, yo|Yorùbá|Yoruba, za|Vahcuengh|Zhuang, zea|Zeêuws|Zeelandic,
  zgh|ⵜⴰⵎⴰⵣⵉⵖⵜ ⵜⴰⵏⴰⵡⴰⵢⵜ|Standard Moroccan Tamazight, zh|中文|Chinese, zh-classical|文言|Literary Chinese,
  zh-min-nan|閩南語 / Bân-lâm-gí|Min Nan Chinese, zh-yue|粵語|Cantonese, zu|isiZulu|Zulu
`
  .trim()
  .split(/,\s+/)
  .map((x) => x.split('|'));
/** Codes of Wikipedias that mean something else, or nothing, as the code of a language. */
const REAL = {
  als: 'gsw',
  'bat-smg': 'sgs',
  'fiu-vro': 'vro',
  'roa-rup': 'rup',
  'zh-classical': 'lzh',
  'zh-min-nan': 'nan',
  'zh-yue': 'yue',
};
/** For these the system gives the name of another language, or none. */
const OWN = ['be-tarask', 'cbk-zam', 'fat', 'map-bms', 'sh', 'simple', 'tw'];
/** The projects without languages, as [address, name]. */
/** @type {[host: string, name: string][]} */
export const projects = [
  ['commons.wikimedia.org', 'Wikimedia Commons'],
  ['species.wikimedia.org', 'Wikispecies'],
  ['meta.wikimedia.org', 'Meta-Wiki'],
  ['www.mediawiki.org', 'MediaWiki'],
];

/**
 * All Wikipedias as [address, name]. A language has its own name, as on Wikipedia itself, with the name in the language of the
 * screens behind it: "Suomi (Finnish)". That one is in English if the webview does not know it.
 */
/** @returns {[host: string, name: string][]} */
export function wikipedias(locale) {
  const names = new Intl.DisplayNames([locale], { type: 'language', fallback: 'none' });
  const translated = (code, english) => {
    if (OWN.includes(code)) return english;
    const real = REAL[code] ?? code;
    const found = names.of(real);
    // The webview only knows the names of larger languages, and repeats the code of the others.
    return !found || [real, ...Intl.getCanonicalLocales(real)].includes(found.toLowerCase()) ? english : found;
  };
  // Georgian has capitals, but does not begin names with them.
  const capital = (s, l) => {
    if (/^\p{Script=Georgian}/u.test(s)) return s;
    const [first] = s;
    return first.toLocaleUpperCase(l) + s.slice(first.length);
  };
  const plain = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  return WIKIPEDIAS.map(([code, native, english]) => {
    const own = capital(native),
      other = capital(translated(code, english), locale);
    const name = plain(own).includes(plain(other)) ? own : `${own} (${other})`;
    return /** @type {[string, string]} */ ([`${code}.wikipedia.org`, name]);
  }).sort((a, b) => a[1].localeCompare(b[1], locale));
}
