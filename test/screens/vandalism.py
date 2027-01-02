"""Fighting vandalism, and messages on your own talk page."""

import time

from screens.app import App
from screens.environment import http, mock


def screens():
    """Fighting vandalism, and then the other parts: pages, links, and the tabs after a restart."""
    app = App(begin=None, testmode=False, mainuser="Hoofd@x")
    app.text("What do you want to do?")
    app.shot("s1-start")
    look_at_the_changes(app)
    revert_and_explain(app)
    keep_a_draft_between_tabs(app)
    publish_after_an_edit_conflict(app)
    send_links_to_iabot(app)
    find_dead_links(app)
    find_the_tabs_after_a_restart(app)
    app.close()


def look_at_the_changes(app):
    app.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'é',code:'Digit2',bubbles:true}))")
    app.text("3 changes fetched.")
    app.text("These are 2 consecutive changes by ~2026-77")
    app.text("HAHA kaas")
    assert app.js("return [...document.querySelectorAll('.risk')].map(x=>x.innerText)") == ["97%", "71%", "8%"]
    app.click("Let AI look at 2")
    app.text("2 changes assessed", timeout=60)
    app.text("Vandalism according to the AI.")
    app.shot("s2-vandalisme")
    app.click("Other changes by")
    app.text("Fietspad")
    app.text("reverted. grapje")


def revert_and_explain(app):
    app.press("t")
    app.text("Tram 1: reverted.")
    edits = app.edits()
    print(edits)
    assert edits[0]["undo"] == "3103" and edits[0]["undoafter"] == "3101" and "~2026-77" in edits[0]["summary"]
    app.text("Nieuweling, edits: 3")
    app.text("beste vervoermiddel")
    app.click("Revert")
    app.text("Give Nieuweling an explanation?")
    app.click("Write message")
    app.shot("s3-bericht")
    app.click("Post on talk page")
    app.text("Message posted")
    edit = app.last_edit()
    print(edit)
    assert edit["title"] == "User talk:Nieuweling" and edit["text"].endswith("artikel. ~~~~")


def keep_a_draft_between_tabs(app):
    """Tabs: the list stays after switching."""
    app.new_tab("Edit a single page")
    app.open_page("https://nl.wikipedia.org/wiki/Leuven")
    app.wait_for_editor()
    app.fill("New text of the page", "Leuven is een stad in Vlaams-Brabant.")
    edit_count = len(app.edits())
    app.js(
        "document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'s',ctrlKey:true,bubbles:true,cancelable:true}))"
    )
    app.text("Nothing has been published.")
    assert len(app.edits()) == edit_count and app.db("select 1 from page where draft like '%Vlaams-Brabant%'")
    app.shot("s4-pagina")
    print(app.tabs())
    app.tab("Vandalism")
    app.text("Een bus rijdt op straat.")
    app.press("o")
    app.text("No changes in the list")
    app.click("Put back: ")
    app.text("Een bus rijdt op straat.")
    assert not app.db("select 1 from vandal where decision='fine'")
    app.press("o")
    app.text("No changes in the list")
    app.click("Get changes")
    app.text("changes fetched.")
    assert "Bus" not in app.js("return document.querySelector('nav ul,main nav').innerText")
    app.tab("Leuven")
    app.wait("document.querySelector('textarea.mono')?.value.includes('Vlaams-Brabant')", "draft")


def publish_after_an_edit_conflict(app):
    """Conflict: your own text stays, compared with the newest revision."""
    app.fill("Edit summary", "herschreven")
    mock("/bewerk_leuven")
    app.click("Publish")
    app.wait(
        "[...document.querySelectorAll('.error,.failed')].some(x=>x.innerText.includes('your text is kept'))",
        "the message about the conflict",
    )
    app.press("d")
    app.text("Extra definitif.")
    app.shot("s5-conflict")
    app.click("Edit")
    assert app.editor_text() == "Leuven is een stad in Vlaams-Brabant."
    app.fill("Edit summary", "herschreven")
    app.click("Publish")
    app.text("Leuven: published.")
    app.click("Edit latest version")
    app.wait_for_editor()


def send_links_to_iabot(app):
    """Links and IABot."""
    app.new_tab("Link maintenance")
    app.click("Suggest pages")
    app.text("2 pages added to the list.")
    assert app.js("return document.querySelector('textarea').value") == "Gent\nBrugge"
    app.click("Suggest pages")
    app.text("No new pages found.")
    app.fill("One title or address", "Gent\nBrugge")
    app.shot("s6-links")
    app.click("Open IABot")
    time.sleep(2)
    assert "IABot" in app.tabs(), app.tabs()
    windows = http("GET", app.session + "/window/handles")["value"]
    print(windows, mock("/iabot-log"))
    this_window = http("GET", app.session + "/window")["value"]
    other_windows = [x for x in windows if x != this_window]
    if other_windows:
        http("POST", app.session + "/window", {"handle": other_windows[0]})
        print(app.js("return [document.querySelector('textarea').value, typeof window.__TAURI_INTERNALS__]"))
        assert app.js("return document.querySelector('textarea').value") == "Gent\nBrugge"
        app.js(
            "window.R='waiting';window.__TAURI_INTERNALS__.invoke('settings')"
            ".then(()=>window.R='ALLOWED',e=>window.R='refused: '+e)"
        )
        time.sleep(1)
        answer = app.js("return window.R")
        print(answer)
        assert answer.startswith("refused")
        http("POST", app.session + "/window", {"handle": this_window})
    app.tab("Link maintenance")
    mock("/iabot-klaar")
    app.click("See what changed")
    app.text("InternetArchiveBot: 1 bron gered")
    assert "Brugge:" not in app.body_text()


def find_dead_links(app):
    app.click("Find dead links")
    app.text("2 pages processed", timeout=40)
    print(app.tabs())
    assert "Dead links: Gent and 1 more" in app.tabs()
    app.shot("s7-dodelinks")


def find_the_tabs_after_a_restart(app):
    """Restart: the tabs are back, on the one that was open."""
    tab_count = len(app.tabs())
    time.sleep(0.6)
    app.restart()
    app.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    print(app.tabs())
    assert len(app.tabs()) == tab_count and "Dead links" in app.js(
        "return document.querySelector('.tab[data-active=true]').innerText"
    ), app.tabs()
    app.shot("s8-herstart")
    app.tab("Dead links")
    app.text("Approve and publish")


def testmode():
    """A tested revert leaves the edit in the list, and an approved test text can be changed and approved again."""
    app = App(begin="Fighting vandalism", testmode=True)
    app.click("Get changes")
    app.text("HAHA kaas")
    count_rows = "return document.querySelectorAll('.row').length"
    row_count = app.js(count_rows)
    app.click("Revert (test)")
    app.text("nothing was reverted")
    assert app.js(count_rows) == row_count and "an explanation?" not in app.body_text()
    app.new_tab("Edit a single page")
    app.open_page("Damme")
    app.fill("New text of the page", "Een.")
    app.fill("Edit summary", "korter")
    app.click("Save (test)")
    app.text("approved in test mode")
    app.click("Edit")
    app.fill("New text of the page", "Twee.")
    app.click("Save (test)")
    time.sleep(1)
    assert app.db("select updated,status from page") == [("Twee.", "trial")] and app.edits() == []
    app.close()


def outdated():
    """Somebody was faster: the screen says what happened and offers the next step."""
    meet_a_newer_edit()
    meet_a_page_that_was_restored()


def meet_a_newer_edit():
    app = App(begin="Fighting vandalism", testmode=False)
    app.text("HAHA kaas")
    app.wait("document.querySelector('iframe')?.srcdoc.includes('Voorbeeld van')", "preview below the difference")
    mock("/bewerk_tram")
    app.click("Revert")
    app.text("Snelle edited this page after this change")
    app.text("Compare with before")
    app.shot("u1-edited")
    app.wait("[...document.querySelectorAll('footer button')].some(b=>b.innerText==='All right')", "still to judge")
    app.click("Undo it in the editor")
    app.text("The edit is undone in the editor.")
    app.click("Edit")
    assert app.editor_text() == "Tram 1 rijdt.\nHAHA kaas\nMeer."
    app.tab("Vandalism")
    app.click("View newest change")
    app.text("Meer.")
    assert (
        app.js("return document.querySelector('.row[aria-current=true] .muted').innerText") == "Snelle"
        and app.edits() == []
    )
    mock("/herstel_tram")
    app.js("const r=[...document.querySelectorAll('.row')];r.find(x=>x.ariaCurrent!=='true').click()")
    time.sleep(0.5)
    app.js("[...document.querySelectorAll('.row')].find(x=>x.innerText.includes('Tram 1')).click()")
    app.text("edited this page after this change")
    app.close()


def meet_a_page_that_was_restored():
    app = App(begin="Fighting vandalism", testmode=False)
    app.text("HAHA kaas")
    mock("/herstel_tram")
    app.click("Revert")
    app.text("Snelle put the page back as it was")
    app.shot("u2-undone")
    row_count = app.js("return document.querySelectorAll('.row').length")
    app.click("Remove from list")
    assert app.js("return document.querySelectorAll('.row').length") == row_count - 1
    app.close()


def message():
    """A new message on your own talk page shows in the header until you have read it."""
    app = App(begin=None)
    app.text("What do you want to do?")
    time.sleep(1)
    assert not app.js("return !!document.querySelector('header .message')")
    mock("/new_message")
    app.restart()
    app.wait("!!document.querySelector('header .message')", "message")
    app.js("document.querySelector('header .message').click()")
    app.text("wrote on your talk page")
    app.shot("y3-message")
    app.click("Mark as read")
    app.wait("!document.querySelector('header .message')", "read")
    app.close()


def archive_by_year():
    """Your own talk page by year: the archives first, then the talk page, then the list of archives."""
    app = App(begin=None, testmode=False)
    app.text("What do you want to do?")
    time.sleep(1)
    open_your_talk_page(app)
    keep_one_topic(app)
    assert app.edits() == []
    app.click("Archive")
    app.text("Archived 2 topics in 2 pages.")
    texts = {x["title"].removeprefix("User talk:TestBot"): x["text"] for x in app.edits()}
    print(texts)
    assert list(texts) == ["/Archief 2024", "/Archief 2025", "", "/Archief"], list(texts)
    assert (
        texts["/Archief 2024"].startswith("== Old ==")
        and "== Later ==" in texts["/Archief 2025"]
        and "Keep" not in texts["/Archief 2025"]
    )
    assert (
        texts[""].startswith("{{Welcome}}\n\n== Undated ==")
        and "== Keep ==" in texts[""]
        and "Old" not in texts[""]
        and "Later" not in texts[""]
    )
    assert texts["/Archief"].splitlines()[1:3] == [
        "* [[User talk:TestBot/Archief 2024|Archief 2024]]",
        "* [[User talk:TestBot/Archief 2025|Archief 2025]]",
    ] and texts["/Archief"].endswith("[[Category:An]]")
    app.close()


def open_your_talk_page(app):
    mock("/years")
    mock("/new_message")
    app.restart()
    app.wait("!!document.querySelector('header .message')", "message")
    app.js("document.querySelector('header .message').click()")
    app.text("wrote on your talk page")
    app.click("Open talk page")
    app.click("Archive by year")
    app.text("Topics that stay on the talk page: 1")
    app.text("Archief 2024")


def keep_one_topic(app):
    """One topic stays after all."""
    app.js("document.querySelectorAll('.archive details').forEach(d=>d.open=true)")
    app.js(
        "[...document.querySelectorAll('.archive details label')].find(l=>l.innerText"
        ".includes('Keep')).querySelector('input').click()"
    )
    app.text("Topics that stay on the talk page: 2")
    app.shot("archive-by-year")
