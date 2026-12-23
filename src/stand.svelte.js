import { invoke } from '@tauri-apps/api/core';
import { vb } from './i18n.js';
// Gedeelde toestand van het venster: één lopende taak, één statusregel.
export const stand = $state({ bezig: false, voortgang: null, tekst: '', fout: false, inst: null, opslaan: 0 });
export function zeg(tekst, fout = false) { stand.tekst = vb(String(tekst)); stand.fout = fout; }
export async function laadInst() { stand.inst = await invoke('instellingen'); }
/** Voert een lange opdracht uit met voortgang. Geeft true terug als ze lukte. */
export async function voerUit(cmd, args = {}, stil = false) {
  if (stand.bezig) return false;
  stand.bezig = true; stand.voortgang = null;
  if (!stil) zeg('');
  try { const r = await invoke(cmd, args); if (!stil) zeg(r); return true; }
  catch (e) { zeg(e, true); return false; }
  finally { stand.bezig = false; stand.voortgang = null; }
}
/** Korte opdracht: fouten komen in de statusregel. */
export async function doe(cmd, args = {}) {
  try { return await invoke(cmd, args); } catch (e) { zeg(e, true); return undefined; }
}
/** Cijfertoets los van de indeling: op azerty geeft Ctrl+1 anders een ander teken. */
export const cijfer = (e) => Number(/^(?:Digit|Numpad)([1-9])$/.exec(e.code)?.[1] ?? 0);
export const isGoedkeuren = (e) => (e.ctrlKey || e.metaKey) && !e.altKey && e.key === 'Enter' && !e.repeat;
/** Losse letters kun je uitzetten bij Instellingen. */
export const letter = (e, welke) => !e.repeat && e.key.length === 1 && (stand.inst?.letters ?? true) && welke.includes(e.key.toLowerCase());
export const inVeld = (e) => e.ctrlKey || e.metaKey || e.altKey || /INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
