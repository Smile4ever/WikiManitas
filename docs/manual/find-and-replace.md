# Find and replace

**What is it for?** A rule finds a piece of text and puts something else in its place, on every page of your task. This chapter starts simply and ends with 22 tested examples.

- [Your first rule](#your-first-rule)
- [The options of a rule](#the-options-of-a-rule)
- [Protected text](#protected-text)
- [Regular expressions, step by step](#regular-expressions-step-by-step)
- [Cheat sheet](#cheat-sheet)
- [Twenty-two recipes](#twenty-two-recipes)
- [Subrules](#subrules)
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

## The options of a rule

| Option | Meaning |
|---|---|
| "Regex" | what you are looking for is a regular expression, not plain text |
| "Case sensitive" | on by default: "ghent" will not find "Ghent" |
| "Only the first hit" | stop after the first replacement on the page |
| "Minor" | this rule on its own is no reason to edit a page |

The rest is under "More":

| Option | Meaning |
|---|---|
| "Only within template (* is any)" | the rule only works inside this template, for example `Infobox bridge`. Use `*` for every template |
| "Repeat at most this many times" | run the rule again on its own result, 1 to 50 times. It stops by itself when nothing changes any more |
| "Only if the text contains this" | otherwise the rule does nothing |
| "Not if the text contains this" | if this is there, the rule does nothing |
| "Only after all other steps of the task" | for example, to tidy up what another step leaves behind |
| "Description for the summary" | appears in the edit summary instead of "old → new" |

The two conditions use the same "Regex" and "Case sensitive" settings as the rule itself. If the rule is limited to a template, they only look inside that template.

## Protected text

Below the rules you will find "Leave templates, footnotes, link targets, files, quotes and URLs alone". It is on by default, and that is usually what you want. After all, a spelling mistake in a quotation or a file name has to stay.

The app skips any hit that so much as touches a protected part. Tables, categories and comments are protected then too.

Does your rule need to work in exactly those places?

- **In a template:** enter the template under "More". The protection then does not apply inside that template, and the rest of the page stays safe.
- **In links, web addresses or footnotes:** clear the tick box. This applies to all rules of the task, so check every proposal carefully.

Comments, `<nowiki>`, source code and formulas are never touched, even with the box cleared.

## Regular expressions, step by step

A regular expression, or regex, is a pattern. Instead of one fixed text, you look for everything that resembles it. Tick "Regex" and try it out as you read. The examples are in Dutch, with the meaning added where you need it.

### 1. Ordinary letters are just letters

`brug` (bridge) finds "brug", also inside "bruggen" and "Zeebrug".

### 2. Whole words

`\b` is a word boundary. `\bbrug\b` only finds the separate word "brug".

### 3. One of these characters

Square brackets hold a choice for a single character. `[Bb]rug` finds "Brug" and "brug". `[0-9]` is a digit; `\d` is shorter and means the same. `[^0-9]` is anything except a digit.

### 4. How many times?

A character after something says how often it may occur:

- `?` zero times or once: `inwoners?` finds "inwoner" and "inwoners" (inhabitant and inhabitants)
- `+` once or more: `\d+` finds "7" and "1884"
- `*` zero times or more
- `{4}` exactly four times: `\d{4}` finds a year
- `{1,3}` one to three times

### 5. Or

`(?:kerk|kapel)` finds "kerk" (church) or "kapel" (chapel).

### 6. Remembering and putting back

The app remembers whatever is between ordinary brackets. In "Replace with", `$1` is the first piece and `$2` the second.

Replacing `(\d+) ?km2` with `$1 km²` turns "12km2" into "12 km²".

If a digit follows straight after it, write `${1}`: `${1}0` is group 1 followed by a zero. A letter is fine as it is: `$1e` is group 1 followed by an e. If you want an actual dollar sign, write `$$`.

### 7. As little as possible

`.` is any character except a new line. `.*` takes as much as possible. In `<b>een</b> en <b>twee</b>` ("one and two"), `<b>.*</b>` finds everything in one go. With a `?` after it, it takes as little as possible: `<b>.*?</b>` first finds only `<b>een</b>`.

It is safer still to say what may not be in it: `[^<]*` stops by itself at `<`.

### 8. Characters with a special meaning

These characters mean something in a regex: `. * + ? ( ) [ ] { } | ^ $ \`. To find the character itself, put `\` in front of it. So you find a link with `\[\[Gent\]\]` and a template with `\{\{`.

If in doubt, leave "Regex" off. Then everything is plain text.

### 9. Start and end of a line

`^` is the start and `$` the end, but of the **whole page**. Put `(?m)` at the front to make them match on every line: `(?m)^\* ` finds an asterisk at the start of each line.

### 10. Looking without taking

`(?=...)` looks at what comes after, `(?<=...)` at what comes before. `(?!...)` and `(?<!...)` say what must not be there. That text is not replaced. `(?<!\[)Gent` finds "Gent" (Ghent) only if there is no `[` in front of it.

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

These rules were made and tested for Dutch text, so the examples are in Dutch. The technique works in any language: put in your own words.

Copy the text after "Find" and "Replace with" without the spaces in front of it. `(empty)` means: leave the field empty. `(one space)` means: type one space.

Each recipe says whether "Regex" has to be on. "Protection off" means: clear the tick box "Leave templates, footnotes, link targets, files, quotes and URLs alone". "Case sensitive" always stays on.

### 1. A spelling mistake

"Definitief" means definitive. This is plain text, without "Regex". Note that it also finds longer words, such as "definitife".

```text
Find:            definitif
Replace with:    definitief
```

Settings: Regex off.

Before:

```wikitext
Er is een definitif plan.
```

After:

```wikitext
Er is een definitief plan.
```

### 2. Only the whole word

"Cadeau" (gift) is the correct spelling. `\b` is a word boundary. Without `\b` the rule would also change "kadopapier" (gift wrap).

```text
Find:            \bkado\b
Replace with:    cadeau
```

Settings: Regex on.

Before:

```wikitext
Een kado in kadopapier.
```

After:

```wikitext
Een cadeau in kadopapier.
```

### 3. A word with or without a capital and an ending

"Interessant" means interesting. `[Ii]` matches I and i. The brackets remember what was there, and `$1` and `$2` put it back.

```text
Find:            \b([Ii])nterressant(e?)\b
Replace with:    $1nteressant$2
```

Settings: Regex on.

Before:

```wikitext
Interressant is ook de interressante gevel.
```

After:

```wikitext
Interessant is ook de interessante gevel.
```

### 4. A set phrase with several wrong forms

"Te allen tijde" means at all times. `(?:a|b)` means: a or b. The `?:` tells the app not to remember that piece.

```text
Find:            \bten? alle(?:n)? tijden?\b
Replace with:    te allen tijde
```

Settings: Regex on.

Before:

```wikitext
De brug is ten alle tijden open.
```

After:

```wikitext
De brug is te allen tijde open.
```

### 5. A phrase with something unknown in the middle

"Zowel ... als" means both ... and. `[^.,;\n]{1,60}?` is a short piece without punctuation. The `?` at the end keeps it as short as possible.

```text
Find:            \bzowel ([^.,;\n]{1,60}?) alsook\b
Replace with:    zowel $1 als
```

Settings: Regex on.

Before:

```wikitext
Ze spreekt zowel Frans alsook Duits.
```

After:

```wikitext
Ze spreekt zowel Frans als Duits.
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
Het dorp is oud.  De kerk, ook.
```

After:

```wikitext
Het dorp is oud. De kerk, ook.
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
Gebouwd in 1884. <ref>Jansen 1990</ref>
```

After:

```wikitext
Gebouwd in 1884.<ref>Jansen 1990</ref>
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
Het meer is 12km2 groot en het park 3 km2.
```

After:

```wikitext
Het meer is 12 km² groot en het park 3 km².
```

### 9. Thousands with a full stop

Dutch writes 1.250 where English writes 1,250. The word "inwoners" (inhabitants) makes the rule safe: in Dutch, 1,250 can also be a decimal number.

```text
Find:            \b(\d{1,3}),(\d{3}) inwoners\b
Replace with:    $1.$2 inwoners
```

Settings: Regex on.

Before:

```wikitext
Het dorp telt 1,250 inwoners.
```

After:

```wikitext
Het dorp telt 1.250 inwoners.
```

### 10. A space after the euro sign

Dutch puts a space between the euro sign and the amount.

```text
Find:            €(\d)
Replace with:    € $1
```

Settings: Regex on.

Before:

```wikitext
De brug kostte €500.
```

After:

```wikitext
De brug kostte € 500.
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
Burgemeester (1990 - 1995)
```

After:

```wikitext
Burgemeester (1990–1995)
```

### 12. Changing the name of a heading

"Externe links" means external links. With `(?m)` at the front, `^` and `$` match on every line. Without `(?m)` they are the start and the end of the whole text.

```text
Find:            (?m)^(={2,6}) *Externe link *(={2,6}) *$
Replace with:    $1 Externe links $2
```

Settings: Regex on.

Before:

```wikitext
Tekst.
==Externe link==
* A
```

After:

```wikitext
Tekst.
== Externe links ==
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
= Geschiedenis =
Tekst.
```

After:

```wikitext
== Geschiedenis ==
Tekst.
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
Alinea een.



Alinea twee.
```

After:

```wikitext
Alinea een.

Alinea twee.
```

### 15. Removing line breaks before a heading

```text
Find:            (?i)(?:<br ?/?>\s*)+(?=\n==)
Replace with:    (empty)
```

Settings: Regex on.

Before:

```wikitext
Laatste zin.<br/><br />
== Bronnen ==
```

After:

```wikitext
Laatste zin.
== Bronnen ==
```

### 16. Removing a form of address

"Dhr." and "mevr." are Mr and Ms.

```text
Find:            \b(?:[Dd]hr|[Mm]evr)\. (?=[A-Z])
Replace with:    (empty)
```

Settings: Regex on.

Before:

```wikitext
Het ontwerp is van dhr. Peeters.
```

After:

```wikitext
Het ontwerp is van Peeters.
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
De UNESCO koos de toren. De UNESCO keurde dat goed.
```

After:

```wikitext
De [[UNESCO]] koos de toren. De UNESCO keurde dat goed.
```

### 18. Replacing a link target and keeping the text

The Dutch article about the former Zaïre is called "Congo-Kinshasa".

```text
Find:            \[\[Zaïre\|([^\[\]|\n]+)\]\]
Replace with:    [[Congo-Kinshasa|$1]]
```

Settings: Regex on, protection off.

Before:

```wikitext
Hij woonde in [[Zaïre|het land]].
```

After:

```wikitext
Hij woonde in [[Congo-Kinshasa|het land]].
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
Geboren in [[1950]] in [[Gent]].
```

After:

```wikitext
Geboren in 1950 in [[Gent]].
```

### 20. From http to https for one site

`(www\.)?` may be missing; `$1` only puts it back if it was there.

```text
Find:            http://(www\.)?voorbeeld\.be\b
Replace with:    https://$1voorbeeld.be
```

Settings: Regex on, protection off.

Before:

```wikitext
Zie [http://www.voorbeeld.be/a de site].
```

After:

```wikitext
Zie [https://www.voorbeeld.be/a de site].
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
|url=https://a.be/x?utm_source=nieuws&utm_medium=mail |titel=X
```

After:

```wikitext
|url=https://a.be/x |titel=X
```

### 22. Removing a template without nested templates

"Weetje" means trivia. `[^{}]*` stops at the first curly bracket. To remove a whole template, "Remove template" under "Templates and files" is safer.

```text
Find:            \{\{[Ww]eetje\|[^{}]*\}\}\n?
Replace with:    (empty)
```

Settings: Regex on, protection off.

Before:

```wikitext
Tekst.
{{Weetje|Iets leuks}}
Meer tekst.
```

After:

```wikitext
Tekst.
Meer tekst.
```

## Subrules

A subrule only works on what the rule above it found. This lets you limit a replacement to one part of the page.

**Example:** change every hyphen at the start of a line into an asterisk, but only under the heading "Bronnen" (sources).

1. Rule 1, with "Regex": find `(?s)== Bronnen ==.*?(?=\n==|\z)`. Leave "Replace with" empty.
2. Click "More" and then "Subrule for 1".
3. Subrule 1.1, with "Regex": find `(?m)^- ` and replace with `* `.
4. Clear the tick box "Leave templates, footnotes, link targets, files, quotes and URLs alone". There are nearly always links or templates under "Bronnen", and a hit that touches anything protected would otherwise be skipped entirely.

Subrules work without protection inside the text that was found, so check such proposals extra carefully.

If a rule has subrules and "Replace with" is empty, the text that was found stays. Only the subrules change anything in it.

If you leave "Find" empty as well, the rule is a **group**: the subrules work on the whole page, but only if the conditions of the group are met. That way you only have to write a condition once.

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
- **The rule does nothing.** Is the text in a template, link or footnote? See [Protected text](#protected-text). Also check "Case sensitive", and `^` and `$` without `(?m)`.
- **The rule does too much.** Add `\b`, or a condition under "More".
- **The rule keeps changing something on every page.** If the result matches again, for example `a` → `aa`, every round makes another change. Set "Repeat at most this many times" to 1.
- **A pattern from AWB does not work.** Some features of .NET do not exist here. See [Coming from AutoWikiBrowser](coming-from-autowikibrowser.md).
