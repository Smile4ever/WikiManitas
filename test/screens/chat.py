"""The AI chat, and what it keeps."""

import json
import time

from screens.app import App
from screens.environment import MOCK, mock

MESSAGE = "Message to the AI"

THREE_EDITS = "document.querySelectorAll('.turn:last-child .edits > li').length === 3"


def chatting():
    """AI chat about the wiki: it reads, it proposes, and only a click posts. And without AI there is nothing left
    of it."""
    app = App(begin="Ask about articles", testmode=False)
    app.text("Nothing is published until you click.")
    app.shot("c1-begin")
    ask_for_help_with_the_app(app)
    get_proposals_for_talk_pages(app)
    post_on_talk_pages(app)
    open_a_page_with_a_proposal(app)
    make_a_task_from_the_chat(app)
    ask_again_and_stop(app)
    let_the_ai_start_tasks(app)
    read_a_web_page(app)
    ask_about_a_change(app)
    post_nothing_in_test_mode(app)
    work_without_ai(app)
    app.close()


def edits_without_thanks(app):
    return [e for e in app.edits() if "thank" not in e]


def ask_for_help_with_the_app(app):
    """Help with the app itself, in a panel that stays open while you work."""
    app.js("document.querySelector('header [data-item=aihelp]').click()")
    app.text("does not see what is on it")
    app.js(
        "[...document.querySelectorAll('.panel button')].find(b=>b.innerText==='What can I do on this screen?').click()"
    )
    app.text('Click "Settings" first.', timeout=90)
    app.shot("c1-help")
    app.js("document.body.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))")
    time.sleep(0.3)
    assert app.js("return !!document.querySelector('.panel')")
    app.js("[...document.querySelectorAll('.panel button')].find(b=>b.innerText==='Close').click()")
    app.wait("!document.querySelector('.panel')", "the help is closed")


def get_proposals_for_talk_pages(app):
    app.fill(MESSAGE, "Schrijf Nieuweling een bericht.")
    app.click("Send")
    app.text("staat: 1 Welkom, 2 Fiets", timeout=90)
    app.text("What the AI looked at: 1")
    app.text("A proposal of the AI was incomplete and was left out.")
    app.shot("c2-voorstellen")
    assert (
        edits_without_thanks(app) == []
        and app.js("return document.title") == "Schrijf Nieuweling een bericht. – WikiManitas"
    ), (
        edits_without_thanks(app),
        app.js("return document.title"),
    )


def post_on_talk_pages(app):
    """You can change a message first. The app signs it, once."""
    app.fill("Message", "Hallo, welkom.")
    app.click("Post on talk page")
    app.text("Message posted on User talk:Nieuweling.")
    assert edits_without_thanks(app) == [
        {"title": "User talk:Nieuweling", "sectiontitle": "Je bijdrage", "text": "Hallo, welkom. ~~~~"}
    ], edits_without_thanks(app)
    app.click("Post on talk page")
    app.text("Message posted on Overleg:Brugge.")
    edit = edits_without_thanks(app)[-1]
    assert (
        edit["text"] == "== Bron ==\nWaar komt dit vandaan? An\n:Uit een boek. ~~~~\n\n== Ander ==\nTekst"
        and edit["summary"] == "/* Bron */ #AI"
    ), edit


def open_a_page_with_a_proposal(app):
    """Another page opens in the editor, where the AI works out its proposal. That changes nothing by itself either."""
    app.click("Open and let the AI propose edits")
    app.wait("document.querySelectorAll('.edits > li').length === 1", "edit in the editor", timeout=90)
    app.shot("c3-bewerker")
    assert len(edits_without_thanks(app)) == 2


def make_a_task_from_the_chat(app):
    app.tab("Schrijf")
    app.click("Make a task with these pages")
    app.text("2 pages in this task")
    assert "Twee steden" in app.tabs(), app.tabs()
    app.tab("Schrijf")
    app.js("[...document.querySelectorAll('button')].filter(b=>b.innerText==='Do not use').at(-1).click()")
    app.text("Not used")


def ask_again_and_stop(app):
    app.fill(MESSAGE, "En nu?")
    app.click("Send")
    app.text("Klaar.", timeout=90)
    app.fill(MESSAGE, "Wacht.")
    app.click("Send")
    app.click("Stop")
    app.text("Stopped.")
    app.wait("document.querySelector('form textarea').value === 'Wacht.'", "question back in the input")


def let_the_ai_start_tasks(app):
    """A task only starts by itself with the box ticked. Its edits wait for you."""
    count_started_tasks = (
        "window.__TAURI_INTERNALS__.invoke('schedules').then(r=>window.R=r.filter(x=>x.name==='Nette taak').length)"
    )
    permission = "The AI may make, open and start tasks when I ask for it"
    app.fill(MESSAGE, "Maak en start de taak.")
    app.click("Send")
    app.text("Mag niet.", timeout=90)
    app.js(count_started_tasks)
    app.wait("window.R === 0", "nothing started")
    app.fill(permission, True)
    app.fill(MESSAGE, "Maak en start de taak.")
    app.click("Send")
    app.wait("document.title.includes('Nette taak')", "the task is open", timeout=90)
    app.js(count_started_tasks)
    app.wait("window.R === 1", "one task")
    assert len(edits_without_thanks(app)) == 2, edits_without_thanks(app)
    app.tab("Schrijf")
    app.text("The app did this for the AI")
    app.fill(permission, False)


def read_a_web_page(app):
    """A web page: the AI reads the text itself, and the address is in the list."""
    app.fill(MESSAGE, f"Lees {MOCK}/bron")
    app.click("Send")
    app.text("Jaarverslag 2025: In 2025 telde het net 52 haltes.", timeout=90)
    app.js("[...document.querySelectorAll('details')].at(-1).open = true")
    app.text(f"Web page: {MOCK}/bron")


def ask_about_a_change(app):
    """From a change: the conversation knows which one."""
    app.new_tab("Fighting vandalism")
    app.text("Fiets")
    app.js("[...document.querySelectorAll('.row')].find(b=>b.innerText.includes('Fiets')).click()")
    app.text("beste vervoermiddel")
    app.click("Ask AI")
    app.text("About:")
    app.fill(MESSAGE, "Wat deed Nieuweling?")
    app.click("Send")
    app.text("Weg: Een fiets is een vervoermiddel.", timeout=90)


def post_nothing_in_test_mode(app):
    """Test mode posts nothing, and leaves the proposal open."""
    app.js(
        "window.__TAURI_INTERNALS__.invoke('save_settings',{updated:{testmode:true}})"
        ".then(()=>window.__TAURI_INTERNALS__.invoke('talk_post',{wiki:'',"
        "page:'User talk:Nieuweling',heading:'x',text:'y',reply:false}))"
        ".then(r=>window.R=r,e=>window.R='refused: '+e)"
    )
    app.wait("window.R === 'Test mode: the message was not placed.'", "test mode")
    app.js(
        "window.__TAURI_INTERNALS__.invoke('talk_post',{wiki:'',page:'Gent',heading:'x',text:'y',"
        "reply:false}).then(r=>window.R=r,e=>window.R='refused: '+e)"
    )
    app.wait("window.R === 'refused: This is not a talk page.'", "only talk pages")
    assert len(edits_without_thanks(app)) == 2, edits_without_thanks(app)


def work_without_ai(app):
    """Without AI: nothing on the screens, and the core refuses as well."""
    request_count = app.requests_to_the_ai()
    app.click("Settings")
    app.js("[...document.querySelectorAll('button')].find(b=>b.innerText.trim()==='AI').click()")
    app.fill("No AI", True)
    app.click("Save")
    app.text("Settings saved.")
    app.shot("c4-zonder")
    app.click_plus()
    app.text("What do you want to do?")
    assert not app.js("return !!document.querySelector('header [data-item=aihelp]')")
    parts = app.js("return document.querySelector('.choices').innerText")
    assert "AI chat" not in parts and "Outdated sentences" not in parts and "Tasks" in parts, parts
    app.pick("Edit a single page")
    app.open_page("Leuven")
    app.wait_for_editor()
    assert "Ask AI" not in app.body_text()
    app.js(
        "window.__TAURI_INTERNALS__.invoke('chat_ask',{wiki:'',chat:'x',question:'x',about:null,"
        "conversation:[],tasks:false}).then(()=>window.R='ALLOWED',e=>window.R=String(e))"
    )
    app.wait("window.R === 'AI is turned off. You can turn it on in Settings.'", "refused")
    assert app.requests_to_the_ai() == request_count


def chat_names():
    """AI chat that starts with an address: the tab is called after the page, and says the whole question when you
    point at it."""
    app = App(begin="Ask about articles")
    url = "https://nl.wikipedia.org/w/index.php?title=Proces-verbaal&diff=2&oldid=1"
    tab_title = "document.querySelector('.tab[data-active=true] .name').title"
    app.fill("Message to the AI", url)
    app.click("Send")
    app.wait("document.title === 'Proces-verbaal – WikiManitas'", "called after the page")
    app.wait(f"{tab_title} === {json.dumps(url)}", "the whole address")
    app.shot("c4-name")
    app.click("Stop")
    app.wait("document.title === 'AI chat – WikiManitas'", "no question, no name")
    assert app.js(f"return {tab_title}") == "AI chat"
    app.close()


def keeping():
    """What the AI proposed is still there after closing the app, so that you do not have to ask again."""
    app = App(begin="Edit a single page", testmode=False)
    decide_on_two_edits(app)
    find_the_decisions_after_a_restart(app)
    start_over_with_the_edits(app)
    request_count = keep_a_conversation(app)
    open_a_page_from_the_list(app, request_count)
    restore_from_the_trash(app)
    app.close()


def restart_and_wait(app):
    time.sleep(1)
    app.restart()
    app.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")


def decide_on_two_edits(app):
    app.open_page("Gent")
    app.wait_for_editor()
    app.fill("New text of the page", app.editor_text() + "\n{{Appendix}}\nEerste zin. Tweede zin. Derde zin.")
    app.wait("!!document.querySelector('[aria-label=\"Message to the AI\"]')", "the conversation is open right away")
    app.fill(MESSAGE, "Drie dingen.")
    app.click("Send")
    app.wait(THREE_EDITS, "three edits", timeout=60)
    app.decide_on_edit(0, "Apply")
    app.decide_on_edit(1, "Do not apply")
    app.requests_to_the_ai()


def find_the_decisions_after_a_restart(app):
    restart_and_wait(app)
    app.tab("Gent")
    app.wait(THREE_EDITS, "edits kept")
    assert app.editor_text().endswith("Zin een. Tweede zin. Derde zin."), app.editor_text()
    app.shot("k1-kept")
    said = app.js("return document.querySelector('.turn .edits').innerText")
    assert said.count("Applied") == 1 and said.count("Not applied") == 1, said
    app.decide_on_edit(2, "Apply")
    assert app.editor_text().endswith("Zin een. Tweede zin. Zin drie."), app.editor_text()


def start_over_with_the_edits(app):
    """Whoever starts over can choose the applied edits again, also after a restart."""
    restart_and_wait(app)
    app.tab("Gent")
    app.ask_ai()
    app.wait(THREE_EDITS, "edits kept twice")
    app.fill("New text of the page", "Eerste zin. Tweede zin. Derde zin.")
    app.wait("!document.querySelector('.turn .edits').innerText.includes('Applied')", "open again")
    app.close_tab()
    time.sleep(0.5)


def keep_a_conversation(app):
    """AI chat keeps its proposals too, in the tab and in the list."""
    app.new_tab("Ask about articles")
    app.text("Earlier conversations")
    app.text("AI proposals: 2")
    app.shot("k2-list")
    app.fill(MESSAGE, "Schrijf Nieuweling een bericht.")
    app.click("Send")
    app.text("staat: 1 Welkom, 2 Fiets", timeout=90)
    app.fill("Message", "Hallo, zelf geschreven.")
    request_count = app.requests_to_the_ai()
    restart_and_wait(app)
    app.click_plus()
    app.text("Continue")
    app.text("AI proposals")
    app.shot("k3-start")
    app.click("Schrijf Nieuweling")
    app.text("staat: 1 Welkom, 2 Fiets")
    assert "zelf geschreven" in app.js("return document.querySelector('.edits textarea').value")
    assert app.tabs().count("Schrijf Nieuweling een bericht.") == 1, app.tabs()
    app.click("New conversation")
    app.text("Earlier conversations")
    app.click("Schrijf Nieuweling")
    app.text("staat: 1 Welkom, 2 Fiets")
    return request_count


def open_a_page_from_the_list(app, request_count):
    """From the list to the page, with the proposals open. There a new conversation takes the place of the old one."""
    app.new_tab("Ask about articles")
    app.click("Gent")
    app.wait(THREE_EDITS, "edits from the list")
    assert app.requests_to_the_ai() == request_count, "nothing was asked again"
    app.click("New conversation")
    app.wait("!document.querySelector('.turn')", "empty")
    time.sleep(0.6)
    assert app.db("select title from chat") == [("Schrijf Nieuweling een bericht.",)], app.db("select title from chat")
    app.new_tab("Ask about articles")
    app.text("Earlier conversations")
    app.click("Delete")
    app.wait("!document.body.innerText.includes('Earlier conversations')", "list empty")
    assert app.db("select * from chat") == [] and app.edits() == []


def restore_from_the_trash(app):
    """Both are in the trash, and come back from there."""
    app.click("Trash (2)")
    app.click("Restore")
    app.text("is back in its place.")
    app.click("Empty trash")
    app.click("Yes, delete everything for good")
    app.text("The trash is empty.")
    assert len(app.db("select * from chat")) == 1


def ailanguage():
    """The AI is told the interface language for its explanation, and nothing extra for Dutch."""
    for language, button, topic, sentence in [
        ("en", "Start with AI chat", "What is it about?", "Write these fields in English"),
        ("nl", "Beginnen met AI-chat", "Waarover gaat het", None),
    ]:
        app = App(begin="New article" if language == "en" else "Nieuw artikel", language=language)
        app.fill(topic, "testtram")
        app.click(button)
        app.shot("85-chat-" + language)
        app.fill("Message to the AI" if language == "en" else "Bericht aan de AI", "Zoek bronnen")
        app.click("Send" if language == "en" else "Versturen")
        app.text("Ik vond een jaarverslag.", timeout=60)
        system_prompt = " ".join(mock("/systeem"))
        assert (sentence in system_prompt) if sentence else "The editor reads" not in system_prompt
        app.close()
