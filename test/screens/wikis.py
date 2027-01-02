"""Working on more than one wiki."""

import json
import time

from screens.app import App

WIKI = "Wiki for this tab"

EDITOR_VALUE = "document.querySelector('textarea.mono')?.value"


def other_wikis():
    """One wiki per tab. The simulated wikis have the same titles, page numbers and revisions, so every mix-up shows."""
    app = App(begin=None, testmode=False, mainuser="Hoofd@x")
    add_the_english_wikipedia(app)
    run_a_task_on_enwiki(app)
    edit_the_same_title_on_two_wikis(app)
    revert_on_the_french_wikipedia(app)
    keep_the_wikis_after_a_restart(app)
    app.close()


def wait_for_status(app, text):
    app.wait("document.querySelector('[role=status]').innerText.includes(%s)" % json.dumps(text), text)


def open_an_empty_tab(app):
    app.click_plus()
    time.sleep(0.4)


def wiki_marks(app):
    return app.js("return [...document.querySelectorAll('.tab .wiki')].map(b=>b.innerText.trim())")


def add_the_english_wikipedia(app):
    app.text("What do you want to do?")
    app.fill(WIKI, "+")
    app.fill("Language code or address", "https://en.wikipedia.org.kwaad.com/")
    app.click("Choose")
    app.text("This is not a Wikimedia wiki")
    app.fill("Language code or address", "en")
    app.shot("m0-toevoegen")
    app.click("Choose")
    app.wait("document.querySelector('.wiki select')?.value==='en.wikipedia.org'", "English chosen")
    app.wait("document.querySelector('header .mode').title.includes('en.wikipedia.org')", "the wiki at the switch")
    app.shot("m1-start-en")
    assert app.js("return [...document.querySelectorAll('section li button')].filter(b=>b.disabled).length") == 0


def run_a_task_on_enwiki(app):
    """A task on the English Wikipedia, which needs an approved bot."""
    app.pick("Tasks")
    app.new_task()
    app.fill("Category", "category:Work")
    app.click("Get")
    app.text("1 page found, 1 new")
    app.click("2. Edits")
    app.unfold()
    screen = app.body_text()
    assert not [
        x
        for x in (
            "Tidy categories",
            "Replace identical sort keys",
            "Add a list of footnotes",
            "Skip disambiguation pages",
            "Add an archive link",
        )
        if x not in screen
    ]
    app.click("Add rule")
    app.fill("Find, rule 1", "teh")
    app.fill("Replace with, rule 1", "the")
    app.fill("Add, one per line", "New")
    app.click("Save")
    app.shot("m2-regels")
    app.text("Task saved.")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.wait("document.querySelector('.tab[data-active=true] .wiki')?.innerText==='en'", "marked as English")
    app.text("Approve and publish", timeout=40)
    app.shot("m3-voorstel")
    app.click("Approve and publish")
    app.text("Your bot is not approved on en.wikipedia.org")
    assert app.edits() == []
    app.click("Settings")
    app.click("Publish")
    app.text("Other wikis")
    app.fill("Bot is approved on en.wikipedia.org", True)
    app.shot("m4-instellingen")
    app.click("Save")
    app.text("Settings saved.")
    app.tab("Category: ")
    app.click("Approve and publish")
    app.text("Gent: published.")
    edit = app.last_edit()
    print(edit)
    assert (
        edit["wiki"] == "en.wikipedia.org"
        and "is the city. [[File:teh.jpg|thumb|x]]" in edit["text"]
        and edit["text"].rstrip().endswith("[[Category:Old]]\n[[Category:New]]")
        and edit["summary"] == "teh → the; category New added"
    ), edit


def edit_the_same_title_on_two_wikis(app):
    """The same title, edited apart on two wikis."""
    app.new_tab("Edit a single page")
    app.fill("Title or address", "Gent")
    assert "en.wikipedia.org" not in app.js("return document.querySelector('header .mode').title")
    app.click("Open page")
    app.wait(EDITOR_VALUE + "?.includes('is een stad')", "the Dutch text")
    app.fill("New text of the page", "NL-tekst")
    app.fill("Edit summary", "x")
    app.click("Publish")
    wait_for_status(app, "published")
    assert "wiki" not in app.last_edit() and app.last_edit()["text"] == "NL-tekst", app.last_edit()
    open_an_empty_tab(app)
    assert app.js("return document.querySelector('.wiki select').value") == "", "a new tab starts on the default wiki"
    app.fill(WIKI, "en.wikipedia.org")
    app.pick("Edit a single page")
    app.open_page("https://fr.wikipedia.org/wiki/Gent")
    app.text("This address belongs to fr.wikipedia.org")
    app.open_page("Gent")
    app.wait(EDITOR_VALUE + "?.includes('Ghent')", "the English text")
    app.shot("m5-pagina-en")
    assert "Repair dead links" in app.body_text()
    app.fill("New text of the page", "EN-text")
    app.fill("Edit summary", "y")
    app.click("Publish")
    wait_for_status(app, "published")
    assert (
        app.last_edit()["wiki"] == "en.wikipedia.org"
        and app.last_edit()["text"] == "EN-text"
        and "bot" not in app.last_edit()
    ), app.last_edit()


def revert_on_the_french_wikipedia(app):
    """Vandalism on two wikis, with the same revision numbers."""
    open_an_empty_tab(app)
    app.fill(WIKI, "+")
    app.fill("Language code or address", "fr")
    app.click("Choose")
    app.wait("document.querySelector('.wiki select')?.value==='fr.wikipedia.org'", "fr")
    app.pick("Fighting vandalism")
    app.text("Tram 1")
    app.wait(
        "document.querySelector('.sam input')?.value==='Annulation de la modification 3103 de ~2026-77'",
        "the French summary",
    )
    app.shot("m6-vandalisme-fr")
    app.click("Revert")
    app.text("Tram 1: reverted.")
    assert app.last_edit()["wiki"] == "fr.wikipedia.org" and app.last_edit()["undo"] == "3103", app.last_edit()
    app.click("Write message")
    assert app.js("return document.querySelector('.message input').value") == "Votre modification de Tram 1"
    app.click("Do not send")
    app.new_tab("Fighting vandalism")
    app.text("Tram 1")
    app.wait(
        "document.querySelector('.sam input')?.value.startsWith('Wijziging door')",
        "revision 3103 is still there on nlwiki",
    )


def keep_the_wikis_after_a_restart(app):
    """The log, and a restart."""
    app.new_tab("Log")
    app.text("fr.wikipedia.org")
    app.shot("m7-logboek")
    assert [r[0] for r in app.db("SELECT DISTINCT wiki FROM task ORDER BY 1")] == ["127.0.0.1", "en.wikipedia.org"]
    marks = wiki_marks(app)
    assert marks == ["en", "en", "fr"], marks
    time.sleep(0.6)
    app.restart()
    app.wait("document.querySelectorAll('.tab .wiki').length===3", "the tabs keep their wiki")


def every_part():
    """Every part opens on another wiki, and another default wiki leaves the open tabs where they are."""
    app = App(begin=None, testmode=False, mainuser="Hoofd@x")
    app.fill(WIKI, "+")
    app.fill("Language code or address", "en")
    app.click("Choose")
    app.wait("document.querySelector('.wiki select')?.value==='en.wikipedia.org'", "en")
    open_every_part(app)
    write_an_english_article(app)
    change_the_default_wiki(app)
    app.close()


def wiki_of_the_tab(app):
    return app.js("return document.querySelector('.tab[data-active=true] .wiki')?.innerText.trim()??''")


def open_every_part(app):
    for number, part in enumerate(
        ["Outdated sentences", "Assess and improve articles", "Wikidata", "Link maintenance", "New article"]
    ):
        if number:
            app.click_plus()
            time.sleep(0.4)
            app.fill(WIKI, "en.wikipedia.org")
        app.pick(part)
        time.sleep(0.8)
        app.shot(f"w{number}-en")
        assert wiki_of_the_tab(app) == "en" and not app.js(
            "return document.querySelector('[role=status] .error, .status .error')?.innerText"
        ), (part, wiki_of_the_tab(app), app.body_text()[:600])
        assert "Dutch" not in app.body_text() and "Citeer" not in app.body_text(), (part, app.body_text())
        if number == 0:
            app.wait(
                "[...document.querySelectorAll('textarea')].some(t=>t.value.includes('currently'))",
                "English signal words",
            )
            app.shot("w0-en-words")


def write_an_english_article(app):
    app.fill("What is it about", "Testtram")
    app.click("Write it myself")
    app.wait("!!document.querySelector(\"[aria-label='Article text']\")", "article")
    assert app.js("return document.querySelector(\"[aria-label='Article text']\").lang") == "en"
    assert app.db("SELECT title,wiki FROM article") == [("Testtram", "en.wikipedia.org")], app.db(
        "SELECT title,wiki FROM article"
    )


def change_the_default_wiki(app):
    """The English Wikipedia as the default one: its tabs lose their mark, the others keep the wiki they were on."""
    app.new_tab("Tasks")
    app.click("Settings")
    app.click("General")
    app.fill("Default wiki", "en.wikipedia.org")
    app.click("Save")
    app.text("Settings saved.")
    marks = app.js("return [...document.querySelectorAll('.tab .wiki')].map(b=>b.innerText.trim())")
    print(marks)
    assert len(marks) == 1 and marks[0] != "en", marks


def customs():
    """The app learns the customs of a wiki that is not built in; and the German import of a history, up to the
    article."""
    app = App(begin=None, testmode=False, mainuser="Hoofd@x")
    learn_the_customs(app)
    ask_for_the_german_import(app)
    put_the_translation_on_top(app)
    publish_the_german_article(app)
    app.close()


def add_wiki(app, code):
    app.fill(WIKI, "+")
    app.fill("Language code or address", code)
    app.click("Choose")
    app.wait(f"document.querySelector('.wiki select')?.value==='{code}.wikipedia.org'", code)


def learn_the_customs(app):
    add_wiki(app, "fi")
    app.pick("Link maintenance")
    time.sleep(1.5)
    app.click("Settings")
    app.click("Publish")
    app.text("Customs learned from 50 articles.")
    app.text("== Lähteet == {{Viitteet}}")
    app.text("3. toukokuuta 2009")
    app.shot("g1-learned")
    assert len(app.db("select key from setting where key='habits fi.wikipedia.org'")) == 1


def ask_for_the_german_import(app):
    app.click_plus()
    time.sleep(0.4)
    add_wiki(app, "de")
    app.pick("New article")
    app.click("Separate translations")
    app.fill("Address or title", "https://en.wikipedia.org/wiki/Example_tram")
    app.click("Get source")
    app.text("0 of 2 sections checked")
    app.text("for the page Benutzer:Hoofd/Example tram")
    app.click("Ask for the import")
    app.click("Yes, place the request")
    app.text("The request is on Wikipedia:Importwünsche.")
    edit = app.last_edit()
    print(edit)
    assert "|Fremdlemma=Example tram\n|Ziel=Benutzer:Hoofd/Example tram\n" in edit["appendtext"]
    app.shot("g2-asked")
    app.click("Check whether it is there")
    app.text("The app puts your translation on top")
    app.shot("g3-there")


def put_the_translation_on_top(app):
    app.fill("Title on this wiki", "Beispielbahn")
    app.fill("Translation of Introduction", "Die '''Beispielbahn''' ist eine Bahn von 1950.")
    app.fill("Translation of History", "== Geschichte ==\nSeit 1972.")
    time.sleep(0.6)
    app.click("Update")
    app.text("Benutzer:Hoofd/Example tram: published.")
    assert (app.last_edit()["pageid"], app.last_edit()["baserevid"]) == ("88", "8801")


def publish_the_german_article(app):
    app.js("[...document.querySelectorAll('article input[type=checkbox]')].forEach(x=>x.click())")
    app.text("2 of 2 sections checked")
    time.sleep(0.6)
    app.select_number("footer select", 1)
    time.sleep(0.3)
    app.click("Publish")
    app.wait("document.querySelector('[role=status]').innerText.includes('Beispielbahn: published.')", "article")
    edits = app.edits()[-2:]
    print(edits)
    assert edits[0]["baserevid"] == "8802" and (edits[1]["from"], edits[1]["to"]) == (
        "Benutzer:Hoofd/Example tram",
        "Beispielbahn",
    )
    assert "Ask for the import" not in app.body_text()
    app.shot("g4-article")


def own_summaries():
    """Edit summaries in a language that the app does not know, and the button to report a problem."""
    app = App(begin=None)
    app.fill(WIKI, "+")
    app.fill("Language code or address", "mt")
    app.click("Choose")
    app.wait("document.querySelector('.wiki select')?.value==='mt.wikipedia.org'", "mt")
    app.click("Settings")
    app.click("Publish")
    app.text("The app has summaries in the language of this wiki.")
    app.fill("Wiki", "mt.wikipedia.org")
    app.text("uses this language: English")
    app.unfold()
    app.fill("title in bold", "titlu")
    app.click("Let the AI translate them")
    app.text("The AI left out 2.")
    app.js("document.querySelector('.lines').scrollIntoView({block:'center'})")
    app.shot("s1-asked")
    app.fill("category {0} removed", "bla")
    app.click("Save the summaries")
    app.text("Keep the marks between braces")
    app.text("Report a problem")
    app.shot("s2-error")
    app.fill("category {0} removed", "kategorija {0} mnehhija")
    app.click("Save the summaries")
    app.text("Edit summaries saved.")
    app.text("with your own words")
    wording = json.loads(app.db("select value from setting where key='wording mt'")[0][0])
    print(len(wording))
    assert (
        wording["title in bold"] == "titlu"
        and wording["category {0} removed"] == "kategorija {0} mnehhija"
        and wording["spelling: "] == "MT spelling: "
    )
    app.click("About WikiManitas")
    app.text("Does something not work?")
    app.shot("s3-about")
    app.close()
