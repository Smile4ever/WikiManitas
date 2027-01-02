"""The window itself: toolbar, start screen, menus, languages, and how the app opens."""

import json
import os
import re
import subprocess
import time
import urllib.parse

from screens.app import App
from screens.environment import APP_BIN, APP_ENV, MOCK, WINDOWS, http

SUBJECT_TEXT = (
    "[...document.querySelectorAll('.screen p')].find(p=>p.innerText.startsWith('Choose a subject you like.'))"
)

SUBJECT_FIELD = "document.querySelector('.screen form input')"

PREVIEW = "document.querySelector('iframe[srcdoc]').contentDocument"

BOLD_IN_PREVIEW = PREVIEW + ".querySelector('b')"

LINK_IN_PREVIEW = PREVIEW + ".querySelector('a[href=\"/wiki/Gent\"]')"


def toolbar():
    """The bar at the top: take out, add and move buttons, also after a restart, and back to how it was."""
    app = App(begin=None)
    app.text("What do you want to do?")
    items_before = toolbar_items(app)
    assert items_before[:3] == ["back", "forward", "goto"] and items_before[-1] == "mode", items_before
    put_the_tabs_at_the_side(app)
    change_the_buttons(app)
    keep_the_buttons_after_a_restart(app)
    go_back_and_forward(app)
    restore_the_buttons(app, items_before)
    app.close()


def toolbar_items(app):
    return app.js("return [...document.querySelectorAll('header > button[data-item]')].map(e=>e.dataset.item)")


def choose_in_toolbar_menu(app, item, what):
    """Opens the menu of a button in the toolbar, and chooses something in it."""
    app.js(
        'document.querySelector(`header [data-item="${arguments[0]}"]`)'
        ".dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,"
        "cancelable:true,clientX:300,clientY:20}))",
        item,
    )
    app.wait("!!document.querySelector('.menu')", "menu of the bar")
    app.js("[...document.querySelectorAll('.menu button')].find(b=>b.innerText===arguments[0]).click()", what)
    time.sleep(0.4)


def add_spare_button(app, name):
    """Puts a button that is not in the toolbar in it."""
    app.js("[...document.querySelectorAll('.spare button')].find(b=>b.innerText.trim()===arguments[0]).click()", name)
    time.sleep(0.3)


def wait_for_tab_in_front(app, name):
    app.wait(
        "document.querySelector('.tab[data-active=true]').innerText.startsWith(%s)" % json.dumps(name),
        "in front: " + name,
    )


def is_disabled(app, item):
    return app.js("return document.querySelector(`header [data-item=${arguments[0]}]`).disabled", item)


def put_the_tabs_at_the_side(app):
    choose_in_toolbar_menu(app, "shortcuts", "Tabs at the side")
    app.wait("!!document.querySelector('aside .tab')", "tabs at the side, from the bar")
    choose_in_toolbar_menu(app, "shortcuts", "Tabs at the top")
    app.wait("!!document.querySelector('header .tab')", "tabs at the top, from the bar")


def change_the_buttons(app):
    choose_in_toolbar_menu(app, "shortcuts", "Remove from toolbar")
    assert "shortcuts" not in toolbar_items(app), toolbar_items(app)
    choose_in_toolbar_menu(app, "settings", "Customize toolbar")
    app.text("Drag a button to the place you want.")
    add_spare_button(app, "Log")
    app.shot("t1-customize")
    assert toolbar_items(app)[-1] == "part:log", toolbar_items(app)
    app.js(
        "const b=document.querySelector('header [data-item=\"part:log\"]');b.focus();b"
        ".dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowLeft',bubbles:true,cancelable:true}))"
    )
    time.sleep(0.4)
    assert toolbar_items(app)[-2:] == ["part:log", "mode"], toolbar_items(app)


def keep_the_buttons_after_a_restart(app):
    app.click("Close")
    app.wait("!document.querySelector('.spare')", "customizing is done")
    items_now = toolbar_items(app)
    app.restart()
    app.text("What do you want to do?")
    assert toolbar_items(app) == items_now, (toolbar_items(app), items_now)
    app.js("document.querySelector('header [data-item=\"part:log\"]').click()")
    app.wait(
        "document.querySelector('.tab[data-active=true]').innerText.startsWith('Log')", "the button opens its part"
    )


def go_back_and_forward(app):
    """Back and forward: with the button, a key and the side of the mouse."""
    assert is_disabled(app, "forward") and not is_disabled(app, "back")
    app.js("document.querySelector('header [data-item=back]').click()")
    wait_for_tab_in_front(app, "Home")
    assert is_disabled(app, "back")
    app.js(
        "window.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',altKey:true,bubbles:true,cancelable:true}))"
    )
    wait_for_tab_in_front(app, "Log")
    app.js("document.body.dispatchEvent(new MouseEvent('mouseup',{button:3,bubbles:true,cancelable:true}))")
    wait_for_tab_in_front(app, "Home")


def restore_the_buttons(app, items_before):
    choose_in_toolbar_menu(app, "settings", "Customize toolbar")
    app.click("Restore defaults")
    app.click("Close")
    app.wait("!document.querySelector('.spare')", "customizing is done")
    assert toolbar_items(app) == items_before, toolbar_items(app)


def startscreen():
    """The start screen: move and hide parts, a button for a ready-made task, also after a restart, and back to how
    it was."""
    app = App(begin=None)
    app.text("What do you want to do?")
    parts_before = parts_on_start_screen(app)
    assert parts_before[:2] == ["part:workbench", "part:vandalism"], parts_before
    app.click("Customize start screen")
    app.text("Drag a part to the place you want")
    arrange_part(app, "part:vandalism", ".up")
    arrange_part(app, "part:links", ".away")
    arrange_part(app, "block:links", ".away")
    app.select(".arrange select", "recipe:spelling")
    time.sleep(0.4)
    app.shot("t2-startscreen")
    app.click("Close")
    parts_now = parts_on_start_screen(app)
    assert (
        parts_now[:2] == ["part:vandalism", "part:workbench"]
        and "part:links" not in parts_now
        and parts_now[-1] == "recipe:spelling"
    ), parts_now
    app.restart()
    app.text("What do you want to do?")
    assert parts_on_start_screen(app) == parts_now, (parts_on_start_screen(app), parts_now)
    assert "Edits per week" not in app.body_text()
    app.js("document.querySelector('[data-part=\"recipe:spelling\"]').click()")
    app.text("Wrong word or words")
    app.tab("Home")
    app.click("Customize start screen")
    app.click("Restore defaults")
    app.click("Close")
    assert parts_on_start_screen(app) == parts_before, parts_on_start_screen(app)
    app.close()


def parts_on_start_screen(app):
    return app.js("return [...document.querySelectorAll('.choices [data-part]')].map(e=>e.dataset.part)")


def arrange_part(app, item, button):
    """Clicks a button of a part while the start screen is being customized. `button` is a selector."""
    app.js('document.querySelector(`.arrange [data-item="${arguments[0]}"] ${arguments[1]}`).click()', item, button)
    time.sleep(0.4)


def handled():
    """× takes something off "Continue"; it comes back after Undo, and when you work on it again, not after a
    restart."""
    app = App(begin="Edit a single page")
    field = "New text of the page"
    app.open_page("Gent")
    app.wait_for_editor()
    app.fill(field, "Een nieuwe tekst.")
    time.sleep(2)
    app.new_tab("Watchlist")
    go_home(app)
    app.wait("[...document.querySelectorAll('.work bdi')].some(b=>b.innerText==='Gent')", "Gent")
    app.shot("z11-continue")
    take_gent_off_the_list(app)
    assert "Gent" not in titles_to_continue(app)
    app.shot("z12-continue")
    app.click("Undo")
    assert "Gent" in titles_to_continue(app)
    take_gent_off_the_list(app)
    time.sleep(1)
    app.restart()
    app.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    go_home(app)
    app.text("What do you want to do?")
    assert "Gent" not in titles_to_continue(app)
    app.tab("Gent")
    app.wait_for_editor()
    assert "nieuwe tekst" in app.editor_text()
    app.fill(field, "Een andere tekst.")
    time.sleep(2)
    go_home(app)
    app.wait("[...document.querySelectorAll('.work bdi')].some(b=>b.innerText==='Gent')", "Gent is back")
    app.close()


def titles_to_continue(app):
    return app.js("return [...document.querySelectorAll('.work bdi')].map(b=>b.innerText)")


def go_home(app):
    time.sleep(1)
    app.tab("Home")
    time.sleep(1)


def take_gent_off_the_list(app):
    app.js("document.querySelector('.work [aria-label=\"Take Gent off the list\"]').click()")
    app.text("is off this list until something changes.")


def context_menu():
    """Right-click: Copy on selected text, the menu of a link, the ordinary menu in a field and with Shift, and
    nothing of the browser elsewhere."""
    app = App(begin="Five small things")
    app.text("Choose a subject you like.")
    # The real clipboard only takes something after a real click, and the driver has none for the right button. So this
    # looks at what the app hands over.
    app.js(
        "Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:(t)=>"
        "{window.COPIED=t;return Promise.resolve()}}})"
    )
    copy_selected_text(app)
    use_the_menu_in_a_field(app)
    use_the_menu_in_a_preview(app)
    app.close()


def menu_items(app):
    return app.js("return [...document.querySelectorAll('.menu [role=menuitem]')].map(b=>b.innerText.trim())")


def right_click(app, at, **more):
    """Right-clicks. True if the menu of the browser stays away."""
    return app.js(
        "const e=" + at + ",r=e.getBoundingClientRect(),o={bubbles:true,cancelable:true,"
        "button:2,clientX:r.left+3,clientY:r.top+3,...arguments[0]};e"
        ".dispatchEvent(new PointerEvent('pointerdown',o));return !e"
        ".dispatchEvent(new MouseEvent('contextmenu',o))",
        more,
    )


def choose_in_menu(app, what):
    app.until(lambda: what in menu_items(app), "in the menu: " + what)
    app.js(
        "[...document.querySelectorAll('.menu [role=menuitem]')].find(b=>b.innerText.trim()===arguments[0]).click()",
        what,
    )
    app.wait("!document.querySelector('.menu')", "the menu is closed")


def copy_with_the_menu(app, what, text):
    """Chooses something in the menu, and checks that this text was copied."""
    app.js("window.COPIED=null")
    choose_in_menu(app, what)
    app.wait("window.COPIED!==null", "something is copied")
    assert app.js("return window.COPIED") == text, app.js("return window.COPIED")


def close_the_menu(app):
    app.js("document.body.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))")
    app.wait("!document.querySelector('.menu')", "the menu is closed")


def select_text(app, at, doc="document"):
    """Selects everything in an element, and returns that text."""
    return app.js(
        f"document.activeElement?.blur();const s={doc}.getSelection();s.selectAllChildren({at});return String(s)"
    )


def copy_selected_text(app):
    selected = select_text(app, SUBJECT_TEXT)
    assert selected.startswith("Choose a subject you like."), selected
    assert right_click(app, SUBJECT_TEXT)
    app.until(lambda: "Copy" in menu_items(app), "Copy on selected text")
    app.shot("m1-copy")
    copy_with_the_menu(app, "Copy", selected)
    select_text(app, SUBJECT_TEXT)
    assert not right_click(app, SUBJECT_TEXT, shiftKey=True) and menu_items(app) == [], "Shift gives the ordinary menu"


def use_the_menu_in_a_field(app):
    """An empty part, and a field with and without a link in it."""
    app.js("getSelection().removeAllRanges()")
    assert right_click(app, "document.querySelector('.screen section')"), "no menu of the browser"
    assert "Copy" not in menu_items(app), menu_items(app)
    close_the_menu(app)
    app.fill("Subject", "treinen")
    assert not right_click(app, SUBJECT_FIELD) and menu_items(app) == [], "a field keeps the ordinary menu"
    app.fill("Subject", "[[Gent]]")
    assert right_click(app, SUBJECT_FIELD)
    app.until(lambda: "Open link in new tab" in menu_items(app), "the menu of a link")
    copy_with_the_menu(app, "Copy link", "[[Gent]]")


def use_the_menu_in_a_preview(app):
    """In the preview of an article."""
    app.new_tab("Edit a single page")
    app.open_page("Brugge")
    app.wait_for_editor()
    app.press("v")
    app.wait(
        "!!document.querySelector('iframe[srcdoc]')?.contentDocument?"
        f".querySelector('a[href=\"/wiki/Gent\"]') && {PREVIEW}.readyState==='complete'",
        "the article",
    )
    # Some versions of WebKit give no events from a document without scripts; there the app leaves the preview alone
    # (see followLinks).
    if app.js(
        f"let heard=false;const d={PREVIEW};d.addEventListener('wm-test',()=>{{heard=true}});d"
        ".dispatchEvent(new Event('wm-test'));return heard"
    ):
        app.wait(PREVIEW + ".documentElement.hasAttribute('data-links')", "the preview gets the clicks")
        assert select_text(app, BOLD_IN_PREVIEW, PREVIEW) == "Brugge"
        assert right_click(app, BOLD_IN_PREVIEW)
        app.shot("m2-preview")
        copy_with_the_menu(app, "Copy", "Brugge")
        select_text(app, BOLD_IN_PREVIEW, PREVIEW)
        assert (
            not right_click(app, BOLD_IN_PREVIEW, shiftKey=True) and menu_items(app) == []
        ), "Shift gives the ordinary menu"
        app.js(PREVIEW + ".getSelection().removeAllRanges()")
        assert right_click(app, LINK_IN_PREVIEW)
        app.until(lambda: "Open link in new tab" in menu_items(app), "the menu of a link")
        copy_with_the_menu(app, "Copy link", "[[Gent]]")
        assert right_click(app, LINK_IN_PREVIEW)
        choose_in_menu(app, "Open link in new tab")
        app.wait(
            "[...document.querySelectorAll('.tab .name')].some(b=>b.innerText.trim()==='Gent')", "the page of the link"
        )
    else:
        assert not WINDOWS
        print("This WebKit gives no events from a preview, so the menu there was not tested.")


def handing_over():
    """The browser opens a page in the app with wikimanitas://open?url=…"""
    app = App(begin=None)
    app.quit()
    time.sleep(1)
    # started with an address: any other argument is ignored
    app.start(link_to_app("https://nl.wikipedia.org/wiki/Gent"), "--task", "x")
    app.wait_for_editor()
    assert "Gent" in app.tabs(), app.tabs()
    assert "no task" not in app.body_text()
    start_a_second_copy(link_to_app("https://nl.m.wikipedia.org/w/index.php?title=Brugge&action=edit"))
    app.wait("[...document.querySelectorAll('.tab .name')].some(x=>x.innerText.trim()==='Brugge')", "second page")
    tab_count = len(app.tabs())
    start_a_second_copy(link_to_app("https://nl.wikipedia.org/wiki/Gent"))
    app.wait("document.querySelector('.tab[data-active=true]').innerText.includes('Gent')", "back to the first page")
    assert len(app.tabs()) == tab_count, app.tabs()
    start_a_second_copy(link_to_app("https://de.wikipedia.org/wiki/Gent"))
    app.wait(
        "document.querySelector('.tab[data-active=true]').innerText.includes('Gent') && document"
        ".querySelectorAll('.tab').length === %d" % (tab_count + 1),
        "a wiki that is new is added",
    )
    tab_count += 1
    start_a_second_copy(link_to_app("https://www.wikidata.org/wiki/Q100"))
    app.text("Open on Wikidata")
    app.click("+")
    tab_count += 1
    start_a_second_copy(link_to_app("https://example.org/wiki/Gent"))
    app.text("This is not the address of a page on a wiki.")
    assert len(app.tabs()) == tab_count and app.edits() == []
    app.close()


def link_to_app(address):
    """The address with which a browser opens this page in the app."""
    return "wikimanitas://open?url=" + urllib.parse.quote(address, safe="")


# a second copy hands its address to the app that is open, and stops
def start_a_second_copy(link):
    """Starts the app again with an address. It has to hand that over and stop."""
    start = time.time()
    assert subprocess.run([APP_BIN, link], env=APP_ENV, timeout=20).returncode == 0
    print("handed over in", round(time.time() - start, 2))


def dark():
    """Screens with a dark system theme and in a narrow window."""
    APP_ENV["GTK_THEME"] = "Adwaita:dark"
    app = App(begin=None, user="")
    app.text("No Wikipedia account has been")
    app.shot("d1-start")
    app.pick("Fighting vandalism")
    app.text("HAHA kaas")
    app.shot("d2-vandalisme")
    app.new_tab("Edit a single page")
    app.open_page("Gent")
    app.wait("!!document.querySelector('textarea')", "field")
    app.shot("d3-editor")
    app.click("Settings")
    app.click("Accounts")
    app.text("App password")
    app.shot("d5-inst")
    http("POST", app.session + "/window/rect", {"width": 760, "height": 560})
    time.sleep(0.6)
    app.tab("Vandalism")
    app.text("HAHA")
    app.shot("d4-smal")
    app.close()
    del APP_ENV["GTK_THEME"]


def languages():
    """Another language starts, changes its writing direction, and leaves no Dutch text on the English screens."""
    app = App(begin=None)
    app.text("What do you want to do?")
    app.shot("80-engels")
    look_for_dutch_remnants(app)
    make_a_list_in_english(app)
    switch_to_other_languages(app)
    app.close()


def look_for_dutch_remnants(app):
    remnants = {}
    for part in [
        "Tasks",
        "Fighting vandalism",
        "Link maintenance",
        "Edit a single page",
        "Assess and improve articles",
        "New article",
        "Wikidata",
        "Outdated sentences",
        "Log",
    ]:
        app.new_tab(part)
        time.sleep(0.8)
        text = app.js("return document.querySelector('main, section')?.parentElement.innerText ?? ''")
        dutch_lines = [
            z for z in text.split("\n") if re.search(r"\b(het|een|niet|geen|naar|voor|wordt|pagina's|deze|nog)\b", z)
        ]
        if dutch_lines:
            remnants[part] = dutch_lines
    print("Dutch remnants:", remnants)
    assert not remnants


def make_a_list_in_english(app):
    app.new_tab("Tasks")
    app.new_task()
    app.text("Get pages")
    app.fill("Category", "Werk")
    app.click("Get")
    app.text("5 pages found, 5 new in the list.")
    app.shot("81-engels-lijst")
    app.new_tab("Tasks")
    app.click_plus()
    time.sleep(0.4)


def switch_to_other_languages(app):
    """Two from right to left and one from left to right; i18n-keys.mjs checks that every language is complete."""
    for language, sentence in [
        ("ar", "ماذا تريد أن تفعل؟"),
        ("fa", "می‌خواهید چه کاری انجام دهید؟"),
        ("nl", "Wat wil je doen?"),
    ]:
        app.js(
            "const e=document.querySelector('form.wiki > label:last-of-type select');"
            "e.value=arguments[0];e.dispatchEvent(new Event('change',{bubbles:true}))",
            language,
        )
        app.text(sentence)
        assert language == "en" or "Tasks" not in app.tabs(), app.tabs()
        app.shot("82-" + language)
        assert app.js("return document.documentElement.dir") == ("rtl" if language in ("ar", "fa") else "ltr"), language
        assert app.js("return document.documentElement.scrollWidth<=innerWidth"), "too wide in " + language


def righttoleft():
    """Arabic: the screens go from right to left, and the wikitext does not."""
    app = App(begin=None, language="ar", testmode=False)
    app.text("ماذا تريد أن تفعل؟")
    app.new_tab("مقالة جديدة")
    time.sleep(0.6)
    app.shot("83-arabisch-artikel")
    app.new_tab("تعديل صفحة واحدة")
    time.sleep(0.6)
    app.fill("عنوان أو رابط", "Gent")
    app.click("فتح")
    app.wait_for_editor()
    assert app.js("return getComputedStyle(document.querySelector('textarea.mono')).direction") == "ltr"
    app.shot("84-arabisch-pagina")
    app.close()


def at_login():
    """The system opens the app when you log in, and no longer after you switch that off."""
    file = os.path.join(
        os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config"), "autostart", "WikiManitas.desktop"
    )
    if WINDOWS:
        return print("only on Linux: it would change this computer")
    app = App(begin=None)
    app.text("What do you want to do?")
    app.click("Settings")
    label = "Open WikiManitas when I log in to my computer"
    app.text(label)
    assert not os.path.exists(file)
    app.fill(label, True)
    app.text("Settings saved.")
    assert "Exec=" + os.path.realpath(APP_BIN) in open(file).read(), open(file).read()
    app.fill(label, False)
    app.wait(
        "![...document.querySelectorAll('label')].find(l=>l.innerText.trim().startsWith('%s'))"
        ".querySelector('input').disabled" % label,
        "ready",
    )
    time.sleep(0.5)
    assert not os.path.exists(file)
    app.close()


def memory():
    """Measures memory with one tab and with 25 tabs full of large pages."""
    app = App(begin=None)
    time.sleep(2)
    print("start", memory_in_use(), "MB")
    for number in range(25):
        app.new_tab("Edit a single page") if number else app.pick("Edit a single page")
        app.open_page(f"Groot {number}")
        app.wait("document.querySelector('textarea')?.value.length>150000", "text")
        if number in (0, 4, 9, 24):
            time.sleep(2)
            print(number + 1, "tabs", memory_in_use(), "MB")
    app.shot("g1-tabs")
    app.close()


def memory_in_use():
    """The memory of the app and its WebView together, in MB."""
    kilobytes = 0
    for process in os.listdir("/proc"):
        try:
            command = open(f"/proc/{process}/comm").read()
            if (
                process.isdigit()
                and ("WebKitWeb" in command or command.startswith("wikimanitas"))
                and "Driver" not in open(f"/proc/{process}/cmdline").read()
            ):
                lines = open(f"/proc/{process}/smaps_rollup")
                kilobytes += int(next(line for line in lines if line.startswith("Pss:")).split()[1])
        except Exception:
            pass
    return round(kilobytes / 1024)


def docshots():
    """Screenshots for the README and the manual: SHOTS=folder python3 test/e2e.py docshots
    The app is on the English Wikipedia here. The simulated server is the proxy for that address,
    so nothing reaches the real one.
    """
    os.environ["ENGLISH"] = "1"
    APP_ENV.update(HTTP_PROXY=MOCK, http_proxy=MOCK)
    app = App(begin=None, testmode=False, mainuser="Editor@x", api_url="http://en.wikipedia.org/w/api.php")
    app.text("What do you want to do?")
    app.shot("start")
    app.pick("Fighting vandalism")
    app.text("HAHA cheese")
    time.sleep(1)
    app.shot("vandalism")
    picture_an_article_with_wikidata(app)
    picture_an_item(app)
    picture_a_task(app)
    app.js("document.querySelectorAll('.tab .close').forEach(b=>b.click())")
    time.sleep(0.5)
    app.new_tab("Watchlist")
    app.text("HAHA cheese")
    time.sleep(1)
    app.shot("watchlist")
    app.new_tab("Assess and improve articles")
    app.fill("Title or address", "London")
    app.click("Next")
    app.click("Check")
    app.text("Points to improve")
    app.wait_for_editor()
    time.sleep(1)
    app.shot("points")
    app.close()


def picture_an_article_with_wikidata(app):
    app.new_tab("Edit a single page")
    app.open_page("Tower Bridge")
    app.wait_for_editor()
    app.js(
        "const t=document.querySelector('textarea.mono');"
        't.value="{{Infobox historic site\\n| name = Tower Bridge\\n'
        "| built = 1894<ref>{{Cite web|url=https://example.org/a|title=Bridges of London}}</ref>\\n"
        "}}\\n\"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))"
    )
    app.click("Wikidata")
    app.text("towerbridge.org.uk")
    app.click("Compare with the infobox")
    app.text("Different")
    app.shot("wikidata")


def picture_an_item(app):
    app.click("+")
    app.open_page("Q84")
    app.text("population")
    app.shot("item")
    app.js("document.querySelector('button[aria-label^=\"Edit population\"]').click()")
    app.text("Add qualifier")
    app.js("document.querySelector('dd form').scrollIntoView({ block: 'center' })")
    time.sleep(0.3)
    app.shot("item-statement")


def picture_a_task(app):
    app.new_tab("Tasks")
    app.new_task()
    app.fill("One per line, also as [[link]] or URL", "Paris\nLondon")
    app.click("Add")
    time.sleep(0.5)
    app.click("2. Edits")
    app.click("Add rule")
    app.fill("Find, rule 1", "definately")
    app.fill("Replace with, rule 1", "definitely")
    app.shot("rules")
    app.click("4. Review")
    app.click("Calculate proposals")
    app.wait("document.body.innerText.includes('definitely')", "proposal")
    app.shot("review")
