"""Writing, translating and assessing articles."""

import json
import time

from screens.app import App
from screens.environment import MOCK, mock

ARTICLE_TEXT = "[aria-label='Article text']"


def fresh_article():
    """A new article with the AI: from sources to the article space."""
    app = App(begin="New article", testmode=False, mainuser="Hoofd@x")
    find_sources(app)
    accept_a_first_version(app)
    refer_to_a_source_again(app)
    decide_later_about_a_proposal(app)
    add_a_translation(app)
    publish_in_the_sandbox(app)
    publish_as_an_article(app)
    publish_on_another_page(app)
    take_a_new_title(app)
    app.close()


def article_text(app):
    return app.js("return document.querySelector(arguments[0]).value", ARTICLE_TEXT)


def find_sources(app):
    app.fill("What is it about", "testtram")
    app.click("Start with AI chat")
    app.text("Find reliable sources")
    app.shot("z1-begin")
    app.click("Find reliable sources")
    app.text("Ik vond een jaarverslag.", timeout=60)


def accept_a_first_version(app):
    app.click("Add as source")
    app.text("Source 1 added.")
    app.text("Added")
    app.fill("Message to the AI", "Schrijf een eerste versie.")
    app.click("Send")
    app.text("AI proposal", timeout=60)
    for warning in [
        "Numbers that are in none of the sources: 1887",
        "so no link: Nergenshuizen",
        "wrote its own footnotes",
        "an unknown source",
    ]:
        app.text(warning)
    app.shot("z2-voorstel")
    app.click("Accept")
    app.wait('document.querySelector("' + ARTICLE_TEXT + '")?.value.length>50', "text")
    text = article_text(app)
    print(text)
    assert (
        text.startswith("'''Testtram''' is een")
        and '<ref name="bron1">{{Citeer web |url=' + MOCK + "/bron |titel=Jaarverslag 2025 |bezochtdatum=" in text
        and '<ref name="bron1" />' in text
        and "invented" not in text
        and "[[Nergenshuizen" not in text
        and "{{Appendix" in text
    )


def refer_to_a_source_again(app):
    """Write on, with a footnote at the cursor."""
    app.click("Sources (1)")
    app.js(
        "const t=document.querySelector(arguments[0]);const i=t.value.indexOf(' Het present');"
        "t.focus();t.setSelectionRange(i,i)",
        ARTICLE_TEXT,
    )
    app.click("Refer to this")
    app.wait('document.querySelector("' + ARTICLE_TEXT + "\").value.split('bron1').length-2===2", "a second reference")


def decide_later_about_a_proposal(app):
    app.click("AI chat")
    app.fill("Message to the AI", "Maak het korter.")
    app.click("Send")
    app.text("vormt een", timeout=60)
    app.click("Decide later")
    app.js(
        "const t=document.querySelector(arguments[0]);t.value+='\\nMijn zin.';t"
        ".dispatchEvent(new Event('input',{bubbles:true}))",
        ARTICLE_TEXT,
    )
    app.click("View proposal")
    app.click("Accept")
    app.text("my later changes are lost")
    app.click("Do not accept")
    app.wait('document.querySelector("' + ARTICLE_TEXT + "\")?.value.includes('Mijn zin.')", "your own text")


def add_a_translation(app):
    app.click("Translation")
    app.fill("Address or title of an", "https://en.wikipedia.org/wiki/Example_tram")
    app.click("Start translation")
    app.text("0 of 2 sections checked")
    app.fill("Translation of History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd.")
    app.js("document.querySelectorAll('article input[type=checkbox]')[1].click()")
    app.text("1 of 2 sections")
    app.click("Put checked sections")
    app.text("1 section added to the article.")
    text = article_text(app)
    print(text)
    assert (
        text.index("Geschiedenis")
        < text.index("{{Appendix")
        < text.index("Bronvermelding anderstalige Wikipedia|taal=en")
        and text.rstrip().endswith("[[Categorie:Tram]]")
        and "Mijn zin." in text
    )


def publish_in_the_sandbox(app):
    app.shot("z3-samen")
    app.click("Publish")
    app.text("Gebruiker:Hoofd/Testtram: published.")
    edit = app.last_edit()
    print(edit["summary"])
    assert (
        "[[:Categorie:Tram]]" in edit["text"]
        and "deels vertaald vanaf [[:en:Example tram]]" in edit["summary"]
        and "nog niet volledig nagekeken" in edit["summary"]
    )


def publish_as_an_article(app):
    """The sandbox version becomes an article."""
    # After publishing, the app reads the article again; a tick from before that would be gone.
    time.sleep(1)
    app.fill("Whole text checked", True)
    app.select_number("footer select", 1)
    time.sleep(0.3)
    app.click("Publish")
    app.wait("document.querySelector('[role=status]').innerText.startsWith('Testtram: published')", "article")
    assert app.last_edit()["title"] == "Testtram" and ", volledig nagekeken" in app.last_edit()["summary"]


def publish_on_another_page(app):
    """Any other page, by its full title: the categories become links there, and it does not have to be checked."""
    app.fill("Whole text checked", False)
    app.select_number("footer select", 2)
    app.wait(
        "[...document.querySelectorAll('footer input')].some(x=>x.value==='Gebruiker:Hoofd/Testtram')",
        "the sandbox as an example",
    )
    app.fill("Page title", "Gebruiker:Ander/Tramlijn")
    app.text("Becomes Gebruiker:Ander/Tramlijn")
    app.click("Publish")
    app.text("Gebruiker:Ander/Tramlijn: published.")
    assert app.last_edit()["title"] == "Gebruiker:Ander/Tramlijn" and "[[Categorie:" not in app.last_edit()["text"]


def take_a_new_title(app):
    """The AI gives another title, and what was published moves along after a click."""
    app.click("AI chat")
    app.fill("Message to the AI", "Andere titel.")
    app.click("Send")
    app.text("New title: Nieuwe naam", timeout=60)
    app.click("Use this title")
    app.wait("document.querySelector('[aria-label=\"Article title\"]').value==='Nieuwe naam'", "title")
    app.text("Published as Gebruiker:Hoofd/Testtram")
    app.shot("z4-titel")
    app.click("Move to the new title")
    app.click("Yes, move this page")
    app.text("Gebruiker:Hoofd/Testtram: moved to Gebruiker:Hoofd/Nieuwe naam.")
    move = app.last_edit()
    assert (move["from"], move["to"]) == ("Gebruiker:Hoofd/Testtram", "Gebruiker:Hoofd/Nieuwe naam"), move


def translating():
    """An article from another wiki, translated section by section."""
    app = App(begin="New article", testmode=False, mainuser="Hoofd@x")
    app.click("Separate translations")
    app.text("Translate article")
    app.js(
        "[...document.querySelectorAll('.tab')].find(x=>x.innerText.trim().startsWith('New article'))"
        ".querySelector('.close').click()"
    )
    time.sleep(0.3)
    get_the_source(app)
    draft_with_the_ai(app)
    publish_an_unfinished_translation(app)
    finish_the_translation(app)
    keep_the_translation_across_tabs(app)
    publish_the_translation(app)
    app.close()


def translation_of(app, section):
    return app.js("return document.querySelector('[aria-label=\"Translation of " + section + "\"]').value")


def get_the_source(app):
    app.fill("Address or title", "https://en.wikipedia.org/wiki/Example_tram")
    app.click("Get source")
    app.text("0 of 2 sections checked")
    app.text("AI draft for 2 empty sections")
    source = app.js("return document.querySelector('[aria-label=\"Source of Introduction\"]').value")
    print(source)
    assert (
        "[[Tram|tram]] in [[Gent|Ghent]]" in source
        and "{{Citeer web |achternaam=Doe" in source
        and "bezochtdatum=2009-05-03" in source
        and "Local.png" not in source
    )
    app.js("document.querySelector('details').open=true")
    app.text("Nowhere")
    app.text("Weird")
    app.shot("x1-bron")


def draft_with_the_ai(app):
    app.click("AI draft for 2")
    app.text("2 sections translated", timeout=60)
    app.text("Numbers from the source that are missing: 1972")
    app.text("Numbers that are not in the source: 1973")
    app.text("Links that are not in the source were removed: Nergens")
    app.text("They are at the bottom of this section")
    app.shot("x2-ontwerp")
    text = translation_of(app, "Introduction")
    print(text, "|", translation_of(app, "History"))
    assert "1950.<ref>{{Citeer web" in text and "bij Nergens." in text


def publish_an_unfinished_translation(app):
    """In the sandbox it may be unfinished."""
    app.fill("Title on this wiki", "Voorbeeldtram (Gent)")
    app.click("Publish")
    app.text("Gebruiker:Hoofd/Voorbeeldtram (Gent): published.")
    edit = app.edits()[0]
    print(edit)
    assert (
        "[[:Categorie:Tram]]" in edit["text"]
        and "{{Bronvermelding anderstalige Wikipedia|taal=en|titel=Example tram|oldid=4242|datum=" in edit["text"]
        and "nog niet volledig nagekeken" in edit["summary"]
        and "[[:en:Example tram]]" in edit["summary"]
    )
    assert app.js("return [...document.querySelectorAll('footer option')][1].disabled")


def finish_the_translation(app):
    app.fill("Translation of History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd.")
    time.sleep(0.6)
    app.js("[...document.querySelectorAll('article input[type=checkbox]')].forEach(x=>x.click())")
    app.text("2 of 2 sections checked")
    time.sleep(0.6)


def keep_the_translation_across_tabs(app):
    app.new_tab("Log")
    app.text("Vertaald vanaf")
    app.tab("Voorbeeldtram")
    app.text("2 of 2 sections checked")


def publish_the_translation(app):
    app.select_number("footer select", 1)
    time.sleep(0.3)
    app.click("Publish")
    app.wait(
        "document.querySelector('[role=status]').innerText"
        ".includes('Voorbeeldtram (Gent): published.')&&!document"
        ".querySelector('[role=status]').innerText.includes('User')",
        "article",
    )
    app.shot("x3-geplaatst")
    app.text("Link on Wikidata")
    edit = app.last_edit()
    print(edit)
    assert (
        edit["title"] == "Voorbeeldtram (Gent)"
        and "\n[[Categorie:Tram]]" in edit["text"]
        and "volledig nagekeken" in edit["summary"]
        and "1972" in edit["text"]
    )


def reviewing():
    """Find points in a list of articles, bring in the AI and solve them in the editor."""
    app = App(begin="Assess and improve", testmode=False, mainuser="Hoofd@x")
    check_a_list_of_articles(app)
    leave_before_the_editor_opens(app)
    look_at_the_points(app)
    put_an_article_aside(app)
    let_the_ai_check_too(app)
    improve_an_article(app)
    point_count = see_the_point_ticked_off(app)
    publish_the_improvement(app)
    look_for_dead_links(app)
    keep_the_points_after_a_restart(app, point_count)
    app.close()


def choose_article(app, title):
    """Chooses an article in the list, and goes back to the list when the click also opened the editor."""
    row = app.js(
        "const row = [...document.querySelectorAll('nav .rowbutton')].find(b=>b.innerText.startsWith(arguments[0]));"
        "const text = row.innerText; row.click(); return text",
        title,
    )
    # Only an article with points opens. That can take a while, and would then cover the list after going back to it.
    if "Points: " in row or "Still open: " in row:
        app.wait(
            "document.querySelector('.tab[data-active=true] .name').innerText.trim().startsWith(%s)"
            % json.dumps(title),
            f"the editor with {title}",
        )
    app.tab("Assess articles")
    time.sleep(0.3)


def chosen_article(app):
    return app.js("return document.querySelector('nav [aria-current=true]').dataset.page")


def check_a_list_of_articles(app):
    app.click("Several articles")
    app.click("From a category or Quarry")
    app.fill("Add from a category", "Werk")
    app.click("Add")
    app.text("5 titles added.")
    app.fill(
        "Articles, one title per line",
        app.js("return document.querySelector('textarea').value") + "\nVoorbeeldtram\nBestaat niet",
    )
    app.click("Next")
    app.text("Articles to check: 7")
    app.click("Check")
    app.text("7 articles checked.", timeout=40)
    app.wait(
        "!!document.querySelector('aside') && !!document.querySelector('textarea.mono')",
        "the first article in the editor",
    )
    app.tab("Assess articles")


def leave_before_the_editor_opens(app):
    """Who goes to another tab while an article is still opening, stays there."""
    app.js(
        "[...document.querySelectorAll('nav .rowbutton')].find(b=>b.innerText.startsWith('Gent')).click();"
        "document.querySelector('.tab.home .name').click()"
    )
    time.sleep(2)
    assert app.js("return !!document.querySelector('.tab.home[data-active=true]')"), "the editor came in front"
    app.tab("Assess articles")


def look_at_the_points(app):
    choose_article(app, "Omleiding")
    app.text("Redirect")
    choose_article(app, "Voorbeeldtram")
    app.text('This sentence seems outdated, because of "momenteel".')
    choose_article(app, "Brugge")
    app.text("There is no image in it.")
    app.text("No other article links to this one.")


def put_an_article_aside(app):
    app.wait(
        "document.querySelector('section iframe')?.srcdoc.includes('<b>Brugge</b>')", "the article below its points"
    )
    app.click("All right")
    assert chosen_article(app) != "Brugge"
    assert app.js("return !document.querySelector('nav [data-page=Brugge]')"), "folded away"
    app.js("document.querySelector('nav .done').click()")
    time.sleep(0.2)
    choose_article(app, "Brugge")
    app.text("Undo")
    app.click("Undo")
    app.wait("!document.querySelector('li.fine')", "open again")


def let_the_ai_check_too(app):
    app.click("Have the AI check it too")
    app.text("1 point was left out", timeout=60)
    app.text("Netjes is een waardeoordeel.")
    assert "Verzonnen punt" not in app.body_text()
    app.shot("o1-punten")


def improve_an_article(app):
    app.click("Improve")
    app.wait(
        "!!document.querySelector('aside') && !!document.querySelector('textarea.mono')", "the editor with the points"
    )
    app.text("Still open: ")
    app.click("Show")
    assert (
        app.js("const t=document.querySelector('textarea.mono');return t.value.slice(t.selectionStart,t.selectionEnd)")
        == "Brugge is netjes."
    )
    app.click("AI suggestion")
    app.wait("document.querySelectorAll('.edits > li').length === 1", "proposal", timeout=60)
    app.click("Apply")
    app.wait(
        "document.querySelector('textarea.mono').value.includes('Brugge is een stad.')", "the proposal in the text"
    )
    app.shot("o2-editor")
    prompt = mock("/prompts")[-1]
    assert "Only change this part" in prompt and "Brugge is netjes." in prompt
    assert app.edits() == [], "nothing is saved before you approve"


def see_the_point_ticked_off(app):
    point_count = app.js("return [...document.querySelectorAll('aside li')].length")
    app.text(f"Still open: {point_count - 1}")
    assert app.js("return document.querySelector('aside .checkrow input').checked"), "the applied edit ticks its point"
    app.tab("Assess articles")
    assert "Netjes is een waardeoordeel." not in app.js(
        "return document.querySelector('section[aria-label=Brugge]').innerText"
    ), "the point is out of the list"
    app.tab("Brugge")
    app.click("AI suggestion")
    app.text("This passage is no longer like this in your text.")
    app.js("[...document.querySelectorAll('aside button')].find(b=>b.innerText==='Template').click()")
    app.text("Show parameters")
    return point_count


def publish_the_improvement(app):
    app.click("Publish")
    app.wait("document.querySelector('[role=status]').innerText.includes('published')", "published")
    print(app.last_edit())
    assert "Brugge is een stad." in app.last_edit()["text"] and "nagekeken door mens" not in app.last_edit()["summary"]


def look_for_dead_links(app):
    app.tab("Assess articles")
    choose_article(app, "Gent")
    app.fill("Also look for dead links", True)
    app.click("Check again")
    app.text("Dead links with an archived version: 1.", timeout=40)
    choose_article(app, "Brugge")
    app.tab("Brugge")


def keep_the_points_after_a_restart(app, point_count):
    """Points stay with the tab and survive a restart."""
    time.sleep(0.6)
    app.restart()
    app.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    app.tab("Brugge")
    app.text(f"Still open: {point_count - 1}")
    app.text("Netjes is een waardeoordeel.")
