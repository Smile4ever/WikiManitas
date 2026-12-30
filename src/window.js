import { getCurrentWindow } from '@tauri-apps/api/window';
import { PHONE } from './phone.js';
/** Is this the first window? Its tabs come back at the next start, and only here do extensions for pages and the daily checks run: twice at the same time, they would overwrite each other's data. */
export const FIRST = PHONE || getCurrentWindow().label === 'main';
