"""Extensions and user scripts."""

import json
import os
import tempfile
import time
import zipfile

from screens.app import App
from screens.environment import APP_ENV, ROOT, WINDOWS, mock

# The scripts of the extension that "pages_extension" installs: one that closes and opens tabs, and one in the page.
CLOSER_BACKGROUND = """
browser.runtime.onMessage.addListener(async (m, s) => {
  if (m.close) {
    const [t] = await browser.tabs.query({ active: true, currentWindow: true });
    await browser.tabs.remove(t.id);
  } else if (m.open)
    await browser.tabs.create({ url: m.open, active: false, index: s.tab.index + 1 });
  return { from: s.tab.title };
});
"""
CLOSER_CONTENT = """
let reach = [];
try {
  reach.push(document.defaultView.parent.document ? 'own' : '');
} catch {
  reach.push('app closed');
}
fetch('https://example.org')
  .then(
    () => reach.push('internet'),
    () => reach.push('no internet'),
  )
  .then(async () => {
    // On Windows the functions of Tauri are in every frame, but nobody listens to them there.
    const inside = document.defaultView.__TAURI_INTERNALS__,
      command = await Promise.race([
        (async () => inside.invoke('settings'))().then(
          () => 'COMMANDS',
          () => 'no commands',
        ),
        new Promise((r) => setTimeout(() => r('no commands'), 1500)),
      ]);
    const r = await browser.runtime.sendMessage({ hello: 1 });
    await browser.storage.sync.set({ seen: r.from });
    const s = await browser.storage.sync.get({ seen: '', other: 5 });
    document.body.append(
      [shared, ...reach, location.pathname, s.seen, s.other, command, origin].join(' | '),
    );
    await browser.notifications.create({
      title: 'Closer',
      message: document.body.textContent.split('here').pop(),
    });
  });
window.addEventListener('auxclick', (e) => {
  if (e.button === 1) {
    e.preventDefault();
    browser.runtime.sendMessage(
      e.target.closest('a') ? { open: e.target.closest('a').href } : { close: true },
    );
  }
});
"""

UNITS_PACKAGE = os.path.join(tempfile.gettempdir(), f"wikimanitas-extension-{os.getpid()}.zip")

TOOL_BUTTONS = "[...document.querySelectorAll('.tools button')].map(x=>x.innerText.trim())"

EDITOR_TEXT = "document.querySelector('textarea.mono').value"

CHOSEN_CHANGE = "document.querySelector('.row[aria-current=true] .name')?.innerText"

SCRIPT_FRAME = "!!document.querySelector('section iframe[hidden]')"

PAGES_PACKAGE = os.path.join(tempfile.gettempdir(), f"wikimanitas-pages-{os.getpid()}.zip")

PAGES_MANIFEST = {
    "manifest_version": 3,
    "name": "Closer",
    "version": "1.0",
    "browser_specific_settings": {"gecko": {"id": "closer@example.org"}},
    "background": {"scripts": ["b.js"]},
    "content_scripts": [{"matches": ["<all_urls>"], "js": ["a.js", "c.js"]}],
    "options_ui": {"page": "o.html"},
    "permissions": ["storage", "tabs", "notifications"],
}

PAGES_FILES = {
    "manifest.json": json.dumps(PAGES_MANIFEST),
    "a.js": "var shared = 'here'",
    "b.js": CLOSER_BACKGROUND,
    "c.js": CLOSER_CONTENT,
    "o.html": "<!doctype html><title>x</title><p id=p></p><script src=/o.js></script>",
    "o.js": "browser.storage.sync.get('seen').then((s) =>"
    " browser.notifications.create({ title: 'Options', message: s.seen + '!' }));",
}


def extensions():
    """Installing the example, using its button and its check; a script that never stops is ended and switched off."""
    APP_ENV["WIKIMANITAS_EXTENSION"] = UNITS_PACKAGE
    pack_the_example()
    app = App(begin="Edit a single page")
    app.open_page("Leuven")
    app.wait_for_editor()
    install_the_example(app)
    use_the_button(app)
    use_the_check(app)
    end_a_script_that_never_stops(app)
    remove_the_example(app)
    app.close()
    del APP_ENV["WIKIMANITAS_EXTENSION"]
    os.remove(UNITS_PACKAGE)


def write_package(package, files):
    """Writes the package of an extension, from the names of its files and their content."""
    with zipfile.ZipFile(package, "w") as archive:
        for name, content in files.items():
            archive.writestr(name, content)


def install_extension(app, name):
    app.click("Install from a file")
    app.click("Install and allow")
    app.text("The extension is installed.")
    assert name in app.js("return document.querySelector('[data-section=extensions]').innerText")


def count_failures(app):
    return app.db("select failures from extension where id like 'endless%'")[0][0]


def pack_the_example():
    """Makes a package of the example in examples/units."""
    example = os.path.join(ROOT, "examples", "units")
    files = {}
    for folder, _, names in os.walk(example):
        for name in names:
            path = os.path.join(folder, name)
            files[os.path.relpath(path, example).replace(os.sep, "/")] = open(path, encoding="utf-8").read()
    write_package(UNITS_PACKAGE, files)


def install_the_example(app):
    assert "Extensions" not in app.js("return " + TOOL_BUTTONS)
    app.click("Settings")
    app.click("Extensions")
    app.click("Install from a file")
    app.text("It does not use the internet itself.")
    app.unfold()
    app.text("Proposes changes, which you see before you publish")
    app.shot("z1-extension")
    app.click("Cancel")
    install_extension(app, "Units")


def use_the_button(app):
    app.tab("Leuven")
    app.fill("New text of the page", "😀 Het is 5km ver en weegt 3,5kg.")
    app.click("Extensions")
    app.click("Space before units")
    app.text("Places changed: 2. In all pages so far: 2.")
    assert app.js("return " + EDITOR_TEXT) == "😀 Het is 5 km ver en weegt 3,5 kg."
    assert app.db("select 1 from page where draft like '%5 km%'") is not None
    app.shot("z2-extension")
    app.click("Space before units")
    app.text("Every unit has a space already.")


def use_the_check(app):
    app.fill("New text of the page", "😀 Het is 5km ver.<ref>x</ref><ref name=a>y</ref><ref name=a />")
    app.click("Check text")
    app.text("2 footnotes")
    app.text("There is no space before the unit")
    app.shot("z3-extension")
    app.click("Apply")
    app.wait(EDITOR_TEXT + "?.startsWith('😀 Het is 5 km ver.<')", "applied")


def end_a_script_that_never_stops(app):
    """One that never stops: the engine cannot end this loop itself."""
    write_package(
        UNITS_PACKAGE,
        {
            "manifest.json": json.dumps(
                {
                    "manifest_version": 3,
                    "name": "Endless",
                    "version": "1",
                    "browser_specific_settings": {"gecko": {"id": "endless@example.org"}},
                    "background": {"scripts": ["a.js"]},
                    "wikimanitas": {
                        "api": 1,
                        "permissions": ["page.read"],
                        "checks": [{"id": "x", "title": "Endless"}],
                    },
                }
            ),
            "a.js": "wikimanitas.checks.onRun.addListener(()=>{const t='ab'.repeat(1.5e5);for(;;)t.split('')})",
        },
    )
    app.click("Settings")
    install_extension(app, "Endless")
    app.tab("Leuven")
    if not app.js("return !!document.querySelector('section[aria-label=\"Check text\"]')"):
        app.click("Check text")
    for number in (1, 2):
        app.text("Endless took too long and was stopped.", timeout=20)
        time.sleep(2)
        assert count_failures(app) == number
        app.fill("New text of the page", f"Tekst {number}")
        deadline = time.time() + 20
        while count_failures(app) == number and time.time() < deadline:
            time.sleep(0.3)
    app.text("failed three times in a row", timeout=20)
    assert app.db("select enabled from extension where id like 'endless%'") == [(0,)]


def remove_the_example(app):
    app.click("Settings")
    app.js(
        "[...document.querySelectorAll('[data-section=extensions] section[aria-label=Units] button')]"
        ".find(x=>x.innerText==='Remove').click()"
    )
    app.click("Yes, remove it")
    app.text("Deleted.")
    assert app.db("select id from extension") == [("endless@example.org",)]


def catalog():
    """The catalog shows what is on our list, installs it after you agree, and refuses a file that is not the right
    one."""
    app = App(begin=None)
    app.click("Settings")
    app.click("Catalog")
    app.text("About Closer")
    assert "Unknown" not in app.body_text()
    app.shot("z7-catalog")
    press_in_catalog(app, "Install Damaged")
    app.text("The download of this extension is not right.")
    assert app.db("select id from extension") == []
    press_in_catalog(app, "Install Closer")
    app.text("Install and allow")
    app.unfold()
    app.text("Works in previews")
    app.shot("z8-catalog")
    app.click("Install and allow")
    app.text("The extension is installed.")
    app.text("✓ Installed")
    assert app.db("select id from extension") == [("deletetabnorestart@hugsmile.eu",)]
    app.close()


def press_in_catalog(app, label):
    """Clicks a button in the catalog of extensions, by its label."""
    app.js('document.querySelector(`[data-section=catalog] button[aria-label="${arguments[0]}"]`).click()', label)


def userscript():
    """A user script from the catalog patrols and thanks on the watchlist, only after a key, and thanks once for
    each edit."""
    app = App(begin=None, testmode=False)
    install_the_script(app)
    open_the_watchlist(app)
    thank_with_a_key(app)
    patrol_with_a_key(app)
    # After a restart it still knows whom you thanked.
    assert app.db("select rev from thanked") == [(3103,)]
    app.close()


def install_the_script(app):
    mock("/patrol")
    app.click("Settings")
    app.click("Extensions")
    app.text("Install from a file")
    app.click("Catalog")
    app.text("About Firepatrol")
    app.text("View on greasyfork.org")
    app.shot("z9-script")
    app.js("document.querySelector('[data-section=catalog] button[aria-label=\"Install Firepatrol\"]').click()")
    app.text("On your watchlist it can mark a change")
    app.click("Install and allow")
    app.text("The extension is installed.")


def open_the_watchlist(app):
    app.new_tab("Watchlist")
    app.wait(CHOSEN_CHANGE + "==='Tram 1'", "the first change")
    app.wait("!!document.querySelector('iframe.after-change')", "preview below the difference")
    app.wait(SCRIPT_FRAME, "the script")
    time.sleep(1.5)
    assert app.edits() == [], "without a key nothing happens"


def thank_with_a_key(app):
    app.press("t")
    app.text("has been thanked.")
    app.text("✓ Thanked")
    app.press("t")
    time.sleep(1)
    assert app.edits() == [{"thank": "3103"}], app.edits()
    app.shot("z10-script")


def patrol_with_a_key(app):
    app.press("m")
    app.text("Tram 1: marked as patrolled.")
    app.wait(CHOSEN_CHANGE + "==='Fiets'", "the next change")
    assert app.last_edit() == {"patrol": "3103"} and "Tram 1" not in app.js(
        "return document.querySelector('nav').innerText"
    )
    app.wait(SCRIPT_FRAME, "the script")
    app.press("m")
    app.text("Fiets: marked as patrolled.")
    app.wait(CHOSEN_CHANGE + "==='Bus'", "the last change")
    app.wait(SCRIPT_FRAME, "the script")
    edit_count = len(app.edits())
    app.press("m")
    time.sleep(1)
    assert app.js("return " + CHOSEN_CHANGE) == "Bus" and "Watchlist" in app.tabs() and len(app.edits()) == edit_count


def pages_extension():
    """An extension for a browser works in a preview: it closes and opens tabs, remembers something, and cannot
    reach the app."""
    APP_ENV["WIKIMANITAS_EXTENSION"] = PAGES_PACKAGE
    write_package(PAGES_PACKAGE, PAGES_FILES)
    app = App(begin="Edit a single page")
    install_the_closer(app)
    run_in_a_preview(app)
    click_with_the_middle_button(app)
    open_its_settings(app)
    allow_other_screens(app)
    app.close()
    del APP_ENV["WIKIMANITAS_EXTENSION"]
    os.remove(PAGES_PACKAGE)


def corner_of_the_preview(app):
    """Where the top left corner of the preview is in the window."""
    return app.js(
        "const r=document.querySelector('iframe.in-page').getBoundingClientRect();"
        "return [Math.round(r.left),Math.round(r.top)]"
    )


def allowed_places(app):
    return app.db("select places from extension")[0][0]


def install_the_closer(app):
    app.click("Settings")
    app.click("Extensions")
    app.click("Install from a file")
    app.text("It does not use the internet itself.")
    app.unfold()
    app.text("Works in previews")
    app.shot("z4-pages")
    app.click("Install and allow")
    app.text("The extension is installed.")


def run_in_a_preview(app):
    app.new_tab("Edit a single page")
    app.open_page("Brugge")
    app.wait_for_editor()
    app.press("v")
    app.wait("!!document.querySelector('iframe.in-page:not([srcdoc])')", "closed-off frame")
    app.text(
        "| app closed | no internet | /wiki/Brugge | Brugge | 5 | no commands | "
        + ("http://wmext.page.localhost" if WINDOWS else "wmext://page.localhost")
    )
    app.shot("z5-pages")


def click_with_the_middle_button(app):
    x, y = corner_of_the_preview(app)
    # Only on Windows: the driver of WebKit presses the middle button, and then lets go of the left one.
    if WINDOWS:
        # The first link is in the list below the first paragraph.
        app.mouse(x + 60, y + 72, 1)
        app.wait("document.querySelectorAll('.tab').length>=4", "a tab in the background")
        tabs = app.tabs()
        assert tabs[tabs.index("Brugge") + 1] == "Gent", tabs
        assert app.js("return document.querySelector('.tab[data-active=true]').innerText").strip().startswith("Brugge")
        app.mouse(x + 400, y + 30, 1)
        app.wait("![...document.querySelectorAll('.tab .name')].some(b=>b.innerText.trim()==='Brugge')", "tab closed")
        assert "Gent" in app.tabs()


def open_its_settings(app):
    app.tab("Settings")
    app.click("Extensions")
    app.js(
        "document.querySelector('[data-section=extensions] section[aria-label=Closer] p + p button, "
        "[data-section=extensions] section[aria-label=Closer] details + p button').click()"
    )
    app.wait("!!document.querySelector('dialog iframe')", "its settings")
    app.text("Options: Brugge!")
    app.shot("z6-pages")


def allow_other_screens(app):
    """Outside previews only after you allow it."""
    app.js("document.querySelector('dialog button').click()")
    assert (
        allowed_places(app) is None
        and app.js("return document.querySelectorAll('iframe[title=WikiManitas]').length") == 0
    )
    app.js(
        "[...document"
        ".querySelectorAll('[data-section=extensions] section[aria-label=Closer] label.screens')]"
        ".find(l=>l.innerText.includes('other screens')).querySelector('input').click()"
    )
    app.wait("!!document.querySelector('iframe[title=WikiManitas]')", "a frame for the screen")
    assert json.loads(allowed_places(app)) == ["screens"]
    if WINDOWS:
        x, y = app.js(
            "const r=document.querySelector('.screen').getBoundingClientRect();"
            "return [Math.round(r.right-40),Math.round(r.bottom-80)]"
        )
        time.sleep(1)
        app.mouse(x, y, 1)
        app.wait(
            "![...document.querySelectorAll('.tab .name')].some(b=>b.innerText.trim()==='Settings')", "Settings closed"
        )
