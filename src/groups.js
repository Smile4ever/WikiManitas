// How a change is written on the screen when many pages have the same one.

/** What you cannot see gets a sign, so that two changes that differ also look different: "↵" for a new line, "‹U+200E›" for a hidden character. */
export const visible = (t) =>
  t.replace(/[^\S \n]|[\p{Cc}\p{Cf}]/gu, (c) =>
    c === '\n' ? '↵\n' : `‹U+${c.codePointAt(0).toString(16).toUpperCase().padStart(4, '0')}›`,
  );
