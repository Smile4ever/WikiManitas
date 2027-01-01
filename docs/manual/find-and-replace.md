# Find and replace

**What is it for?** A rule finds a piece of text and puts something else in its place, on every page of your task. This chapter starts simply and ends with 22 tested examples.

- [Your first rule](#your-first-rule)
- [Replacing selected text everywhere](#replacing-selected-text-everywhere)
- [The options of a rule](#the-options-of-a-rule)
- [Protected text](#protected-text)
- [Regular expressions, step by step](#regular-expressions-step-by-step)
- [Cheat sheet](#cheat-sheet)
- [Twenty-two recipes](#twenty-two-recipes)
- [Subrules](#subrules)
- [Examples with a rule](#examples-with-a-rule)
- [Rule sets](#rule-sets)
- [Having the AI write a rule](#having-the-ai-write-a-rule)
- [Estimating risks with AI](#estimating-risks-with-ai)
- [Find and replace in the editor](#find-and-replace-in-the-editor)
- [What can go wrong?](#what-can-go-wrong)

## Your first rule

![A rule in step 2 of a task](../screenshots/rules.png)

1. Open a task and go to "2. Edits".
2. Under "Find and replace", click "Add rule".
3. In "Find", enter what is wrong, and in "Replace with" what it should be. If you leave that empty, the text that was found disappears.
4. Test the rule at the bottom, under "Try out rules".
5. Click "Save".

You can add as many rules as you like. They run from top to bottom, each on the result of the one before. Use ↑ to move a rule up and × to remove it. The tick box in front switches a rule off for a while. Once you have more than fifty rules, "Find a rule" appears.

## Replacing selected text everywhere

Do you see a mistake while you read, for example in a preview? Select it, right-click it and choose "Replace everywhere…". The app makes a task with that text in "Find", and puts the cursor in "Replace with".

1. Fill in what it should be. Until then the rule is off, so that it removes nothing by accident. Do you want to remove the text? Then leave "Replace with" empty and tick the box in front of the rule.
2. Click "Save", and then "Get pages". A search for the text is filled in already. Nothing is fetched before you click.
3. Check each proposal, as in every task.

The rule looks for exactly this text in the wikitext. If there is a link, a footnote or bold text in the middle of what you selected, the wikitext looks different, so select a shorter piece. For more than one line, or more than 250 characters, "Replace everywhere…" is not in the menu.

In the editor, use "Find and replace" and ["On other pages too"](editing-a-page.md#find-and-replace) instead.

## The options of a rule

| Option | Meaning |
|---|---|
| "Regex" | what you are looking for is a regular expression, not plain text |
| "Case sensitive" | on by default: "london" will not find "London" |
| "Only the first hit" | stop after the first replacement on the page |
| "Minor" | this rule on its own is no reason to edit a page |

The rest is under "More":

| Option | Meaning |
|---|---|
| "Only within template (* is any)" | the rule only works inside this template, for example `Infobox bridge`. Use `*` for every template |
| "Repeat at most this many times" | run the rule again on its own result, 1 to 50 times. It stops by itself when nothing changes any more |
| "Only if the text contains this" | otherwise the rule does nothing |
| "Not if the text contains this" | if this is there, the rule does nothing |
| "Templates, footnotes, link targets, files, quotes and URLs" | whether this rule leaves them alone. Normally "As for the task". See [Protected text](#protected-text) |
| "Only after all other steps of the task" | for example, to tidy up what another step leaves behind |
| "Description for the summary" | appears in the edit summary instead of "old → new" |
| "Add example", "Add text that must stay" | see [Examples with a rule](#examples-with-a-rule) |

The two conditions use the same "Regex" and "Case sensitive" settings as the rule itself. If the rule is limited to a template, they only look inside that template.

## Protected text

Below the rules you will find "Leave templates, footnotes, link targets, files, quotes and URLs alone". It is on by default, and that is usually what you want. After all, a spelling mistake in a quotation or a file name has to stay.

The app skips any hit that so much as touches a protected part. Tables, categories and comments are protected then too.

Does your rule need to work in exactly those places?

- **In a template:** enter the template under "More". The protection then does not apply inside that template, and the rest of the page stays safe.
- **In links, web addresses, footnotes or everywhere:** click "More" at that rule and choose "Change them too" at "Templates, footnotes, link targets, files, quotes and URLs". The other rules stay careful. Check every proposal of this rule.
- **With all rules of the task:** clear the tick box.

The other way round works too: with the box cleared, "Leave alone" protects these parts for one rule. In a rule for one template, "Leave alone" protects what is inside that template, such as footnotes, links and other templates.

A [subrule](#subrules) does what the rule above it does, unless you choose something else there.

"Leave archive links alone" stands below it and is also on by default. An address such as `https://web.archive.org/web/2009/http://www.example.org/page` holds the old address of the page. If you replace that old address everywhere, the archive link would no longer work. With this box ticked, only the other links change, also with the first box cleared. A hit that touches an archive link is skipped entirely, so clear this box too if you want to change or remove archive links themselves. This box always applies to all rules of the task.

Comments, `<nowiki>`, source code and formulas are never touched, even with the box cleared.

Do you only want to replace one web address? "Replace a web address" under "Ready-made tasks" makes the list and the rule for you: see the [recipe](recipes.md#18-replacing-a-web-address-everywhere).

### Why did a rule do nothing?

"Try out rules" tells you what was left alone, and so does the reason of a page that was skipped because nothing changed:

- "Skipped 3 hits in protected text.": the rule would have changed three places, but they touch a protected part.
- "Left 2 hits in archive links alone.": the same for links to a web archive.
- "Found 4 hits with other upper or lower case.": no rule changed anything, but the text is there with other capitals. Clear "Case sensitive" if you want those too. The app only looks for this with plain text, not with "Regex".

Places in comments and code are not counted.

## Regular expressions, step by step

A regular expression, or regex, is a pattern. Instead of one fixed text, you look for everything that resembles it. Tick "Regex" and try it out as you read.

### 1. Ordinary letters are just letters

`bridge` finds "bridge", also inside "bridges" and "Cambridge".

### 2. Whole words

`\b` is a word boundary. `\bbridge\b` only finds the separate word "bridge".

### 3. One of these characters

Square brackets hold a choice for a single character. `[Bb]ridge` finds "Bridge" and "bridge". `[0-9]` is a digit; `\d` is shorter and means the same. `[^0-9]` is anything except a digit.

### 4. How many times?

A character after something says how often it may occur:

- `?` zero times or once: `inhabitants?` finds "inhabitant" and "inhabitants"
- `+` once or more: `\d+` finds "7" and "1884"
- `*` zero times or more
- `{4}` exactly four times: `\d{4}` finds a year
- `{1,3}` one to three times

### 5. Or

`(?:church|chapel)` finds "church" or "chapel".

### 6. Remembering and putting back

The app remembers whatever is between ordinary brackets. In "Replace with", `$1` is the first piece and `$2` the second.

Replacing `(\d+) ?km2` with `$1 km²` turns "12km2" into "12 km²".

If a digit follows straight after it, write `${1}`: `${1}0` is group 1 followed by a zero. A letter is fine as it is: `$1e` is group 1 followed by an e. If you want an actual dollar sign, write `$$`.

### 7. As little as possible

`.` is any character except a new line. `.*` takes as much as possible. In `<b>one</b> and <b>two</b>`, `<b>.*</b>` finds everything in one go. With a `?` after it, it takes as little as possible: `<b>.*?</b>` first finds only `<b>one</b>`.

It is safer still to say what may not be in it: `[^<]*` stops by itself at `<`.

### 8. Characters with a special meaning

These characters mean something in a regex: `. * + ? ( ) [ ] { } | ^ $ \`. To find the character itself, put `\` in front of it. So you find a link with `\[\[London\]\]` and a template with `\{\{`.

If in doubt, leave "Regex" off. Then everything is plain text.

### 9. Start and end of a line

`^` is the start and `$` the end, but of the **whole page**. Put `(?m)` at the front to make them match on every line: `(?m)^\* ` finds an asterisk at the start of each line.

### 10. Looking without taking

`(?=...)` looks at what comes after, `(?<=...)` at what comes before. `(?!...)` and `(?<!...)` say what must not be there. That text is not replaced. `(?<!\[)London` finds "London" only if there is no `[` in front of it.

## Cheat sheet

| Character | Meaning |
|---|---|
| `.` | any character except a new line |
| `\d` `\w` `\s` | a digit; a letter, digit or `_`; a space, tab or new line |
| `\D` `\W` `\S` | the opposite |
| `\b` | word boundary |
| `[abc]` `[^abc]` `[a-z]` | one of these; none of these; a range |
| `?` `+` `*` `{2,5}` | 0 or 1; 1 or more; 0 or more; 2 to 5 times |
| `+?` `*?` | as little as possible |
| `(...)` `(?:...)` | group that is remembered; group that is not remembered |
| `(?<name>...)` | group with a name, which you put back with `${name}` |
| `a\|b` | a or b (in the rule itself without `\`) |
| `^` `$` | start and end of the page; with `(?m)`, of every line |
| `\n` `\t` | new line, tab. These also work in "Replace with" and in plain text in "Find" |
| `(?i)` `(?m)` `(?s)` | ignore upper and lower case; `^` and `$` per line; `.` also matches a new line |
| `$1` `${1}` `$&` `$$` | group 1; the same; everything that was found; a dollar sign |

Code words such as `%%title%%` work in "Find" and in "Replace with". See [Choosing edits](choosing-edits.md).

## Twenty-two recipes

These rules are made and tested for English text. The technique works in any language: put in your own words.

Copy the text after "Find" and "Replace with" without the spaces in front of it. `(empty)` means: leave the field empty. `(one space)` means: type one space.

Each recipe says whether "Regex" has to be on. "Protection off" means: clear the tick box "Leave templates, footnotes, link targets, files, quotes and URLs alone". "Case sensitive" always stays on.

### 1. A spelling mistake

This is plain text, without "Regex". Note that it also finds the text inside longer words.

```text
Find:            definately
Replace with:    definitely
```

Settings: Regex off.

Before:

```wikitext
It is definately a bridge.
```

After:

```wikitext
It is definitely a bridge.
```

### 2. Only the whole word

`\b` is a word boundary. Without `\b` the rule would also change "tehran".

```text
Find:            \bteh\b
Replace with:    the
```

Settings: Regex on.

Before:

```wikitext
He crossed teh bridge in tehran.
```

After:

```wikitext
He crossed the bridge in tehran.
```

### 3. A word with or without a capital and an ending

`[Ss]` matches S and s. The brackets remember what was there, and `$1` and `$2` put it back.

```text
Find:            \b([Ss])eperate(ly|d)?\b
Replace with:    $1eparate$2
```

Settings: Regex on.

Before:

```wikitext
Seperate towers were built seperately.
```

After:

```wikitext
Separate towers were built separately.
```

### 4. A set phrase with several wrong forms

`(?:a|b)` means: a or b. The `?:` tells the app not to remember that piece.

```text
Find:            \b(?:for all intensive|for all intents and) purposes\b
Replace with:    in effect
```

Settings: Regex on.

Before:

```wikitext
It was for all intensive purposes a toll bridge.
```

After:

```wikitext
It was in effect a toll bridge.
```

### 5. A phrase with something unknown in the middle

`[^.,;\n]{1,60}?` is a short piece without punctuation. The `?` at the end keeps it as short as possible.

```text
Find:            \bboth ([^.,;\n]{1,60}?) as well as\b
Replace with:    both $1 and
```

Settings: Regex on.

Before:

```wikitext
She speaks both French as well as German.
```

After:

```wikitext
She speaks both French and German.
```

### 6. Double spaces after a punctuation mark

`(?<=...)` looks at what comes before without taking it, and `(?=...)` looks at what comes after.

```text
Find:            (?<=[.,;:]) {2,}(?=\S)
Replace with:    (one space)
```

Settings: Regex on.

Before:

```wikitext
The village is old.  The church, too.
```

After:

```wikitext
The village is old. The church, too.
```

### 7. Removing the space before a footnote

The footnote itself is protected. The rule still works, because `(?=...)` only looks at it.

```text
Find:            (?<=[^\s|=]) +(?=<ref[ >/])
Replace with:    (empty)
```

Settings: Regex on.

Before:

```wikitext
Built in 1884. <ref>Smith 1990</ref>
```

After:

```wikitext
Built in 1884.<ref>Smith 1990</ref>
```

### 8. Square kilometres

`\d+` is one or more digits, and ` ?` is a space that may be missing.

```text
Find:            (\d+) ?km2\b
Replace with:    $1 km²
```

Settings: Regex on.

Before:

```wikitext
The lake covers 12km2 and the park 3 km2.
```

After:

```wikitext
The lake covers 12 km² and the park 3 km².
```

### 9. Thousands with a comma

The word "inhabitants" makes the rule safe: without it, the rule would also change years.

```text
Find:            \b(\d{1,3})(\d{3}) inhabitants\b
Replace with:    $1,$2 inhabitants
```

Settings: Regex on.

Before:

```wikitext
The village has 1250 inhabitants.
```

After:

```wikitext
The village has 1,250 inhabitants.
```

### 10. No space after a currency sign

English writes the amount right after the sign. Many other languages put a space there.

```text
Find:            ([£€]) (\d)
Replace with:    $1$2
```

Settings: Regex on.

Before:

```wikitext
The bridge cost £ 500.
```

After:

```wikitext
The bridge cost £500.
```

### 11. A period with a hyphen

Only four-digit years that start with 1 or 2. There is also a standard correction for this.

```text
Find:            \b([12]\d{3}) ?- ?([12]\d{3})\b
Replace with:    $1–$2
```

Settings: Regex on.

Before:

```wikitext
Mayor (1990 - 1995)
```

After:

```wikitext
Mayor (1990–1995)
```

### 12. Changing the name of a heading

With `(?m)` at the front, `^` and `$` match on every line. Without `(?m)` they are the start and the end of the whole text.

```text
Find:            (?m)^(={2,6}) *External link *(={2,6}) *$
Replace with:    $1 External links $2
```

Settings: Regex on.

Before:

```wikitext
Text.
==External link==
* A
```

After:

```wikitext
Text.
== External links ==
* A
```

### 13. Moving a heading down one level

A heading with a single `=` is only for the page title.

```text
Find:            (?m)^= *([^=\n]+?) *= *$
Replace with:    == $1 ==
```

Settings: Regex on.

Before:

```wikitext
= History =
Text.
```

After:

```wikitext
== History ==
Text.
```

### 14. Too many blank lines

`\n` is a line break, also in "Replace with".

```text
Find:            \n{3,}
Replace with:    \n\n
```

Settings: Regex on.

Before:

```wikitext
Paragraph one.



Paragraph two.
```

After:

```wikitext
Paragraph one.

Paragraph two.
```

### 15. Removing line breaks before a heading

```text
Find:            (?i)(?:<br ?/?>\s*)+(?=\n==)
Replace with:    (empty)
```

Settings: Regex on.

Before:

```wikitext
Last sentence.<br/><br />
== Sources ==
```

After:

```wikitext
Last sentence.
== Sources ==
```

### 16. Removing a form of address

```text
Find:            \b(?:Mr|Mrs|Ms)\. (?=[A-Z])
Replace with:    (empty)
```

Settings: Regex on.

Before:

```wikitext
The design is by Mr. Jones.
```

After:

```wikitext
The design is by Jones.
```

### 17. Linking a word at its first mention

Also tick "Only the first hit". The parts with `!` rule out an existing link.

```text
Find:            (?<![\[|\w])UNESCO(?![\]|\w])
Replace with:    [[UNESCO]]
```

Settings: Regex on, "Only the first hit" on.

Before:

```wikitext
UNESCO chose the tower. UNESCO approved it.
```

After:

```wikitext
[[UNESCO]] chose the tower. UNESCO approved it.
```

### 18. Replacing a link target and keeping the text

```text
Find:            \[\[Bombay\|([^\[\]|\n]+)\]\]
Replace with:    [[Mumbai|$1]]
```

Settings: Regex on, protection off.

Before:

```wikitext
He lived in [[Bombay|the city]].
```

After:

```wikitext
He lived in [[Mumbai|the city]].
```

### 19. Removing links to years

`\[` is an ordinary square bracket. Without `\` it has a special meaning.

```text
Find:            \[\[(\d{4})\]\]
Replace with:    $1
```

Settings: Regex on, protection off.

Before:

```wikitext
Born in [[1950]] in [[London]].
```

After:

```wikitext
Born in 1950 in [[London]].
```

### 20. From http to https for one site

`(www\.)?` may be missing; `$1` only puts it back if it was there.

```text
Find:            http://(www\.)?example\.com\b
Replace with:    https://$1example.com
```

Settings: Regex on, protection off.

Before:

```wikitext
See [http://www.example.com/a the site].
```

After:

```wikitext
See [https://www.example.com/a the site].
```

### 21. Removing tracking codes from a web address

This removes everything from `?utm_` onwards. If anything else comes after it, check the result.

```text
Find:            (https?://[^\s|\]<?]+)\?utm_[^\s|\]<]*
Replace with:    $1
```

Settings: Regex on, protection off.

Before:

```wikitext
|url=https://example.com/x?utm_source=news&utm_medium=mail |title=X
```

After:

```wikitext
|url=https://example.com/x |title=X
```

### 22. Removing a template without nested templates

`[^{}]*` stops at the first curly bracket. To remove a whole template, "Remove template" under "Templates and files" is safer.

```text
Find:            \{\{[Tt]rivia\|[^{}]*\}\}\n?
Replace with:    (empty)
```

Settings: Regex on, protection off.

Before:

```wikitext
Text.
{{Trivia|Something nice}}
More text.
```

After:

```wikitext
Text.
More text.
```

## Subrules

A subrule only works on what the rule above it found. This lets you limit a replacement to one part of the page.

**Example:** change every hyphen at the start of a line into an asterisk, but only under the heading "Sources".

1. Rule 1, with "Regex": find `(?s)== Sources ==.*?(?=\n==|\z)`. Leave "Replace with" empty.
2. Click "More" and then "Subrule for 1".
3. Subrule 1.1, with "Regex": find `(?m)^- ` and replace with `* `.
4. Under "More" of rule 1, choose "Change them too" at "Templates, footnotes, link targets, files, quotes and URLs". There are nearly always links or templates under "Sources", and a hit that touches anything protected would otherwise be skipped entirely.

Subrules work without protection inside the text that was found, so check such proposals extra carefully. To protect templates, links and footnotes there, choose "Leave alone" under "More" of the subrule.

If a rule has subrules and "Replace with" is empty, the text that was found stays. Only the subrules change anything in it.

If you leave "Find" empty as well, the rule is a **group**: the subrules work on the whole page, but only if the conditions of the group are met. That way you only have to write a condition once.

## Examples with a rule

A small change to a rule can break what worked before. With examples you notice that right away.

1. Click "More" at the rule.
2. Click "Add example". Enter a piece of wikitext under "This text", and under "Should become" what the whole piece must be after the rules. Leave that empty if everything in it has to disappear.
3. Click "Add text that must stay" for a text that looks like it, but must not change.

The app checks all examples again whenever you change a rule of the task. They go through all find and replace rules of the task, in order, and with the protection of the task. Other edits, such as standard corrections, do not take part. Examples of a rule that is switched off are not checked.

If an example fails, you see the result and often the reason below that rule. "Another rule causes this" means that the rule is right on its own, but another one changes the text too. At the top, next to "Save" and "Start task", you see how many fail. That is only a warning: you can save and start anyway.

Examples are saved with the task and with a [rule set](#rule-sets), and are in the file when you click "Export". Adding an example changes nothing on a page, so proposals you already have stay.

Data that is filled in per page, such as `%%wikidata:P569%%`, is not filled in for an example.

## Rule sets

Do you use the same rules in several tasks? Click "Rule sets" below the rules.

- **Keep rules:** enter a name under "Save the rules of this task as a set" and click "Save". All rules go along, also those that are switched off, with their subrules, conditions, protection and examples. If there is already a set with that name, the button says "Replace this set", and the old set goes to the trash.
- **Use them:** click "Add to this task" at a set. The task gets a copy of the rules, below the ones it has. Click "Save" to keep them. What you change in the task stays out of the set, and the other way round.
- **"Rename"** and **"Remove"**: a set you remove stays in the [trash](start-screen-and-tabs.md#the-trash) for 30 days. Tasks that use its rules keep them.
- **"Export"** and **"Import set"**: a JSON file, for a colleague or another computer. "Import rules or task" can read such a file too.

A rule keeps the protection it had. Did it leave templates and footnotes alone because its task did, and does this task not do that? Then the copy gets "Leave alone" under "More", and the other way round. Only "Leave archive links alone" applies to a whole task: the app tells you if that is off here and was on for the set.

A set is the same on every wiki. It only holds rules, never a program or a module.

## Having the AI write a rule

You know what should change, but not how to write the rule? Click "Have the AI write a rule" and describe it, such as "write 12km as 12 km, but not in web addresses". Then click "Write rule".

The AI writes a rule with an explanation and examples. The app does not take its word for it:

1. It checks whether the rule is valid and runs the examples. If something is wrong, the AI gets one chance to repair it.
2. It tries the rule on at most twenty pages from your list and shows what would change there. The AI does not get to see those pages.

Look at the changes, and click "Use this rule" if they are right. Only then the rule is added to your task, with its examples, and only "Save" keeps it. Nothing is changed on the wiki. If you see a yellow line that the rule also changes templates, footnotes and links, check its proposals extra carefully.

If one rule cannot do what you ask, the AI says so. An example that is still wrong is marked; you can use the rule anyway and adjust it. With "No AI" in the settings, the button is not there.

## Estimating risks with AI

A rule that is right on ten pages can break something on the eleventh. Click "Estimate risks with AI" to have your rules checked. This only happens when you click it.

The app tries your rules on at most twenty pages from your list and shows the changes to the AI. For each rule you see:

- "Low risk", "Medium risk" or "High risk", with an explanation
- on how many of those pages the rule changes something, and which of the changes it looked at the AI considers wrong
- an example of what can go wrong
- sometimes a safer rule, which you can take over with "Use this rule"

The app first runs the example and the safer rule itself, and leaves out what is not right. It is still an estimate by an AI, which can be wrong. Nothing is changed or saved. At most thirty rules are included.

## Find and replace in the editor

You can also find and replace in the [editor](editing-a-page.md) (Ctrl+F). It works slightly differently from a rule in a task:

| | Rule in a task | Editor |
|---|---|---|
| Upper and lower case | matter by default | do not matter by default |
| `^` and `$` | whole page, unless you use `(?m)` | every line |
| Templates, links, footnotes | protected by default | not protected |
| Putting back all the text that was found | `$&` | `$0` |

## What can go wrong?

- **"Rule '...' is not a valid regular expression".** This message appears while you type. Usually a bracket is missing, or a character needs `\` in front of it.
- **"Rule '...' is too heavy for this page".** The pattern tries too many possibilities. Replace `.*` with something more precise, such as `[^\n]*` or `[^{}]*`.
- **The rule does nothing.** "Try out rules" often says why. Is the text in a template, link or footnote? See [Protected text](#protected-text). Also check "Case sensitive", and `^` and `$` without `(?m)`.
- **The rule does too much.** Add `\b`, or a condition under "More".
- **The rule keeps changing something on every page.** If the result matches again, for example `a` → `aa`, every round makes another change. Set "Repeat at most this many times" to 1.
- **A pattern from AWB does not work.** Some features of .NET do not exist here. See [Coming from AutoWikiBrowser](coming-from-autowikibrowser.md).
