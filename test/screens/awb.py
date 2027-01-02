"""What AutoWikiBrowser can do as well: many kinds of lists, its settings, its plug-ins, and classes on talk pages."""

import os
import sys
import time

from screens.app import App
from screens.environment import MOCK, WINDOWS


def parity():
    """What AutoWikiBrowser can do as well: more lists, a program, new pages, page actions, rules after the
    corrections."""
    app = App(testmode=False)
    app.new_task()
    combine_many_sources(app)
    collect_from_a_search_window(app)
    trim_and_sort_the_list(app)
    write_rules_around_a_program(app)
    publish_a_new_page(app)
    watch_and_move_a_page(app)
    apply_the_rules_again(app)
    app.close()
    run_a_module_of_awb()
    change_nothing_in_test_mode()


def titles_in_list(app):
    return [t for t, in app.db("select title from page order by sequence,id")]


def get_pages_from(app, kind, **fields):
    """Gets pages from a source. The fields are the labels on the screen, with _ for a space."""
    app.js(
        "const s=document.querySelector('select');s.value=arguments[0];s"
        ".dispatchEvent(new Event('change',{bubbles:true}))",
        kind,
    )
    time.sleep(0.3)
    for label, value in fields.items():
        app.fill(label.replace("_", " "), value)
    app.click("Get")


def combine_many_sources(app):
    get_pages_from(app, "checkwiki", Number_of_the_error="16")
    app.text("2 pages found, 2 new in the list.")
    app.shot("awb-lijst")
    get_pages_from(app, "links_red", Red_links="Gent")
    app.text("1 page found, 1 new")
    get_pages_from(app, "here_redirects", Links_to_a_page="Gent")
    app.text("3 pages found, 2 new")
    assert titles_in_list(app) == ["Gent", "Brugge", "Nieuwstad", "Omleiding", "Leuven"], titles_in_list(app)
    get_pages_from(app, "page_hidden", Hidden="Gent")
    app.text("1 page found, 1 new")
    assert "Categorie:Verborgen" in titles_in_list(app)
    app.fill("Also their talk pages", True)
    get_pages_from(app, "all_redirects")
    app.text("2 pages found, 1 new")
    assert "Overleg:Gent" in titles_in_list(app)
    app.fill("Also their talk pages", False)
    get_pages_from(app, "web", Address=MOCK + "/tabel", Pattern="<td>(.*?)</td>")
    app.text("2 pages found, 0 new")


def collect_from_a_search_window(app):
    app.select("select", "websearch")
    time.sleep(0.3)
    app.fill("Search for", "mooiste stad")
    app.click("Open the search")
    app.text("The search is open in a separate window.")
    time.sleep(1.5)
    app.shot("awb-search")
    app.click("Add the pages from the window")
    app.text("2 pages found, 1 new")
    assert "Brugge (stad)" in titles_in_list(app), titles_in_list(app)
    app.select("select", "web")
    time.sleep(0.3)


def trim_and_sort_the_list(app):
    app.unfold()
    app.js("[...document.querySelectorAll('button')].filter(b=>b.innerText.trim()==='Keep only these').at(-1).click()")
    app.text("removed from the list.")
    assert "Overleg:Gent" not in titles_in_list(app), titles_in_list(app)
    app.unfold()
    app.click("Replace redirects by")
    app.text("1 page replaced in the list.")
    assert "Omleiding" not in titles_in_list(app) and titles_in_list(app).count("Gent") == 1, titles_in_list(app)
    app.fill("One per line", "Gent\nNieuwstad\nBrugge")
    app.js("[...document.querySelectorAll('button')].filter(b=>b.innerText.trim()==='Keep only these')[0].click()")
    app.text("3 pages compared")
    assert sorted(titles_in_list(app)) == ["Brugge", "Gent", "Nieuwstad"], titles_in_list(app)
    app.js("document.querySelector('[aria-label=\"Move Gent to the end\"]').click()")
    time.sleep(0.6)
    assert titles_in_list(app)[-1] == "Gent", titles_in_list(app)
    app.unfold()
    app.click("Refresh these pages")
    app.text("3 pages refreshed.")
    assert app.last_edit()["purge"].split("|")[-1] == "Gent"
    app.shot("awb-lijst2")


def write_rules_around_a_program(app):
    """A program first, then rules, a sort key in a category, and a rule at the very end. The page that does not
    exist is created.
    """
    script = os.path.join(app.data_folder, "taal.py")
    open(script, "w", encoding="utf-8").write(
        "import sys\nt=sys.stdin.read()\nif 'Brugge' in t: print('skip: geen Brugge', "
        "file=sys.stderr)\nprint(t.replace('Gent','Gent (é)',1))\nprint('summary: accent', "
        "file=sys.stderr)\n"
    )
    app.click("2. Edits")
    app.unfold()
    app.click("Add rule")
    app.fill("Find, rule 1", "AF")
    app.fill("Replace with, rule 1", "%%pagename%% klaar")
    app.click("More")
    app.fill("After the other steps, rule 1", True)
    app.fill("Program or script", sys.executable)
    app.fill("Arguments", f'"{script}" "%%title%%"')
    app.fill("Text at the end", "AF")
    app.fill("Put the text at the end before", True)
    app.fill("Add, one per line", "Plaats|%%key%%")
    app.fill("Pages that do not exist", "too")
    app.shot("awb-regels")
    app.fill("Page title", "Preview")
    app.fill("Example text", "Gent.")
    app.click("Try out")
    app.text("accent")
    app.text("Preview klaar")
    app.click("Save")
    app.text("Task saved.")


def publish_a_new_page(app):
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("3 pages processed, 2 with changes")
    status_by_title = dict(app.db("select title,status||':'||reason from page"))
    assert "geen Brugge" in status_by_title["Brugge"], status_by_title
    text_by_title = dict(app.db("select title,updated from page"))
    print(text_by_title)
    assert (
        text_by_title["Nieuwstad"] == "Nieuwstad klaar\n\n[[Categorie:Plaats|Nieuwstad]]"
        and "Gent (é)" in text_by_title["Gent"]
        and "Gent klaar" in text_by_title["Gent"]
        and "AF" not in text_by_title["Gent"]
    ), text_by_title
    app.click("Approve and publish")
    app.text("Nieuwstad: published.")
    assert app.last_edit()["title"] == "Nieuwstad"


def watch_and_move_a_page(app):
    """The page itself: its history in the app, watch it and move it."""
    app.wait("document.querySelector('main section h2')?.innerText==='Gent'", "Gent")
    app.click("History")
    app.text("An")
    app.click("History")
    app.click("Watch")
    app.text("added to your watchlist.")
    assert app.last_edit() == {"action": "watch", "titles": "Gent"}, app.last_edit()
    app.click("Move, delete or protect")
    app.fill("New title", "Gent (stad)")
    app.fill("Reason for the log", "duidelijker")
    app.shot("awb-verplaatsen")
    app.click("Carry out")
    edit_count = len(app.edits())
    app.click("Yes, move this page")
    app.text("Gent: moved to Gent (stad).")
    assert app.edits()[edit_count] == {
        "action": "move",
        "from": "Gent",
        "to": "Gent (stad)",
        "reason": "duidelijker",
        "movetalk": "1",
    }, app.edits()[edit_count]


def apply_the_rules_again(app):
    app.click("Edit")
    app.fill("New text of the page", "Een AF.\n[[Gebruiker:X]]")
    app.click("Apply the rules again")
    app.text("The rules changed your text.")
    assert "Een Gent klaar." in app.editor_text()
    app.click("Check text")
    app.text("This link leads to a user page.")
    app.shot("awb-tekst")


def run_a_module_of_awb():
    """A module of AWB comes in with the file, but does not run before you turn it on."""
    if WINDOWS:
        app = App(begin=None)
        app.pick("Tasks")
        app.new_task()
        app.add_pages("Gent")
        app.text("1 page in this task")
        app.click("2. Edits")
        module_code = (
            "public string ProcessArticle(string ArticleText, string ArticleTitle, "
            "int wikiNamespace, out string Summary, out bool Skip)\n{ Skip = false;"
            ' Summary = "per module";\nreturn ArticleText.Replace("definitif", '
            '"definitief"); }'
        )
        app.upload(
            "input[accept*=xml]",
            "a.xml",
            "<AutoWikiBrowserPreferences><Module><Enabled>true</Enabled><Code>"
            + module_code
            + "</Code></Module></AutoWikiBrowserPreferences>",
        )
        app.text("The file has a module with program code.")
        app.unfold()
        app.fill("Example text", "definitif")
        app.click("Try out")
        time.sleep(1)
        assert "per module" not in app.js("return document.querySelector('.form').innerText")
        app.fill("Run this module on every page", True)
        app.click("Try out")
        app.text("per module")
        app.js("document.querySelector('.form').scrollIntoView()")
        app.shot("awb-module")
        app.fill("Name", "Mijn module")
        app.click("Save")
        app.text("Task saved.")
        # started for one task, with its proposals
        time.sleep(0.6)
        app.restart("--task", "mijn module", "--start")
        app.text("Approve (test)", timeout=40)
        assert "definitief" in app.db("select updated from page")[0][0] and app.edits() == []
        app.close()


def change_nothing_in_test_mode():
    """In test mode a page action does nothing."""
    app = App(begin="Edit a single page", testmode=True)
    app.open_page("Gent")
    app.text("Move, delete or protect")
    app.click("Move, delete or protect")
    app.fill("Action", "delete")
    app.fill("Reason for the log", "x")
    app.click("Carry out")
    app.click("Yes, delete this page")
    app.text("test mode is on, so nothing was changed")
    assert app.edits() == []
    app.close()


def plugins():
    """What the plug-ins of AWB did: a table of your own, a spelling list as a source, links to a site, and a
    template on talk pages."""
    app = App(testmode=False)
    app.new_task()
    app.fill("Source", "table")
    upload_a_table(app)
    fill_a_template_from_the_table(app)
    use_a_spelling_list_as_source(app)
    take_over_plugin_settings(app)
    app.close()


def plugin_setting(name, value):
    """One setting of a plug-in, as AutoWikiBrowser writes it in its file."""
    return f"<anyType><Name>{name}</Name><Setting>{value}</Setting></anyType>"


def upload_a_table(app):
    app.upload(
        'input[accept^=".csv"]',
        "a.csv",
        'Titel;Inwoners;Opmerking\nGent;265.086;"a; ""b"""\nBrugge;;\n;1;\n',
    )
    app.text("3 rows")
    app.text("%%csv:inwoners%%")
    app.shot("pl1-table")
    app.click("Get list")
    app.text("1 row without a usable page")
    app.text("2 pages in this task")
    print(app.db("select title,problem_note,source_row from page"))


def fill_a_template_from_the_table(app):
    app.click("2. Edits")
    app.click("Add template action")
    app.fill("Template action 1", "add")
    app.fill("Template 1", "Infobox stad")
    app.fill("Value 1", "inwoners=%%csv:inwoners%%")
    app.fill("Remove links to these sites", "https://127.0.0.1/")
    app.shot("pl2-edits")
    app.click("Save")
    app.text("Task saved.")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("2 pages processed, 1 with")
    app.shot("pl3-review")
    text = app.db("select updated from page where title='Gent'")[0][0]
    print(text)
    assert (
        text.startswith("{{Infobox stad|inwoners=265.086}}\n'''Gent")
        and "127.0.0.1" not in text
        and "<ref>" not in text
    )
    app.text("template Infobox stad added")
    app.click("Approve and publish")
    app.text("Gent: published.")
    edit = app.last_edit()
    print(edit["summary"])
    assert (
        "sjabloon Infobox stad toegevoegd" in edit["summary"] and "links naar 127.0.0.1 verwijderd" in edit["summary"]
    )


def use_a_spelling_list_as_source(app):
    """Pages with words from the spelling list."""
    app.new_tab("Tasks")
    app.new_task()
    app.fill("Source", "typos")
    app.fill("Wiki page with <Typo>", "Gebruiker:T/Typo")
    app.click("Get")
    app.text("2 pages found, 2 new")
    app.shot("pl4-typos")


def take_over_plugin_settings(app):
    """Settings of Delinker come along, those of another plug-in are named."""
    app.click("2. Edits")
    app.upload(
        "input[accept*=xml]",
        "a.xml",
        "<AutoWikiBrowserPreferences><Plugin><PluginPrefs><Name>Delinker</Name><PluginSettings>"
        + plugin_setting("Enabled", "true")
        + plugin_setting("Link", "spam.example")
        + "</PluginSettings></PluginPrefs><PluginPrefs><Name>TheTemplator</Name><PluginSettings>"
        + plugin_setting("enabled", "true")
        + "</PluginSettings></PluginPrefs></Plugin></AutoWikiBrowserPreferences>",
    )
    app.text("Settings of these plug-ins were not taken over: TheTemplator.")
    assert app.js("return [...document.querySelectorAll('textarea')].some(t=>t.value==='spam.example')")


def classes():
    """The class of an article for the templates on its talk page: from the page itself, from other templates, or
    an estimate that you have to check."""
    app = App(begin=None, testmode=False)
    app.text("What do you want to do?")
    app.fill("Wiki for this tab", "+")
    app.fill("Language code or address", "en")
    app.click("Choose")
    app.wait("document.querySelector('header .mode').title.includes('en.wikipedia.org')", "wiki of the tab")
    app.pick("Tasks")
    app.new_task()
    app.unfold()
    app.fill("One per line, also as [[link]] or URL", "Talk:Small\nTalk:Grown\nTalk:Shelled\nTalk:Rated")
    app.click("Add")
    app.text("4 pages in this task")
    app.click("2. Edits")
    app.unfold()
    app.click("Add template action")
    app.fill("Template action 1", "add")
    app.fill("Template 1", "WikiProject Food")
    app.fill("Value 1", "class=%%class:estimate%%|importance=low")
    app.shot("kl1-edits")
    app.click("Save")
    app.text("Task saved.")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("4 pages processed, 4 with")
    app.shot("kl2-review")
    results = {t: (u, n) for t, u, n in app.db("select title,updated,notes from page")}
    print(results)
    assert (
        rated("class=Stub|") in results["Talk:Small"][0]
        and rated("class=Start|") in results["Talk:Rated"][0]
        and rated("class=C|") in results["Talk:Grown"][0]
        and rated("") in results["Talk:Shelled"][0]
    ), results
    # only the estimate asks for a check, so that page is never saved automatically
    assert {t for t, (u, n) in results.items() if n != "[]"} == {"Talk:Grown"}, results
    app.js("[...document.querySelectorAll('button')].find(b=>b.innerText.includes('Talk:Grown')).click()")
    app.text("The class C is an estimate by a model of Wikimedia. Check it.")
    app.shot("kl3-estimate")
    app.close()


def rated(rating):
    """The template as it comes on the talk page."""
    return "{{WikiProject Food|" + rating + "importance=low}}"
