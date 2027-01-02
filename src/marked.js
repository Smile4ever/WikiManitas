const WIDE = /[\u3040-\u30ff\u4e00-\u9fff]/;
/** Cuts a line into pieces, and says of each whether it is one of these words. Chinese and Japanese go by two characters, as in the core. */
export function marked(line, words) {
  const out = [];
  const put = (t, yes) => {
    if (out.at(-1)?.yes === yes) out.at(-1).t += t;
    else out.push({ t, yes });
  };
  for (const [piece] of line.matchAll(
    /[\u3040-\u30ff\u4e00-\u9fff]+|(?:(?![\u3040-\u30ff\u4e00-\u9fff])[\p{Alphabetic}\p{N}])+|[^]/gu,
  )) {
    if (!WIDE.test(piece)) {
      put(piece, words.has(piece.toLowerCase()));
      continue;
    }
    const c = [...piece];
    c.forEach((x, i) => put(x, words.has(x + c[i + 1]) || words.has(c[i - 1] + x)));
  }
  return out;
}
