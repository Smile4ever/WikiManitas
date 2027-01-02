"""Wikidata, Quarry and templates."""

import json

from screens.app import App
from screens.environment import mock


def data():
    """Template help, Wikidata and Quarry."""
    app = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x")
    fill_a_template(app)
    update_a_template(app)
    insert_a_link_from_wikidata(app)
    make_a_list_from_wikidata(app)
    make_a_list_from_quarry(app)
    combine_two_tables(app)
    write_a_query(app)
    run_the_query(app)
    run_a_query_again(app)
    put_the_data_in_a_template(app)
    improve_labels_and_descriptions(app)
    revert_on_wikidata(app)
    app.close()


def page_text(app):
    return app.js("return document.querySelector('[aria-label=\"New text of the page\"]').value")


def fill_a_template(app):
    app.open_page("Gent")
    app.wait_for_editor()
    app.js("const t=document.querySelector('textarea.mono');t.focus();t.setSelectionRange(0,0)")
    app.click("Template")
    app.fill("Template", "Infobox")
    app.click("Infobox plaats")
    app.text("Gegevens over een plaats")
    app.text("required")
    app.text("Still to fill in: Naam")
    app.click("Suggestions from Wikidata")
    app.click("inwonertal: 265.086 (1 januari 2024)")
    app.click("land: België")
    app.fill("naam", "Gent")
    app.shot("q1-sjabloon")
    assert not app.js("return !!document.querySelector('[aria-label=burgemeester]')")
    app.click("All 5 parameters")
    app.wait("!!document.querySelector('[aria-label=burgemeester]')", "every")
    app.click("Insert template")
    text = page_text(app)
    print(text[:90])
    assert text.startswith("{{Infobox plaats\n| naam = Gent\n| land = België\n| inwoners = 265.086\n}}'''Gent")


def update_a_template(app):
    app.js("const t=document.querySelector('textarea.mono');t.focus();t.setSelectionRange(25,25)")
    app.click("Template")
    app.wait("document.querySelector('[aria-label=naam]')?.value==='Gent'", "existing")
    app.fill("naam", "Gent (stad)")
    app.click("Update template")
    app.wait(
        "document.querySelector('textarea.mono').value.includes('| naam = Gent (stad)\\n| land = België')",
        "updated template",
    )


def insert_a_link_from_wikidata(app):
    app.click("Wikidata")
    app.text("inwonertal")
    app.shot("q2-wikidata")
    app.click("België")
    assert "[[België]]" in page_text(app)


def make_a_list_from_wikidata(app):
    """List from Wikidata, with its data in a template."""
    app.new_tab("Tasks")
    app.new_task()
    app.fill("Source", "wikidata")
    app.fill("Conditions or SPARQL", "P31=Q515; P18=")
    app.click("Get")
    app.text("2 pages found, 2 new")
    app.text("Damme (stad)")
    app.fill("Source", "quarry")
    app.fill("Address or number", "99")
    app.click("View result")
    app.text("still running on Quarry")


def make_a_list_from_quarry(app):
    """An address in the wrong form moves to the right one."""
    app.fill("Source", "problemlist")
    app.fill("Wiki page with the list", "https://quarry.wmcloud.org/query/1234")
    app.wait("[...document.querySelectorAll('button')].some(b=>b.textContent==='View result')", "form for Quarry")
    app.click("View result")
    app.text("Steden met weinig links")
    app.text("This query is about dewiki")
    app.text("days old")
    app.text("%%quarry:aantal_links%%")
    app.click("Get list")
    app.text("2 pages on the problem list, 1 new")
    app.text("Gent: aantal_links: 3; aantal_links: 8")
    app.shot("q3-quarry")


def combine_two_tables(app):
    """Another table without page_title only narrows the list."""
    app.fill("Table", "1")
    app.fill("Column with the page", "artikelnaam")
    app.fill("What to do with the results", "keep")
    app.click("Get list")
    app.text("1 page compared, 2 removed from the list.")
    app.fill("Table", "0")
    app.fill("What to do with the results", "add")
    app.click("Get list")
    app.text("2 pages on the problem list, 1 new")


def write_a_query(app):
    app.js("document.querySelector('details').open=true")
    app.fill("Articles in the category", "Categorie:Plaats in België")
    app.fill("Which articles", "short")
    app.click("Make query")
    app.text("filled in for nlwiki_p")
    assert "p.page_len < 1500" in app.js("return document.querySelector('details textarea.mono').value")
    app.shot("q3b-query")


def run_the_query(app):
    """Running it: Quarry's own window, filled in by the app. The page in the simulated server logs in and clicks
    as the user.
    """
    app.click("Run on Quarry")
    app.text('Click "Submit Query" in Quarry\'s window')
    assert not mock("/quarry-log"), "the app may not run it itself"
    app.text("Query 77")
    runs = mock("/quarry-log")
    assert len(runs) == 1 and runs[0]["db"] == "nlwiki_p" and "p.page_len < 1500" in runs[0]["text"], runs
    app.shot("q3c-run")
    app.fill("What to do with the results", "keep")
    app.click("Get list")
    app.text("1 page compared, 1 removed from the list.")


def run_a_query_again(app):
    """Someone else's query is not run; your own is run again."""
    app.js("document.querySelector('details').open=false")
    app.fill("Address or number", "1234")
    app.click("View result")
    app.text("Steden met weinig links")
    app.click("Run again on Quarry")
    app.text("Submit Query")
    app.wait(
        "!document.body.innerText.includes('Submit Query')&&document.body.innerText"
        ".includes('Steden met weinig links')",
        "result after running again",
    )
    runs = mock("/quarry-log")
    assert len(runs) == 2 and runs[1]["id"] == 1234 and runs[1]["text"] == "SELECT 1", runs
    app.fill("Address or number", "55")
    app.click("View result")
    app.text("Steden met weinig links")
    app.click("Run again on Quarry")
    app.text("belongs to someone else")
    assert len(mock("/quarry-log")) == 2
    app.fill("Address or number", "1234")
    app.click("View result")
    app.text("Steden met weinig links")
    app.fill("What to do with the results", "add")
    app.click("Get list")
    app.text("2 pages on the problem list, 1 new")


def put_the_data_in_a_template(app):
    app.click("2. Edits")
    app.click("Add template action")
    app.fill("Template 1", "X")
    app.fill("Parameter 1", "inwoners")
    app.fill("Value 1", "%%wikidata:P1082%%")
    app.fill("Text at the end", "Land: %%wikidata:P17%%, %%quarry:aantal_links%% links")
    app.click("Save")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.text("2 pages processed, 1 with")
    app.text("Land: [[België]], 3 links")


def improve_labels_and_descriptions(app):
    """Labels, descriptions and links to articles."""
    app.new_tab("Wikidata")
    app.fill("Articles, one", "Gent\nDamme\nNergens")
    app.click("Check on Wikidata")
    app.text("3 pages checked: 2 without item, 0 without a label, 1 without a description.")
    app.click("AI description for 1")
    app.text("1 description suggested", timeout=60)
    app.shot("q4-labels")
    app.js(
        "const i=document.querySelector('input[aria-label=\"Description of Gent\"]');i.focus();i"
        ".dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))"
    )
    app.text("Q100: saved on Wikidata.")
    edit = app.last_edit()
    print(edit)
    assert (
        edit["baserevid"] == "1000"
        and edit["summary"]
        and json.loads(edit["data"])
        == {"descriptions": {"nl": {"language": "nl", "value": "stad in Oost-Vlaanderen, België"}}}
    )
    app.click("Find item")
    app.click("Link")
    app.text("Q200: saved")
    assert json.loads(app.last_edit()["data"])["sitelinks"]["nlwiki"]["title"] == "Damme"


def revert_on_wikidata(app):
    app.new_tab("Log")
    app.text("Dutch description: stad")
    edit_count = len(app.edits())
    app.click("Revert")
    app.click("Yes, revert")
    app.text("reverted")
    edit = app.last_edit()
    print(edit)
    assert (
        len(app.edits()) == edit_count + 1
        and edit["action"] == "edit"
        and edit["title"] in ("Q100", "Q200")
        and edit["undo"] == "1001"
    )


def statements():
    """Infobox and Wikidata side by side, and adding a statement with a source."""
    app = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x")
    app.open_page("Gent")
    app.wait_for_editor()
    app.js(
        "const t=document.querySelector('textarea.mono');"
        't.value="{{Infobox plaats\\n| naam = Gent\\n| land = [[België]]\\n'
        "| inwoners = 270.000<ref>{{Citeer web|url=https://bron.be/a|titel=Bron A}}</ref>\\n}}\\n"
        "\"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))"
    )
    compare_with_the_infobox(app)
    add_a_statement_from_the_article(app)
    take_a_value_over_in_the_article(app)
    compare_from_the_list(app)
    make_a_new_item(app)
    app.new_tab("Log")
    app.text("new item for Damme")
    app.close()


def compare_with_the_infobox(app):
    app.click("Wikidata")
    app.text("Source: stad.gent")
    app.text("1 januari 2024.")
    app.shot("u1-gegevens")
    app.click("Compare with the infobox")
    app.text("Different")
    app.text("Same: 1.")
    app.text("Only on Wikidata")
    app.shot("u2-vergelijken")


def add_a_statement_from_the_article(app):
    """From the article to Wikidata: first the warning, only then the second value."""
    edit_count = len(app.edits())
    app.click("Add to Wikidata")
    app.text("Add statement to Q100")
    app.text("https://bron.be/a")
    app.fill("Valid on", "1 januari 2025")
    app.shot("u3-uitspraak")
    app.js(
        "[...document.querySelectorAll('.statement button')].find(b=>b.innerText.trim()==='Add to Wikidata').click()"
    )
    app.text("There is already another value: 265086 (2024-01-01)")
    assert len(app.edits()) == edit_count
    app.shot("u4-botst")
    app.js("document.querySelector('.statement input[type=checkbox]').click()")
    app.click("Add anyway")
    app.text("Q100: saved on Wikidata.")
    edit = app.last_edit()
    old_claim, new_claim = json.loads(edit["data"])["claims"]
    assert (
        old_claim["id"] == "Q100$1"
        and old_claim["rank"] == "normal"
        and old_claim["references"]
        and new_claim["rank"] == "preferred"
    )
    assert (
        new_claim["mainsnak"]["datavalue"]["value"] == {"amount": "+270000", "unit": "1"}
        and new_claim["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] == "+2025-01-01T00:00:00Z"
        and new_claim["references"][0]["snaks"]["P854"][0]["datavalue"]["value"] == "https://bron.be/a"
    )
    app.text("Same: 2.")


def take_a_value_over_in_the_article(app):
    """From Wikidata to the article."""
    app.js(
        "[...document.querySelectorAll('tr')].find(r=>r.innerText.startsWith('burgemeester'))"
        ".querySelector('button').click()"
    )
    app.wait(
        "document.querySelector('[aria-label=\"New text of the page\"]').value.includes('burgemeester = Mathias')",
        "accepted",
    )
    print(page_text(app)[:220])
    assert "Bron A" in page_text(app)


def compare_from_the_list(app):
    """From the list straight to the comparison."""
    app.new_tab("Wikidata")
    app.fill("Articles, one", "Brugge\nGent")
    app.click("Check on Wikidata")
    app.click("Compare infobox")
    app.text("Same: 3.")
    app.shot("u6-uit-lijst")
    app.click("Wikidata")


def make_a_new_item(app):
    """New item: not possible without saying what it is."""
    edit_count = len(app.edits())
    app.new_tab("Wikidata")
    app.fill("Articles, one", "Damme")
    app.click("Check on Wikidata")
    app.click("Find item")
    app.text("The new item is a")
    assert app.js(
        "return [...document.querySelectorAll('button')]"
        ".find(b=>b.innerText.trim().startsWith('Create new item')).disabled"
    )
    app.fill("The new item is a", "human")
    app.click("human")
    app.shot("u5-nieuw-item")
    app.click("Create new item")
    app.click("Create new item")
    assert len(app.edits()) == edit_count, "a double click makes nothing"
    app.click("Yes, does not exist")
    app.text("Q300: new item")
    item = json.loads(app.last_edit()["data"])
    print(item)
    assert item["claims"][0]["mainsnak"]["datavalue"]["value"]["id"] == "Q5"


def items():
    """A whole item of Wikidata: names, statements and pages on wikis."""
    app = App(begin=None, testmode=False, mainuser="Hoofd@x")
    app.open_page("https://www.wikidata.org/wiki/Q100")
    app.text("population")
    app.text("Preferred")
    app.text("Sources (1)")
    assert "Ghent" in app.tabs(), app.tabs()
    app.shot("w1-item")
    assert field_value(app, "Also known as (nl)") == "Arteveldestad" and field_value(app, "Label (en)") == "Ghent"
    change_the_names(app)
    change_a_statement(app)
    add_a_statement_with_a_source(app)
    remove_a_statement(app)
    link_a_page_on_a_wiki(app)
    change_another_item(app)
    app.close()
    change_nothing_in_test_mode()


def sent_data(app):
    """What the app last sent to Wikidata."""
    return json.loads(app.last_edit()["data"])


def field_value(app, label):
    return app.js("return document.querySelector('[aria-label=' + JSON.stringify(arguments[0]) + ']').value", label)


def change_the_names(app):
    """Names: only what changed goes to Wikidata, and it stays when you switch tabs."""
    app.fill("Also known as (nl)", "Arteveldestad | Gand")
    app.click("+")
    app.tab("Ghent")
    app.wait("!!document.querySelector('[aria-label=\"Also known as (nl)\"]')", "back")
    assert field_value(app, "Also known as (nl)") == "Arteveldestad | Gand"
    app.click("Save")
    app.text("Q100: saved on Wikidata.")
    assert sent_data(app) == {
        "aliases": {"nl": [{"language": "nl", "value": "Arteveldestad"}, {"language": "nl", "value": "Gand"}]}
    }, sent_data(app)


def change_a_statement(app):
    """A statement: a new amount, the date and the source go back as they were."""
    label = app.js(
        "return [...document.querySelectorAll('button[aria-label^=\"Edit population\"]')][0].getAttribute('aria-label')"
    )
    print(label)
    app.js("document.querySelector('button[aria-label^=\"Edit population\"]').click()")
    app.text("Add qualifier")
    app.fill("population", "270.000")
    app.click("Save")
    app.text("Does 270.000 have thousands or decimals")
    app.fill("population", "270000")
    app.shot("w2-statement")
    app.click("Save")
    app.wait("!document.body.innerText.includes('Add qualifier')", "saved")
    claim = sent_data(app)["claims"][0]
    print(claim)
    assert (
        claim["id"] == "Q100$1"
        and claim["rank"] == "preferred"
        and claim["mainsnak"]["datavalue"]["value"] == {"amount": "+270000", "unit": "1"}
        and claim["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] == "+2024-01-01T00:00:00Z"
        and claim["references"][0]["snaks"]["P1476"][0]["datavalue"]["value"]["text"] == "Gent in cijfers"
    )


def add_a_statement_with_a_source(app):
    """A new value needs a source."""
    edit_count = len(app.edits())
    app.click("Add statement")
    app.fill("Property", "inwoner")
    app.click("inwonertal")
    app.text("Rank")
    app.fill("population", "12")
    app.click("Save")
    app.text("Give a source.")
    assert len(app.edits()) == edit_count
    app.click("Add source")
    app.text("Source 1")
    app.fill("reference URL", "https://nl.wikipedia.org/wiki/Gent")
    app.click("Save")
    app.text("are not sources")
    app.fill("reference URL", "https://stad.gent/x")
    app.click("Save")
    app.wait("!document.body.innerText.includes('Add qualifier')", "added")
    claim = sent_data(app)["claims"][0]
    assert (
        "id" not in claim
        and claim["references"][0]["snaks-order"] == ["P854", "P813"]
        and claim["references"][0]["snaks"]["P813"][0]["datavalue"]["value"]["precision"] == 11
    ), claim


def remove_a_statement(app):
    """Removing asks first."""
    app.js(
        "[...[...document.querySelectorAll('.claim')].find(c=>c.innerText.includes('Mathias'))"
        ".querySelectorAll('button')].find(b=>b.innerText.trim()==='Remove').click()"
    )
    app.click("Yes, remove")
    app.wait("!document.body.innerText.includes('Mathias')", "removed")
    assert sent_data(app) == {"claims": [{"id": "Q100$P6-0", "remove": ""}]}


def link_a_page_on_a_wiki(app):
    """A page on a wiki."""
    app.unfold()
    app.click("Add page")
    app.fill("Wiki", "dewiki")
    app.fill("Title of the page", "Gent")
    app.js("[...document.querySelectorAll('form.line button')].find(b=>b.innerText.trim()==='Save').click()")
    app.wait("[...document.querySelectorAll('.links th')].some(x=>x.innerText==='dewiki')", "link")
    assert sent_data(app)["sitelinks"] == {"dewiki": {"site": "dewiki", "title": "Gent"}}
    app.shot("w3-links")


def change_another_item(app):
    """To another item."""
    app.click("Belgium")
    app.wait("document.querySelector('h2').innerText==='Belgium'", "other item")
    edit_count = len(app.edits())
    app.fill("Label (en)", "Kingdom of Belgium")
    app.click("Save")
    app.text("Q31: saved")
    assert len(app.edits()) == edit_count + 1


def change_nothing_in_test_mode():
    app = App(begin="Wikidata", testmode=True)
    app.fill("Open an item", "Damme")
    app.click("Damme")
    app.wait(
        "document.querySelector('h2')?.innerText==='Damme'||document.querySelector('h2')?.innerText==='Q200'", "item"
    )
    app.fill("Label (en)", "Damme!")
    app.click("Save (test)")
    app.text("Test mode: Q200 was not changed.")
    assert (
        app.edits() == [] and app.js("return document.querySelector('[aria-label=\"Label (en)\"]').value") == "Damme!"
    )
    app.close()


def software():
    """New versions of software from Tweakers: the day of release from GitHub, and one edit that replaces the old
    version."""
    app = App(begin="Wikidata", testmode=False, mainuser="Hoofd@x")
    app.click("Software versions")
    app.click("Find new versions")
    app.text("Newer than on Wikidata (1)")
    app.text("No item with a version found (1)")
    app.text("Nothing to add (1)")
    app.shot("v1-versions")
    app.text("Day found at qBittorrent v5.3.2")
    assert app.js("return document.querySelector('input[type=date]').value") == "2026-12-24"
    assert app.edits() == []
    app.shot("v2-day")
    replace_the_old_version(app)
    choose_an_item_yourself(app)
    look_every_day()


def replace_the_old_version(app):
    app.click("Save")
    app.text("Q600: saved on Wikidata.")
    edit = app.last_edit()
    old_claim, new_claim = json.loads(edit["data"])["claims"]
    print(new_claim)
    assert (
        edit["id"] == "Q600"
        and old_claim["id"]
        and old_claim["rank"] == "normal"
        and old_claim["mainsnak"]["datavalue"]["value"] == "5.3.1"
    )
    assert (
        new_claim["rank"] == "preferred"
        and new_claim["mainsnak"]["datavalue"]["value"] == "5.3.2"
        and new_claim["qualifiers"]["P577"][0]["datavalue"]["value"]["time"] == "+2026-12-24T00:00:00Z"
        and new_claim["qualifiers"]["P548"][0]["datavalue"]["value"]["id"] == "Q2804309"
    )
    assert [r["snaks"]["P854"][0]["datavalue"]["value"] for r in new_claim["references"]] == [
        "https://github.com/qbittorrent/qBittorrent/releases/tag/release-5.3.2",
        "https://tweakers.net/downloads/1/x.html",
    ]
    app.text("Newer than on Wikidata (0)")


def choose_an_item_yourself(app):
    """An item you choose yourself is remembered, and gets its first version."""
    app.click("Choose item")
    app.click("Damme")
    app.text("No version on Wikidata yet")
    assert app.db("select value from setting where key='software:damme'") == [("Q200",)]
    app.close()


def look_every_day():
    """Every day by itself: the start screen says what waits, and nothing was saved."""
    app = App(begin=None, versions_daily=True)
    app.text("New: 1")
    assert app.edits() == []
    app.shot("v3-start")
    app.js(
        "[...document.querySelectorAll('.work li button')].find(b=>b.innerText.startsWith('Software versions')).click()"
    )
    app.text("Day found at qBittorrent v5.3.2")
    app.text("Last looked:")
    assert app.js("return document.querySelector('input[type=date]').value") == "2026-12-24"
    app.close()
