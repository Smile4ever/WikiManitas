// The newest version in a few sentences, for the message on the start screen and above the list of changes.
// Write new ones for every version with something new; test/news.test.js asks for it. Each is translated in src/languages.
/** Marks a text for i18n-keys.mjs; the screen translates it. */
const _t = (s) => s;
export const SUMMARY = {
  version: '0.23.0',
  lines: [
    _t('The AI has ready-made fact checks: for a whole article, or for names, dates, numbers and quotations.'),
    _t(
      'Bot edits and scheduled tasks are now one part of the app: "Tasks", where you start a task yourself or let it start at set times.',
    ),
    _t('You can arrange the start screen as you like, with buttons for your own tasks.'),
    _t(
      'New ready-made tasks put archived versions in the place of links to a website that is gone, and repair broken archive links.',
    ),
    _t('In the editor, the AI chat is open beside the text right away.'),
  ],
};
