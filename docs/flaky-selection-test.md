# To do: a screen test that sometimes fails on a lost selection

Written on 28 December 2026. The cause is not known yet.

## What happens

A button selects a piece of the text in the editor. Now and then the text field gets the focus, but nothing is selected. On the same code the test passes most of the time.

It was seen in two tests in `test/e2e.py`:

- `editor`: after "Next" in find and replace. The three places found are marked, but the first one is not selected.
- `reviewing`: after "Show" at a point to improve. "Brugge is netjes." should be selected.

## When

All on GitHub, on Linux, with WebKitGTK 2.50.4 where that was checked (28 December):

| Run | Date (UTC) | Test |
| --- | --- | --- |
| [52124576299](https://github.com/Smile4ever/WikiManitas/actions/runs/52124576299) | 27 December, 14:42 | `editor` (three other tests failed too) |
| [52376446057](https://github.com/Smile4ever/WikiManitas/actions/runs/52376446057) | 28 December, 20:12 | `reviewing` |
| [52385996928](https://github.com/Smile4ever/WikiManitas/actions/runs/52385996928) | 28 December, on `main` for 0.20.0 | `editor` |

Run [52383361548](https://github.com/Smile4ever/WikiManitas/actions/runs/52383361548) passed all 52 tests on the same commit as the last one. The first failure is from before 0.18.0, so 0.20.0 did not bring it in. The screenshots are in the runs, under *Artifacts*, until GitHub deletes them.

## What is known

- Both go through `select()` in `src/Toolbar.svelte`: `field.focus()`, then `field.setSelectionRange()`.
- The field has the focus in both screenshots, so `select()` probably did run and the selection went away, or was never set.
- `editor` waits 25 seconds for the selection, so waiting longer does not help. `reviewing` looks only once.
- Not known: whether people see this too, and whether it happens on Windows or macOS.

## Ideas, none of them tried

1. Log `selectionchange`, `focus` and every write to the `value` of the field in the test, to see what comes after `setSelectionRange()`.
2. Run only `editor` and `reviewing` many times in CI, one and two at once, to see how often it fails and whether a busy computer matters.
3. Look whether something writes the text again just after the page opens: `bind:value` in `src/WikiText.svelte`, or the effects in `src/PageDetail.svelte`.
4. Set the selection again in the next frame if it is gone. Only do this once the cause is clear, or it hides a real mistake.

Do not just let the test try again: if people lose their selection too, the app has to be repaired.
