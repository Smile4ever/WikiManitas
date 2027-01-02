"""The editor for a single page."""

import time

from screens.app import App
from screens.environment import mock


def editor():
    """The editor for one page: search, clean up, the AI beside the text, publish, and the tabs."""
    app = App(begin="Edit a single page", testmode=False)
    app.open_page("Gent")
    app.wait_for_editor()
    search_and_replace(app)
    make_list_items(app)
    replace_with_a_pattern(app)
    clean_up_markup(app)
    accept_a_proposal_of_the_ai(app)
    ask_something_without_an_edit(app)
    ask_a_follow_up(app)
    ask_what_others_changed(app)
    decide_on_each_edit(app)
    look_at_the_difference(app)
    publish_from_the_summary(app)
    revert_from_the_log(app)
    reopen_a_closed_tab(app)
    follow_changes_live(app)
    tabs_before = use_the_menu_of_a_tab(app)
    put_the_tabs_at_the_side(app, tabs_before)
    clear_old_texts(app)
    app.close()


def put_list_sign_at(app, place, sign):
    """Puts the cursor at this place, and clicks the button for a list."""
    app.js(
        "document.querySelector('textarea.mono').setSelectionRange(arguments[0],arguments[0]);"
        "[...document.querySelectorAll('button')].find(b=>b.innerText.trim()===arguments[1]).click()",
        place,
        sign,
    )
    time.sleep(0.3)


def edit_summary(app):
    return app.js("return document.querySelector('.single .sam input').value")


def press_key(app, key, **modifiers):
    app.js(
        "document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true,"
        "cancelable:true,...arguments[1]}))",
        key,
        modifiers,
    )
    time.sleep(0.4)


def choose_in_tab_menu(app, tab, what):
    """Opens the menu of a tab with the right mouse button, and chooses something in it."""
    app.js(
        "[...document.querySelectorAll('.tab')].find(x=>x.innerText.trim().startsWith(arguments[0]))"
        ".dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,"
        "cancelable:true,clientX:60,clientY:20}))",
        tab,
    )
    app.wait("!!document.querySelector('.menu')", "tab menu")
    app.js("[...document.querySelectorAll('.menu button')].find(b=>b.innerText===arguments[0]).click()", what)
    time.sleep(0.4)


def is_first_tab(app):
    return app.js(
        "return document.querySelector('.tab[data-active=true]')?.previousElementSibling?.classList.contains('home')"
    )


def search_and_replace(app):
    app.js("window.dispatchEvent(new KeyboardEvent('keydown',{key:'f',ctrlKey:true,bubbles:true,cancelable:true}))")
    app.wait("!!document.querySelector('[aria-label=\"Search in text\"]')", "the search bar")
    app.fill("Search in text", "STAD")
    app.text("Found: 3")
    app.fill("Replace in text with", "gemeente")
    app.click("Next")
    app.wait(
        "(t=>t.value.slice(t.selectionStart,t.selectionEnd))(document.querySelector('textarea.mono'))==='stad'",
        "the first place found",
    )
    app.click("Replace")
    assert app.editor_text().count("gemeente") == 1, app.editor_text()
    app.click("Replace all")
    app.text("Replaced 2 times.")
    assert "stad" not in app.editor_text().lower()
    app.js("document.querySelector('textarea.mono').focus();document.execCommand('undo')")
    time.sleep(0.3)
    assert app.editor_text().count("gemeente") == 1, app.editor_text()


def make_list_items(app):
    """The buttons for a list, with the cursor at the start of a line and on an empty one."""
    text_before = app.editor_text()
    app.fill("New text of the page", "Een\n\nTwee")
    app.js("document.querySelector('button[aria-label=\"Special characters\"]').click()")
    time.sleep(0.3)
    put_list_sign_at(app, 5, "*")
    assert app.editor_text() == "Een\n\n* Twee", app.editor_text()
    put_list_sign_at(app, 4, "#")
    assert app.editor_text() == "Een\n# \n* Twee", app.editor_text()
    put_list_sign_at(app, 0, "*")
    assert app.editor_text() == "* Een\n# \n* Twee", app.editor_text()
    app.js("document.querySelector('button[aria-label=\"Special characters\"]').click()")
    time.sleep(0.3)
    app.fill("New text of the page", text_before)


def replace_with_a_pattern(app):
    """With a regular expression, a group and capitals."""
    text_before = app.editor_text()
    app.fill("Regex", True)
    app.fill("Search in text", "(g)(ent)\\b")
    app.fill("Case sensitive", True)
    app.text("Found: 0")
    app.fill("Search in text", "(G)(ent)\\b")
    app.text("Found: ")
    app.fill("Replace in text with", "$2-$1")
    app.click("Replace all")
    assert "ent-G" in app.editor_text() and "Gent" not in app.editor_text(), app.editor_text()
    app.fill("Search in text", "(")
    app.text("This regular expression is not valid.")
    app.fill("New text of the page", text_before)
    app.fill("Search in text", "")
    app.fill("Regex", False)
    app.fill("Case sensitive", False)


def clean_up_markup(app):
    app.click("Clean up markup")
    app.text("Applied to your text")
    assert "de de" not in app.editor_text() and "== Kop ==" in app.editor_text()
    app.click("Repair dead links")
    app.wait("document.querySelector('textarea.mono').value.includes('archiefurl')", "the link to the archive")
    print(app.js("return document.querySelector('.single .sam input').value"))
    app.shot("e1-editor")
    # Only cosmetic work: the button must apply that too.
    text_before = app.editor_text()
    app.fill(
        "New text of the page",
        "{{Infobox plaats\n| locatie=\n| soort = Buurtschap\n| naam= Vriezelaar\n| web= \n|lat=51\n}}\nGent.",
    )
    app.click("Clean up markup")
    app.wait("document.querySelector('textarea.mono').value.includes('naam = Vriezelaar')", "the spaces")
    assert (
        app.editor_text()
        == "{{Infobox plaats\n| locatie =\n| soort = Buurtschap\n| naam = Vriezelaar\n| web = \n| lat = 51\n}}\nGent."
    ), app.editor_text()
    app.fill("New text of the page", text_before)


def accept_a_proposal_of_the_ai(app):
    app.fill("New text of the page", app.editor_text() + "\nGent is netjes.")
    app.ask_ai()
    app.fill("Message to the AI", "Maak neutraal.")
    app.click("Send")
    app.wait("document.querySelectorAll('.edits > li').length === 1", "AI", timeout=60)
    assert "Gent is netjes." in app.editor_text(), "nothing changes before you decide"
    app.click("Apply")
    app.wait(
        "document.querySelector('textarea.mono').value.includes('Gent is een stad') && document"
        ".querySelector('textarea.mono').value.includes('{{Appendix}}')",
        "applied, with a list of footnotes",
    )


def ask_something_without_an_edit(app):
    """An answer without an edit gets its own place, with lists and links."""
    text_before = app.editor_text()
    app.fill("Message to the AI", "Wat ontbreekt er?")
    app.click("Send")
    app.wait("document.querySelectorAll('.answer li').length === 2", "answer", timeout=60)
    assert (
        app.editor_text() == text_before
        and "**" not in app.js("return document.querySelector('.answer').innerText")
        and "Voorzitter" not in app.js("return document.querySelector('.status').innerText")
    )
    assert app.js("return document.querySelector('.answer .link').title") == "https://example.org/a_(b)"
    app.shot("e2-antwoord")


def ask_a_follow_up(app):
    """The next question can refer to the earlier ones, also after switching tabs."""
    app.new_tab("Log")
    app.tab("Gent")
    app.wait("document.querySelectorAll('.turn').length === 2", "conversation kept")
    app.fill("Message to the AI", "En het eerste punt?")
    app.click("Send")
    app.text("Dat ging over de voorzitter.")


def ask_what_others_changed(app):
    """The AI knows what others changed before."""
    app.fill("Message to the AI", "Wat deed Bea?")
    app.click("Send")
    app.text("Bea verving Twee.", timeout=60)


def decide_on_each_edit(app):
    """Each edit is decided apart; Ctrl+Z takes back the decision, and the summary only names what was applied."""
    app.fill("New text of the page", app.editor_text() + "\nEerste zin. Tweede zin. Derde zin.")
    app.fill("Message to the AI", "Drie dingen.")
    app.click("Send")
    app.wait("document.querySelectorAll('.turn:last-child .edits > li').length === 3", "three edits", timeout=60)
    app.shot("e2-keuze")
    app.decide_on_edit(0, "Apply")
    app.decide_on_edit(1, "Do not apply")
    assert app.editor_text().endswith("Zin een. Tweede zin. Derde zin."), app.editor_text()
    assert (
        "eerste" in edit_summary(app) and "drie zinnen" not in edit_summary(app) and "tweede" not in edit_summary(app)
    ), edit_summary(app)
    app.js("document.querySelector('textarea.mono').focus();document.execCommand('undo')")
    time.sleep(0.3)
    assert app.editor_text().endswith("Eerste zin. Tweede zin. Derde zin.") and "eerste" not in edit_summary(
        app
    ), edit_summary(app)
    app.decide_on_edit(0, "Apply")
    app.decide_on_edit(2, "Apply")
    assert app.editor_text().endswith("Zin een. Tweede zin. Zin drie."), app.editor_text()


def look_at_the_difference(app):
    app.tab("Log")
    app.close_tab()
    time.sleep(0.4)
    app.tab("Gent")
    assert "nagekeken door mens" not in app.js("return document.querySelector('.single .sam input').value")
    app.click("Difference")
    app.text("New")
    app.shot("e2-verschil")
    assert app.edits() == []


def publish_from_the_summary(app):
    """Enter in the summary publishes, and then the article itself is shown."""
    app.js(
        "document.querySelector('.single .sam input')"
        ".dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true}))"
    )
    app.text("Gent: published.")
    app.wait("!!document.querySelector('iframe[srcdoc]')", "article")
    assert len(app.edits()) == 1


def revert_from_the_log(app):
    app.new_tab("Log")
    app.text("View change")
    app.fill("Type", "vandalism")
    app.text("Nothing found.")
    app.fill("Type", "")
    app.text("View change")
    app.shot("e3-logboek")
    app.click("Revert")
    app.click("Yes, revert")
    app.text("Gent: reverted.")
    app.text("Reverted")


def reopen_a_closed_tab(app):
    """Ctrl+W closes a tab, and Ctrl+Shift+T brings it back."""
    press_key(app, "w", ctrlKey=True)
    assert app.tabs() == ["Home", "Gent"]
    press_key(app, "T", ctrlKey=True, shiftKey=True)
    assert app.tabs() == ["Home", "Gent", "Log"], app.tabs()


def follow_changes_live(app):
    app.js("window.__liveMs=500")
    app.new_tab("Fighting vandalism")
    app.fill("Follow live", True)
    app.text("Tram 1")
    app.text("HAHA kaas")
    time.sleep(1.2)
    assert app.js("return document.querySelectorAll('.risk').length") == 3
    app.fill("Follow live", False)
    app.select_number(".source", 1)
    app.click("Get changes")
    app.text("1 change fetched.")
    app.text("beste vervoermiddel")


def use_the_menu_of_a_tab(app):
    """The menu of a tab: duplicate, refresh, close. Returns the tabs as they are afterwards."""
    tabs_before = app.tabs()
    choose_in_tab_menu(app, "Log", "Duplicate")
    assert app.tabs().count("Log") == 2 and len(app.tabs()) == len(tabs_before) + 1, app.tabs()
    choose_in_tab_menu(app, "Log", "Refresh")
    app.text("Reverted")
    choose_in_tab_menu(app, "Log", "Close")
    assert app.tabs() == tabs_before, app.tabs()
    app.tab("Log")
    for _ in tabs_before:
        press_key(app, "PageUp", ctrlKey=True, shiftKey=True)
    assert is_first_tab(app) and sorted(app.tabs()) == sorted(tabs_before), app.tabs()
    return app.tabs()


def put_the_tabs_at_the_side(app, tabs_before):
    choose_in_tab_menu(app, "Log", "Tabs at the side")
    app.wait("!!document.querySelector('aside .tab')", "tabs at the side")
    assert app.tabs() == tabs_before, app.tabs()
    app.shot("e3-tabs-side")
    # The list floats: it moves nothing, does not repeat the tabs, and closes with a click next to it.
    top_of_body = "return document.querySelector('.body').getBoundingClientRect().top"
    top_before = app.js(top_of_body)
    app.js("document.querySelector('.goto').click()")
    app.wait("document.querySelectorAll('.panel .tabname').length>=8", "list without tabs")
    assert app.js(top_of_body) == top_before and not app.js("return !!document.querySelector('.panel .close')")
    app.shot("e3-goto-side")
    app.js("document.querySelector('.screen').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))")
    app.wait("!document.querySelector('.panel')", "list closed")
    choose_in_tab_menu(app, "Log", "Tabs at the top")
    app.wait("!!document.querySelector('header .tab')", "tabs at the top")


def clear_old_texts(app):
    app.change_db("UPDATE page SET changed=datetime('now','-40 days')")
    app.click("Settings")
    app.click("Storage")
    app.click("Delete old texts")
    app.text("Texts of 1 page cleared.")
    assert app.db("select old,updated,title from page") == [("", "", "Gent")]


def merging():
    """Somebody edits the page in another place: both edits end up in the text, and nothing is lost."""
    app = App(begin="Edit a single page", testmode=False)
    app.open_page("Leuven")
    app.wait_for_editor()
    merge_with_another_edit(app)
    merge_a_draft_opened_later(app)
    name_the_section(app)
    start_a_task_from_the_list(app)
    app.close()


def text_so_far(app):
    """The wikitext in the editor, or nothing if there is no editor yet."""
    return app.js("return document.querySelector('textarea.mono')?.value ?? ''")


def merge_with_another_edit(app):
    text_before = text_so_far(app)
    app.fill("New text of the page", "Van mij. " + text_before)
    app.fill("Edit summary", "aanvulling")
    mock("/bewerk_leuven")
    app.click("Publish")
    app.text("Both edits are in your text now: check it")
    app.text("in another place")
    assert not app.edits() and text_so_far(app) == "Van mij. " + text_before + "\nExtra definitif.", text_so_far(app)
    app.shot("z1-merged")
    app.click("Publish")
    app.text("Leuven: published.")
    assert app.edits()[0]["text"] == "Van mij. " + text_before + "\nExtra definitif."


def merge_a_draft_opened_later(app):
    """Unfinished work that is opened again later."""
    app.click("Edit latest version")
    app.wait_for_editor()
    text_before = text_so_far(app)
    app.fill("New text of the page", "Later. " + text_before)
    time.sleep(1)
    app.close_tab()
    mock("/bewerk_leuven")
    app.new_tab("Edit a single page")
    app.open_page("Leuven")
    app.text("in another place")
    assert text_so_far(app) == "Later. " + text_before + "\nExtra definitif.", text_so_far(app)


def name_the_section(app):
    """The section in the summary."""
    app.new_tab("Edit a single page")
    app.open_page("Voorbeeldtram")
    app.wait("(document.querySelector('textarea.mono')?.value??'').includes('1950')", "field")
    app.fill("New text of the page", text_so_far(app).replace("1950", "1951"))
    app.text("Name the section: Geschiedenis")
    app.fill("Name the section", True)
    app.fill("Edit summary", "jaartal")
    app.click("Publish")
    app.text("Voorbeeldtram: published.")
    assert app.last_edit()["summary"] == "/* Geschiedenis */ jaartal", app.last_edit()


def start_a_task_from_the_list(app):
    """From the list straight to the proposals."""
    app.new_tab("Tasks")
    app.new_task()
    app.add_pages("Gent")
    app.text("1 page in this task")
    app.click("2. Edits")
    app.click("Add rule")
    app.fill("Find, rule 1", "mooiste")
    app.fill("Replace with, rule 1", "grootste")
    app.click("Save")
    app.text("Task saved.")
    app.click("1. List")
    app.click("Start task")
    app.text("1 page processed, 1 with changes")
    app.text("Approve and publish")


def losing():
    """The connection is lost just after the wiki saved the edit: publishing again notices that it is there already."""
    app = App(begin="Edit a single page", testmode=False)
    app.open_page("Leuven")
    app.wait_for_editor()
    app.fill("New text of the page", "Van mij.")
    app.fill("Edit summary", "korter")
    mock("/lose_answer")
    app.click("Publish")
    app.text("cannot be reached")
    assert len(app.edits()) == 1
    app.click("Publish")
    app.text("Leuven: published.")
    assert len(app.edits()) == 1 and app.db("select status from page") == [("published",)]
    app.close()


def new_page():
    """A page that does not exist yet, and its next version."""
    app = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x")
    app.open_page("gloednieuw onderwerp")
    app.text("gloednieuw onderwerp does not exist yet.")
    app.text("Start new article")
    app.open_page("Wikipedia:gloednieuw onderwerp")
    app.click("Create new page")
    app.wait_for_editor()
    app.fill("New text of the page", "'''Iets''' is iets.")
    app.fill("Edit summary", "nieuw artikel")
    app.click("Publish")
    app.text("Wikipedia:gloednieuw onderwerp: published.")
    edits = app.edits()
    print(edits)
    assert edits == [
        {"title": "Wikipedia:gloednieuw onderwerp", "text": "'''Iets''' is iets.", "summary": "nieuw artikel"}
    ]
    app.click("Revert")
    app.click("Yes, ")
    app.text("you cannot revert a new page")
    app.click("Edit latest version")
    app.wait("document.querySelector('textarea.mono')?.value.includes('is iets')", "the page exists now")
    app.fill("New text of the page", "'''Iets''' is meer.")
    app.fill("Edit summary", "")
    app.click("Publish")
    app.wait("document.querySelector('[role=status]').innerText.includes('published')", "published a second time")
    assert app.last_edit()["pageid"] == "501" and not app.last_edit().get("summary"), app.last_edit()
    app.close()
