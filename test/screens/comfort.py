"""Smaller conveniences in the lists and the editor."""

import json
import time

from screens.app import App
from screens.environment import MOCK

CITATION = (
    "{{Citeer web |url=https://krant.example/tram |titel=Tram rijdt |werk=De Krant |bezochtdatum="
    + time.strftime("%Y-%m-%d")
    + "}}"
)

LIST_OF_FOOTNOTES = "\n\n{{Appendix}}"

SOURCE_FIELD = "Web address, DOI, ISBN or PMID of the source"

DEAD_PAGE = MOCK + "/dood"


def comfort():
    """Smaller conveniences: changing the list, putting back, undoing one change, all tabs, about the user, ideas
    and sections."""
    app = App(testmode=False)
    change_the_list(app)
    put_a_rejected_page_back(app)
    search_all_tabs(app)
    find_subjects(app)
    look_at_the_user(app)
    go_to_a_section(app)
    add_footnotes(app)
    get_a_list_of_footnotes(app)
    complete_bare_footnotes(app)
    complete_titles_while_typing(app)
    use_the_history(app)
    insert_an_image_and_bold(app)
    make_a_task_from_a_replacement(app)
    make_a_task_that_adds_links(app)
    import_awb_settings(app)
    import_awb_settings_as_a_task(app)
    import_other_files(app)
    app.js("[...document.querySelectorAll('.tab .name')].find(b=>b.innerText.trim()==='Gent').click()")
    time.sleep(0.6)
    check_the_text_while_typing(app)
    give_a_footnote_a_title(app)
    preview_beside_the_text(app)
    see_an_undone_edit_in_the_log(app)
    app.close()


def press_key(app, key, ctrl=False, shift=False):
    app.js(
        "document.activeElement?.blur();document.body"
        ".dispatchEvent(new KeyboardEvent('keydown',"
        "{key:arguments[0],ctrlKey:arguments[1],shiftKey:arguments[2],bubbles:true}))",
        key,
        ctrl,
        shift,
    )


def titles_in_list(app):
    return app.js("return [...document.querySelectorAll('.titles li span')].map(x=>x.innerText)")


def press_button(app, label):
    app.js('document.querySelector(`[aria-label="${arguments[0]}"]`).click()', label)
    time.sleep(0.4)


def put_cursor_after(app, text):
    app.js(
        "const f=document.querySelector('textarea.mono');f.focus();"
        "const i=f.value.indexOf(arguments[0])+arguments[0].length;f.setSelectionRange(i,i)",
        text,
    )


def press_key_in_editor(app, key):
    app.js(
        "document.querySelector('textarea.mono').dispatchEvent(new KeyboardEvent('keydown',"
        "{key:arguments[0],bubbles:true,cancelable:true}))",
        key,
    )


def type_in_editor(app, text):
    app.js(
        "const f=document.querySelector('textarea.mono');f.focus();"
        "document.execCommand('insertText',false,arguments[0])",
        text,
    )


def import_file(app, text, name):
    app.js(
        "const i=document"
        ".querySelector('input[aria-label=\"Import a task or AWB settings\"]'),d=new DataTransfer();"
        "d.items.add(new File([arguments[0]],arguments[1]));i.files=d.files;i"
        ".dispatchEvent(new Event('change',{bubbles:true}))",
        text,
        name,
    )


def change_the_list(app):
    app.new_task()
    app.add_pages("Gent\nBrugge\nLeuven")
    app.text("3 pages in this task")
    press_button(app, "Move Leuven to the front")
    assert titles_in_list(app) == ["Leuven", "Gent", "Brugge"], titles_in_list(app)
    press_button(app, "Remove Gent from the list")
    assert titles_in_list(app) == ["Leuven", "Brugge"], titles_in_list(app)
    app.click("Put back removed pages (1)")
    time.sleep(0.4)
    app.click("Reverse order")
    time.sleep(0.4)
    assert titles_in_list(app) == ["Brugge", "Gent", "Leuven"], titles_in_list(app)


def put_a_rejected_page_back(app):
    """A rejected proposal comes back; one change of a proposal is undone."""
    app.click("2. Edits")
    app.click("Add rule")
    app.fill("Find, rule 1", "definitif")
    app.fill("Replace with, rule 1", "definitief")
    app.click("Save")
    app.text("Task saved.")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("Approve and publish")
    title = app.js("return document.querySelector('.row[aria-current=true]').dataset.page")
    app.press("a")
    app.text(title + ": rejected.")
    app.text("Put back: " + title)
    press_key(app, "z", ctrl=True)
    app.wait("document.querySelector('.row[aria-current=true]')?.dataset.page===" + json.dumps(title), "put back")
    assert app.db("select status from page where title='%s'" % title) == [("ready",)]
    app.click("↶")
    app.text("Every change is undone.")
    app.click("Back to the calculated text")
    app.text("definitief")


def search_all_tabs(app):
    """All tabs, also to open a page."""
    for part in ["Log", "Wikidata", "New article"]:
        app.new_tab(part)
    app.js("const b=document.querySelector('header .goto');b.focus();b.click()")
    app.wait("document.activeElement.matches('.panel input')", "type right away")
    app.js("dispatchEvent(new Event('framepress'))")
    app.wait("!document.querySelector('.panel')", "a click in a frame closes the list")
    press_key(app, "A", ctrl=True, shift=True)
    app.wait("!!document.querySelector('.panel input')", "list of tabs")
    app.fill("Search tabs, tasks, settings and pages", "wikid")
    assert app.js("return document.querySelectorAll('.tabname').length") == 2
    app.js("document.querySelector('.tabname').click()")
    app.wait("document.querySelector('.tab[data-active=true]').innerText.includes('Wikidata')", "chosen tab")
    press_key(app, "p", ctrl=True)
    app.fill("Search tabs, tasks, settings and pages", "new art")
    assert not app.js(
        "return [...document.querySelectorAll('.tabname')].some(x=>x.innerText.startsWith('New article\\nWith AI'))"
    ), "searching begins nothing new"
    app.fill("Search tabs, tasks, settings and pages", "stora")
    app.wait("[...document.querySelectorAll('.tabname')].some(x=>x.innerText.startsWith('Storage'))", "setting")
    app.js("document.querySelector('.tabname').click()")
    app.text("The database is")
    app.close_tab()


def find_subjects(app):
    """Subjects for an article."""
    app.tab("New article")
    app.fill("Page with wanted articles", "Wikipedia:Wensen")
    app.click("Show subjects")
    app.text("2 articles that do not exist yet")
    app.text("Zweefbrug van X")
    app.text("Translate from English")
    app.click("Most linked")
    app.click("Show subjects")
    app.text("Weesje")
    app.text("42 links")


def look_at_the_user(app):
    """Who made the change: what the wiki knows about this user."""
    app.new_tab("Fighting vandalism")
    app.wait("document.querySelectorAll('nav .row').length>1", "changes")
    app.text("No talk page yet")
    assert "Account since" not in app.body_text(), "a temporary account is no account"
    app.js("[...document.querySelectorAll('nav .row')].find(x=>x.innerText.includes('Nieuweling')).click()")
    app.text("Account since 20 Dec 2026")
    app.text("Reverted: 2 of the last 4 edits")
    app.text("Ask for a block")
    app.text("Fiets · Welkom")


def go_to_a_section(app):
    """The list of sections brings you to one."""
    app.new_tab("Edit a single page")
    app.open_page("Gent")
    app.fill("New text of the page", "Intro\n\n== Een ==\na\n=== Twee ===\nb\n== Drie ==\nc")
    app.wait("!!document.querySelector('.jump')", "sections")
    assert (
        app.js(
            "const s=document.querySelector('.jump');s.value='1';s"
            ".dispatchEvent(new Event('change',{bubbles:true}));const f=document"
            ".querySelector('textarea.mono');return f.value.slice(f.selectionStart,f.selectionEnd)"
        )
        == "=== Twee ==="
    )


def add_footnotes(app):
    """A footnote from an address, and the same source again."""
    app.fill("New text of the page", "Een tram.\nEen bus." + LIST_OF_FOOTNOTES)
    put_cursor_after(app, "tram.")
    app.click("Footnote")
    app.fill(SOURCE_FIELD, "krant.example/tram")
    app.click("Insert footnote")
    app.text("Footnote added.")
    assert app.editor_text() == "Een tram.<ref>" + CITATION + "</ref>\nEen bus." + LIST_OF_FOOTNOTES, app.editor_text()
    put_cursor_after(app, "bus.")
    app.click("Footnote")
    app.fill(SOURCE_FIELD, "https://krant.example/tram")
    app.click("Insert footnote")
    app.text("This source was already in the text")
    assert (
        app.editor_text()
        == 'Een tram.<ref name="krant">' + CITATION + '</ref>\nEen bus.<ref name="krant" />' + LIST_OF_FOOTNOTES
    ), app.editor_text()


def get_a_list_of_footnotes(app):
    """Whoever adds the first footnote gets a list of footnotes too."""
    app.fill("New text of the page", "Een tram.\n\n[[Categorie:Tram]]")
    put_cursor_after(app, "tram.")
    app.click("Footnote")
    app.fill(SOURCE_FIELD, "krant.example/tram")
    app.click("Insert footnote")
    app.text("with a list of footnotes at the end")
    assert (
        app.editor_text() == "Een tram.<ref>" + CITATION + "</ref>" + LIST_OF_FOOTNOTES + "\n\n[[Categorie:Tram]]"
    ), app.editor_text()


def complete_bare_footnotes(app):
    """Footnotes with only an address, and a page nobody can read."""
    app.fill("New text of the page", "A<ref>[https://krant.example/x]</ref> B<ref name=b>" + DEAD_PAGE + "</ref>")
    app.click("Footnote")
    app.click("Complete these")
    app.text("Footnotes completed: 1.")
    app.text("because the page cannot be read: 1")
    assert app.editor_text() == "A<ref>" + CITATION + "</ref> B<ref name=b>" + DEAD_PAGE + "</ref>", app.editor_text()


def complete_titles_while_typing(app):
    """Titles while you type a link or a template."""
    app.fill("New text of the page", "Een ")
    put_cursor_after(app, "Een ")
    type_in_editor(app, "[[merc")
    app.wait("!!document.querySelector('.offer li')", "suggested titles")
    app.shot("c0-titles")
    press_key_in_editor(app, "Enter")
    assert app.editor_text() == "Een [[mercurius]]", app.editor_text()
    type_in_editor(app, " en {{info")
    app.wait("!!document.querySelector('.offer li')", "suggested templates")
    press_key_in_editor(app, "Escape")
    assert not app.js("return !!document.querySelector('.offer')")
    type_in_editor(app, "b")
    app.wait("!!document.querySelector('.offer li')", "again")
    press_key_in_editor(app, "Tab")
    assert app.editor_text() == "Een [[mercurius]] en {{infobox plaats}}", app.editor_text()


def use_the_history(app):
    """The history: what an edit changed, that edit undone, and an older version put back."""
    app.fill("New text of the page", "Nul\nEen\nTwee fout\nDrie")
    app.click("History")
    app.text("→ Kop: link")
    app.js("document.querySelectorAll('.history li button')[1].click()")
    app.wait("document.querySelector('.history del,.history ins')?.innerText.includes('fout')", "change")
    app.click("Undo this edit")
    app.text("The edit is undone in the editor.")
    app.click("Edit")
    assert app.editor_text() == "Nul\nEen\nTwee\nDrie", app.editor_text()
    app.click("History")
    app.text("→ Kop: link")
    app.js("document.querySelectorAll('.history li button')[2].click()")
    app.click("Restore this version")
    app.click("Yes, replace my text")
    app.text("The older version is in the editor.")
    app.click("Edit")
    assert app.editor_text() == "Een\nTwee\nDrie", app.editor_text()
    assert "teruggezet" in app.js(
        "return [...document.querySelectorAll('label')]"
        ".find(x=>x.innerText.startsWith('Edit summary')).querySelector('input').value"
    )


def insert_an_image_and_bold(app):
    """An image from Commons, and bold."""
    app.fill("New text of the page", "Een stad.")
    put_cursor_after(app, "stad.")
    app.click("Image")
    app.text("Een toren")
    app.click("Een toren")
    app.fill("Caption", "De toren")
    app.click("Insert at the cursor")
    assert app.editor_text() == "Een stad.[[Bestand:Toren.jpg|mini|De toren]]", app.editor_text()
    app.js("const f=document.querySelector('textarea.mono');f.focus();f.setSelectionRange(4,8)")
    app.js("document.querySelector('[aria-label=Bold]').click()")
    assert app.editor_text().startswith("Een '''stad'''."), app.editor_text()


def make_a_task_from_a_replacement(app):
    """A replacement becomes a task."""
    app.fill("New text of the page", "Dit is teh huis")
    app.click("Find and replace")
    app.fill("Search in text", "teh")
    app.fill("Replace in text with", "the")
    app.click("On other pages too")
    app.text("A new task with this rule.")
    app.wait("document.querySelector('input[required]')?.value==='insource:\"teh\"'", "search filled in")
    rules = json.loads(app.db("select config from task order by id desc limit 1")[0][0])["rules"]
    assert len(rules) == 1 and (rules[0]["find"], rules[0]["door"]) == ("teh", "the"), rules


def make_a_task_that_adds_links(app):
    app.new_tab("Edit a single page")
    app.open_page("Gent")
    app.click("Link from other articles")
    app.wait("document.querySelector('input[required]')?.value==='\"Gent\" -linksto:\"Gent\"'", "search for links")
    assert json.loads(app.db("select config from task order by id desc limit 1")[0][0])["rules"][0]["once"]


def import_awb_settings(app):
    """The settings of AWB, with an advanced rule and a list."""
    app.click("2. Edits")
    app.upload(
        "input[accept*=xml]",
        "a.xml",
        '<AutoWikiBrowserPreferences xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><List>'
        "<ArticleList><Article><Name>Brugge</Name></Article></ArticleList></List><FindAndReplace>"
        '<AdvancedReps><IRule xsi:type="InTemplateRule"><enabled_>true</enabled_><Children />'
        "<TemplateNames_><string>Oud</string></TemplateNames_><ReplaceWith_>Nieuw</ReplaceWith_>"
        "<DoReplace_>true</DoReplace_></IRule></AdvancedReps></FindAndReplace><Module>"
        "<Enabled>true</Enabled></Module></AutoWikiBrowserPreferences>",
    )
    app.text("Rules read: 1.")
    app.text("module with program code")
    app.text("1 title read")
    app.click("Save")
    app.text("Task saved.")
    rules = json.loads(app.db("select config from task order by id desc limit 1")[0][0])["rules"]
    assert len(rules) == 2 and rules[1]["in_template"] == "Oud" and rules[1]["sub"], rules


def import_awb_settings_as_a_task(app):
    """Or as a new task, from the list of tasks."""
    app.click("All tasks")
    app.text("Tasks")
    app.upload(
        'input[aria-label="Import a task or AWB settings"]',
        "mijn regels.xml",
        "<AutoWikiBrowserPreferences><FindAndReplace><Replacements><Replacement><Find>aa</Find>"
        "<Replace>b</Replace></Replacement></Replacements></FindAndReplace></AutoWikiBrowserPreferences>",
    )
    app.text("Rules read: 1.")
    app.wait("document.querySelector('.name input')?.value === 'mijn regels'", "name of the file")
    app.click("Save")
    app.text("Task saved.")
    assert app.db("select count(*) from task where name='mijn regels' and config like '%\"aa\"%'")[0][0] == 1


def import_other_files(app):
    """A broken file makes no task, and a text file is a list of titles."""
    task_count = app.db("select count(*) from task")[0][0]
    app.click("All tasks")
    app.text("Tasks")
    import_file(app, "<kapot", "kapot.xml")
    app.text("No rules found.")
    assert app.db("select count(*) from task")[0][0] == task_count
    import_file(app, "Gent\nBrugge", "steden.txt")
    app.text("2 pages in this task")
    assert app.db("select count(*) from task where name='steden'")[0][0] == 1


def check_the_text_while_typing(app):
    """The text is checked while you type; a link to a disambiguation page gets the page that is meant."""
    app.fill(
        "New text of the page", "De [[Mercurius|planeet]] is [[Gent]] en [[Gent|stad]].\n[[Categorie:Onzin]] {{weg"
    )
    app.text("Check text (1)")
    app.click("Check text (1)")
    app.text("{{ is not closed with }}.")
    app.text("Linked more than once: 1")
    app.wait("!!document.querySelector('[aria-label=\"Intended page for Mercurius\"]')", "meanings")
    app.js(
        "const s=document.querySelector('[aria-label=\"Intended page for Mercurius\"]');"
        "s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    app.wait(
        "document.querySelector('textarea.mono').value.startsWith('De [[Mercurius (planeet)|planeet]] is')",
        "meaning chosen",
    )
    app.js("document.querySelectorAll('section details').forEach(d=>d.open=true)")
    time.sleep(0.6)
    app.click("Remove link")
    assert "[[Gent]] en stad." in app.editor_text(), app.editor_text()
    app.shot("c1-check")
    app.click("Footnote")


def give_a_footnote_a_title(app):
    app.fill(SOURCE_FIELD, DEAD_PAGE + "?x")
    app.click("Insert footnote")
    app.text("Enter the title yourself.")
    app.fill("Title", "Zelf")
    app.click("Insert footnote")
    app.wait("document.querySelector('textarea.mono').value.includes('|titel=Zelf |')", "a title of your own")


def preview_beside_the_text(app):
    """The preview next to the text, for which the AI chat has to make room."""
    app.fill("New text of the page", "Een stad die ongewenst")
    app.click("Ask AI")
    app.click("Preview beside the text")
    app.wait("!!document.querySelector('.together iframe')", "preview beside")
    app.shot("c2-beside")
    app.click("Preview beside the text")


def see_an_undone_edit_in_the_log(app):
    """An edit that somebody else undid is marked in the log."""
    app.fill("Edit summary", "Proef")
    app.click("Publish")
    app.text("Gent: published.")
    app.new_tab("Log")
    app.text("Edits undone by somebody else: 1")
    app.text("Undone by somebody else")
    app.shot("c3-log")
