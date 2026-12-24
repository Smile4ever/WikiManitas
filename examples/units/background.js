// An example of an extension for WikiManitas: a space between a number and its unit.
const UNIT = /(?<![\w.,/-])(\d+(?:[.,]\d+)?)(km|kg|cm|mm)\b/g;
const say = (name, ...values) => browser.i18n.getMessage(name, values.map(String));

// A button under "Extensions" in the editor. What you give back is a proposal: the user sees it first.
wikimanitas.commands.onRun.addListener(async ({ page }) => {
  const found = [...page.text.matchAll(UNIT)].length;
  if (!found) return { message: say("nothing") };
  const { total = 0 } = await browser.storage.local.get("total");
  await browser.storage.local.set({ total: total + found });
  return {
    text: page.text.replace(UNIT, "$1 $2"),
    summary: say("summary"),
    message: say("done", found, total + found),
  };
});

// Remarks in "Check text", each with its place and perhaps a better text for that place.
wikimanitas.checks.onRun.addListener(({ page }) =>
  [...page.text.matchAll(UNIT)].map((m) => ({
    message: say("missing"),
    start: m.index,
    end: m.index + m[0].length,
    fix: `${m[1]} ${m[2]}`,
  })),
);
