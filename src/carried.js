// The preferences that the window keeps itself and that go along in a backup for another computer.
// The same names are in src-tauri/src/carried.rs, which checks what is in a file.
const NAMES = ['notify', 'sound', 'snippets'];
const list = (s) => {
  try {
    const v = JSON.parse(s ?? '[]');
    return Array.isArray(v) ? v : [];
  } catch {
    return [];
  }
};

export const ofWindow = (storage) =>
  Object.fromEntries(NAMES.map((n) => [n, storage.getItem(n)]).filter(([, v]) => v !== null));
/** Takes them over from a file. Pieces of text that you have here already stay. */
export function putKept(storage, values) {
  for (const n of NAMES) {
    if (typeof values?.[n] !== 'string') continue;
    storage.setItem(
      n,
      n === 'snippets' ? JSON.stringify([...new Set([...list(storage.getItem(n)), ...list(values[n])])]) : values[n],
    );
  }
}
