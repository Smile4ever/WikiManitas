import { LOCALE } from './i18n.js';

/** How far something is, as "42%" in the way of this language. Rounded down: only what is finished says 100%. Empty when the total is unknown. */
export const percent = (done, total) => (total > 0 ? (Math.floor(Math.min(done / total, 1) * 100) / 100).toLocaleString(LOCALE, { style: 'percent' }) : '');
