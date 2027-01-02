"""Five small things."""

import json

from screens.app import App

# The heading above each kind of small thing.
HEADINGS = {
    "description": "What is this about, in a few words?",
    "meaning": "Which one is meant here?",
    "orphan": "No other article leads here",
    "deadlink": "This source is gone",
    "markup": "Something is wrong in this line",
}
# The article that the simulated wiki has for each kind.
TITLES = {
    "description": "Kleinstad",
    "meaning": "Zonnestelsel",
    "orphan": "Dorpskern",
    "deadlink": "Veerpont",
    "markup": "Hangbrug",
}
AI_ROWS = (
    "[...document.querySelectorAll('li')].filter(l=>l.querySelector('bdi')&&l.querySelector('input[type=checkbox]'))"
)

TICKS_OF_THE_AI = {"Kleinstad": True, "Zonnestelsel": True, "Dorpskern": False, "Hangbrug": True}

MY_TICKS = {**TICKS_OF_THE_AI, "Zonnestelsel": False, "Dorpskern": True}


def kept_round(app):
    """The round of five small things as the app keeps it, or nothing."""
    rows = app.db("select value from setting where key like 'five %' and key not like 'five found %'")
    return json.loads(rows[0][0]) if rows and rows[0][0] else {}


def restart_five(app):
    """Restarts the app once it has kept the tab, and goes back to that tab."""
    app.until(
        lambda: '"five"' in (app.db("select value from setting where key='tabs'") or [("",)])[0][0], "the tab is kept"
    )
    app.restart()
    app.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    app.tab("Five small things")


def five_things():
    """Five small things: each is looked at and saved in test mode or skipped, the round survives a restart, and
    Stop clears it."""
    app = App(begin="Five small things", testmode=True)
    stop_the_round(app)
    handle_all_five(app)
    check_what_is_remembered(app)
    ask_for_five_more(app)
    app.close()


def shown_kind(app):
    """Which kind of small thing is on the screen now, or None."""
    return next(
        (
            kind
            for kind, heading in HEADINGS.items()
            if heading in app.js("return [...document.querySelectorAll('h2')].map(h=>h.innerText.trim())")
        ),
        None,
    )


def find_five(app):
    app.fill("Subject", "kleine dingen")
    app.click("Find five")
    app.until(lambda: shown_kind(app), "the first one", timeout=60)


def save_in_test_mode(app):
    app.click("Save (test)")


def describe(app):
    app.text("Er wonen 900 mensen.")
    app.fill("Description", "stad in het oosten")
    save_in_test_mode(app)


def choose_the_meaning(app):
    app.js("document.querySelector('input[name=meaning][value=\"Mercurius (planeet)\"]').click()")
    app.text("What changes")
    save_in_test_mode(app)


def skip_the_orphan(app):
    app.text("Oude molenweg")
    app.text("What changes")
    app.click("Skip")


def skip_the_dead_link(app):
    app.text("The saved copy")
    app.text("What changes")
    app.click("Skip")


def repair_the_markup(app):
    app.text("Bold text is not closed on this line.")
    app.fill("The line", "Een '''hangbrug''' is een brug die aan kabels hangt.")
    app.text("The mistake is gone.")
    app.click("Preview")
    app.wait("!!document.querySelector('iframe')?.srcdoc", "preview")
    app.shot("f1-line")
    save_in_test_mode(app)


def stop_the_round(app):
    """Stop: nothing is left of the round, and nothing counts as done."""
    find_five(app)
    app.until(lambda: len(kept_round(app).get("list") or []) == 5, "the round is kept")
    assert {x["kind"]: x["title"] for x in kept_round(app)["list"]} == TITLES, kept_round(app)
    app.click("Stop")
    app.text("Choose a subject you like.")
    app.until(lambda: not kept_round(app).get("list"), "the round is cleared")
    assert app.db("select * from small") == []


def handle_all_five(app):
    find_five(app)
    handlers = {
        "description": describe,
        "meaning": choose_the_meaning,
        "orphan": skip_the_orphan,
        "deadlink": skip_the_dead_link,
        "markup": repair_the_markup,
    }
    handled = []
    for _ in TITLES:
        app.until(lambda: shown_kind(app) not in (None, *handled), "the next one")
        kind = shown_kind(app)
        app.text(TITLES[kind])
        if len(handled) == 2:
            app.until(lambda: kept_round(app).get("nr") == 2, "the place in the round is kept")
            restart_five(app)
            app.until(lambda: shown_kind(app), "the round is back")
            assert shown_kind(app) == kind, (shown_kind(app), kind, handled)
            app.text(TITLES[kind])
        handlers[kind](app)
        handled.append(kind)


def check_what_is_remembered(app):
    app.text("That was the last one")
    app.text("You tried these in test mode")
    app.shot("f2-end")
    screen = app.body_text()
    assert all((TITLES[k] in screen) == (k not in ("orphan", "deadlink")) for k in TITLES), screen
    app.until(lambda: len(app.db("select * from small")) == 5, "all five are remembered")
    assert app.db("select title from small where rev is not null") == [] and app.edits() == [], app.edits()
    texts = dict(app.db("select title,updated from page"))
    assert "[[Mercurius (planeet)|Mercurius]]" in texts["Zonnestelsel"] and texts["Hangbrug"].startswith(
        "Een '''hangbrug''' is"
    ), texts


def ask_for_five_more(app):
    """What you did or skipped does not come back."""
    app.click("Five more")
    app.text("Nothing found.", timeout=60)


def five_ai():
    """The AI works out five small things; ticks and changes survive a restart without asking again, and only what
    has a tick is saved."""
    app = App(begin="Five small things", testmode=True)
    let_the_ai_find_five(app)
    change_the_ticks(app)
    save_what_has_a_tick(app)
    app.close()


def ticks_on_screen(app):
    return dict(
        app.js(
            "return "
            + AI_ROWS
            + ".map(l=>[l.querySelector('bdi').innerText.trim(),l.querySelector('input[type=checkbox]').checked])"
        )
    )


def click_tick(app, title):
    return app.js(
        "[..." + AI_ROWS + "].find(l=>l.querySelector('bdi').innerText.trim()===arguments[0])"
        ".querySelector('input[type=checkbox]').click()",
        title,
    )


def value_in_row(app, title, field):
    return app.js(
        "return [..."
        + AI_ROWS
        + "].find(l=>l.querySelector('bdi').innerText.trim()===arguments[0]).querySelector(arguments[1]).value",
        title,
        field,
    )


def are_my_ticks_kept(app):
    """Whether the app has kept the ticks and the description that we changed."""
    kept = kept_round(app)
    marks = kept.get("marks") or []
    return {
        thing["title"]: mark["on"] for thing, mark in zip(kept.get("list") or [], marks)
    } == MY_TICKS and "plaats in het oosten" in [mark["choice"] for mark in marks]


def let_the_ai_find_five(app):
    app.fill("Subject", "vier dingen")
    app.click("Find five with AI")
    app.text("The AI is not sure.", timeout=120)
    app.shot("f3-ai")
    app.until(lambda: ticks_on_screen(app) == TICKS_OF_THE_AI, "what the AI is sure of has a tick")
    assert (
        value_in_row(app, "Kleinstad", "input:not([type=checkbox])") == "stad in het oosten"
        and value_in_row(app, "Zonnestelsel", "select") == "Mercurius (planeet)"
        and "'''hangbrug'''" in value_in_row(app, "Hangbrug", "textarea")
    )


def change_the_ticks(app):
    """You do not agree with everything."""
    click_tick(app, "Zonnestelsel")
    click_tick(app, "Dorpskern")
    app.fill("Description", "plaats in het oosten")
    app.until(lambda: ticks_on_screen(app) == MY_TICKS, "your ticks")
    app.until(lambda: are_my_ticks_kept(app), "your ticks are kept")
    request_count = app.requests_to_the_ai()
    restart_five(app)
    app.until(lambda: ticks_on_screen(app) == MY_TICKS, "your ticks are back")
    assert (
        value_in_row(app, "Kleinstad", "input:not([type=checkbox])") == "plaats in het oosten"
        and app.requests_to_the_ai() == request_count
    ), "nothing was asked again"


def save_what_has_a_tick(app):
    app.click("Save (test)")
    app.new_tab("Log")
    app.tab("Five small things")
    app.text("That was the last one")
    app.text("You tried these in test mode")
    screen = app.body_text()
    assert all((x in screen) == on for x, on in MY_TICKS.items()), screen
    texts = dict(app.db("select title,updated from page"))
    assert (
        "De [[Oude molenweg]] loopt" in texts["Dorpskern"]
        and "'''hangbrug''' is" in texts["Hangbrug"]
        and "Zonnestelsel" not in texts
        and app.edits() == []
    ), texts
    app.click("Done")
    app.text("Choose a subject you like.")
    app.until(lambda: not kept_round(app).get("list"), "the round is cleared")
