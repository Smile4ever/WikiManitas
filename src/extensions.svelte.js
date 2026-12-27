import { invoke } from '@tauri-apps/api/core';
import { PHONE } from './phone.js';
/** What is installed. All editors and Settings share it. */
/** `round` goes up after installing: then the frames of extensions start again. */
export const installed = $state({ list: [], round: 0 });
export async function refresh() { if (!PHONE) installed.list = await invoke('extensions'); }
/** Commands or checks of what is switched on: [{ id, name, item }]. */
export const offered = (kind) => installed.list.filter((x) => x.on && !x.problem).flatMap((x) => x[kind].map((item) => ({ id: x.id, name: x.name, item })));
refresh().catch(() => {});
