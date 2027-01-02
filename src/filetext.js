/** The text of a file you chose. Lists from Excel or an old Notepad are not always UTF-8. */
export async function fileText(file) {
  const b = new Uint8Array(await file.arrayBuffer());
  const wide = b[0] === 0xff && b[1] === 0xfe ? 'utf-16le' : b[0] === 0xfe && b[1] === 0xff ? 'utf-16be' : '';
  if (wide) return new TextDecoder(wide).decode(b);
  // The mark at the start of a file is left out by the decoder.
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(b);
  } catch {
    return new TextDecoder('windows-1252').decode(b);
  }
}
