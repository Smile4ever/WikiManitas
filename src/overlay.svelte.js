// What lies over the screens: a menu, a panel under the header, the shortcuts, and what you are dragging.
// There is one of each in a window, so App.svelte and the parts around the screens share them here.
import { shared } from './shared.svelte.js';
import { active } from './tabs.svelte.js';

class Overlay {
  /** The menu of a tab { id, x, y } or of a link { link, from, x, y }. In a preview, extensions can add `items`, also where there is no link. */
  menu = $state.raw(null);
  /** What is open under the header, such as 'account' or 'mode'. */
  panel = $state('');
  /** Without a working account, the button with your name opens the login instead of the menu. That stays so until you close it. */
  loggingIn = $state(false);
  /** What to search for right away. */
  asked = $state('');
  /** The page of the link you right-clicked, for a new reminder. */
  remembered = $state.raw(null);
  /** The list of shortcuts. */
  help = $state(false);
  /** The tab you drag to another place: { id, x, y, on }. */
  drag = $state.raw(null);
  /** You drag the edge of the tabs at the side. */
  sizing = $state(false);
}
export const overlay = new Overlay();

/** Tasks use the bot account, everything else is done by hand. */
export const byBot = () => ['workbench', 'sentences'].includes(active()?.kind);
/** The account that the visible tab works with. */
export const accountHere = () => shared.accounts.find((a) => (byBot() ? a.bot : a.hand));
/** Whether that one is logged in: 'ok', 'busy' or what went wrong. */
export const loginHere = () => shared.logins[accountHere()?.login];

/** Opens this panel, or closes it. */
export function toggle(p) {
  if (p === 'account') overlay.loggingIn = !accountHere() || !['ok', 'busy'].includes(loginHere());
  overlay.asked = '';
  overlay.panel = overlay.panel === p ? '' : p;
}
/** A panel floats over the screen: a click next to it closes it. The buttons that open one do that themselves. */
export function closePanel() {
  // Not while logging in: you may be fetching a password from elsewhere.
  // The help of the AI stays too, so that you can do what it says.
  if (overlay.panel !== 'aihelp' && !(overlay.panel === 'account' && overlay.loggingIn)) overlay.panel = '';
}
