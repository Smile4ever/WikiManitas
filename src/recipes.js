// The ready-made tasks: a name, a few fields, and the ordinary task that follows from them. To add one, add it here,
// with its example in test/recipes.json, which both test/recipes.test.js and the core try out.
// Plain code without the app around it. docs/manual/recipes.md describes them.

/** Marks a text for i18n-keys.mjs; the screen translates it. */
const _t = (s) => s;
const CATEGORY = { id: 'category', name: _t('Category'), space: 14, example: 'Bridges in London' };
const TEMPLATE = { id: 'template', name: _t('Template'), space: 10, example: 'Infobox bridge' };
/** The name of a website as you can type or paste it: http://www.example.org/ is example.org. Empty if it is not one. */
const siteOf = (s) => {
  const m = /^(?:https?:\/\/)?(?:\*\.)?(?:www\.)?([^\s/?#:*%"|<>[\]{}]+\.[^\s/?#:*%"|<>[\]{}.]+)\/?$/i.exec(s);
  return m ? m[1].toLowerCase() : '';
};
const DEEPER = { id: 'deeper', name: _t('Also the subcategories'), check: true };

/** How a word can be in a text: as typed, and with a capital at the start of a sentence. Gives [[wrong, right], …]. */
function cases(wrong, right) {
  const [a] = wrong,
    [b] = right,
    up = (s, c) => c.toUpperCase() + s.slice(c.length),
    small = (c) => c === c.toLowerCase() && c !== c.toUpperCase();
  return small(a) && small(b) && a.toUpperCase().length === a.length
    ? [
        [wrong, right],
        [up(wrong, a), up(right, b)],
      ]
    : [[wrong, right]];
}
const escaped = (s) => s.replace(/[\\^$.*+?()[\]{}|]/g, '\\$&');
/** Only a whole word, also in languages with other letters than a to z. */
const whole = (s) =>
  `${/^[\p{L}\p{N}]/u.test(s) ? '(?<![\\p{L}\\p{M}\\p{N}])' : ''}${escaped(s)}${/[\p{L}\p{M}\p{N}]$/u.test(s) ? '(?![\\p{L}\\p{M}\\p{N}])' : ''}`;
const quoted = (s) => s.replaceAll('"', ' ').replace(/\s+/g, ' ').trim();

/**
 * A field has `optional` if it may stay empty, `space` if it is a title in that namespace, `title` if it is another title, and `check` if you tick it.
 * `make` gets the values, and gives the `name` of the task, the `source` of its pages as the form in step 1 knows it, and what differs in its edits.
 * `named`: the name of the recipe comes in front of that of the task. One with `own` has a form of its own.
 */
export const RECIPES = [
  {
    id: 'spelling',
    name: _t('Correct a spelling mistake'),
    what: _t(
      'Finds the articles with a wrong word, and corrects it. Quotations, templates and links stay as they are.',
    ),
    fields: [
      { id: 'old', name: _t('Wrong word or words'), example: 'definately' },
      { id: 'new', name: _t('How it should be'), example: 'definitely' },
    ],
    make: (v) => ({
      name: `${v.old} → ${v.new}`,
      source: { kind: 'search', value: `insource:"${quoted(v.old)}"` },
      config: {
        rules: cases(v.old, v.new).map(([a, b]) => ({ find: whole(a), door: b.replaceAll('$', '$$$$'), regex: true })),
        need_rule: true,
      },
    }),
  },
  {
    id: 'address',
    name: _t('Replace a web address'),
    what: _t(
      'Finds the articles with a link to the old address, and makes a task with the rule to replace it. You see every change before it is saved.',
    ),
    own: true,
  },
  {
    id: 'category',
    name: _t('Rename a category'),
    what: _t(
      'Puts the pages and subcategories of a category in another one. Sort keys stay. You rename the page of the category itself separately.',
    ),
    fields: [
      { ...CATEGORY, id: 'old', name: _t('Old name'), example: 'Bridges at London' },
      { ...CATEGORY, id: 'new', name: _t('New name') },
    ],
    make: (v) => ({
      name: `${v.old} → ${v.new}`,
      source: { kind: 'category', value: v.old, spaces: [0, 14] },
      config: { cat_replace: [`${v.old} > ${v.new}`] },
    }),
  },
  {
    id: 'parameter',
    name: _t('Rename a template parameter'),
    what: _t(
      'Gives a parameter another name in every article with the template. If the new name is there already, the page stays as it is.',
    ),
    fields: [
      TEMPLATE,
      { id: 'old', name: _t('Old name'), example: 'birthdate' },
      { id: 'new', name: _t('New name'), example: 'birth_date' },
    ],
    make: (v) => ({
      name: `${v.template}: ${v.old} → ${v.new}`,
      source: { kind: 'template', value: v.template },
      config: { templates: [{ template: v.template, action: 'param_rename', param: v.old, value: v.new }] },
    }),
  },
  {
    id: 'image',
    name: _t('Replace an image everywhere'),
    what: _t(
      'Puts another image in the place of this one, also in galleries and templates. Check whether the caption still fits.',
    ),
    fields: [
      { id: 'old', name: _t('Old file'), space: 6, example: 'Old.jpg' },
      { id: 'new', name: _t('New file'), space: 6, example: 'New.jpg' },
    ],
    make: (v) => ({
      name: `${v.old} → ${v.new}`,
      source: { kind: 'fileusage', value: v.old },
      config: { files: [`${v.old} > ${v.new}`] },
    }),
  },
  {
    id: 'without',
    name: _t('Find articles without a certain template'),
    what: _t(
      'Makes a list of the articles in a category that do not have the template. You choose yourself what to do with them.',
    ),
    fields: [CATEGORY, TEMPLATE, DEEPER],
    list: true,
    make: (v) => ({
      name: `${v.category} − ${v.template}`,
      source: {
        kind: 'search',
        value: `${v.deeper ? 'deepcat' : 'incategory'}:"${quoted(v.category)}" -hastemplate:"${quoted(v.template)}"`,
      },
      config: {},
    }),
  },
  {
    id: 'deadlinks',
    name: _t('Repair dead links in a category'),
    named: true,
    what: _t(
      'Visits the links in the articles of a category, and adds an archived version to those that no longer work.',
    ),
    fields: [CATEGORY, DEEPER],
    make: (v) => ({
      name: v.category,
      source: { kind: 'category', value: v.category, depth: v.deeper ? 2 : 0 },
      config: { dead_links: true, dead_links_plain: true },
    }),
  },
  {
    id: 'gone',
    name: _t('A website is gone'),
    named: true,
    what: _t(
      'Finds the articles with a link to a website that is gone or has another owner now, and puts an archived version in its place. Also if something still responds there.',
    ),
    fields: [
      { id: 'site', name: _t('Website'), example: 'example.org' },
      { id: 'until', name: _t('Last year that the site was still good (optional)'), example: '2015', optional: true },
    ],
    make: (v) => ({
      name: v.site,
      source: { kind: 'external_links', value: `*.${v.site}` },
      config: { dead_links: true, dead_links_plain: true, gone_site: v.site, gone_until: v.until },
    }),
  },
  {
    id: 'archives',
    name: _t('Repair broken archive links'),
    named: true,
    what: _t(
      'Finds links to the Wayback Machine with another archive link in them, a space in the address, or no address, and repairs them if that is certain. The others get a note.',
    ),
    fields: [],
    // Another archive right behind the date, or no address at all.
    make: () => ({
      name: '',
      source: {
        kind: 'search',
        value:
          'insource:"web.archive.org" insource:/web\\.archive\\.org\\/web\\/[0-9]+\\/?(https?:\\/\\/web\\.archive\\.org|[] |}<])/',
      },
      config: { fixes: ['archive_links'] },
    }),
  },
  {
    id: 'disambiguation',
    name: _t('Resolve links to a disambiguation page'),
    named: true,
    what: _t(
      'Finds the articles with a link to a disambiguation page. When reviewing, you choose the right page for each link.',
    ),
    fields: [{ id: 'title', name: _t('Disambiguation page'), space: 0, example: 'Mercury' }],
    make: (v) => ({
      name: v.title,
      source: { kind: 'whatlinkshere', value: v.title },
      config: { dp: true, dp_only: [v.title] },
    }),
  },
];

const MISTAKES = {
  empty: _t('Enter a value first.'),
  sign: _t('A title cannot contain # < > [ ] { } or |.'),
  same: _t('The old and the new one are the same.'),
  site: _t('Enter only the name of the website, such as example.org.'),
  year: _t('Enter a year with four digits.'),
  parameter: _t('The name of a parameter cannot contain = { } or |.'),
};
/**
 * The task for what somebody filled in: { name, source, config }, or { error } if that cannot be right.
 * `names`: what comes before the title in this wiki, such as { 14: ['Catégorie'] }. It may be there or not.
 * @returns {{ error?: string, name?: string, source?: any, config?: any }}
 */
export function taskOf(id, values, names = {}) {
  const r = RECIPES.find((x) => x.id === id),
    v = {};
  const before = { 6: ['File', 'Image'], 10: ['Template', 'Sjabloon'], 14: ['Category'] };
  for (const f of r.fields) {
    if (f.check) {
      v[f.id] = !!values[f.id];
      continue;
    }
    let s = (values[f.id] ?? '').trim();
    if (f.space !== undefined) {
      s = s
        .replace(/^\[\[:?|\]\]$/g, '')
        .replace(/^\{\{|\}\}$/g, '')
        .replaceAll('_', ' ')
        .trim();
      const own = [...(before[f.space] ?? []), ...(names[f.space] ?? [])].find((n) =>
        s.toLowerCase().startsWith(`${n.toLowerCase()}:`),
      );
      if (own) s = s.slice(own.length + 1).trim();
      if (/[#<>[\]{}|]/.test(s)) return { error: MISTAKES.sign };
    }
    if (!s && !f.optional) return { error: MISTAKES.empty };
    v[f.id] = s;
  }
  if (id === 'parameter' && /[={}|]/.test(v.old + v.new)) return { error: MISTAKES.parameter };
  if (id === 'gone') {
    if (!(v.site = siteOf(v.site))) return { error: MISTAKES.site };
    if (v.until && !/^(19|20)\d\d$/.test(v.until)) return { error: MISTAKES.year };
  }
  if ('new' in v && v.old === v.new) return { error: MISTAKES.same };
  const t = r.make(v);
  return { ...t, name: t.name.slice(0, 80), source: { spaces: [0], depth: 0, ...t.source } };
}
