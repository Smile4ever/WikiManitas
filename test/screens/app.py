"""The app as a test operates it: start it, click, type, read the screen, and look in its database."""

import atexit
import base64
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import time

from screens.environment import (
    APP_BIN,
    APP_ENV,
    DEBUG_PORT,
    DRIVER,
    DRIVER_PORT,
    FIRST_DATA_FOLDER,
    MOCK,
    MOCK_PORT,
    SHOTS,
    TEMP_FOLDER,
    TEST_FOLDER,
    WINDOWS,
    http,
    mock,
    stop,
)

# The simulated wiki is Dutch; a new installation has English lists.
DUTCH_LISTS = {
    "categories": ["Informatica", "Mobiliteit"],
    "words": ["momenteel", "op dit moment", "onlangs", "tegenwoordig"],
}

# Gives a field a value, as if somebody typed or chose it. The field is found by its label, or by its aria-label.
FILL = """
const a = arguments[0],
  ls = [...document.querySelectorAll('label')],
  l =
    ls.find((l) => l.innerText.trim().split('\\n')[0].trim() === a) ??
    ls.find((l) => l.innerText.trim().startsWith(a));
const e =
  l?.querySelector('input,select,textarea') ??
  document.querySelector(`[aria-label="${arguments[0]}"]`);
if (!e) return false;
if (e.type === 'checkbox' || e.type === 'radio') {
  if (e.checked !== arguments[1]) e.click();
  return true;
}
e.value = arguments[1];
e.dispatchEvent(new Event('input', { bubbles: true }));
e.dispatchEvent(new Event('change', { bubbles: true }));
return true;
"""


class App:
    """The running app, with a simulated server and a driver of its own."""

    last = None  # the app that was started last, for the screenshot when a test fails
    test_name = ""
    data_folder = FIRST_DATA_FOLDER
    folder_number = 0

    def __init__(self, begin="Tasks", **settings):
        """Starts the app with these settings, and opens the part `begin` from the start screen."""
        App.last = self
        if WINDOWS:
            self.use_another_folder()
        shutil.rmtree(App.data_folder, ignore_errors=True)
        os.makedirs(App.data_folder)
        self.write_settings(settings)
        self.start_servers()
        atexit.register(self.close)
        self.start()
        if begin:
            self.pick(begin)

    # Starting and stopping

    def use_another_folder(self):
        """Windows keeps the files of an app that just closed for a moment, so each app gets its own folder."""
        shutil.rmtree(App.data_folder, ignore_errors=True)
        shutil.rmtree(App.data_folder + "-webview", ignore_errors=True)
        App.folder_number += 1
        App.data_folder = os.path.join(TEMP_FOLDER, f"wikimanitas-e2e-{os.getpid()}-{App.folder_number}")
        APP_ENV["WIKIMANITAS_DATA"] = App.data_folder

    def write_settings(self, settings):
        """Makes the database of the app, with the settings for a test."""
        everything = {
            "api_url": MOCK + "/w/api.php",
            "user": "TestBot@x",
            "pause": 0,
            "risk_url": MOCK + "/risico",
            "wikidata_query": MOCK + "/sparql",
            "language": "en",
            "welcomed": True,
            **DUTCH_LISTS,
            **settings,
        }
        connection = sqlite3.connect(App.data_folder + "/wikimanitas.db")
        connection.execute("CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL)")
        connection.execute("INSERT INTO setting VALUES('all',?)", [json.dumps(everything)])
        connection.commit()
        connection.close()

    def start_servers(self):
        """Starts the simulated server and the driver, and waits until both answer."""
        # On Windows, sys.executable can be a launcher; stopping that leaves the real server running,
        # and the next one would share its port.
        self.mock_server = subprocess.Popen(
            [sys.executable, TEST_FOLDER + "/mock_server.py", str(MOCK_PORT)], env={**os.environ, "PYTHONUTF8": "1"}
        )
        if WINDOWS:
            command = ["node", TEST_FOLDER + "/driver-windows.mjs", str(DRIVER_PORT), str(DEBUG_PORT)]
        else:
            tauri_driver = os.environ.get("TAURI_DRIVER", "tauri-driver")
            command = [tauri_driver, "--port", str(DRIVER_PORT), "--native-port", str(DEBUG_PORT)]
        self.driver = subprocess.Popen(command, env=APP_ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(60):
            time.sleep(0.25)
            try:
                mock("/edits")
                http("GET", DRIVER + "/status")
                break
            except Exception:
                pass

    def start(self, *args):
        """Opens the app itself, with these arguments on its command line."""
        self.session = DRIVER + "/session"
        options = {"application": APP_BIN, "args": list(args)}
        wanted = {"alwaysMatch": {"tauri:options": options, "browserName": "wry"}}
        self.session += "/" + http("POST", self.session, {"capabilities": wanted})["value"]["sessionId"]

    def quit(self):
        """Closes the app, and leaves the simulated server and the driver running."""
        http("DELETE", self.session)

    def restart(self, *args):
        """Closes the app and opens it again, with the same data."""
        self.quit()
        time.sleep(1)
        self.start(*args)

    def close(self):
        """Ends the test: closes the app, the driver and the simulated server."""
        if self.driver.poll() is not None:
            return
        try:
            self.quit()
        except Exception:
            pass
        self.driver.terminate()
        stop(self.mock_server)
        self.driver.wait()
        self.mock_server.wait()
        time.sleep(0.5)

    # Looking and waiting

    def js(self, code, *args):
        """Runs JavaScript in the window. The code finds `args` in `arguments`."""
        return http("POST", self.session + "/execute/sync", {"script": code, "args": list(args)})["value"]

    def body_text(self):
        """All the text on the screen."""
        return self.js("return document.body.innerText")

    def editor_text(self):
        """The wikitext in the editor."""
        return self.js("return document.querySelector('textarea.mono').value")

    def until(self, condition, what, timeout=25):
        """Waits until `condition` holds, for what is not on the screen, such as what the app keeps."""
        end = time.time() + timeout
        while time.time() < end:
            if condition():
                return
            time.sleep(0.15)
        self.shot("error-" + App.test_name)
        raise AssertionError(f"waited in vain for: {what}\n" + self.body_text()[:2500])

    def wait(self, code, what, timeout=25):
        """Waits until this JavaScript expression is true. `what` says in the error what was expected."""
        self.until(lambda: self.js("return (" + code + ")"), what, timeout)

    def text(self, text, **options):
        """Waits until this text is on the screen."""
        self.wait("document.body.innerText.includes(%s)" % json.dumps(text), text, **options)

    def wait_for_editor(self):
        self.wait("!!document.querySelector('textarea.mono')", "the editor")

    def shot(self, name):
        """A picture in the folder SHOTS. With ONLY_ERRORS only when a test fails. A failing screenshot never fails
        the test."""
        if not SHOTS or (not name.startswith("error") and os.environ.get("ONLY_ERRORS")):
            return
        try:
            with open(f"{SHOTS}/{name}.png", "wb") as file:
                file.write(base64.b64decode(http("GET", self.session + "/screenshot", timeout=20)["value"]))
        except Exception as e:
            print("no screenshot", name, e)

    # Tabs and parts of the app

    def pick(self, name):
        """Opens a part from the start screen, or a task from the list of tasks."""
        # On the start screen this is a field, not a button.
        if name in ("Edit a single page", "تعديل صفحة واحدة"):
            self.wait("!!document.querySelector('form.edit input')", name)
            return
        # The log has a link there.
        if name == "Log":
            self.click("View or revert what you published")
            time.sleep(0.4)
            return
        buttons = "[...document.querySelectorAll('.choices li button, .tasks li button')]"
        self.wait(buttons + ".some(b=>b.innerText.includes(%s))" % json.dumps(name), name)
        self.js(buttons + ".find(b=>b.innerText.includes(arguments[0])).click()", name)
        time.sleep(0.4)

    def tab(self, name):
        """Goes to the tab whose name starts like this."""
        self.js(
            "[...document.querySelectorAll('.tab .name')]"
            ".find(b=>b.innerText.trim().startsWith(arguments[0])).click()",
            name,
        )
        time.sleep(0.4)

    def tabs(self):
        """The names of the open tabs."""
        return self.js("return [...document.querySelectorAll('.tab .name')].map(b=>b.innerText.trim())")

    def click_plus(self):
        """The button next to the tabs, which opens the start screen in a new tab."""
        self.js("document.querySelector('.plus').click()")

    def new_tab(self, name):
        """Opens a part in a new tab."""
        self.click_plus()
        time.sleep(0.2)
        self.pick(name)

    def close_tab(self):
        """Closes the tab that is open."""
        self.js("document.querySelector('.tab[data-active=true] .close').click()")

    def new_task(self):
        self.click("New task")
        self.click("Empty task")

    def add_pages(self, titles):
        """Puts pages in the list of a task, one title per line."""
        self.fill("One per line", titles)
        self.click("Add")

    def open_page(self, title):
        """Opens a page in the part "Edit a single page"."""
        self.fill("Title or address", title)
        self.click("Open page")

    def ask_ai(self):
        """Opens the conversation beside the text."""
        # In a wide window the conversation is open already.
        if not self.js("return !!document.querySelector('[aria-label=\"Message to the AI\"]')"):
            self.click("Ask AI")

    def decide_on_edit(self, number, button):
        """Clicks a button of one of the edits that the AI proposed last. The first edit is 0."""
        self.js(
            "[...document.querySelectorAll('.turn:last-child .edits > li')[arguments[0]].querySelectorAll('button')]"
            ".find(b=>b.innerText===arguments[1]).click()",
            number,
            button,
        )
        time.sleep(0.3)

    # Clicking and typing

    def unfold(self):
        """Opens everything that is folded."""
        self.js("document.querySelectorAll('details').forEach(d=>d.open=true)")

    def click(self, text):
        """Clicks the button that starts with this text. A button with exactly this text goes first."""
        starts_so = "b.innerText.trim().startsWith(%s)&&!b.disabled"
        # What is folded has no visible text.
        if not self.js(f"return [...document.querySelectorAll('button')].some(b=>{starts_so % 'arguments[0]'})", text):
            self.unfold()
        self.wait(f"[...document.querySelectorAll('button')].some(b=>{starts_so % json.dumps(text)})", "button " + text)
        self.js(
            "[...document.querySelectorAll('button')]"
            ".filter(b=>!b.disabled&&b.innerText.trim().startsWith(arguments[0]))"
            ".sort((a,b)=>(b.innerText.trim()===arguments[0])-(a.innerText.trim()===arguments[0]))[0].click()",
            text,
        )
        time.sleep(0.25)

    def fill(self, label, value):
        """Gives the field with this label a value: a text, an option, or True and False for a tick."""
        for _ in range(40):
            if self.js(FILL, label, value):
                time.sleep(0.1)
                return
            self.unfold()
            time.sleep(0.15)
        raise AssertionError(f"field {label}\n" + self.body_text()[:2500])

    def select(self, css, value):
        """Chooses the option with this value in a list without a label."""
        self.js(
            f"const s=document.querySelector('{css}');s.value='{value}';"
            "s.dispatchEvent(new Event('change',{bubbles:true}))"
        )

    def select_number(self, css, number):
        """Chooses an option by its place in the list. The first is 0."""
        self.js(
            f"const s=document.querySelector('{css}');s.selectedIndex={number};"
            "s.dispatchEvent(new Event('change',{bubbles:true}))"
        )

    def upload(self, css, name, content):
        """Gives a file to a file field."""
        self.js(
            f"const i=document.querySelector('{css}'),d=new DataTransfer();"
            f"d.items.add(new File([arguments[0]],'{name}'));"
            "i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))",
            content,
        )

    def press(self, key):
        """Presses a key while no field has the focus."""
        self.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true}))", key)
        time.sleep(0.6)

    def mouse(self, x, y, button=0):
        """A real click: it also reaches a frame that this test cannot look into."""
        steps = [
            {"type": "pointerMove", "x": x, "y": y},
            {"type": "pointerDown", "button": button},
            {"type": "pointerUp", "button": button},
        ]
        actions = [{"duration": 0, **step} for step in steps]
        http("POST", self.session + "/actions", {"actions": [{"type": "pointer", "id": "pointer", "actions": actions}]})
        time.sleep(0.4)

    # What the app keeps, and what reached the simulated server

    def db(self, query):
        """The rows that a query finds in the database of the app."""
        # Closed right away: an open connection keeps the app from replacing the file.
        connection = sqlite3.connect(App.data_folder + "/wikimanitas.db")
        try:
            return connection.execute(query).fetchall()
        finally:
            connection.close()

    def change_db(self, query, values=()):
        """Changes the database behind the back of the app."""
        connection = sqlite3.connect(App.data_folder + "/wikimanitas.db")
        connection.execute(query, values)
        connection.commit()
        connection.close()

    def saved_settings(self):
        """The settings as the app keeps them."""
        return json.loads(self.db("select value from setting where key='all'")[0][0])

    def read_export(self):
        """Prints the file that the app just exported, and removes it."""
        path = self.js("return document.querySelector('[role=status]').innerText").split("Saved as ")[1].strip()
        print(open(path, encoding="utf-8").read())
        os.remove(path)

    def edits(self):
        """Everything that the app saved on the simulated wikis, the oldest first."""
        return mock("/edits")

    def last_edit(self):
        return self.edits()[-1]

    def requests_to_the_ai(self):
        """How often the app asked the AI something."""
        return len(mock("/routes"))
