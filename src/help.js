/** The AI writes names of buttons and the like as {{Settings}}, in English, because the manual is in English. Here they become the
 *  names that you see; `translate` gives those. Quotation marks that the AI put around them are not doubled. */
export const named = (answer, translate) =>
  answer.replace(/["“”„«]?\{\{\s*([^{}\n]+?)\s*\}\}["“”»]?/g, (_, name) => `"${translate(name)}"`);
