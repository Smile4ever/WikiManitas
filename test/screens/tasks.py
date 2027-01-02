"""Tasks: a list of pages, the rules, and the review."""

import bz2
import json
import sqlite3
import time

from screens.app import App
from screens.environment import MOCK, mock


def workbench():
    """A task from start to finish: the list, the rules, the review, and an instruction for the AI."""
    app = App(testmode=False)
    fill_the_list(app)
    write_the_rules(app)
    calculate_the_proposals(app)
    publish_and_reject_with_keys(app)
    publish_after_an_edit_conflict(app)
    let_the_ai_change_the_text(app)
    remove_and_rename_tasks(app)
    app.close()


def fill_the_list(app):
    app.shot("1-leeg")
    app.new_task()
    app.text("Get pages")
    app.fill("Category", "Werk")
    app.click("Get")
    app.text("5 pages found, 5 new")
    app.add_pages("[[Bestaat niet]]")
    app.text("6 pages in this task")
    app.shot("2-lijst")


def write_the_rules(app):
    app.click("2. Edits")
    app.click("Add rule")
    app.fill("Find, rule 1", r"\b([Dd])efinitif\b")
    app.fill("Replace with, rule 1", "$1efinitief")
    app.fill("Regex, rule 1", True)
    app.fill("Remove double words", True)
    app.fill("Even out spaces around", True)
    app.fill("Add an archive link", True)
    app.fill("Replace, per line", "Oud > Nieuw")
    app.fill("Example text", "een definitif plan")
    app.click("Try out")
    app.text("een definitief plan")
    app.shot("3-regels")
    app.fill("Replace with, rule 1", "$1efinitief")
    app.click("Save")
    app.text("Task saved.")


def calculate_the_proposals(app):
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("6 pages processed, 3 with changes")
    app.text("Approve and publish")
    app.shot("4-beoordelen")
    status_by_title = dict(app.db("select title,status||':'||reason from page"))
    print(status_by_title)
    assert (
        status_by_title["Omleiding"] == "skipped:Redirect"
        and status_by_title["Bestaat niet"].endswith("does not exist")
        and "in use" in status_by_title["Bezig"]
    )


def publish_and_reject_with_keys(app):
    """Publishes Gent and rejects Brugge, with the keys."""
    # The page that is ready first is open, and that is not always the first of the list.
    app.js("[...document.querySelectorAll('nav .row')].find(x=>x.querySelector('strong').innerText==='Gent').click()")
    app.wait("document.querySelector('nav .row[aria-current=true] strong')?.innerText==='Gent'", "Gent chosen")
    app.press("v")
    app.wait("!!document.querySelector('iframe')?.srcdoc", "example")
    app.shot("5-voorbeeld")
    assert app.js("return document.title") == "Category: Werk – WikiManitas"
    app.press("v")
    app.press("g")
    app.text("Gent: published.")
    edits = app.edits()
    assert len(edits) == 1, edits
    text = edits[0]["text"]
    print(text, edits[0]["summary"])
    for expected in [
        "definitief de mooiste",
        "== Kop ==",
        "|archiefurl=https://web.archive.org/web/20090601120000/",
        "|archiefdatum=1 juni 2009 |dodeurl=ja}}</ref>",
        "[[Categorie:Nieuw]]",
    ]:
        assert expected in text, expected
    app.press("a")
    app.text("Brugge: rejected.")


def publish_after_an_edit_conflict(app):
    """Conflict: somebody edits Leuven just before saving."""
    mock("/bewerk_leuven")
    app.press("g")
    app.text("changed in the meantime")
    assert len(app.edits()) == 1
    # nothing left to review, so the next round starts by itself
    app.wait("[...document.querySelectorAll('nav .row strong')].some(x=>x.innerText==='Leuven')", "Leuven again")
    app.text("Approve and publish")
    app.press("b")
    app.wait_for_editor()
    app.fill("New text of the page", app.editor_text() + "\nMet de hand.")
    time.sleep(0.5)
    app.shot("6-bewerken")
    app.click("Approve and publish")
    app.text("Leuven: published.")
    text = app.edits()[1]["text"]
    print(text)
    assert "Extra definitief." in text and "{{x|definitif}}" in text and text.endswith("Met de hand.")
    app.click("Export log")
    app.text("Saved as")
    app.read_export()


def let_the_ai_change_the_text(app):
    """AI instruction through the installed Claude Code CLI."""
    app.click("2. Edits")
    app.click("Export")
    app.text(".json")
    app.read_export()
    app.click("Copy")
    app.wait("document.querySelector('.name input').value.startsWith('Copy of')", "Copy of")
    app.fill("What should the AI", "Maak de toon neutraal.")
    app.click("Save")
    app.click("1. List")
    app.add_pages("Brugge\nOmleiding")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("2 pages processed, 1 with", timeout=60)
    app.text("neutrale formulering")
    app.text("did not fit exactly")
    app.shot("7-ai")
    assert app.js("return [...document.querySelectorAll('.sam input')][0].value").endswith("mens)") is False


def remove_and_rename_tasks(app):
    app.click("2. Edits")
    app.click("Remove")
    app.text("The task is in the trash for 30 days.")
    assert app.db("select count(*) from task where single=3")[0][0] == 1
    # Without a task the tab shows all tasks; a task that is open elsewhere is not opened twice.
    app.wait("!!document.querySelector('.tasks')", "list of tasks")
    assert "Tasks" in app.tabs(), app.tabs()
    tab_count = len(app.tabs())
    app.pick("Category: Werk")
    assert "Tasks" not in app.tabs() and len(app.tabs()) == tab_count - 1, app.tabs()
    app.click("All tasks")
    app.pick("Category: Werk")
    app.text("1. List")
    app.shot("8-taken")
    app.js("document.querySelector('.title button').click()")
    app.fill("Name of the task", "Spelling")
    app.js("document.querySelector('input.title')?.dispatchEvent(new FocusEvent('blur'))")
    app.wait("document.querySelector('.tab[data-active=true] .name').innerText.trim()==='Spelling'", "renamed")
    app.wait("document.title==='Spelling – WikiManitas'", "title of the window")
    assert app.db("select name from task where single=0") == [("Spelling",)]


def automatic():
    """Saving without review: only what is certain, with a stop, and never with the AI. And the risks of a rule."""
    save_what_is_certain()
    go_to_sleep_afterwards()
    wait_for_a_wiki_that_is_away()
    stop_during_the_pause()
    estimate_the_risks_of_a_rule()
    publish_nothing_in_test_mode()


def start_with_rules(titles, rules, **settings):
    """Starts the app with a task for these pages. Each rule is a pair: what to find, and its replacement."""
    app = App(**{"testmode": False, **settings})
    app.new_task()
    app.add_pages(titles)
    app.text("pages in this task")
    app.click("2. Edits")
    for number, (find, replacement) in enumerate(rules, 1):
        app.click("Add rule")
        app.fill(f"Find, rule {number}", find)
        app.fill(f"Replace with, rule {number}", replacement)
    app.click("Save")
    app.text("Task saved.")
    return app


def save_what_is_certain():
    """Two pages are saved, and the page where a link changes waits for a review."""
    app = start_with_rules("Gent\nBrugge\nLeuven", [("definitif", "definitief"), ("netjes", "[[netjes")], botflag=False)
    app.click("3. Run")
    app.click("Save automatically")
    app.text("These edits are made by TestBot.")
    app.text("They get no bot flag")
    assert app.edits() == []
    app.shot("auto-1")
    app.click("Yes: save up to 25")
    app.text("2 pages saved automatically. 1 page is waiting for your review.")
    assert [e["pageid"] for e in app.edits()] == ["11", "15"] and dict(app.db("select title,status from page")) == {
        "Gent": "published",
        "Leuven": "published",
        "Brugge": "ready",
    }, app.edits()
    app.text("Approve and publish")
    assert app.js("return document.querySelector('nav .row strong').innerText") == "Brugge"
    app.shot("auto-2")
    app.click("2. Edits")
    app.fill("What should the AI", "x")
    app.click("Save")
    app.text("Task saved.")
    app.click("3. Run")
    app.text("Calculate proposals")
    assert "Save automatically" not in app.body_text()
    app.close()


def go_to_sleep_afterwards():
    """Afterwards the computer can go to sleep: with a countdown, that this test cancels."""
    app = start_with_rules("Gent\nLeuven", [("definitif", "definitief")], pause=4)
    app.click("3. Run")
    app.click("Save automatically")
    app.click("Yes: save up to")
    app.fill("When this is finished", "sleep")
    app.text("The computer goes to sleep in", timeout=40)
    app.click("Cancel")
    time.sleep(1.5)
    assert "goes to sleep" not in app.body_text()
    app.close()


def wait_for_a_wiki_that_is_away():
    """The wiki is away for longer than the short attempts of a request take (5 s): it waits and goes on."""
    app = start_with_rules("Gent\nLeuven", [("definitif", "definitief")])
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("2 with changes")
    app.click("2. Edits")
    app.click("1. List")
    app.add_pages("Brugge")
    app.text("3 pages in this task")
    app.click("4. Review")
    mock("/away")
    app.click("3. Run")
    app.click("Save automatically")
    app.click("Yes: save up to")
    app.text("Trying again in a minute.")
    app.text("pages saved automatically.", timeout=40)
    assert [e["pageid"] for e in app.edits()] == ["11", "15"], app.db("select title,status,reason from page")
    app.close()


def stop_during_the_pause():
    """Stopping during the pause: the next page is not saved."""
    app = start_with_rules("Gent\nLeuven", [("definitif", "definitief")], pause=4)
    app.click("3. Run")
    app.click("Save automatically")
    app.click("Yes: save up to")
    app.wait(
        "document.body.innerText.includes('Saving automatically: Leuven') || document.body.innerText.includes('Gent')",
        "first page",
    )
    for _ in range(60):
        if app.edits():
            break
        time.sleep(0.1)
    app.click("Stop")
    app.text("Stopped. 1 page saved automatically.")
    time.sleep(4.5)
    assert len(app.edits()) == 1, app.edits()
    app.close()


def estimate_the_risks_of_a_rule():
    """The AI looks at what a rule changes, and proposes a better one."""
    app = start_with_rules("Gent\nBrugge", [("net", "netwerk")])
    app.click("Estimate risks with AI")
    app.text("Medium risk", timeout=60)
    app.text("Changed 1 of 2 pages. The AI looked at 1 change and calls 1 wrong.")
    app.text("Het internetwerk is groot.")
    app.shot("auto-3")
    app.click("Use this rule")
    assert (
        app.js("return document.querySelector('[aria-label=\"Find, rule 1\"]').value") == r"\bnet\b"
        and "Medium risk" not in app.body_text()
    )
    app.close()


def publish_nothing_in_test_mode():
    """Test mode publishes nothing."""
    app = start_with_rules("Gent\nBrugge", [("definitif", "definitief")], testmode=True)
    app.click("3. Run")
    app.click("Save automatically")
    app.click("Yes: approve up to")
    app.text("1 page approved in test mode, not published.")
    assert app.edits() == []
    app.close()


def fresh():
    """Rules for templates and disambiguation pages, the stop switch, and lists from a dump."""
    app = App(testmode=False)
    write_rules_for_a_template(app)
    choose_the_meaning_of_a_link(app)
    stop_after_a_message(app)
    check_the_published_text(app)
    dump_file = make_a_list_from_a_dump(app)
    compare_with_a_category(app)
    find_sentences_in_a_dump(app, dump_file)
    app.close()


def titles_in_list(app):
    return app.js("return [...document.querySelectorAll('.columns ul li span')].map(x=>x.innerText)")


def write_rules_for_a_template(app):
    app.new_task()
    app.add_pages("Astronomie")
    app.text("1 page in this task")
    app.click("2. Edits")
    app.fill("Wiki page with <Typo>", "Gebruiker:T/Typo")
    app.click("Load")
    app.text("1 spelling rules loaded. 1 rule is invalid")
    app.fill("Resolve links", True)
    app.fill("Let the AI propose", True)
    app.click("Add template action")
    app.fill("Template 1", "Infobox hemel")
    app.fill("Parameter 1", "straal")
    app.fill("Value 1", "5 km")
    app.fill("Replace files", "Oud.jpg > Nieuw.jpg")
    app.click("Add rule")
    app.fill("Find, rule 1", "zon")
    app.click("More")
    app.fill("Only within template, rule 1", "Infobox hemel")
    app.fill("Case sensitive, rule 1", False)
    app.click("Subrule for 1")
    app.fill("Find, rule 1.1", "z")
    app.fill("Replace with, rule 1.1", "Z")
    app.fill("Case sensitive, rule 1.1", False)
    app.fill("Replace with, rule 1.1", "S")
    app.shot("n1-regels")


def choose_the_meaning_of_a_link(app):
    app.click("Save")
    app.text("Task saved.")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("1 page processed, 1 with", timeout=60)
    app.text("AI proposal: Mercurius (planeet)")
    assert app.js(
        "return [...document.querySelectorAll('select')].filter(s=>s.ariaLabel?.startsWith('Intended')).map(s=>s.value)"
    ) == ["Mercurius (planeet)", ""]
    app.js(
        "const s=[...document.querySelectorAll('select')]"
        ".filter(s=>s.ariaLabel?.startsWith('Intended'))[1];s.value='Mercurius (god)';s"
        ".dispatchEvent(new Event('change',{bubbles:true}))"
    )
    time.sleep(0.5)
    app.shot("n2-doorverwijs")
    summary = app.js("return document.querySelector('.sam input').value")
    print(summary)
    assert (
        "[[Mercurius]] → [[Mercurius (planeet)]], [[Mercurius]] → [[Mercurius (god)]]" in summary
        and "mens)" not in summary
    )


def stop_after_a_message(app):
    """Stop switch: a message on the talk page after the first check stops the saving."""
    app.db("select 1")
    app.change_db(f"INSERT INTO setting VALUES('talk:{MOCK}/w/api.php:TestBot','700')")
    mock("/bericht")
    app.click("Approve and publish")
    app.text("Moderator wrote on your talk page (Stop even)")
    app.shot("n3-noodrem")
    assert app.edits() == []
    app.click("Read, continue")
    app.text("Saving works again.")
    app.click("Approve and publish")
    app.text("Astronomie: published.")


def check_the_published_text(app):
    text = app.edits()[0]["text"]
    print(text)
    assert (
        text == "De [[Mercurius (planeet)|Mercurius]] draait om de zon. "
        "De god [[Mercurius (god)|Mercurius]] is wiens naam hij draagt, zie [[Gent]]. "
        "Een definitief besluit.\n\n{{Infobox hemel\n| naam = Son\n| straal = 5 km\n}}\n"
        "[[Bestand:Nieuw.jpg|mini|Tekst]]\n\n[[Categorie:Hemel]]"
    )


def make_a_list_from_a_dump(app):
    """Lists: search a dump, sort, export, split and compare."""
    dump_file = app.data_folder + "/nlwiki-test-pages-articles.xml.bz2"
    pages = "".join(
        f"<page><title>{t}</title><ns>0</ns><id>{i}</id><revision><id>1</id><text>{x}</text></revision></page>"
        for i, (t, x) in enumerate(
            [
                ("Zeeland", "Het telt momenteel 40 mooie winkels in totaal."),
                ("Aalst", "momenteel ja"),
                ("Mechelen", "momenteel ook"),
                ("Niets", "empty"),
            ],
            50,
        )
    )
    open(dump_file, "wb").write(bz2.compress(f"<mediawiki>{pages}</mediawiki>".encode()))
    app.new_task()
    app.fill("Source", "dump")
    app.fill("Dump file", dump_file)
    app.fill("Text contains", "momenteel")
    app.click("Search dump")
    app.text("4 pages read, 3 found, 3 new in the list")
    app.shot("n4-lijst")
    assert titles_in_list(app) == ["Zeeland", "Aalst", "Mechelen"], titles_in_list(app)
    app.click("Sort alphabetically")
    app.text("sorted alphabetically")
    time.sleep(0.5)
    assert titles_in_list(app) == ["Aalst", "Mechelen", "Zeeland"]
    app.click("Export list")
    app.text(".txt")
    app.read_export()
    app.fill("Pages per part", "2")
    app.click("Split into tasks")
    app.text("Divided over 2 tasks")
    print(app.db("select t.name,p.title from page p join task t on t.id=p.task_id"))
    app.add_pages("Astronomie")
    app.text("3 pages in this task")
    first_task = str(app.db("select id from task order by id")[0][0])
    app.fill("Other task", first_task)
    app.click("Compare")
    app.text("1 page compared, 2 removed from the list")
    return dump_file


def compare_with_a_category(app):
    """Compares with a source, and removes the rest."""
    app.fill("Source", "category")
    app.fill("Category", "Werk")
    app.fill("What to do with", "keep")
    app.click("Get")
    app.text("5 pages compared, 1 removed")


def find_sentences_in_a_dump(app, dump_file):
    app.new_tab("Outdated sentences")
    app.js(
        "[...document.querySelectorAll('button[aria-expanded]')].find(b=>b.innerText.trim()==='Database dump').click()"
    )
    app.fill("Dump file", dump_file)
    app.click("Search dump")
    app.text("1 new candidate")
    app.click("Make proposals")
    app.text("1 sentence assessed, 0 proposals")
    assert app.db("select status from item") == [("conflict",)] and set(mock("/routes")) == {"claude_code"}


def further():
    """Dead links, drafts, reverting, learning from rejections, and adjusting a proposal."""
    app = App(testmode=False)
    repair_dead_links(app)
    keep_a_draft(app)
    change_the_task_with_a_draft(app)
    revert_a_page(app)
    learn_from_a_rejection(app)
    look_at_insight(app)
    app.close()
    # sentences: draft, adjust and revert
    app = App(begin="Outdated sentences", testmode=False, ai_route="api", price_in=2, price_out=10)
    adjust_a_sentence(app)
    revert_a_sentence(app)
    edit_the_whole_article(app)
    app.close()


def repair_dead_links(app):
    app.new_task()
    app.add_pages("Linkpagina\nBrugge\nDamme")
    app.text("3 pages in this task")
    app.click("2. Edits")
    app.fill("Replace dead plain", True)
    app.click("Save")
    app.text("Task saved.")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("3 pages processed, 1 with")
    app.text("Redirects to a general or error page")
    app.shot("v1-links")


def keep_a_draft(app):
    """A draft is kept after switching screens."""
    app.press("b")
    app.wait_for_editor()
    text = app.editor_text()
    print(text)
    archived = "https://web.archive.org/web/20090601120000/http://x/dood"
    assert text == f"Zie [{archived} Titel 2009].<ref>[{archived} {MOCK}/diep/pagina]</ref> En [{MOCK}/bron Goed]."
    app.fill("New text of the page", text + " Eigen zin.")
    app.click("Settings")
    time.sleep(0.4)
    app.tab("Linkpagina and 2 more")
    app.text("Your earlier edits have been restored")
    app.text("Draft.")
    app.shot("v2-concept")


def change_the_task_with_a_draft(app):
    """A changed task does not throw away the draft."""
    app.click("2. Edits")
    app.fill("What should the AI", "Maak de toon neutraal.")
    app.click("Save")
    app.text("Task saved.")
    app.click("4. Review")
    app.text("Your earlier edits have been restored")
    app.click("Approve and publish")
    app.text("Linkpagina: published.")
    assert app.edits()[0]["text"].endswith("Eigen zin.")


def revert_a_page(app):
    app.wait("!!document.querySelector('input[value=published]')", "published pages")
    app.fill("Published", True)
    app.click("Revert")
    app.click("Yes, revert")
    app.text("Linkpagina: reverted.")
    edits = app.edits()
    print(edits[1])
    assert edits[1]["undo"] == "900" and edits[1]["summary"].startswith("Eigen bewerking teruggedraaid: ")


def learn_from_a_rejection(app):
    """Rejects with a reason, and the AI learns from it. Also the limit per run."""
    app.db("select 1")
    connection = sqlite3.connect(app.data_folder + "/wikimanitas.db")
    settings = json.loads(connection.execute("select value from setting where key='all'").fetchone()[0])
    settings["max_tokens"] = 1
    connection.execute("update setting set value=? where key='all'", [json.dumps(settings)])
    connection.commit()
    connection.close()
    # The AI works on three pages at once and finishes those, so Damme only waits for the next round with one page per
    # round.
    app.fill("Pages per round", "1")
    app.click("Calculate proposals")
    app.text("1 page processed, 1 with changes. Your limit per round", timeout=60)
    app.fill("Reason for rejecting", "te kort door de bocht")
    app.shot("v3-grens")
    app.click("Reject")
    app.text("Brugge: rejected.")
    app.click("Calculate proposals")
    app.text("Damme")
    app.text("neutrale formulering", timeout=60)
    prompts = mock("/prompts")
    print(prompts[-1])
    assert (
        "te kort door de bocht" in prompts[-1] and "te kort" not in prompts[0] and "Brugge is een stad" in prompts[-1]
    )
    app.click("Approve and publish")
    app.text("Damme: published.")


def look_at_insight(app):
    app.click("Insight")
    app.text("Right at once")
    app.text("te kort door de bocht")
    rows = app.js("return [...document.querySelectorAll('tbody tr')].map(r=>r.innerText)")
    print(rows)
    app.shot("v4-inzicht")
    assert "AI instruction\t1\t0\t1\t0\t50%" in rows and "Dead links\t0\t0\t0\t1\t0%" in rows
    app.click("Settings")
    app.click("AI")
    app.text("Claude Code: ")
    app.js("[...document.querySelectorAll('legend')].find(l=>l.innerText==='AI usage').scrollIntoView()")
    app.shot("v5-verbruik")
    print(app.db("select route,input,output,cost from usage"))


def adjust_a_sentence(app):
    app.click("Search articles")
    app.text("3 new candidates")
    app.click("Make proposals")
    app.text("3 sentences assessed")
    app.text("$0,00")
    app.click("Edit sentence")
    app.fill("New sentence in wikitext", "De nieuwe versie stond gepland voor 2009.")
    time.sleep(0.6)
    app.new_tab("Tasks")
    app.tab("Outdated sentences")
    app.text("Your earlier edits have been restored")
    app.click("Approve and publish")
    app.text("published.")
    assert "stond gepland voor 2009" in app.edits()[0]["text"]
    assert app.db("select ai_new from item where status='published'") == [
        ("De nieuwe versie was aangekondigd voor 2009.",)
    ]


def revert_a_sentence(app):
    app.wait("!!document.querySelector('option[value=published]')", "published pages")
    app.fill("Show", "published")
    app.click("Revert")
    app.click("Yes, ")
    app.text("reverted.")
    app.click("Insight")
    app.text("zal in [jaar]")
    app.shot("v6-zinnen")


def edit_the_whole_article(app):
    """The whole article, with the proposal as a point; afterwards the sentence is handled and the log has one line
    for the edit.
    """
    app.click("Insight")
    app.fill("Show", "proposal")
    app.wait("!!document.querySelector('.row[aria-current=true]')", "proposal")
    edit_count = len(app.edits())
    [(sentence, updated)] = app.db(
        "select sentence,updated from item where status='proposal' order by score desc,id limit 1"
    )
    app.click("Edit article")
    app.text("Points to improve")
    app.click("Apply")
    app.text("Applied to your text")
    app.text("Still open: 0")
    app.click("Publish")
    app.text("published.")
    assert (
        len(app.edits()) == edit_count + 1
        and updated in app.last_edit()["text"]
        and sentence not in app.last_edit()["text"]
    )
    assert ("published", sentence, None) in app.db("select status,sentence,revision from item")


def keyboard():
    """Everything with the keyboard, also on an azerty keyboard."""
    app = App(testmode=False)
    app.new_task()
    app.add_pages("Leuven\nGent")
    app.text("2 pages in this task")
    app.shot("w1-lijst")
    write_a_rule_with_keys(app)
    review_with_keys(app)
    turn_off_single_letters(app)
    app.close()


def press_key(app, key, code="", target="document.body", **modifiers):
    app.js(
        "const e=" + target + ";e.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],code:arguments[1],"
        "bubbles:true,cancelable:true,...arguments[2]}))",
        key,
        code,
        modifiers,
    )
    time.sleep(0.4)


def write_a_rule_with_keys(app):
    """Azerty: Alt+2 and Ctrl+3 give no digit there."""
    press_key(app, "é", "Digit2", altKey=True)
    app.text("Find and replace")
    app.click("Add rule")
    app.fill("Find, rule 1", "definitif")
    app.fill("Replace with, rule 1", "definitief")
    press_key(app, "s", "KeyS", ctrlKey=True)
    app.text("Task saved.")
    press_key(app, "F5")
    app.text("2 pages processed, 2 with")
    app.shot("w2-beoordelen")


def review_with_keys(app):
    press_key(app, "h")
    app.wait("!!document.querySelector('.history li')", "the history")
    press_key(app, "b")
    app.wait_for_editor()
    press_key(app, "g", target="document.querySelector('textarea.mono')")
    assert app.edits() == []
    press_key(app, "Enter", target="document.querySelector('textarea.mono')", ctrlKey=True)
    app.text("Leuven: published.")
    assert len(app.edits()) == 1
    press_key(app, "F1")
    app.text("Save changes, without")
    app.shot("w3-sneltoetsen")
    press_key(app, "Escape")
    app.wait("!document.body.innerText.includes('Save changes, without')", "the help is closed")


def turn_off_single_letters(app):
    app.click("Settings")
    app.fill("Single letters as shortcuts", False)
    app.click("Save")
    app.text("Settings saved.")
    press_key(app, "é", "Digit2", ctrlKey=True)
    app.text("Approve and publish")
    press_key(app, "g")
    press_key(app, "a")
    assert len(app.edits()) == 1 and app.db("select status from page where title='Gent'") == [("ready",)]


def problemlist():
    """A page on the wiki that lists problems: solve them, and tick them off there."""
    app = App(testmode=False)
    get_the_problem_list(app)
    publish_a_solution(app)
    tick_off_what_is_solved(app)
    app.close()


def get_the_problem_list(app):
    app.new_task()
    app.fill("Source", "problemlist")
    app.fill("Wiki page with the list", "https://nl.wikipedia.org/wiki/Wikipedia:Werklijst")
    app.fill("Only under", "toon")
    app.click("Get list")
    app.text("2 pages on the problem list, 2 new")
    app.text("Brugge: klinkt als reclame")
    app.shot("p1-lijst")
    app.fill("Only under", "")
    app.click("Update list")
    app.text("3 pages on the problem list, 1 new")


def publish_a_solution(app):
    app.click("2. Edits")
    app.fill("What should the AI", "Los het probleem op.")
    app.click("Save")
    app.text("Task saved.")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("3 pages processed, 2 with", timeout=60)
    app.text("klinkt als reclame")
    app.shot("p2-beoordelen")
    assert any("klinkt als reclame" in p for p in mock("/prompts"))


def tick_off_what_is_solved(app):
    app.click("Approve and publish")
    app.text("Brugge: published.")
    app.click("1. List")
    app.click("Remove from the list")
    app.text("the proposal is ready")
    app.click("4. Review")
    app.js("[...document.querySelectorAll('.row')].find(r=>r.innerText.includes('Werklijst')).click()")
    app.text("Discard proposal")
    app.shot("p3-afvinken")
    app.click("Approve and publish")
    app.text("Wikipedia:Werklijst: published.")
    edit = app.last_edit()
    print(edit)
    assert (
        edit["text"] == "== Toon ==\n* [[Damme]] idem\n== Spelling ==\n* [[leuven]]: tikfout\n"
        and "van de lijst gehaald" in edit["summary"]
    )
    app.click("1. List")
    app.click("Update list")
    app.text("2 pages on the problem list, 0 new")


def reverting():
    """Test text is kept, and reverting a whole task."""
    app = App(begin="Edit a single page", testmode=True)
    keep_a_test_text(app)
    app.click("Settings")
    app.click("Publish")
    app.fill("Test mode", False)
    app.text("Settings saved.")
    revert_a_whole_task(app)
    get_pages_from_special_lists(app)
    edits = app.edits()
    print([x.get("undo") for x in edits])
    assert [bool(x.get("undo")) for x in edits] == [False, False, True, True]
    app.close()


def keep_a_test_text(app):
    app.open_page("Damme")
    app.fill("New text of the page", "Damme is klein.")
    app.fill("Edit summary", "korter")
    app.click("Save (test)")
    app.text("approved in test mode")
    app.js("document.querySelector('.tab .close').click()")
    app.text("What do you want to do?")
    app.pick("Edit a single page")
    app.text("Continue")
    app.click("Damme")
    app.text("Damme is klein.")
    assert app.edits() == []
    app.click("Edit")
    app.click("Start over")
    app.click("Yes, discard my")
    app.wait("document.querySelector('textarea.mono')?.value==='Damme is netjes.'", "the new version")


def revert_a_whole_task(app):
    app.new_tab("Tasks")
    app.new_task()
    app.add_pages("Brugge\nDamme")
    app.click("2. Edits")
    app.fill("Replace, per line", "Oud > Nieuw")
    app.click("Add rule")
    app.fill("Find, rule 1", "netjes")
    app.fill("Replace with, rule 1", "fraai")
    app.click("Save")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("2 pages processed, 2 with")
    app.click("Approve and publish")
    app.text("Brugge: published.")
    app.click("Approve and publish")
    app.text("Damme: published.")
    app.wait("!!document.querySelector('input[value=published]')", "published pages")
    app.fill("Published", True)
    app.click("Revert everything (2)")
    app.fill("Type 2 to confirm", "2")
    app.shot("t1-alles")
    app.click("Yes: revert all 2")
    app.text("2 of 2 edits reverted.")


def get_pages_from_special_lists(app):
    app.new_task()
    app.fill("Source", "special")
    app.fill("List", "Lonelypages")
    app.click("Get")
    app.text("1 page found, 1 new")
    app.text("Weesje")
    app.fill("Source", "watchlist")
    app.click("Get")
    app.text("2 pages found, 2 new")
    app.shot("t2-bronnen")


def recover():
    """Mistakes can be put right: an emptied list, a revert, and settings that were not saved yet."""
    app = App(testmode=False)
    app.new_task()
    app.add_pages("Brugge\nDamme")
    app.text("2 pages in this task")
    put_back_pages_and_a_task(app)
    discard_a_setting(app)
    undo_a_revert(app)
    thank_somebody(app)
    app.close()


def put_back_pages_and_a_task(app):
    app.click("Empty the list")
    app.text("0 pages in this task")
    app.click("Put back removed pages (2)")
    app.text("2 pages put back in the list.")
    app.text("2 pages in this task")
    app.click("2. Edits")
    app.click("Remove")
    app.click("Trash (1)")
    app.click("Restore")
    app.text("is back in its place.")
    assert app.db("select count(*) from task where single=0")[0][0] == 1
    app.click("Open")
    app.click("2. Edits")


def discard_a_setting(app):
    app.click("Settings")
    app.fill("Single letters as shortcuts", False)
    app.text("Not saved yet.")
    app.tab("Brugge and 1 more")
    app.tab("Settings")
    app.text("Not saved yet.")
    app.click("Discard")
    assert "Not saved yet." not in app.body_text()


def undo_a_revert(app):
    app.new_tab("Fighting vandalism")
    app.text("HAHA kaas")
    app.click("Revert")
    app.text("Tram 1: reverted.")
    app.click("Undo")
    app.text("Tram 1: your revert has been undone.")
    edits = app.edits()
    assert len(edits) == 2 and edits[1]["undo"] != "3103" and "undoafter" not in edits[1], edits
    assert app.db("select decision from vandal where rev=3103") == [("undone",)]


def thank_somebody(app):
    user = app.js("return document.querySelector('.row[aria-current=true] .muted').innerText")
    row_count = app.js("return document.querySelectorAll('.row').length")
    app.click("Thank")
    app.click("Thank")
    assert len(app.edits()) == 2
    app.click("Yes, thank")
    app.text(user + " has been thanked.")
    assert "thank" in app.last_edit() and app.js("return document.querySelectorAll('.row').length") == row_count - 1


def planned():
    """Scheduled tasks: software versions in test mode, and an instruction for the AI made from the parts you tick."""
    app = App(testmode=True)
    schedule_software_versions(app)
    make_a_task_from_parts(app)
    schedule_a_task(app)
    open_a_tab_of_an_older_version(app)
    app.close()


def schedule_software_versions(app):
    app.click("New task")
    app.click("Update software versions on Wikidata")
    app.click("Schedule")
    app.fill("Publish by itself, with the bot account", True)
    app.fill("The wiki approved my bot for exactly this work", True)
    app.shot("p1-software")
    app.click("Save")
    app.text("Saved. The task starts by itself")
    app.click("Run now")
    app.text("1 version approved in test mode, not published.")
    app.click("What it did")
    app.text("qBittorrent 5.3.2")
    assert app.edits() == []
    assert app.db("select count(*) from task where single=0 and name='Software versions'") == [(0,)]


def make_a_task_from_parts(app):
    app.click("All tasks")
    app.click("New task")
    app.click("Improve articles with AI")
    app.fill("Links to other articles", True)
    app.shot("p2-improve")
    app.click("Make task")
    app.text("0 pages in this task")
    config = json.loads(app.db("select config from task where single=0")[0][0])
    assert "Link the first mention" in config["ai_instruction"] and "Search the web" not in config["ai_instruction"]


def schedule_a_task(app):
    """The times belong to the task, and the list of tasks shows them."""
    app.add_pages("Gent")
    app.text("1 page in this task")
    app.click("3. Run")
    app.click("Schedule")
    app.fill("Get new pages before each run from", "category")
    app.fill("Name of the category", "Bridges")
    app.click("Save")
    app.text("Keeps the edits for you")
    app.shot("p3-run")
    assert (
        json.loads(app.db("select plan from schedule join task on task.id=task_id where single=0")[0][0])["value"]
        == "Bridges"
    )
    app.click("All tasks")
    app.text("Software versions")
    app.text("Every day at")
    app.shot("p4-tasks")
    time.sleep(0.6)


def open_a_tab_of_an_older_version(app):
    """A tab that an older version kept on the scheduled tasks opens the list of tasks."""
    app.quit()
    app.change_db(
        "INSERT OR REPLACE INTO setting VALUES('tabs',?)", [json.dumps([{"kind": "schedule", "active": True, "s": {}}])]
    )
    app.start()
    app.text("Every day at")
    assert app.tabs()[1:] == ["Tasks"], app.tabs()


def long_list():
    """The list on the review screen holds 500 pages; searching looks through all of them."""
    app = App()
    app.new_task()
    app.add_pages("\n".join(f"Pagina {n}" for n in range(1200)))
    app.wait("/1[.,]?200 pages in this task/.test(document.body.innerText)", "1200 pages")
    app.change_db("UPDATE page SET status='skipped',reason='Nothing to change'")
    app.click("All tasks")
    app.pick("Pagina 0")
    app.click("4. Review")
    app.fill("Skipped", True)
    row_count = "document.querySelectorAll('.row').length"
    app.wait(row_count + "===500", "the first 500")
    app.text("500 of 1200")
    app.fill("Search in these pages", "pagina 1187")
    app.wait(row_count + "===1", "found")
    app.text("Pagina 1187")
    app.fill("Search in these pages", "")
    app.wait(row_count + "===500", "all of them")
    app.close()
