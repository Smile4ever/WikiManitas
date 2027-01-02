"""Operates the real app through tauri-driver (on Windows: driver-windows.mjs) against test/mock_server.py. See docs/development.md."""

import tempfile, traceback, atexit, json, os, re, shutil, socket, sqlite3, subprocess, sys, time, urllib.request, base64
from concurrent.futures import ThreadPoolExecutor, as_completed

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.environ.get("APP_BIN") or os.path.join(HERE, "../src-tauri/target/debug/wikimanitas")
WINDOWS = sys.platform == "win32"
SHOTS = os.environ.get("SHOTS")
if WINDOWS and not os.environ.get("APP_BIN"):
    APP += ".exe"


def ports():
    """Four ports that no other run uses, not even one from another folder. The first stays taken while this process runs: that reserves the rest.
    They are below the ports that the system hands out by itself."""
    for first in range(20000, 30000, 10):
        taken = []
        try:
            for n in range(4):
                s = socket.socket()
                taken.append(s)
                s.bind(("127.0.0.1", first + n))
        except OSError:
            for s in taken:
                s.close()
            continue
        for s in taken[1:]:
            s.close()
        return taken[0], first + 1, first + 2, first + 3
    raise RuntimeError("no free ports")


RESERVED, MOCK_PORT, DRIVER_PORT, DEBUG_PORT = ports()
MOCK = f"http://127.0.0.1:{MOCK_PORT}"
DRIVER = f"http://127.0.0.1:{DRIVER_PORT}"
DATA = os.path.join(tempfile.gettempdir() if WINDOWS else "/tmp", f"wikimanitas-e2e-{MOCK_PORT}")
ROUND = 0
TEST = ""
sys.stdout.reconfigure(encoding="utf-8")
env = {
    **os.environ,
    "WIKIMANITAS_DATA": DATA,
    "WIKIMANITAS_TEST": "1",
    "WIKIMANITAS_RELEASES": MOCK + "/release",
    "WIKIMANITAS_ADDONS": MOCK,
    "WIKIMANITAS_SEARCH": MOCK + "/zoek",
    "WIKIMANITAS_UPDATE_KEY": "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEI5QTdDNkFGNjVGNEY1RTEKUldUaDlmUmxyOGFudWRyckpDVHd0U0laNXQ3TUlKZTZkMHV1aWhneTBha2xVbEUvOTkyTUlWTUUK",
    "WIKIMANITAS_WIKIDATA": MOCK + "/wd",
    "WIKIMANITAS_QUARRY": MOCK,
    "WIKIMANITAS_VERSIONS": MOCK + "/meuktracker",
    "WIKIMANITAS_GITHUB": MOCK,
    "WIKIMANITAS_MODELS": MOCK + "/models/",
    "WIKIMANITAS_COMMONS": MOCK + "/w/api.php",
    "WIKIMANITAS_IABOT": MOCK + "/iabot/index.php",
    "WIKIMANITAS_WIKI_MAIN": "secret",
    "WIKIMANITAS_API_KEY": "k",
    "WIKIMANITAS_OPENAI_KEY": "openai-secret",
    "WIKIMANITAS_OPENAI": MOCK,
    "WIKIMANITAS_WIKI_PASS": "secret",
    "ANTHROPIC_API_KEY": "sk-test",
    "ANTHROPIC_BASE_URL": MOCK,
    "WIKIMANITAS_ARCHIVE": MOCK + "/archief",
    "NO_PROXY": "127.0.0.1,localhost",
    "no_proxy": "127.0.0.1,localhost",
    "WEBKIT_DISABLE_COMPOSITING_MODE": "1",
    "LIBGL_ALWAYS_SOFTWARE": "1",
    "APP_BIN": APP,
    "PYTHONUTF8": "1",
    "XDG_DOWNLOAD_DIR": DATA,
    **({} if WINDOWS else {"XDG_DATA_HOME": DATA + "-webview"}),
}
op = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def http(m, u, b=None, timeout=60):
    r = urllib.request.Request(
        u, method=m, data=None if b is None else json.dumps(b).encode(), headers={"content-type": "application/json"}
    )
    try:
        return json.loads(op.open(r, timeout=timeout).read() or b"null")
    except urllib.error.HTTPError as e:
        raise RuntimeError(e.read().decode()[:3500])


def stop(p):
    if WINDOWS:
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True)
    p.terminate()


# The simulated wiki is Dutch; a new installation has English lists.
DUTCH_LISTS = {
    "categories": ["Informatica", "Mobiliteit"],
    "words": ["momenteel", "op dit moment", "onlangs", "tegenwoordig"],
}


class App:
    last = None

    def __init__(s, begin="Tasks", **inst):
        App.last = s
        if WINDOWS:
            s.other_folder()
        shutil.rmtree(DATA, ignore_errors=True)
        os.makedirs(DATA)
        c = sqlite3.connect(DATA + "/wikimanitas.db")
        c.execute("CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL)")
        c.execute(
            "INSERT INTO setting VALUES('all',?)",
            [
                json.dumps(
                    {
                        "api_url": MOCK + "/w/api.php",
                        "user": "TestBot@x",
                        "pause": 0,
                        "risk_url": MOCK + "/risico",
                        "wikidata_query": MOCK + "/sparql",
                        "language": "en",
                        "welcomed": True,
                        **DUTCH_LISTS,
                        **inst,
                    }
                )
            ],
        )
        c.commit()
        c.close()
        # On Windows, sys.executable can be a launcher; stopping that leaves the real server running, and the next one would share its port.
        s.mock = subprocess.Popen(
            [sys.executable, HERE + "/mock_server.py", str(MOCK_PORT)], env={**os.environ, "PYTHONUTF8": "1"}
        )
        s.drv = subprocess.Popen(
            (
                ["node", HERE + "/driver-windows.mjs", str(DRIVER_PORT), str(DEBUG_PORT)]
                if WINDOWS
                else [
                    os.environ.get("TAURI_DRIVER", "tauri-driver"),
                    "--port",
                    str(DRIVER_PORT),
                    "--native-port",
                    str(DEBUG_PORT),
                ]
            ),
            env=env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        for _ in range(60):
            time.sleep(0.25)
            try:
                http("GET", MOCK + "/edits")
                http("GET", DRIVER + "/status")
                break
            except Exception:
                pass
        atexit.register(s.close)
        s.start()
        if begin:
            s.pick(begin)

    def other_folder(s):
        """Windows keeps the files of an app that just closed for a moment, so each app gets its own folder."""
        global DATA, ROUND
        shutil.rmtree(DATA, ignore_errors=True)
        shutil.rmtree(DATA + "-webview", ignore_errors=True)
        ROUND += 1
        DATA = os.path.join(tempfile.gettempdir(), f"wikimanitas-e2e-{os.getpid()}-{ROUND}")
        env["WIKIMANITAS_DATA"] = DATA

    def start(s, *args):
        s.u = DRIVER + "/session"
        s.u += (
            "/"
            + http(
                "POST",
                s.u,
                {
                    "capabilities": {
                        "alwaysMatch": {"tauri:options": {"application": APP, "args": list(args)}, "browserName": "wry"}
                    }
                },
            )["value"]["sessionId"]
        )

    def pick(s, n):
        # On the start screen this is a field, not a button.
        if n in ("Edit a single page", "تعديل صفحة واحدة"):
            s.wait("!!document.querySelector('form.edit input')", n)
            return
        # The log has a link there.
        if n == "Log":
            s.click("View or revert what you published")
            time.sleep(0.4)
            return
        s.wait(
            "[...document.querySelectorAll('.choices li button, .tasks li button')].some(b=>b.innerText.includes(%s))"
            % json.dumps(n),
            n,
        )
        s.js(
            "[...document.querySelectorAll('.choices li button, .tasks li button')].find(b=>b.innerText.includes(arguments[0])).click()",
            n,
        )
        time.sleep(0.4)

    def tab(s, n):
        s.js(
            "[...document.querySelectorAll('.tab .name')].find(b=>b.innerText.trim().startsWith(arguments[0])).click()",
            n,
        )
        time.sleep(0.4)

    def tabs(s):
        return s.js("return [...document.querySelectorAll('.tab .name')].map(b=>b.innerText.trim())")

    def newtab(s, n):
        s.js("document.querySelector('.plus').click()")
        time.sleep(0.2)
        s.pick(n)

    def js(s, code, *a):
        return http("POST", s.u + "/execute/sync", {"script": code, "args": list(a)})["value"]

    def wait(s, code, what, timeout=25):
        end = time.time() + timeout
        while time.time() < end:
            if s.js("return (" + code + ")"):
                return
            time.sleep(0.15)
        s.shot("error-" + TEST)
        raise AssertionError(f"waited in vain for: {what}\n" + s.js("return document.body.innerText")[:2500])

    def text(s, t, **k):
        s.wait("document.body.innerText.includes(%s)" % json.dumps(t), t, **k)

    def until(s, true, what, timeout=25):
        """Like wait, for what is not on the screen, such as what the app keeps."""
        end = time.time() + timeout
        while time.time() < end:
            if true():
                return
            time.sleep(0.15)
        s.shot("error-" + TEST)
        raise AssertionError(f"waited in vain for: {what}\n" + s.js("return document.body.innerText")[:2500])

    def unfold(s):
        s.js("document.querySelectorAll('details').forEach(d=>d.open=true)")

    def click(s, t):
        # What is folded has no visible text.
        if not s.js(
            "return [...document.querySelectorAll('button')].some(b=>b.innerText.trim().startsWith(arguments[0])&&!b.disabled)",
            t,
        ):
            s.unfold()
        s.wait(
            "[...document.querySelectorAll('button')].some(b=>b.innerText.trim().startsWith(%s)&&!b.disabled)"
            % json.dumps(t),
            "button " + t,
        )
        s.js(
            "[...document.querySelectorAll('button')].filter(b=>!b.disabled&&b.innerText.trim().startsWith(arguments[0])).sort((a,b)=>(b.innerText.trim()===arguments[0])-(a.innerText.trim()===arguments[0]))[0].click()",
            t,
        )
        time.sleep(0.25)

    def newtask(s):
        s.click("New task")
        s.click("Empty task")

    def ask_ai(s):
        # In a wide window the conversation is open already.
        if not s.js("return !!document.querySelector('[aria-label=\"Message to the AI\"]')"):
            s.click("Ask AI")

    def fill(s, label, w):
        for _ in range(40):
            if s._fill(label, w):
                time.sleep(0.1)
                return
            s.unfold()
            time.sleep(0.15)
        raise AssertionError(f"field {label}\n" + s.js("return document.body.innerText")[:2500])

    def _fill(s, label, w):
        return s.js(
            """const a=arguments[0],ls=[...document.querySelectorAll('label')],l=ls.find(l=>l.innerText.trim().split('\\n')[0].trim()===a)??ls.find(l=>l.innerText.trim().startsWith(a));const e=l?.querySelector('input,select,textarea')??document.querySelector(`[aria-label="${arguments[0]}"]`);if(!e)return false;
          if(e.type==='checkbox'||e.type==='radio'){if(e.checked!==arguments[1])e.click();return true}
          e.value=arguments[1];e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}));return true""",
            label,
            w,
        )

    def onkey(s, k):
        (
            s.js(
                "document.activeElement?.blur();window.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true}))",
                k,
            )
            if False
            else s.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true}))", k)
        )
        time.sleep(0.6)

    def act(s, *actions, kind="pointer"):
        http(
            "POST",
            s.u + "/actions",
            {"actions": [{"type": kind, "id": kind, "actions": [{"duration": 0, **x} for x in actions]}]},
        )
        time.sleep(0.4)

    def mouse(s, x, y, button=0, times=1):
        """A real click: it also reaches a frame that this test cannot look into."""
        s.act(
            {"type": "pointerMove", "x": x, "y": y},
            *[{"type": t, "button": button} for t in ("pointerDown", "pointerUp") * times],
        )

    def shot(s, n):
        """A picture in the folder SHOTS. With ONLY_ERRORS only when a test fails. A failing screenshot never fails the test."""
        if not SHOTS or (not n.startswith("error") and os.environ.get("ONLY_ERRORS")):
            return
        try:
            open(f"{SHOTS}/{n}.png", "wb").write(
                base64.b64decode(http("GET", s.u + "/screenshot", timeout=20)["value"])
            )
        except Exception as e:
            print("no screenshot", n, e)

    def db(s, q):
        # Closed right away: an open connection keeps the app from replacing the file.
        c = sqlite3.connect(DATA + "/wikimanitas.db")
        try:
            return c.execute(q).fetchall()
        finally:
            c.close()

    def read_export(s):
        p = s.js("return document.querySelector('[role=status]').innerText").split("Saved as ")[1].strip()
        print(open(p, encoding="utf-8").read())
        os.remove(p)

    def edits(s):
        return http("GET", MOCK + "/edits")

    def close(s):
        if s.drv.poll() is not None:
            return
        try:
            http("DELETE", s.u)
        except Exception:
            pass
        s.drv.terminate()
        stop(s.mock)
        s.drv.wait()
        s.mock.wait()
        time.sleep(0.5)


def workbench():
    a = App(testmode=False)
    a.shot("1-leeg")
    a.newtask()
    a.text("Get pages")
    a.fill("Category", "Werk")
    a.click("Get")
    a.text("5 pages found, 5 new")
    a.fill("One per line", "[[Bestaat niet]]")
    a.click("Add")
    a.text("6 pages in this task")
    a.shot("2-lijst")
    a.click("2. Edits")
    a.click("Add rule")
    a.fill("Find, rule 1", r"\b([Dd])efinitif\b")
    a.fill("Replace with, rule 1", "$1efinitief")
    a.fill("Regex, rule 1", True)
    a.fill("Remove double words", True)
    a.fill("Even out spaces around", True)
    a.fill("Add an archive link", True)
    a.fill("Replace, per line", "Oud > Nieuw")
    a.fill("Example text", "een definitif plan")
    a.click("Try out")
    a.text("een definitief plan")
    a.shot("3-regels")
    a.fill("Replace with, rule 1", "$1efinitief")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("6 pages processed, 3 with changes")
    a.text("Approve and publish")
    a.shot("4-beoordelen")
    st = dict(a.db("select title,status||':'||reason from page"))
    print(st)
    assert (
        st["Omleiding"] == "skipped:Redirect"
        and st["Bestaat niet"].endswith("does not exist")
        and "in use" in st["Bezig"]
    )
    # The page that is ready first is open, and that is not always the first of the list.
    a.js("[...document.querySelectorAll('nav .row')].find(x=>x.querySelector('strong').innerText==='Gent').click()")
    a.wait("document.querySelector('nav .row[aria-current=true] strong')?.innerText==='Gent'", "Gent chosen")
    a.onkey("v")
    a.wait("!!document.querySelector('iframe')?.srcdoc", "example")
    a.shot("5-voorbeeld")
    assert a.js("return document.title") == "Category: Werk – WikiManitas"
    a.onkey("v")
    a.onkey("g")
    a.text("Gent: published.")
    e = a.edits()
    assert len(e) == 1, e
    t = e[0]["text"]
    print(t, e[0]["summary"])
    for x in [
        "definitief de mooiste",
        "== Kop ==",
        "|archiefurl=https://web.archive.org/web/20090601120000/",
        "|archiefdatum=1 juni 2009 |dodeurl=ja}}</ref>",
        "[[Categorie:Nieuw]]",
    ]:
        assert x in t, x
    a.onkey("a")
    a.text("Brugge: rejected.")
    # conflict: somebody edits Leuven just before saving
    http("GET", MOCK + "/bewerk_leuven")
    a.onkey("g")
    a.text("changed in the meantime")
    assert len(a.edits()) == 1
    # nothing left to review, so the next round starts by itself
    a.wait("[...document.querySelectorAll('nav .row strong')].some(x=>x.innerText==='Leuven')", "Leuven again")
    a.text("Approve and publish")
    a.onkey("b")
    a.wait("!!document.querySelector('textarea.mono')", "bewerkveld")
    a.fill("New text of the page", a.js("return document.querySelector('textarea.mono').value") + "\nMet de hand.")
    time.sleep(0.5)
    a.shot("6-bewerken")
    a.click("Approve and publish")
    a.text("Leuven: published.")
    t = a.edits()[1]["text"]
    print(t)
    assert "Extra definitief." in t and "{{x|definitif}}" in t and t.endswith("Met de hand.")
    a.click("Export log")
    a.text("Saved as")
    a.read_export()
    # AI instruction through the installed Claude Code CLI
    a.click("2. Edits")
    a.click("Export")
    a.text(".json")
    a.read_export()
    a.click("Copy")
    a.wait("document.querySelector('.name input').value.startsWith('Copy of')", "Copy of")
    a.fill("What should the AI", "Maak de toon neutraal.")
    a.click("Save")
    a.click("1. List")
    a.fill("One per line", "Brugge\nOmleiding")
    a.click("Add")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("2 pages processed, 1 with", timeout=60)
    a.text("neutrale formulering")
    a.text("did not fit exactly")
    a.shot("7-ai")
    assert a.js("return [...document.querySelectorAll('.sam input')][0].value").endswith("mens)") is False
    a.click("2. Edits")
    a.click("Remove")
    a.text("The task is in the trash for 30 days.")
    assert a.db("select count(*) from task where single=3")[0][0] == 1
    # Without a task the tab shows all tasks; a task that is open elsewhere is not opened twice.
    a.wait("!!document.querySelector('.tasks')", "list of tasks")
    assert "Tasks" in a.tabs(), a.tabs()
    n = len(a.tabs())
    a.pick("Category: Werk")
    assert "Tasks" not in a.tabs() and len(a.tabs()) == n - 1, a.tabs()
    a.click("All tasks")
    a.pick("Category: Werk")
    a.text("1. List")
    a.shot("8-taken")
    a.js("document.querySelector('.title button').click()")
    a.fill("Name of the task", "Spelling")
    a.js("document.querySelector('input.title')?.dispatchEvent(new FocusEvent('blur'))")
    a.wait("document.querySelector('.tab[data-active=true] .name').innerText.trim()==='Spelling'", "renamed")
    a.wait("document.title==='Spelling – WikiManitas'", "title of the window")
    assert a.db("select name from task where single=0") == [("Spelling",)]
    a.close()


def automatic():
    """Saving without review: only what is certain, with a stop, and never with the AI. And the risks of a rule."""

    def begin(titles, rules, **inst):
        a = App(**{"testmode": False, **inst})
        a.newtask()
        a.fill("One per line", titles)
        a.click("Add")
        a.text("pages in this task")
        a.click("2. Edits")
        for n, (x, y) in enumerate(rules, 1):
            a.click("Add rule")
            a.fill(f"Find, rule {n}", x)
            a.fill(f"Replace with, rule {n}", y)
        a.click("Save")
        a.text("Task saved.")
        return a

    a = begin("Gent\nBrugge\nLeuven", [("definitif", "definitief"), ("netjes", "[[netjes")], botflag=False)
    a.click("3. Run")
    a.click("Save automatically")
    a.text("These edits are made by TestBot.")
    a.text("They get no bot flag")
    assert a.edits() == []
    a.shot("auto-1")
    a.click("Yes: save up to 25")
    a.text("2 pages saved automatically. 1 page is waiting for your review.")
    assert [e["pageid"] for e in a.edits()] == ["11", "15"] and dict(a.db("select title,status from page")) == {
        "Gent": "published",
        "Leuven": "published",
        "Brugge": "ready",
    }, a.edits()
    a.text("Approve and publish")
    assert a.js("return document.querySelector('nav .row strong').innerText") == "Brugge"
    a.shot("auto-2")
    a.click("2. Edits")
    a.fill("What should the AI", "x")
    a.click("Save")
    a.text("Task saved.")
    a.click("3. Run")
    a.text("Calculate proposals")
    assert "Save automatically" not in a.js("return document.body.innerText")
    a.close()
    # afterwards the computer can go to sleep: with a countdown, that this test cancels
    a = begin("Gent\nLeuven", [("definitif", "definitief")], pause=4)
    a.click("3. Run")
    a.click("Save automatically")
    a.click("Yes: save up to")
    a.fill("When this is finished", "sleep")
    a.text("The computer goes to sleep in", timeout=40)
    a.click("Cancel")
    time.sleep(1.5)
    assert "goes to sleep" not in a.js("return document.body.innerText")
    a.close()
    # the wiki is away for longer than the short attempts of a request take (5 s): it waits and goes on
    a = begin("Gent\nLeuven", [("definitif", "definitief")])
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("2 with changes")
    a.click("2. Edits")
    a.click("1. List")
    a.fill("One per line", "Brugge")
    a.click("Add")
    a.text("3 pages in this task")
    a.click("4. Review")
    http("GET", MOCK + "/away")
    a.click("3. Run")
    a.click("Save automatically")
    a.click("Yes: save up to")
    a.text("Trying again in a minute.")
    a.text("pages saved automatically.", timeout=40)
    assert [e["pageid"] for e in a.edits()] == ["11", "15"], a.db("select title,status,reason from page")
    a.close()
    # stopping during the pause: the next page is not saved
    a = begin("Gent\nLeuven", [("definitif", "definitief")], pause=4)
    a.click("3. Run")
    a.click("Save automatically")
    a.click("Yes: save up to")
    a.wait(
        "document.body.innerText.includes('Saving automatically: Leuven') || document.body.innerText.includes('Gent')",
        "first page",
    )
    for _ in range(60):
        if a.edits():
            break
        time.sleep(0.1)
    a.click("Stop")
    a.text("Stopped. 1 page saved automatically.")
    time.sleep(4.5)
    assert len(a.edits()) == 1, a.edits()
    a.close()
    # the risks of a rule
    a = begin("Gent\nBrugge", [("net", "netwerk")])
    a.click("Estimate risks with AI")
    a.text("Medium risk", timeout=60)
    a.text("Changed 1 of 2 pages. The AI looked at 1 change and calls 1 wrong.")
    a.text("Het internetwerk is groot.")
    a.shot("auto-3")
    a.click("Use this rule")
    assert a.js(
        "return document.querySelector('[aria-label=\"Find, rule 1\"]').value"
    ) == r"\bnet\b" and "Medium risk" not in a.js("return document.body.innerText")
    a.close()
    # test mode publishes nothing
    a = begin("Gent\nBrugge", [("definitif", "definitief")], testmode=True)
    a.click("3. Run")
    a.click("Save automatically")
    a.click("Yes: approve up to")
    a.text("1 page approved in test mode, not published.")
    assert a.edits() == []
    a.close()


def parity():
    """What AutoWikiBrowser can do as well: more lists, a program, new pages, page actions, rules after the corrections."""
    a = App(testmode=False)
    a.newtask()
    titles = lambda: [t for t, in a.db("select title from page order by sequence,id")]

    def source(kind, **fields):
        a.js(
            "const s=document.querySelector('select');s.value=arguments[0];s.dispatchEvent(new Event('change',{bubbles:true}))",
            kind,
        )
        time.sleep(0.3)
        for k, v in fields.items():
            a.fill(k.replace("_", " "), v)
        a.click("Get")

    source("checkwiki", Number_of_the_error="16")
    a.text("2 pages found, 2 new in the list.")
    a.shot("awb-lijst")
    source("links_red", Red_links="Gent")
    a.text("1 page found, 1 new")
    source("here_redirects", Links_to_a_page="Gent")
    a.text("3 pages found, 2 new")
    assert titles() == ["Gent", "Brugge", "Nieuwstad", "Omleiding", "Leuven"], titles()
    source("page_hidden", Hidden="Gent")
    a.text("1 page found, 1 new")
    assert "Categorie:Verborgen" in titles()
    a.fill("Also their talk pages", True)
    source("all_redirects")
    a.text("2 pages found, 1 new")
    assert "Overleg:Gent" in titles()
    a.fill("Also their talk pages", False)
    source("web", Address=MOCK + "/tabel", Pattern="<td>(.*?)</td>")
    a.text("2 pages found, 0 new")
    a.js(
        "const s=document.querySelector('select');s.value='websearch';s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    time.sleep(0.3)
    a.fill("Search for", "mooiste stad")
    a.click("Open the search")
    a.text("The search is open in a separate window.")
    time.sleep(1.5)
    a.shot("awb-search")
    a.click("Add the pages from the window")
    a.text("2 pages found, 1 new")
    assert "Brugge (stad)" in titles(), titles()
    a.js("const s=document.querySelector('select');s.value='web';s.dispatchEvent(new Event('change',{bubbles:true}))")
    time.sleep(0.3)
    a.unfold()
    a.js("[...document.querySelectorAll('button')].filter(b=>b.innerText.trim()==='Keep only these').at(-1).click()")
    a.text("removed from the list.")
    assert "Overleg:Gent" not in titles(), titles()
    a.unfold()
    a.click("Replace redirects by")
    a.text("1 page replaced in the list.")
    assert "Omleiding" not in titles() and titles().count("Gent") == 1, titles()
    a.fill("One per line", "Gent\nNieuwstad\nBrugge")
    a.js("[...document.querySelectorAll('button')].filter(b=>b.innerText.trim()==='Keep only these')[0].click()")
    a.text("3 pages compared")
    assert sorted(titles()) == ["Brugge", "Gent", "Nieuwstad"], titles()
    a.js("document.querySelector('[aria-label=\"Move Gent to the end\"]').click()")
    time.sleep(0.6)
    assert titles()[-1] == "Gent", titles()
    a.unfold()
    a.click("Refresh these pages")
    a.text("3 pages refreshed.")
    assert a.edits()[-1]["purge"].split("|")[-1] == "Gent"
    a.shot("awb-lijst2")
    # a program first, then rules, a sort key in a category, and a rule at the very end; the page that does not exist is created
    script = os.path.join(DATA, "taal.py")
    open(script, "w", encoding="utf-8").write(
        "import sys\nt=sys.stdin.read()\nif 'Brugge' in t: print('skip: geen Brugge', file=sys.stderr)\nprint(t.replace('Gent','Gent (é)',1))\nprint('summary: accent', file=sys.stderr)\n"
    )
    a.click("2. Edits")
    a.unfold()
    a.click("Add rule")
    a.fill("Find, rule 1", "AF")
    a.fill("Replace with, rule 1", "%%pagename%% klaar")
    a.click("More")
    a.fill("After the other steps, rule 1", True)
    a.fill("Program or script", sys.executable)
    a.fill("Arguments", f'"{script}" "%%title%%"')
    a.fill("Text at the end", "AF")
    a.fill("Put the text at the end before", True)
    a.fill("Add, one per line", "Plaats|%%key%%")
    a.fill("Pages that do not exist", "too")
    a.shot("awb-regels")
    a.fill("Page title", "Preview")
    a.fill("Example text", "Gent.")
    a.click("Try out")
    a.text("accent")
    a.text("Preview klaar")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("3 pages processed, 2 with changes")
    s = dict(a.db("select title,status||':'||reason from page"))
    assert "geen Brugge" in s["Brugge"], s
    p = dict(a.db("select title,updated from page"))
    print(p)
    assert (
        p["Nieuwstad"] == "Nieuwstad klaar\n\n[[Categorie:Plaats|Nieuwstad]]"
        and "Gent (é)" in p["Gent"]
        and "Gent klaar" in p["Gent"]
        and "AF" not in p["Gent"]
    ), p
    a.click("Approve and publish")
    a.text("Nieuwstad: published.")
    assert a.edits()[-1]["title"] == "Nieuwstad"
    # the page itself: history in the app, watch, move, rules again
    a.wait("document.querySelector('main section h2')?.innerText==='Gent'", "Gent")
    a.click("History")
    a.text("An")
    a.click("History")
    a.click("Watch")
    a.text("added to your watchlist.")
    assert a.edits()[-1] == {"action": "watch", "titles": "Gent"}, a.edits()[-1]
    a.click("Move, delete or protect")
    a.fill("New title", "Gent (stad)")
    a.fill("Reason for the log", "duidelijker")
    a.shot("awb-verplaatsen")
    a.click("Carry out")
    n = len(a.edits())
    a.click("Yes, move this page")
    a.text("Gent: moved to Gent (stad).")
    assert a.edits()[n] == {
        "action": "move",
        "from": "Gent",
        "to": "Gent (stad)",
        "reason": "duidelijker",
        "movetalk": "1",
    }, a.edits()[n]
    a.click("Edit")
    a.fill("New text of the page", "Een AF.\n[[Gebruiker:X]]")
    a.click("Apply the rules again")
    a.text("The rules changed your text.")
    assert "Een Gent klaar." in a.js("return document.querySelector('textarea.mono').value")
    a.click("Check text")
    a.text("This link leads to a user page.")
    a.shot("awb-tekst")
    a.close()
    # a module of AWB comes in with the file, but does not run before you turn it on
    if WINDOWS:
        a = App(begin=None)
        a.pick("Tasks")
        a.newtask()
        a.fill("One per line", "Gent")
        a.click("Add")
        a.text("1 page in this task")
        a.click("2. Edits")
        code = 'public string ProcessArticle(string ArticleText, string ArticleTitle, int wikiNamespace, out string Summary, out bool Skip)\n{ Skip = false; Summary = "per module";\nreturn ArticleText.Replace("definitif", "definitief"); }'
        a.js(
            "const i=document.querySelector('input[accept*=xml]'),d=new DataTransfer();d.items.add(new File([arguments[0]],'a.xml'));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))",
            "<AutoWikiBrowserPreferences><Module><Enabled>true</Enabled><Code>"
            + code
            + "</Code></Module></AutoWikiBrowserPreferences>",
        )
        a.text("The file has a module with program code.")
        a.unfold()
        a.fill("Example text", "definitif")
        a.click("Try out")
        time.sleep(1)
        assert "per module" not in a.js("return document.querySelector('.form').innerText")
        a.fill("Run this module on every page", True)
        a.click("Try out")
        a.text("per module")
        a.js("document.querySelector('.form').scrollIntoView()")
        a.shot("awb-module")
        a.fill("Name", "Mijn module")
        a.click("Save")
        a.text("Task saved.")
        # started for one task, with its proposals
        time.sleep(0.6)
        http("DELETE", a.u)
        time.sleep(1)
        a.start("--task", "mijn module", "--start")
        a.text("Approve (test)", timeout=40)
        assert "definitief" in a.db("select updated from page")[0][0] and a.edits() == []
        a.close()
    # in test mode a page action does nothing
    a = App(begin="Edit a single page", testmode=True)
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.text("Move, delete or protect")
    a.click("Move, delete or protect")
    a.fill("Action", "delete")
    a.fill("Reason for the log", "x")
    a.click("Carry out")
    a.click("Yes, delete this page")
    a.text("test mode is on, so nothing was changed")
    assert a.edits() == []
    a.close()


def sentences(name, quota, expected, **inst):
    a = App(begin="Outdated sentences", **inst)
    if quota:
        http("GET", MOCK + "/limiet")
    a.click("Search articles")
    a.text("3 new candidates")
    a.click("Make proposals")
    a.text(expected, timeout=60)
    a.shot(name)
    r = http("GET", MOCK + "/routes")
    h = a.db("select status,origin from item")
    print(name, r, h)
    if name == "a-claude":
        a.onkey("g")
        a.text("approved in test mode")
        assert a.edits() == []
        a.click("Settings")
        a.click("AI")
        a.text("Claude Code)")
        a.shot("8-instellingen")
    a.close()
    return r, h


def fresh():
    a = App(testmode=False)
    a.newtask()
    a.fill("One per line", "Astronomie")
    a.click("Add")
    a.text("1 page in this task")
    a.click("2. Edits")
    a.fill("Wiki page with <Typo>", "Gebruiker:T/Typo")
    a.click("Load")
    a.text("1 spelling rules loaded. 1 rule is invalid")
    a.fill("Resolve links", True)
    a.fill("Let the AI propose", True)
    a.click("Add template action")
    a.fill("Template 1", "Infobox hemel")
    a.fill("Parameter 1", "straal")
    a.fill("Value 1", "5 km")
    a.fill("Replace files", "Oud.jpg > Nieuw.jpg")
    a.click("Add rule")
    a.fill("Find, rule 1", "zon")
    a.click("More")
    a.fill("Only within template, rule 1", "Infobox hemel")
    a.fill("Case sensitive, rule 1", False)
    a.click("Subrule for 1")
    a.fill("Find, rule 1.1", "z")
    a.fill("Replace with, rule 1.1", "Z")
    a.fill("Case sensitive, rule 1.1", False)
    a.fill("Replace with, rule 1.1", "S")
    a.shot("n1-regels")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("1 page processed, 1 with", timeout=60)
    a.text("AI proposal: Mercurius (planeet)")
    assert a.js(
        "return [...document.querySelectorAll('select')].filter(s=>s.ariaLabel?.startsWith('Intended')).map(s=>s.value)"
    ) == ["Mercurius (planeet)", ""]
    a.js(
        "const s=[...document.querySelectorAll('select')].filter(s=>s.ariaLabel?.startsWith('Intended'))[1];s.value='Mercurius (god)';s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    time.sleep(0.5)
    a.shot("n2-doorverwijs")
    s = a.js("return document.querySelector('.sam input').value")
    print(s)
    assert "[[Mercurius]] → [[Mercurius (planeet)]], [[Mercurius]] → [[Mercurius (god)]]" in s and "mens)" not in s
    # stop switch: with a message after the first check
    a.db("select 1")
    c = sqlite3.connect(DATA + "/wikimanitas.db")
    c.execute(f"INSERT INTO setting VALUES('talk:{MOCK}/w/api.php:TestBot','700')")
    c.commit()
    c.close()
    http("GET", MOCK + "/bericht")
    a.click("Approve and publish")
    a.text("Moderator wrote on your talk page (Stop even)")
    a.shot("n3-noodrem")
    assert a.edits() == []
    a.click("Read, continue")
    a.text("Saving works again.")
    a.click("Approve and publish")
    a.text("Astronomie: published.")
    t = a.edits()[0]["text"]
    print(t)
    assert (
        t
        == "De [[Mercurius (planeet)|Mercurius]] draait om de zon. De god [[Mercurius (god)|Mercurius]] is wiens naam hij draagt, zie [[Gent]]. Een definitief besluit.\n\n{{Infobox hemel\n| naam = Son\n| straal = 5 km\n}}\n[[Bestand:Nieuw.jpg|mini|Tekst]]\n\n[[Categorie:Hemel]]"
    )
    # lists: dump, sort, compare, split
    import bz2

    d = DATA + "/nlwiki-test-pages-articles.xml.bz2"
    pag = "".join(
        f"<page><title>{t}</title><ns>0</ns><id>{i}</id><revision><id>1</id><text>{x}</text></revision></page>"
        for i, (t, x) in enumerate(
            [
                ("Zeeland", "Het telt momenteel 40 mooie winkels in totaal."),
                ("Aalst", "momenteel ja"),
                ("Mechelen", "momenteel ook"),
                ("Niets", "empty"),
            ],
            50,
        )
    )
    open(d, "wb").write(bz2.compress(f"<mediawiki>{pag}</mediawiki>".encode()))
    a.newtask()
    a.fill("Source", "dump")
    a.fill("Dump file", d)
    a.fill("Text contains", "momenteel")
    a.click("Search dump")
    a.text("4 pages read, 3 found, 3 new in the list")
    a.shot("n4-lijst")
    follow = lambda: a.js("return [...document.querySelectorAll('.columns ul li span')].map(x=>x.innerText)")
    assert follow() == ["Zeeland", "Aalst", "Mechelen"], follow()
    a.click("Sort alphabetically")
    a.text("sorted alphabetically")
    time.sleep(0.5)
    assert follow() == ["Aalst", "Mechelen", "Zeeland"]
    a.click("Export list")
    a.text(".txt")
    a.read_export()
    a.fill("Pages per part", "2")
    a.click("Split into tasks")
    a.text("Divided over 2 tasks")
    print(a.db("select t.name,p.title from page p join task t on t.id=p.task_id"))
    a.fill("One per line", "Astronomie")
    a.click("Add")
    a.text("3 pages in this task")
    first = str(a.db("select id from task order by id")[0][0])
    a.fill("Other task", first)
    a.click("Compare")
    a.text("1 page compared, 2 removed from the list")
    # compare with a source: remove
    a.fill("Source", "category")
    a.fill("Category", "Werk")
    a.fill("What to do with", "keep")
    a.click("Get")
    a.text("5 pages compared, 1 removed")
    a.newtab("Outdated sentences")
    a.js(
        "[...document.querySelectorAll('button[aria-expanded]')].find(b=>b.innerText.trim()==='Database dump').click()"
    )
    a.fill("Dump file", d)
    a.click("Search dump")
    a.text("1 new candidate")
    a.click("Make proposals")
    a.text("1 sentence assessed, 0 proposals")
    assert a.db("select status from item") == [("conflict",)] and set(http("GET", MOCK + "/routes")) == {"claude_code"}
    a.close()


def further():
    a = App(testmode=False)
    title = lambda: a.js("return document.querySelector('section h2').innerText")
    a.newtask()
    a.fill("One per line", "Linkpagina\nBrugge\nDamme")
    a.click("Add")
    a.text("3 pages in this task")
    a.click("2. Edits")
    a.fill("Replace dead plain", True)
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("3 pages processed, 1 with")
    a.text("Redirects to a general or error page")
    a.shot("v1-links")
    # a draft is kept after switching screens
    a.onkey("b")
    a.wait("!!document.querySelector('textarea.mono')", "bewerkveld")
    t = a.js("return document.querySelector('textarea.mono').value")
    print(t)
    W = "https://web.archive.org/web/20090601120000/http://x/dood"
    assert t == f"Zie [{W} Titel 2009].<ref>[{W} {MOCK}/diep/pagina]</ref> En [{MOCK}/bron Goed]."
    a.fill("New text of the page", t + " Eigen zin.")
    a.click("Settings")
    time.sleep(0.4)
    a.tab("Linkpagina and 2 more")
    a.text("Your earlier edits have been restored")
    a.text("Draft.")
    a.shot("v2-concept")
    # a changed task does not throw away the draft
    a.click("2. Edits")
    a.fill("What should the AI", "Maak de toon neutraal.")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.text("Your earlier edits have been restored")
    a.click("Approve and publish")
    a.text("Linkpagina: published.")
    assert a.edits()[0]["text"].endswith("Eigen zin.")
    # revert
    a.wait("!!document.querySelector('input[value=published]')", "published pages")
    a.fill("Published", True)
    a.click("Revert")
    a.click("Yes, revert")
    a.text("Linkpagina: reverted.")
    e = a.edits()
    print(e[1])
    assert e[1]["undo"] == "900" and e[1]["summary"].startswith("Eigen bewerking teruggedraaid: ")
    # reject with a reason, then the AI learns from it; limit per run
    a.db("select 1")
    c = sqlite3.connect(DATA + "/wikimanitas.db")
    d = json.loads(c.execute("select value from setting where key='all'").fetchone()[0])
    d["max_tokens"] = 1
    c.execute("update setting set value=? where key='all'", [json.dumps(d)])
    c.commit()
    c.close()
    # The AI works on three pages at once and finishes those, so Damme only waits for the next round with one page per round.
    a.fill("Pages per round", "1")
    a.click("Calculate proposals")
    a.text("1 page processed, 1 with changes. Your limit per round", timeout=60)
    a.fill("Reason for rejecting", "te kort door de bocht")
    a.shot("v3-grens")
    a.click("Reject")
    a.text("Brugge: rejected.")
    a.click("Calculate proposals")
    a.text("Damme")
    a.text("neutrale formulering", timeout=60)
    p = http("GET", MOCK + "/prompts")
    print(p[-1])
    assert "te kort door de bocht" in p[-1] and "te kort" not in p[0] and "Brugge is een stad" in p[-1]
    a.click("Approve and publish")
    a.text("Damme: published.")
    a.click("Insight")
    a.text("Right at once")
    a.text("te kort door de bocht")
    r = a.js("return [...document.querySelectorAll('tbody tr')].map(r=>r.innerText)")
    print(r)
    a.shot("v4-inzicht")
    assert "AI instruction\t1\t0\t1\t0\t50%" in r and "Dead links\t0\t0\t0\t1\t0%" in r
    a.click("Settings")
    a.click("AI")
    a.text("Claude Code: ")
    a.js("[...document.querySelectorAll('legend')].find(l=>l.innerText==='AI usage').scrollIntoView()")
    a.shot("v5-verbruik")
    print(a.db("select route,input,output,cost from usage"))
    a.close()
    # sentences: draft, adjust and revert
    a = App(begin="Outdated sentences", testmode=False, ai_route="api", price_in=2, price_out=10)
    a.click("Search articles")
    a.text("3 new candidates")
    a.click("Make proposals")
    a.text("3 sentences assessed")
    a.text("$0,00")
    a.click("Edit sentence")
    a.fill("New sentence in wikitext", "De nieuwe versie stond gepland voor 2009.")
    time.sleep(0.6)
    a.newtab("Tasks")
    a.tab("Outdated sentences")
    a.text("Your earlier edits have been restored")
    a.click("Approve and publish")
    a.text("published.")
    assert "stond gepland voor 2009" in a.edits()[0]["text"]
    assert a.db("select ai_new from item where status='published'") == [
        ("De nieuwe versie was aangekondigd voor 2009.",)
    ]
    a.wait("!!document.querySelector('option[value=published]')", "published pages")
    a.fill("Show", "published")
    a.click("Revert")
    a.click("Yes, ")
    a.text("reverted.")
    a.click("Insight")
    a.text("zal in [jaar]")
    a.shot("v6-zinnen")
    # the whole article, with the proposal as a point; afterwards the sentence is handled and the log has one line for the edit
    a.click("Insight")
    a.fill("Show", "proposal")
    a.wait("!!document.querySelector('.row[aria-current=true]')", "proposal")
    n = len(a.edits())
    [(sentence, updated)] = a.db(
        "select sentence,updated from item where status='proposal' order by score desc,id limit 1"
    )
    a.click("Edit article")
    a.text("Points to improve")
    a.click("Apply")
    a.text("Applied to your text")
    a.text("Still open: 0")
    a.click("Publish")
    a.text("published.")
    assert len(a.edits()) == n + 1 and updated in a.edits()[-1]["text"] and sentence not in a.edits()[-1]["text"]
    assert ("published", sentence, None) in a.db("select status,sentence,revision from item")
    a.close()


def keyboard():
    a = App(testmode=False)
    k = lambda key, code="", el="document.body", **m: (
        a.js(
            "const e="
            + el
            + ";e.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],code:arguments[1],bubbles:true,cancelable:true,...arguments[2]}))",
            key,
            code,
            m,
        ),
        time.sleep(0.4),
    )
    a.newtask()
    a.fill("One per line", "Leuven\nGent")
    a.click("Add")
    a.text("2 pages in this task")
    a.shot("w1-lijst")
    # azerty: Alt+2 and Ctrl+3 give no digit there
    k("é", "Digit2", altKey=True)
    a.text("Find and replace")
    a.click("Add rule")
    a.fill("Find, rule 1", "definitif")
    a.fill("Replace with, rule 1", "definitief")
    k("s", "KeyS", ctrlKey=True)
    a.text("Task saved.")
    k("F5")
    a.text("2 pages processed, 2 with")
    a.shot("w2-beoordelen")
    k("h")
    a.wait("!!document.querySelector('.history li')", "geschiedenis")
    k("b")
    a.wait("!!document.querySelector('textarea.mono')", "bewerkveld")
    k("g", el="document.querySelector('textarea.mono')")
    assert a.edits() == []
    k("Enter", el="document.querySelector('textarea.mono')", ctrlKey=True)
    a.text("Leuven: published.")
    assert len(a.edits()) == 1
    k("F1")
    a.text("Save changes, without")
    a.shot("w3-sneltoetsen")
    k("Escape")
    a.wait("!document.body.innerText.includes('Save changes, without')", "hulp dicht")
    a.click("Settings")
    a.fill("Single letters as shortcuts", False)
    a.click("Save")
    a.text("Settings saved.")
    k("é", "Digit2", ctrlKey=True)
    a.text("Approve and publish")
    k("g")
    k("a")
    assert len(a.edits()) == 1 and a.db("select status from page where title='Gent'") == [("ready",)]
    a.close()


def problemlist():
    a = App(testmode=False)
    a.newtask()
    a.fill("Source", "problemlist")
    a.fill("Wiki page with the list", "https://nl.wikipedia.org/wiki/Wikipedia:Werklijst")
    a.fill("Only under", "toon")
    a.click("Get list")
    a.text("2 pages on the problem list, 2 new")
    a.text("Brugge: klinkt als reclame")
    a.shot("p1-lijst")
    a.fill("Only under", "")
    a.click("Update list")
    a.text("3 pages on the problem list, 1 new")
    a.click("2. Edits")
    a.fill("What should the AI", "Los het probleem op.")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("3 pages processed, 2 with", timeout=60)
    a.text("klinkt als reclame")
    a.shot("p2-beoordelen")
    assert any(
        "klinkt als reclame" in p for p in http("GET", MOCK + "/prompts")
    )  # three pages at once, so in any order
    a.click("Approve and publish")
    a.text("Brugge: published.")
    a.click("1. List")
    a.click("Remove from the list")
    a.text("the proposal is ready")
    a.click("4. Review")
    a.js("[...document.querySelectorAll('.row')].find(r=>r.innerText.includes('Werklijst')).click()")
    a.text("Discard proposal")
    a.shot("p3-afvinken")
    a.click("Approve and publish")
    a.text("Wikipedia:Werklijst: published.")
    e = a.edits()[-1]
    print(e)
    assert (
        e["text"] == "== Toon ==\n* [[Damme]] idem\n== Spelling ==\n* [[leuven]]: tikfout\n"
        and "van de lijst gehaald" in e["summary"]
    )
    a.click("1. List")
    a.click("Update list")
    a.text("2 pages on the problem list, 0 new")
    a.close()


def plugins():
    """What the plug-ins of AWB did: a table of your own, a spelling list as a source, links to a site, and a template on talk pages."""
    a = App(testmode=False)
    a.newtask()
    a.fill("Source", "table")
    a.js(
        "const i=document.querySelector('input[accept^=\".csv\"]'),d=new DataTransfer();d.items.add(new File([arguments[0]],'a.csv'));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))",
        'Titel;Inwoners;Opmerking\nGent;265.086;"a; ""b"""\nBrugge;;\n;1;\n',
    )
    a.text("3 rows")
    a.text("%%csv:inwoners%%")
    a.shot("pl1-table")
    a.click("Get list")
    a.text("1 row without a usable page")
    a.text("2 pages in this task")
    print(a.db("select title,problem_note,source_row from page"))
    a.click("2. Edits")
    a.click("Add template action")
    a.fill("Template action 1", "add")
    a.fill("Template 1", "Infobox stad")
    a.fill("Value 1", "inwoners=%%csv:inwoners%%")
    a.fill("Remove links to these sites", "https://127.0.0.1/")
    a.shot("pl2-edits")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("2 pages processed, 1 with")
    a.shot("pl3-review")
    new = a.db("select updated from page where title='Gent'")[0][0]
    print(new)
    assert (
        new.startswith("{{Infobox stad|inwoners=265.086}}\n'''Gent") and "127.0.0.1" not in new and "<ref>" not in new
    )
    a.text("template Infobox stad added")
    a.click("Approve and publish")
    a.text("Gent: published.")
    e = a.edits()[-1]
    print(e["summary"])
    assert "sjabloon Infobox stad toegevoegd" in e["summary"] and "links naar 127.0.0.1 verwijderd" in e["summary"]
    # pages with words from the spelling list
    a.newtab("Tasks")
    a.newtask()
    a.fill("Source", "typos")
    a.fill("Wiki page with <Typo>", "Gebruiker:T/Typo")
    a.click("Get")
    a.text("2 pages found, 2 new")
    a.shot("pl4-typos")
    # settings of Delinker come along, those of another plug-in are named
    a.click("2. Edits")
    pair = lambda k, v: f"<anyType><Name>{k}</Name><Setting>{v}</Setting></anyType>"
    a.js(
        "const i=document.querySelector('input[accept*=xml]'),d=new DataTransfer();d.items.add(new File([arguments[0]],'a.xml'));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))",
        "<AutoWikiBrowserPreferences><Plugin><PluginPrefs><Name>Delinker</Name><PluginSettings>"
        + pair("Enabled", "true")
        + pair("Link", "spam.example")
        + "</PluginSettings></PluginPrefs><PluginPrefs><Name>TheTemplator</Name><PluginSettings>"
        + pair("enabled", "true")
        + "</PluginSettings></PluginPrefs></Plugin></AutoWikiBrowserPreferences>",
    )
    a.text("Settings of these plug-ins were not taken over: TheTemplator.")
    assert a.js("return [...document.querySelectorAll('textarea')].some(t=>t.value==='spam.example')")
    a.close()


def classes():
    """The class of an article for the templates on its talk page: from the page itself, from other templates, or an estimate that you have to check."""
    a = App(begin=None, testmode=False)
    a.text("What do you want to do?")
    a.fill("Wiki for this tab", "+")
    a.fill("Language code or address", "en")
    a.click("Choose")
    a.wait("document.querySelector('header .mode').title.includes('en.wikipedia.org')", "wiki of the tab")
    a.pick("Tasks")
    a.newtask()
    a.unfold()
    a.fill("One per line, also as [[link]] or URL", "Talk:Small\nTalk:Grown\nTalk:Shelled\nTalk:Rated")
    a.click("Add")
    a.text("4 pages in this task")
    a.click("2. Edits")
    a.unfold()
    a.click("Add template action")
    a.fill("Template action 1", "add")
    a.fill("Template 1", "WikiProject Food")
    a.fill("Value 1", "class=%%class:estimate%%|importance=low")
    a.shot("kl1-edits")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("4 pages processed, 4 with")
    a.shot("kl2-review")
    r = {t: (u, n) for t, u, n in a.db("select title,updated,notes from page")}
    print(r)
    new = lambda c: "{{WikiProject Food|" + c + "importance=low}}"
    assert (
        new("class=Stub|") in r["Talk:Small"][0]
        and new("class=Start|") in r["Talk:Rated"][0]
        and new("class=C|") in r["Talk:Grown"][0]
        and new("") in r["Talk:Shelled"][0]
    ), r
    # only the estimate asks for a check, so that page is never saved automatically
    assert {t for t, (u, n) in r.items() if n != "[]"} == {"Talk:Grown"}, r
    a.js("[...document.querySelectorAll('button')].find(b=>b.innerText.includes('Talk:Grown')).click()")
    a.text("The class C is an estimate by a model of Wikimedia. Check it.")
    a.shot("kl3-estimate")
    a.close()


def memory():
    """Measures memory with one tab and with 25 tabs full of large pages."""

    def mb():
        n = 0
        for p in os.listdir("/proc"):
            try:
                c = open(f"/proc/{p}/comm").read()
                if (
                    p.isdigit()
                    and ("WebKitWeb" in c or c.startswith("wikimanitas"))
                    and "Driver" not in open(f"/proc/{p}/cmdline").read()
                ):
                    n += int(next(l for l in open(f"/proc/{p}/smaps_rollup") if l.startswith("Pss:")).split()[1])
            except Exception:
                pass
        return round(n / 1024)

    a = App(begin=None)
    time.sleep(2)
    print("start", mb(), "MB")
    for n in range(25):
        a.newtab("Edit a single page") if n else a.pick("Edit a single page")
        a.fill("Title or address", f"Groot {n}")
        a.click("Open page")
        a.wait("document.querySelector('textarea')?.value.length>150000", "text")
        if n in (0, 4, 9, 24):
            time.sleep(2)
            print(n + 1, "tabbladen", mb(), "MB")
    a.shot("g1-tabs")
    a.close()


def editor():
    a = App(begin="Edit a single page", testmode=False)
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "bewerkveld")
    v = lambda: a.js("return document.querySelector('textarea.mono').value")
    a.js("window.dispatchEvent(new KeyboardEvent('keydown',{key:'f',ctrlKey:true,bubbles:true,cancelable:true}))")
    a.wait("!!document.querySelector('[aria-label=\"Search in text\"]')", "zoekbalk")
    a.fill("Search in text", "STAD")
    a.text("Found: 3")
    a.fill("Replace in text with", "gemeente")
    a.click("Next")
    a.wait(
        "(t=>t.value.slice(t.selectionStart,t.selectionEnd))(document.querySelector('textarea.mono'))==='stad'",
        "the first place found",
    )
    a.click("Replace")
    assert v().count("gemeente") == 1, v()
    a.click("Replace all")
    a.text("Replaced 2 times.")
    assert "stad" not in v().lower()
    a.js("document.querySelector('textarea.mono').focus();document.execCommand('undo')")
    time.sleep(0.3)
    assert v().count("gemeente") == 1, v()
    # The buttons for a list, with the cursor at the start of a line and on an empty one.
    was = v()
    a.fill("New text of the page", "Een\n\nTwee")
    a.js("document.querySelector('button[aria-label=\"Special characters\"]').click()")
    time.sleep(0.3)
    at = lambda i, sign: (
        a.js(
            "document.querySelector('textarea.mono').setSelectionRange(arguments[0],arguments[0]);[...document.querySelectorAll('button')].find(b=>b.innerText.trim()===arguments[1]).click()",
            i,
            sign,
        ),
        time.sleep(0.3),
    )
    at(5, "*")
    assert v() == "Een\n\n* Twee", v()
    at(4, "#")
    assert v() == "Een\n# \n* Twee", v()
    at(0, "*")
    assert v() == "* Een\n# \n* Twee", v()
    a.js("document.querySelector('button[aria-label=\"Special characters\"]').click()")
    time.sleep(0.3)
    a.fill("New text of the page", was)
    # with a regular expression, a group and capitals
    was = v()
    a.fill("Regex", True)
    a.fill("Search in text", "(g)(ent)\\b")
    a.fill("Case sensitive", True)
    a.text("Found: 0")
    a.fill("Search in text", "(G)(ent)\\b")
    a.text("Found: ")
    a.fill("Replace in text with", "$2-$1")
    a.click("Replace all")
    assert "ent-G" in v() and "Gent" not in v(), v()
    a.fill("Search in text", "(")
    a.text("This regular expression is not valid.")
    a.fill("New text of the page", was)
    a.fill("Search in text", "")
    a.fill("Regex", False)
    a.fill("Case sensitive", False)
    a.click("Clean up markup")
    a.text("Applied to your text")
    assert "de de" not in v() and "== Kop ==" in v()
    a.click("Repair dead links")
    a.wait("document.querySelector('textarea.mono').value.includes('archiefurl')", "archieflink")
    print(a.js("return document.querySelector('.single .sam input').value"))
    a.shot("e1-editor")
    # Only cosmetic work: the button must apply that too.
    earlier = v()
    a.fill(
        "New text of the page",
        "{{Infobox plaats\n| locatie=\n| soort = Buurtschap\n| naam= Vriezelaar\n| web= \n|lat=51\n}}\nGent.",
    )
    a.click("Clean up markup")
    a.wait("document.querySelector('textarea.mono').value.includes('naam = Vriezelaar')", "spaties")
    assert (
        v()
        == "{{Infobox plaats\n| locatie =\n| soort = Buurtschap\n| naam = Vriezelaar\n| web = \n| lat = 51\n}}\nGent."
    ), v()
    a.fill("New text of the page", earlier)
    a.fill("New text of the page", v() + "\nGent is netjes.")
    a.ask_ai()
    a.fill("Message to the AI", "Maak neutraal.")
    a.click("Send")
    a.wait("document.querySelectorAll('.edits > li').length === 1", "AI", timeout=60)
    assert "Gent is netjes." in v(), "nothing changes before you decide"
    a.click("Apply")
    a.wait(
        "document.querySelector('textarea.mono').value.includes('Gent is een stad') && document.querySelector('textarea.mono').value.includes('{{Appendix}}')",
        "applied, with a list of footnotes",
    )
    # An answer without an edit gets its own place, with lists and links.
    before = v()
    a.fill("Message to the AI", "Wat ontbreekt er?")
    a.click("Send")
    a.wait("document.querySelectorAll('.answer li').length === 2", "answer", timeout=60)
    assert (
        v() == before
        and "**" not in a.js("return document.querySelector('.answer').innerText")
        and "Voorzitter" not in a.js("return document.querySelector('.status').innerText")
    )
    assert a.js("return document.querySelector('.answer .link').title") == "https://example.org/a_(b)"
    a.shot("e2-antwoord")
    # The next question can refer to the earlier ones, also after switching tabs.
    a.newtab("Log")
    a.tab("Gent")
    a.wait("document.querySelectorAll('.turn').length === 2", "conversation kept")
    a.fill("Message to the AI", "En het eerste punt?")
    a.click("Send")
    a.text("Dat ging over de voorzitter.")
    # The AI knows what others changed before.
    a.fill("Message to the AI", "Wat deed Bea?")
    a.click("Send")
    a.text("Bea verving Twee.", timeout=60)
    # Each edit is decided apart; Ctrl+Z takes back the decision, and the summary only names what was applied.
    a.fill("New text of the page", v() + "\nEerste zin. Tweede zin. Derde zin.")
    a.fill("Message to the AI", "Drie dingen.")
    a.click("Send")
    a.wait("document.querySelectorAll('.turn:last-child .edits > li').length === 3", "three edits", timeout=60)
    a.shot("e2-keuze")
    edit = lambda n, what: (
        a.js(
            "[...document.querySelectorAll('.turn:last-child .edits > li')[arguments[0]].querySelectorAll('button')].find(b=>b.innerText===arguments[1]).click()",
            n,
            what,
        ),
        time.sleep(0.3),
    )
    summ = lambda: a.js("return document.querySelector('.single .sam input').value")
    edit(0, "Apply")
    edit(1, "Do not apply")
    assert v().endswith("Zin een. Tweede zin. Derde zin."), v()
    assert "eerste" in summ() and "drie zinnen" not in summ() and "tweede" not in summ(), summ()
    a.js("document.querySelector('textarea.mono').focus();document.execCommand('undo')")
    time.sleep(0.3)
    assert v().endswith("Eerste zin. Tweede zin. Derde zin.") and "eerste" not in summ(), summ()
    edit(0, "Apply")
    edit(2, "Apply")
    assert v().endswith("Zin een. Tweede zin. Zin drie."), v()
    a.tab("Log")
    a.js("document.querySelector('.tab[data-active=true] .close').click()")
    time.sleep(0.4)
    a.tab("Gent")
    assert "nagekeken door mens" not in a.js("return document.querySelector('.single .sam input').value")
    a.click("Difference")
    a.text("New")
    a.shot("e2-verschil")
    assert a.edits() == []
    # Enter in the summary publishes, and then the article itself is shown.
    a.js(
        "document.querySelector('.single .sam input').dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true}))"
    )
    a.text("Gent: published.")
    a.wait("!!document.querySelector('iframe[srcdoc]')", "article")
    assert len(a.edits()) == 1
    a.newtab("Log")
    a.text("View change")
    a.fill("Type", "vandalism")
    a.text("Nothing found.")
    a.fill("Type", "")
    a.text("View change")
    a.shot("e3-logboek")
    a.click("Revert")
    a.click("Yes, revert")
    a.text("Gent: reverted.")
    a.text("Reverted")
    # close and reopen a tab, follow live
    k = lambda key, **m: (
        a.js(
            "document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true,cancelable:true,...arguments[1]}))",
            key,
            m,
        ),
        time.sleep(0.4),
    )
    k("w", ctrlKey=True)
    assert a.tabs() == ["Home", "Gent"]
    k("T", ctrlKey=True, shiftKey=True)
    assert a.tabs() == ["Home", "Gent", "Log"], a.tabs()
    a.js("window.__liveMs=500")
    a.newtab("Fighting vandalism")
    a.fill("Follow live", True)
    a.text("Tram 1")
    a.text("HAHA kaas")
    time.sleep(1.2)
    assert a.js("return document.querySelectorAll('.risk').length") == 3
    a.fill("Follow live", False)
    a.js(
        "const s=document.querySelector('.source');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    a.click("Get changes")
    a.text("1 change fetched.")
    a.text("beste vervoermiddel")
    # the menu of a tab: duplicate, refresh, close
    menu = lambda n, what: (
        a.js(
            "[...document.querySelectorAll('.tab')].find(x=>x.innerText.trim().startsWith(arguments[0])).dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:60,clientY:20}))",
            n,
        ),
        a.wait("!!document.querySelector('.menu')", "tab menu"),
        a.js("[...document.querySelectorAll('.menu button')].find(b=>b.innerText===arguments[0]).click()", what),
        time.sleep(0.4),
    )
    n = a.tabs()
    menu("Log", "Duplicate")
    assert a.tabs().count("Log") == 2 and len(a.tabs()) == len(n) + 1, a.tabs()
    menu("Log", "Refresh")
    a.text("Reverted")
    menu("Log", "Close")
    assert a.tabs() == n, a.tabs()
    first = lambda: a.js(
        "return document.querySelector('.tab[data-active=true]')?.previousElementSibling?.classList.contains('home')"
    )
    a.tab("Log")
    [k("PageUp", ctrlKey=True, shiftKey=True) for _ in n]
    assert first() and sorted(a.tabs()) == sorted(n), a.tabs()
    n = a.tabs()
    menu("Log", "Tabs at the side")
    a.wait("!!document.querySelector('aside .tab')", "tabs at the side")
    assert a.tabs() == n, a.tabs()
    a.shot("e3-tabs-side")
    # The list floats: it moves nothing, does not repeat the tabs, and closes with a click next to it.
    top = "return document.querySelector('.body').getBoundingClientRect().top"
    before = a.js(top)
    a.js("document.querySelector('.goto').click()")
    a.wait("document.querySelectorAll('.panel .tabname').length>=8", "list without tabs")
    assert a.js(top) == before and not a.js("return !!document.querySelector('.panel .close')")
    a.shot("e3-goto-side")
    a.js("document.querySelector('.screen').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))")
    a.wait("!document.querySelector('.panel')", "list closed")
    menu("Log", "Tabs at the top")
    a.wait("!!document.querySelector('header .tab')", "tabs at the top")
    # clear old texts
    c = sqlite3.connect(DATA + "/wikimanitas.db")
    c.execute("UPDATE page SET changed=datetime('now','-40 days')")
    c.commit()
    c.close()
    a.click("Settings")
    a.click("Storage")
    a.click("Delete old texts")
    a.text("Texts of 1 page cleared.")
    assert a.db("select old,updated,title from page") == [("", "", "Gent")]
    a.close()


def toolbar():
    """The bar at the top: take out, add and move buttons, also after a restart, and back to how it was."""
    a = App(begin=None)
    a.text("What do you want to do?")
    items = lambda: a.js("return [...document.querySelectorAll('header > button[data-item]')].map(e=>e.dataset.item)")
    menu = lambda item, what: (
        a.js(
            "document.querySelector(`header [data-item=\"${arguments[0]}\"]`).dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:300,clientY:20}))",
            item,
        ),
        a.wait("!!document.querySelector('.menu')", "menu of the bar"),
        a.js("[...document.querySelectorAll('.menu button')].find(b=>b.innerText===arguments[0]).click()", what),
        time.sleep(0.4),
    )
    spare = lambda name: (
        a.js(
            "[...document.querySelectorAll('.spare button')].find(b=>b.innerText.trim()===arguments[0]).click()", name
        ),
        time.sleep(0.3),
    )
    was = items()
    assert was[:3] == ["back", "forward", "goto"] and was[-1] == "mode", was
    menu("shortcuts", "Tabs at the side")
    a.wait("!!document.querySelector('aside .tab')", "tabs at the side, from the bar")
    menu("shortcuts", "Tabs at the top")
    a.wait("!!document.querySelector('header .tab')", "tabs at the top, from the bar")
    menu("shortcuts", "Remove from toolbar")
    assert "shortcuts" not in items(), items()
    menu("settings", "Customize toolbar")
    a.text("Drag a button to the place you want.")
    spare("Log")
    a.shot("t1-customize")
    assert items()[-1] == "part:log", items()
    a.js(
        "const b=document.querySelector('header [data-item=\"part:log\"]');b.focus();b.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowLeft',bubbles:true,cancelable:true}))"
    )
    time.sleep(0.4)
    assert items()[-2:] == ["part:log", "mode"], items()
    a.click("Close")
    a.wait("!document.querySelector('.spare')", "customizing is done")
    now = items()
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.text("What do you want to do?")
    assert items() == now, (items(), now)
    a.js("document.querySelector('header [data-item=\"part:log\"]').click()")
    a.wait("document.querySelector('.tab[data-active=true]').innerText.startsWith('Log')", "the button opens its part")
    # Back and forward: with the button, a key and the side of the mouse.
    front = lambda name: a.wait(
        "document.querySelector('.tab[data-active=true]').innerText.startsWith(%s)" % json.dumps(name),
        "in front: " + name,
    )
    off = lambda item: a.js("return document.querySelector(`header [data-item=${arguments[0]}]`).disabled", item)
    assert off("forward") and not off("back")
    a.js("document.querySelector('header [data-item=back]').click()")
    front("Home")
    assert off("back")
    a.js(
        "window.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',altKey:true,bubbles:true,cancelable:true}))"
    )
    front("Log")
    a.js("document.body.dispatchEvent(new MouseEvent('mouseup',{button:3,bubbles:true,cancelable:true}))")
    front("Home")
    menu("settings", "Customize toolbar")
    a.click("Restore defaults")
    a.click("Close")
    a.wait("!document.querySelector('.spare')", "customizing is done")
    assert items() == was, items()
    a.close()


def startscreen():
    """The start screen: move and hide parts, a button for a ready-made task, also after a restart, and back to how it was."""
    a = App(begin=None)
    a.text("What do you want to do?")
    parts = lambda: a.js("return [...document.querySelectorAll('.choices [data-part]')].map(e=>e.dataset.part)")
    row = lambda item, what: (
        a.js('document.querySelector(`.arrange [data-item="${arguments[0]}"] ${arguments[1]}`).click()', item, what),
        time.sleep(0.4),
    )
    was = parts()
    assert was[:2] == ["part:workbench", "part:vandalism"], was
    a.click("Customize start screen")
    a.text("Drag a part to the place you want")
    row("part:vandalism", ".up")
    row("part:links", ".away")
    row("block:links", ".away")
    a.js(
        "const s=document.querySelector('.arrange select');s.value='recipe:spelling';s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    time.sleep(0.4)
    a.shot("t2-startscreen")
    a.click("Close")
    now = parts()
    assert (
        now[:2] == ["part:vandalism", "part:workbench"] and "part:links" not in now and now[-1] == "recipe:spelling"
    ), now
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.text("What do you want to do?")
    assert parts() == now, (parts(), now)
    assert "Edits per week" not in a.js("return document.body.innerText")
    a.js("document.querySelector('[data-part=\"recipe:spelling\"]').click()")
    a.text("Wrong word or words")
    a.tab("Home")
    a.click("Customize start screen")
    a.click("Restore defaults")
    a.click("Close")
    assert parts() == was, parts()
    a.close()


def chatting():
    """AI chat about the wiki: it reads, it proposes, and only a click posts. And without AI there is nothing left of it."""
    a = App(begin="Ask about articles", testmode=False)
    T = "Message to the AI"
    edits = lambda: [e for e in a.edits() if "thank" not in e]
    a.text("Nothing is published until you click.")
    a.shot("c1-begin")
    # Help with the app itself, in a panel that stays open while you work.
    a.js("document.querySelector('header [data-item=aihelp]').click()")
    a.text("does not see what is on it")
    a.js(
        "[...document.querySelectorAll('.panel button')].find(b=>b.innerText==='What can I do on this screen?').click()"
    )
    a.text('Click "Settings" first.', timeout=90)
    a.shot("c1-help")
    a.js("document.body.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))")
    time.sleep(0.3)
    assert a.js("return !!document.querySelector('.panel')")
    a.js("[...document.querySelectorAll('.panel button')].find(b=>b.innerText==='Close').click()")
    a.wait("!document.querySelector('.panel')", "the help is closed")
    a.fill(T, "Schrijf Nieuweling een bericht.")
    a.click("Send")
    a.text("staat: 1 Welkom, 2 Fiets", timeout=90)
    a.text("What the AI looked at: 1")
    a.text("A proposal of the AI was incomplete and was left out.")
    a.shot("c2-voorstellen")
    assert edits() == [] and a.js("return document.title") == "Schrijf Nieuweling een bericht. – WikiManitas", (
        edits(),
        a.js("return document.title"),
    )
    # You can change a message first. The app signs it, once.
    a.fill("Message", "Hallo, welkom.")
    a.click("Post on talk page")
    a.text("Message posted on User talk:Nieuweling.")
    assert edits() == [
        {"title": "User talk:Nieuweling", "sectiontitle": "Je bijdrage", "text": "Hallo, welkom. ~~~~"}
    ], edits()
    a.click("Post on talk page")
    a.text("Message posted on Overleg:Brugge.")
    e = edits()[-1]
    assert (
        e["text"] == "== Bron ==\nWaar komt dit vandaan? An\n:Uit een boek. ~~~~\n\n== Ander ==\nTekst"
        and e["summary"] == "/* Bron */ #AI"
    ), e
    # Another page opens in the editor, where the AI works out its proposal. That changes nothing by itself either.
    a.click("Open and let the AI propose edits")
    a.wait("document.querySelectorAll('.edits > li').length === 1", "edit in the editor", timeout=90)
    a.shot("c3-bewerker")
    assert len(edits()) == 2
    a.tab("Schrijf")
    a.click("Make a task with these pages")
    a.text("2 pages in this task")
    assert "Twee steden" in a.tabs(), a.tabs()
    a.tab("Schrijf")
    a.js("[...document.querySelectorAll('button')].filter(b=>b.innerText==='Do not use').at(-1).click()")
    a.text("Not used")
    a.fill(T, "En nu?")
    a.click("Send")
    a.text("Klaar.", timeout=90)
    a.fill(T, "Wacht.")
    a.click("Send")
    a.click("Stop")
    a.text("Stopped.")
    a.wait("document.querySelector('form textarea').value === 'Wacht.'", "question back in the input")
    # A task only starts by itself with the box ticked. Its edits wait for you.
    started = (
        "window.__TAURI_INTERNALS__.invoke('schedules').then(r=>window.R=r.filter(x=>x.name==='Nette taak').length)"
    )
    box = "The AI may make, open and start tasks when I ask for it"
    a.fill(T, "Maak en start de taak.")
    a.click("Send")
    a.text("Mag niet.", timeout=90)
    a.js(started)
    a.wait("window.R === 0", "nothing started")
    a.fill(box, True)
    a.fill(T, "Maak en start de taak.")
    a.click("Send")
    a.wait("document.title.includes('Nette taak')", "the task is open", timeout=90)
    a.js(started)
    a.wait("window.R === 1", "one task")
    assert len(edits()) == 2, edits()
    a.tab("Schrijf")
    a.text("The app did this for the AI")
    a.fill(box, False)
    # A web page: the AI reads the text itself, and the address is in the list.
    a.fill(T, f"Lees {MOCK}/bron")
    a.click("Send")
    a.text("Jaarverslag 2025: In 2025 telde het net 52 haltes.", timeout=90)
    a.js("[...document.querySelectorAll('details')].at(-1).open = true")
    a.text(f"Web page: {MOCK}/bron")
    # From a change: the conversation knows which one.
    a.newtab("Fighting vandalism")
    a.text("Fiets")
    a.js("[...document.querySelectorAll('.row')].find(b=>b.innerText.includes('Fiets')).click()")
    a.text("beste vervoermiddel")
    a.click("Ask AI")
    a.text("About:")
    a.fill(T, "Wat deed Nieuweling?")
    a.click("Send")
    a.text("Weg: Een fiets is een vervoermiddel.", timeout=90)
    # Test mode posts nothing, and leaves the proposal open.
    a.js(
        "window.__TAURI_INTERNALS__.invoke('save_settings',{updated:{testmode:true}}).then(()=>window.__TAURI_INTERNALS__.invoke('talk_post',{wiki:'',page:'User talk:Nieuweling',heading:'x',text:'y',reply:false})).then(r=>window.R=r,e=>window.R='refused: '+e)"
    )
    a.wait("window.R === 'Test mode: the message was not placed.'", "test mode")
    a.js(
        "window.__TAURI_INTERNALS__.invoke('talk_post',{wiki:'',page:'Gent',heading:'x',text:'y',reply:false}).then(r=>window.R=r,e=>window.R='refused: '+e)"
    )
    a.wait("window.R === 'refused: This is not a talk page.'", "only talk pages")
    assert len(edits()) == 2, edits()
    # Without AI: nothing on the screens, and the core refuses as well.
    n = len(http("GET", MOCK + "/routes"))
    a.click("Settings")
    a.js("[...document.querySelectorAll('button')].find(b=>b.innerText.trim()==='AI').click()")
    a.fill("No AI", True)
    a.click("Save")
    a.text("Settings saved.")
    a.shot("c4-zonder")
    a.js("document.querySelector('.plus').click()")
    a.text("What do you want to do?")
    assert not a.js("return !!document.querySelector('header [data-item=aihelp]')")
    body = a.js("return document.querySelector('.choices').innerText")
    assert "AI chat" not in body and "Outdated sentences" not in body and "Tasks" in body, body
    a.pick("Edit a single page")
    a.fill("Title or address", "Leuven")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    assert "Ask AI" not in a.js("return document.body.innerText")
    a.js(
        "window.__TAURI_INTERNALS__.invoke('chat_ask',{wiki:'',chat:'x',question:'x',about:null,conversation:[]}).then(()=>window.R='ALLOWED',e=>window.R=String(e))"
    )
    a.wait("window.R === 'AI is turned off. You can turn it on in Settings.'", "refused")
    assert len(http("GET", MOCK + "/routes")) == n
    a.close()


def chat_names():
    """AI chat that starts with an address: the tab is called after the page, and says the whole question when you point at it."""
    a = App(begin="Ask about articles")
    url = "https://nl.wikipedia.org/w/index.php?title=Proces-verbaal&diff=2&oldid=1"
    tip = "document.querySelector('.tab[data-active=true] .name').title"
    a.fill("Message to the AI", url)
    a.click("Send")
    a.wait("document.title === 'Proces-verbaal – WikiManitas'", "called after the page")
    a.wait(f"{tip} === {json.dumps(url)}", "the whole address")
    a.shot("c4-name")
    a.click("Stop")
    a.wait("document.title === 'AI chat – WikiManitas'", "no question, no name")
    assert a.js(f"return {tip}") == "AI chat"
    a.close()


def keeping():
    """What the AI proposed is still there after closing the app, so that you do not have to ask again."""
    a = App(begin="Edit a single page", testmode=False)
    T = "Message to the AI"
    v = lambda: a.js("return document.querySelector('textarea.mono').value")
    edits = "document.querySelectorAll('.turn:last-child .edits > li').length === 3"
    asked = lambda: len(http("GET", MOCK + "/routes"))
    edit = lambda n, what: (
        a.js(
            "[...document.querySelectorAll('.turn:last-child .edits > li')[arguments[0]].querySelectorAll('button')].find(b=>b.innerText===arguments[1]).click()",
            n,
            what,
        ),
        time.sleep(0.3),
    )

    def restart():
        time.sleep(1)
        http("DELETE", a.u)
        time.sleep(1)
        a.start()
        a.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")

    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.fill("New text of the page", v() + "\n{{Appendix}}\nEerste zin. Tweede zin. Derde zin.")
    a.wait("!!document.querySelector('[aria-label=\"Message to the AI\"]')", "the conversation is open right away")
    a.fill(T, "Drie dingen.")
    a.click("Send")
    a.wait(edits, "three edits", timeout=60)
    edit(0, "Apply")
    edit(1, "Do not apply")
    n = asked()
    restart()
    a.tab("Gent")
    a.wait(edits, "edits kept")
    assert v().endswith("Zin een. Tweede zin. Derde zin."), v()
    a.shot("k1-kept")
    said = a.js("return document.querySelector('.turn .edits').innerText")
    assert said.count("Applied") == 1 and said.count("Not applied") == 1, said
    edit(2, "Apply")
    assert v().endswith("Zin een. Tweede zin. Zin drie."), v()
    # Whoever starts over can choose the applied edits again, also after a restart.
    restart()
    a.tab("Gent")
    a.ask_ai()
    a.wait(edits, "edits kept twice")
    a.fill("New text of the page", "Eerste zin. Tweede zin. Derde zin.")
    a.wait("!document.querySelector('.turn .edits').innerText.includes('Applied')", "open again")
    a.js("document.querySelector('.tab[data-active=true] .close').click()")
    time.sleep(0.5)
    # AI chat keeps its proposals too, in the tab and in the list.
    a.newtab("Ask about articles")
    a.text("Earlier conversations")
    a.text("AI proposals: 2")
    a.shot("k2-list")
    a.fill(T, "Schrijf Nieuweling een bericht.")
    a.click("Send")
    a.text("staat: 1 Welkom, 2 Fiets", timeout=90)
    a.fill("Message", "Hallo, zelf geschreven.")
    n = asked()
    restart()
    a.js("document.querySelector('.plus').click()")
    a.text("Continue")
    a.text("AI proposals")
    a.shot("k3-start")
    a.click("Schrijf Nieuweling")
    a.text("staat: 1 Welkom, 2 Fiets")
    assert "zelf geschreven" in a.js("return document.querySelector('.edits textarea').value")
    assert a.tabs().count("Schrijf Nieuweling een bericht.") == 1, a.tabs()
    a.click("New conversation")
    a.text("Earlier conversations")
    a.click("Schrijf Nieuweling")
    a.text("staat: 1 Welkom, 2 Fiets")
    # From the list to the page, with the proposals open. There a new conversation takes the place of the old one.
    a.newtab("Ask about articles")
    a.click("Gent")
    a.wait(edits, "edits from the list")
    assert asked() == n, "nothing was asked again"
    a.click("New conversation")
    a.wait("!document.querySelector('.turn')", "empty")
    time.sleep(0.6)
    assert a.db("select title from chat") == [("Schrijf Nieuweling een bericht.",)], a.db("select title from chat")
    a.newtab("Ask about articles")
    a.text("Earlier conversations")
    a.click("Delete")
    a.wait("!document.body.innerText.includes('Earlier conversations')", "list empty")
    assert a.db("select * from chat") == [] and a.edits() == []
    # Both are in the trash, and come back from there.
    a.click("Trash (2)")
    a.click("Restore")
    a.text("is back in its place.")
    a.click("Empty trash")
    a.click("Yes, delete everything for good")
    a.text("The trash is empty.")
    assert len(a.db("select * from chat")) == 1
    a.close()


def reverting():
    """Test text is kept, and reverting a whole task."""
    a = App(begin="Edit a single page", testmode=True)
    a.fill("Title or address", "Damme")
    a.click("Open page")
    a.fill("New text of the page", "Damme is klein.")
    a.fill("Edit summary", "korter")
    a.click("Save (test)")
    a.text("approved in test mode")
    a.js("document.querySelector('.tab .close').click()")
    a.text("What do you want to do?")
    a.pick("Edit a single page")
    a.text("Continue")
    a.click("Damme")
    a.text("Damme is klein.")
    assert a.edits() == []
    a.click("Edit")
    a.click("Start over")
    a.click("Yes, discard my")
    a.wait("document.querySelector('textarea.mono')?.value==='Damme is netjes.'", "nieuwe versie")
    a.click("Settings")
    a.click("Publish")
    a.fill("Test mode", False)
    a.text("Settings saved.")
    a.newtab("Tasks")
    a.newtask()
    a.fill("One per line", "Brugge\nDamme")
    a.click("Add")
    a.click("2. Edits")
    a.fill("Replace, per line", "Oud > Nieuw")
    a.click("Add rule")
    a.fill("Find, rule 1", "netjes")
    a.fill("Replace with, rule 1", "fraai")
    a.click("Save")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("2 pages processed, 2 with")
    a.click("Approve and publish")
    a.text("Brugge: published.")
    a.click("Approve and publish")
    a.text("Damme: published.")
    a.wait("!!document.querySelector('input[value=published]')", "published pages")
    a.fill("Published", True)
    a.click("Revert everything (2)")
    a.fill("Type 2 to confirm", "2")
    a.shot("t1-alles")
    a.click("Yes: revert all 2")
    a.text("2 of 2 edits reverted.")
    a.newtask()
    a.fill("Source", "special")
    a.fill("List", "Lonelypages")
    a.click("Get")
    a.text("1 page found, 1 new")
    a.text("Weesje")
    a.fill("Source", "watchlist")
    a.click("Get")
    a.text("2 pages found, 2 new")
    a.shot("t2-bronnen")
    e = a.edits()
    print([x.get("undo") for x in e])
    assert [bool(x.get("undo")) for x in e] == [False, False, True, True]
    a.close()


def fresh_article():
    a = App(begin="New article", testmode=False, mainuser="Hoofd@x")
    T = "[aria-label='Article text']"
    v = lambda: a.js("return document.querySelector(arguments[0]).value", T)
    a.fill("What is it about", "testtram")
    a.click("Start with AI chat")
    a.text("Find reliable sources")
    a.shot("z1-begin")
    a.click("Find reliable sources")
    a.text("Ik vond een jaarverslag.", timeout=60)
    a.click("Add as source")
    a.text("Source 1 added.")
    a.text("Added")
    a.fill("Message to the AI", "Schrijf een eerste versie.")
    a.click("Send")
    a.text("AI proposal", timeout=60)
    for x in [
        "Numbers that are in none of the sources: 1887",
        "so no link: Nergenshuizen",
        "wrote its own footnotes",
        "an unknown source",
    ]:
        a.text(x)
    a.shot("z2-voorstel")
    a.click("Accept")
    a.wait('document.querySelector("' + T + '")?.value.length>50', "text")
    t = v()
    print(t)
    assert (
        t.startswith("'''Testtram''' is een")
        and '<ref name="bron1">{{Citeer web |url=' + MOCK + "/bron |titel=Jaarverslag 2025 |bezochtdatum=" in t
        and '<ref name="bron1" />' in t
        and "invented" not in t
        and "[[Nergenshuizen" not in t
        and "{{Appendix" in t
    )
    # write on, footnote at the cursor, and ask again
    a.click("Sources (1)")
    a.js(
        "const t=document.querySelector(arguments[0]);const i=t.value.indexOf(' Het present');t.focus();t.setSelectionRange(i,i)",
        T,
    )
    a.click("Refer to this")
    a.wait('document.querySelector("' + T + "\").value.split('bron1').length-2===2", "tweede verwijzing")
    a.click("AI chat")
    a.fill("Message to the AI", "Maak het korter.")
    a.click("Send")
    a.text("vormt een", timeout=60)
    a.click("Decide later")
    a.js(
        "const t=document.querySelector(arguments[0]);t.value+='\\nMijn zin.';t.dispatchEvent(new Event('input',{bubbles:true}))",
        T,
    )
    a.click("View proposal")
    a.click("Accept")
    a.text("my later changes are lost")
    a.click("Do not accept")
    a.wait('document.querySelector("' + T + "\")?.value.includes('Mijn zin.')", "eigen tekst")
    # add a translation
    a.click("Translation")
    a.fill("Address or title of an", "https://en.wikipedia.org/wiki/Example_tram")
    a.click("Start translation")
    a.text("0 of 2 sections checked")
    a.fill("Translation of History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd.")
    a.js("document.querySelectorAll('article input[type=checkbox]')[1].click()")
    a.text("1 of 2 sections")
    a.click("Put checked sections")
    a.text("1 section added to the article.")
    t = v()
    print(t)
    assert (
        t.index("Geschiedenis") < t.index("{{Appendix") < t.index("Bronvermelding anderstalige Wikipedia|taal=en")
        and t.rstrip().endswith("[[Categorie:Tram]]")
        and "Mijn zin." in t
    )
    a.shot("z3-samen")
    a.click("Publish")
    a.text("Gebruiker:Hoofd/Testtram: published.")
    e = a.edits()[-1]
    print(e["summary"])
    assert (
        "[[:Categorie:Tram]]" in e["text"]
        and "deels vertaald vanaf [[:en:Example tram]]" in e["summary"]
        and "nog niet volledig nagekeken" in e["summary"]
    )
    # After publishing, the app reads the article again; a tick from before that would be gone.
    time.sleep(1)
    a.fill("Whole text checked", True)
    a.js(
        "const s=document.querySelector('footer select');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    time.sleep(0.3)
    a.click("Publish")
    a.wait("document.querySelector('[role=status]').innerText.startsWith('Testtram: published')", "article")
    assert a.edits()[-1]["title"] == "Testtram" and ", volledig nagekeken" in a.edits()[-1]["summary"]
    # any other page, by its full title: the categories become links there, and it does not have to be checked
    a.fill("Whole text checked", False)
    a.js(
        "const s=document.querySelector('footer select');s.selectedIndex=2;s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    a.wait(
        "[...document.querySelectorAll('footer input')].some(x=>x.value==='Gebruiker:Hoofd/Testtram')",
        "the sandbox as an example",
    )
    a.fill("Page title", "Gebruiker:Ander/Tramlijn")
    a.text("Becomes Gebruiker:Ander/Tramlijn")
    a.click("Publish")
    a.text("Gebruiker:Ander/Tramlijn: published.")
    assert a.edits()[-1]["title"] == "Gebruiker:Ander/Tramlijn" and "[[Categorie:" not in a.edits()[-1]["text"]
    # the AI gives another title, and what was published moves along after a click
    a.click("AI chat")
    a.fill("Message to the AI", "Andere titel.")
    a.click("Send")
    a.text("New title: Nieuwe naam", timeout=60)
    a.click("Use this title")
    a.wait("document.querySelector('[aria-label=\"Article title\"]').value==='Nieuwe naam'", "title")
    a.text("Published as Gebruiker:Hoofd/Testtram")
    a.shot("z4-titel")
    a.click("Move to the new title")
    a.click("Yes, move this page")
    a.text("Gebruiker:Hoofd/Testtram: moved to Gebruiker:Hoofd/Nieuwe naam.")
    e = a.edits()[-1]
    assert (e["from"], e["to"]) == ("Gebruiker:Hoofd/Testtram", "Gebruiker:Hoofd/Nieuwe naam"), e
    a.close()


def data():
    """Template help, Wikidata and Quarry."""
    a = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x")
    v = lambda: a.js("return document.querySelector('[aria-label=\"New text of the page\"]').value")
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.js("const t=document.querySelector('textarea.mono');t.focus();t.setSelectionRange(0,0)")
    a.click("Template")
    a.fill("Template", "Infobox")
    a.click("Infobox plaats")
    a.text("Gegevens over een plaats")
    a.text("required")
    a.text("Still to fill in: Naam")
    a.click("Suggestions from Wikidata")
    a.click("inwonertal: 265.086 (1 januari 2024)")
    a.click("land: België")
    a.fill("naam", "Gent")
    a.shot("q1-sjabloon")
    assert not a.js("return !!document.querySelector('[aria-label=burgemeester]')")
    a.click("All 5 parameters")
    a.wait("!!document.querySelector('[aria-label=burgemeester]')", "every")
    a.click("Insert template")
    t = v()
    print(t[:90])
    assert t.startswith("{{Infobox plaats\n| naam = Gent\n| land = België\n| inwoners = 265.086\n}}'''Gent")
    a.js("const t=document.querySelector('textarea.mono');t.focus();t.setSelectionRange(25,25)")
    a.click("Template")
    a.wait("document.querySelector('[aria-label=naam]')?.value==='Gent'", "existing")
    a.fill("naam", "Gent (stad)")
    a.click("Update template")
    a.wait(
        "document.querySelector('textarea.mono').value.includes('| naam = Gent (stad)\\n| land = België')",
        "updated template",
    )
    a.click("Wikidata")
    a.text("inwonertal")
    a.shot("q2-wikidata")
    a.click("België")
    assert "[[België]]" in v()
    # list from Wikidata, with its data in a template
    a.newtab("Tasks")
    a.newtask()
    a.fill("Source", "wikidata")
    a.fill("Conditions or SPARQL", "P31=Q515; P18=")
    a.click("Get")
    a.text("2 pages found, 2 new")
    a.text("Damme (stad)")
    a.fill("Source", "quarry")
    a.fill("Address or number", "99")
    a.click("View result")
    a.text("still running on Quarry")
    # an address in the wrong form moves to the right one
    a.fill("Source", "problemlist")
    a.fill("Wiki page with the list", "https://quarry.wmcloud.org/query/1234")
    a.wait("[...document.querySelectorAll('button')].some(b=>b.textContent==='View result')", "form for Quarry")
    a.click("View result")
    a.text("Steden met weinig links")
    a.text("This query is about dewiki")
    a.text("days old")
    a.text("%%quarry:aantal_links%%")
    a.click("Get list")
    a.text("2 pages on the problem list, 1 new")
    a.text("Gent: aantal_links: 3; aantal_links: 8")
    a.shot("q3-quarry")
    # another table without page_title only narrows the list
    a.fill("Table", "1")
    a.fill("Column with the page", "artikelnaam")
    a.fill("What to do with the results", "keep")
    a.click("Get list")
    a.text("1 page compared, 2 removed from the list.")
    a.fill("Table", "0")
    a.fill("What to do with the results", "add")
    a.click("Get list")
    a.text("2 pages on the problem list, 1 new")
    a.js("document.querySelector('details').open=true")
    a.fill("Articles in the category", "Categorie:Plaats in België")
    a.fill("Which articles", "short")
    a.click("Make query")
    a.text("filled in for nlwiki_p")
    assert "p.page_len < 1500" in a.js("return document.querySelector('details textarea.mono').value")
    a.shot("q3b-query")
    # running it: Quarry's own window, filled in by the app; the page in the mock logs in and clicks as the user
    a.click("Run on Quarry")
    a.text('Click "Submit Query" in Quarry\'s window')
    assert not http("GET", MOCK + "/quarry-log"), "the app may not run it itself"
    a.text("Query 77")
    q = http("GET", MOCK + "/quarry-log")
    assert len(q) == 1 and q[0]["db"] == "nlwiki_p" and "p.page_len < 1500" in q[0]["text"], q
    a.shot("q3c-run")
    a.fill("What to do with the results", "keep")
    a.click("Get list")
    a.text("1 page compared, 1 removed from the list.")
    # someone else's query is not run; your own is run again
    a.js("document.querySelector('details').open=false")
    a.fill("Address or number", "1234")
    a.click("View result")
    a.text("Steden met weinig links")
    a.click("Run again on Quarry")
    a.text("Submit Query")
    a.wait(
        "!document.body.innerText.includes('Submit Query')&&document.body.innerText.includes('Steden met weinig links')",
        "result after running again",
    )
    q = http("GET", MOCK + "/quarry-log")
    assert len(q) == 2 and q[1]["id"] == 1234 and q[1]["text"] == "SELECT 1", q
    a.fill("Address or number", "55")
    a.click("View result")
    a.text("Steden met weinig links")
    a.click("Run again on Quarry")
    a.text("belongs to someone else")
    assert len(http("GET", MOCK + "/quarry-log")) == 2
    a.fill("Address or number", "1234")
    a.click("View result")
    a.text("Steden met weinig links")
    a.fill("What to do with the results", "add")
    a.click("Get list")
    a.text("2 pages on the problem list, 1 new")
    a.click("2. Edits")
    a.click("Add template action")
    a.fill("Template 1", "X")
    a.fill("Parameter 1", "inwoners")
    a.fill("Value 1", "%%wikidata:P1082%%")
    a.fill("Text at the end", "Land: %%wikidata:P17%%, %%quarry:aantal_links%% links")
    a.click("Save")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("2 pages processed, 1 with")
    a.text("Land: [[België]], 3 links")
    # labels and descriptions
    a.newtab("Wikidata")
    a.fill("Articles, one", "Gent\nDamme\nNergens")
    a.click("Check on Wikidata")
    a.text("3 pages checked: 2 without item, 0 without a label, 1 without a description.")
    a.click("AI description for 1")
    a.text("1 description suggested", timeout=60)
    a.shot("q4-labels")
    a.js(
        "const i=document.querySelector('input[aria-label=\"Description of Gent\"]');i.focus();i.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))"
    )
    a.text("Q100: saved on Wikidata.")
    e = a.edits()[-1]
    print(e)
    assert (
        e["baserevid"] == "1000"
        and e["summary"]
        and json.loads(e["data"])
        == {"descriptions": {"nl": {"language": "nl", "value": "stad in Oost-Vlaanderen, België"}}}
    )
    a.click("Find item")
    a.click("Link")
    a.text("Q200: saved")
    assert json.loads(a.edits()[-1]["data"])["sitelinks"]["nlwiki"]["title"] == "Damme"
    a.newtab("Log")
    a.text("Dutch description: stad")
    n = len(a.edits())
    a.click("Revert")
    a.click("Yes, revert")
    a.text("reverted")
    e = a.edits()[-1]
    print(e)
    assert len(a.edits()) == n + 1 and e["action"] == "edit" and e["title"] in ("Q100", "Q200") and e["undo"] == "1001"
    a.close()


def statements():
    """Infobox and Wikidata side by side, and adding a statement with a source."""
    a = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x")
    v = lambda: a.js("return document.querySelector('[aria-label=\"New text of the page\"]').value")
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.js(
        """const t=document.querySelector('textarea.mono');t.value="{{Infobox plaats\\n| naam = Gent\\n| land = [[België]]\\n| inwoners = 270.000<ref>{{Citeer web|url=https://bron.be/a|titel=Bron A}}</ref>\\n}}\\n"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))"""
    )
    a.click("Wikidata")
    a.text("Source: stad.gent")
    a.text("1 januari 2024.")
    a.shot("u1-gegevens")
    a.click("Compare with the infobox")
    a.text("Different")
    a.text("Same: 1.")
    a.text("Only on Wikidata")
    a.shot("u2-vergelijken")
    # from the article to Wikidata: first the warning, only then the second value
    n = len(a.edits())
    a.click("Add to Wikidata")
    a.text("Add statement to Q100")
    a.text("https://bron.be/a")
    a.fill("Valid on", "1 januari 2025")
    a.shot("u3-uitspraak")
    a.js("[...document.querySelectorAll('.statement button')].find(b=>b.innerText.trim()==='Add to Wikidata').click()")
    a.text("There is already another value: 265086 (2024-01-01)")
    assert len(a.edits()) == n
    a.shot("u4-botst")
    a.js("document.querySelector('.statement input[type=checkbox]').click()")
    a.click("Add anyway")
    a.text("Q100: saved on Wikidata.")
    e = a.edits()[-1]
    old, c = json.loads(e["data"])["claims"]
    assert old["id"] == "Q100$1" and old["rank"] == "normal" and old["references"] and c["rank"] == "preferred"
    assert (
        c["mainsnak"]["datavalue"]["value"] == {"amount": "+270000", "unit": "1"}
        and c["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] == "+2025-01-01T00:00:00Z"
        and c["references"][0]["snaks"]["P854"][0]["datavalue"]["value"] == "https://bron.be/a"
    )
    a.text("Same: 2.")
    # from Wikidata to the article
    a.js(
        "[...document.querySelectorAll('tr')].find(r=>r.innerText.startsWith('burgemeester')).querySelector('button').click()"
    )
    a.wait(
        "document.querySelector('[aria-label=\"New text of the page\"]').value.includes('burgemeester = Mathias')",
        "accepted",
    )
    print(v()[:220])
    assert "Bron A" in v()
    # from the list straight to the comparison
    a.newtab("Wikidata")
    a.fill("Articles, one", "Brugge\nGent")
    a.click("Check on Wikidata")
    a.click("Compare infobox")
    a.text("Same: 3.")
    a.shot("u6-uit-lijst")
    a.click("Wikidata")
    # new item: not possible without saying what it is
    n = len(a.edits())
    a.newtab("Wikidata")
    a.fill("Articles, one", "Damme")
    a.click("Check on Wikidata")
    a.click("Find item")
    a.text("The new item is a")
    assert a.js(
        "return [...document.querySelectorAll('button')].find(b=>b.innerText.trim().startsWith('Create new item')).disabled"
    )
    a.fill("The new item is a", "human")
    a.click("human")
    a.shot("u5-nieuw-item")
    a.click("Create new item")
    a.click("Create new item")
    assert len(a.edits()) == n, "a double click makes nothing"
    a.click("Yes, does not exist")
    a.text("Q300: new item")
    d = json.loads(a.edits()[-1]["data"])
    print(d)
    assert d["claims"][0]["mainsnak"]["datavalue"]["value"]["id"] == "Q5"
    a.newtab("Log")
    a.text("new item for Damme")
    a.close()


def items():
    """A whole item of Wikidata: names, statements and pages on wikis."""
    a = App(begin=None, testmode=False, mainuser="Hoofd@x")
    sent = lambda: json.loads(a.edits()[-1]["data"])
    a.fill("Title or address", "https://www.wikidata.org/wiki/Q100")
    a.click("Open page")
    a.text("population")
    a.text("Preferred")
    a.text("Sources (1)")
    assert "Ghent" in a.tabs(), a.tabs()
    a.shot("w1-item")
    value = lambda l: a.js(
        "return document.querySelector('[aria-label=' + JSON.stringify(arguments[0]) + ']').value", l
    )
    assert value("Also known as (nl)") == "Arteveldestad" and value("Label (en)") == "Ghent"
    # names: only what changed goes to Wikidata, and it stays when you switch tabs
    a.fill("Also known as (nl)", "Arteveldestad | Gand")
    a.click("+")
    a.tab("Ghent")
    a.wait("!!document.querySelector('[aria-label=\"Also known as (nl)\"]')", "back")
    assert value("Also known as (nl)") == "Arteveldestad | Gand"
    a.click("Save")
    a.text("Q100: saved on Wikidata.")
    assert sent() == {
        "aliases": {"nl": [{"language": "nl", "value": "Arteveldestad"}, {"language": "nl", "value": "Gand"}]}
    }, sent()
    # a statement: a new amount, the date and the source go back as they were
    label = a.js(
        "return [...document.querySelectorAll('button[aria-label^=\"Edit population\"]')][0].getAttribute('aria-label')"
    )
    print(label)
    a.js("document.querySelector('button[aria-label^=\"Edit population\"]').click()")
    a.text("Add qualifier")
    a.fill("population", "270.000")
    a.click("Save")
    a.text("Does 270.000 have thousands or decimals")
    a.fill("population", "270000")
    a.shot("w2-statement")
    a.click("Save")
    a.wait("!document.body.innerText.includes('Add qualifier')", "saved")
    c = sent()["claims"][0]
    print(c)
    assert (
        c["id"] == "Q100$1"
        and c["rank"] == "preferred"
        and c["mainsnak"]["datavalue"]["value"] == {"amount": "+270000", "unit": "1"}
        and c["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] == "+2024-01-01T00:00:00Z"
        and c["references"][0]["snaks"]["P1476"][0]["datavalue"]["value"]["text"] == "Gent in cijfers"
    )
    # a new value needs a source
    n = len(a.edits())
    a.click("Add statement")
    a.fill("Property", "inwoner")
    a.click("inwonertal")
    a.text("Rank")
    a.fill("population", "12")
    a.click("Save")
    a.text("Give a source.")
    assert len(a.edits()) == n
    a.click("Add source")
    a.text("Source 1")
    a.fill("reference URL", "https://nl.wikipedia.org/wiki/Gent")
    a.click("Save")
    a.text("are not sources")
    a.fill("reference URL", "https://stad.gent/x")
    a.click("Save")
    a.wait("!document.body.innerText.includes('Add qualifier')", "added")
    c = sent()["claims"][0]
    assert (
        "id" not in c
        and c["references"][0]["snaks-order"] == ["P854", "P813"]
        and c["references"][0]["snaks"]["P813"][0]["datavalue"]["value"]["precision"] == 11
    ), c
    # removing asks first
    a.js(
        "[...[...document.querySelectorAll('.claim')].find(c=>c.innerText.includes('Mathias')).querySelectorAll('button')].find(b=>b.innerText.trim()==='Remove').click()"
    )
    a.click("Yes, remove")
    a.wait("!document.body.innerText.includes('Mathias')", "removed")
    assert sent() == {"claims": [{"id": "Q100$P6-0", "remove": ""}]}
    # a page on a wiki
    a.unfold()
    a.click("Add page")
    a.fill("Wiki", "dewiki")
    a.fill("Title of the page", "Gent")
    a.js("[...document.querySelectorAll('form.line button')].find(b=>b.innerText.trim()==='Save').click()")
    a.wait("[...document.querySelectorAll('.links th')].some(x=>x.innerText==='dewiki')", "link")
    assert sent()["sitelinks"] == {"dewiki": {"site": "dewiki", "title": "Gent"}}
    a.shot("w3-links")
    # to another item, and test mode changes nothing
    a.click("Belgium")
    a.wait("document.querySelector('h2').innerText==='Belgium'", "other item")
    n = len(a.edits())
    a.fill("Label (en)", "Kingdom of Belgium")
    a.click("Save")
    a.text("Q31: saved")
    assert len(a.edits()) == n + 1
    a.close()
    a = App(begin="Wikidata", testmode=True)
    a.fill("Open an item", "Damme")
    a.click("Damme")
    a.wait(
        "document.querySelector('h2')?.innerText==='Damme'||document.querySelector('h2')?.innerText==='Q200'", "item"
    )
    a.fill("Label (en)", "Damme!")
    a.click("Save (test)")
    a.text("Test mode: Q200 was not changed.")
    assert a.edits() == [] and a.js("return document.querySelector('[aria-label=\"Label (en)\"]').value") == "Damme!"
    a.close()


def software():
    """New versions of software from Tweakers: the day of release from GitHub, and one edit that replaces the old version."""
    a = App(begin="Wikidata", testmode=False, mainuser="Hoofd@x")
    a.click("Software versions")
    a.click("Find new versions")
    a.text("Newer than on Wikidata (1)")
    a.text("No item with a version found (1)")
    a.text("Nothing to add (1)")
    a.shot("v1-versions")
    a.text("Day found at qBittorrent v5.3.2")
    assert a.js("return document.querySelector('input[type=date]').value") == "2026-12-24"
    assert a.edits() == []
    a.shot("v2-day")
    a.click("Save")
    a.text("Q600: saved on Wikidata.")
    e = a.edits()[-1]
    old, c = json.loads(e["data"])["claims"]
    print(c)
    assert (
        e["id"] == "Q600" and old["id"] and old["rank"] == "normal" and old["mainsnak"]["datavalue"]["value"] == "5.3.1"
    )
    assert (
        c["rank"] == "preferred"
        and c["mainsnak"]["datavalue"]["value"] == "5.3.2"
        and c["qualifiers"]["P577"][0]["datavalue"]["value"]["time"] == "+2026-12-24T00:00:00Z"
        and c["qualifiers"]["P548"][0]["datavalue"]["value"]["id"] == "Q2804309"
    )
    assert [r["snaks"]["P854"][0]["datavalue"]["value"] for r in c["references"]] == [
        "https://github.com/qbittorrent/qBittorrent/releases/tag/release-5.3.2",
        "https://tweakers.net/downloads/1/x.html",
    ]
    a.text("Newer than on Wikidata (0)")
    # An item you choose yourself is remembered, and gets its first version.
    a.click("Choose item")
    a.click("Damme")
    a.text("No version on Wikidata yet")
    assert a.db("select value from setting where key='software:damme'") == [("Q200",)]
    a.close()
    # Every day by itself: the start screen says what waits, and nothing was saved.
    a = App(begin=None, versions_daily=True)
    a.text("New: 1")
    assert a.edits() == []
    a.shot("v3-start")
    a.js(
        "[...document.querySelectorAll('.work li button')].find(b=>b.innerText.startsWith('Software versions')).click()"
    )
    a.text("Day found at qBittorrent v5.3.2")
    a.text("Last looked:")
    assert a.js("return document.querySelector('input[type=date]').value") == "2026-12-24"
    a.close()


def planned():
    """Scheduled tasks: software versions in test mode, and an instruction for the AI made from the parts you tick."""
    a = App(testmode=True)
    a.click("New task")
    a.click("Update software versions on Wikidata")
    a.click("Schedule")
    a.fill("Publish by itself, with the bot account", True)
    a.fill("The wiki approved my bot for exactly this work", True)
    a.shot("p1-software")
    a.click("Save")
    a.text("Saved. The task starts by itself")
    a.click("Run now")
    a.text("1 version approved in test mode, not published.")
    a.click("What it did")
    a.text("qBittorrent 5.3.2")
    assert a.edits() == []
    assert a.db("select count(*) from task where single=0 and name='Software versions'") == [(0,)]
    a.click("All tasks")
    a.click("New task")
    a.click("Improve articles with AI")
    a.fill("Links to other articles", True)
    a.shot("p2-improve")
    a.click("Make task")
    a.text("0 pages in this task")
    c = json.loads(a.db("select config from task where single=0")[0][0])
    assert "Link the first mention" in c["ai_instruction"] and "Search the web" not in c["ai_instruction"]
    # the times belong to the task, and the list of tasks shows them
    a.fill("One per line", "Gent")
    a.click("Add")
    a.text("1 page in this task")
    a.click("3. Run")
    a.click("Schedule")
    a.fill("Get new pages before each run from", "category")
    a.fill("Name of the category", "Bridges")
    a.click("Save")
    a.text("Keeps the edits for you")
    a.shot("p3-run")
    assert (
        json.loads(a.db("select plan from schedule join task on task.id=task_id where single=0")[0][0])["value"]
        == "Bridges"
    )
    a.click("All tasks")
    a.text("Software versions")
    a.text("Every day at")
    a.shot("p4-tasks")
    time.sleep(0.6)
    # a tab that an older version kept on the scheduled tasks opens the list of tasks
    http("DELETE", a.u)
    c = sqlite3.connect(DATA + "/wikimanitas.db")
    c.execute(
        "INSERT OR REPLACE INTO setting VALUES('tabs',?)", [json.dumps([{"kind": "schedule", "active": True, "s": {}}])]
    )
    c.commit()
    c.close()
    a.start()
    a.text("Every day at")
    assert a.tabs()[1:] == ["Tasks"], a.tabs()
    a.close()


def at_login():
    """The system opens the app when you log in, and no longer after you switch that off."""
    file = os.path.join(
        os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config"), "autostart", "WikiManitas.desktop"
    )
    if WINDOWS:
        return print("only on Linux: it would change this computer")
    a = App(begin=None)
    a.text("What do you want to do?")
    a.click("Settings")
    label = "Open WikiManitas when I log in to my computer"
    a.text(label)
    assert not os.path.exists(file)
    a.fill(label, True)
    a.text("Settings saved.")
    assert "Exec=" + os.path.realpath(APP) in open(file).read(), open(file).read()
    a.fill(label, False)
    a.wait(
        "![...document.querySelectorAll('label')].find(l=>l.innerText.trim().startsWith('%s')).querySelector('input').disabled"
        % label,
        "ready",
    )
    time.sleep(0.5)
    assert not os.path.exists(file)
    a.close()


def new_page():
    a = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x")
    a.fill("Title or address", "gloednieuw onderwerp")
    a.click("Open page")
    a.text("gloednieuw onderwerp does not exist yet.")
    a.text("Start new article")
    a.fill("Title or address", "Wikipedia:gloednieuw onderwerp")
    a.click("Open page")
    a.click("Create new page")
    a.wait("!!document.querySelector('textarea.mono')", "bewerkveld")
    a.fill("New text of the page", "'''Iets''' is iets.")
    a.fill("Edit summary", "nieuw artikel")
    a.click("Publish")
    a.text("Wikipedia:gloednieuw onderwerp: published.")
    e = a.edits()
    print(e)
    assert e == [{"title": "Wikipedia:gloednieuw onderwerp", "text": "'''Iets''' is iets.", "summary": "nieuw artikel"}]
    a.click("Revert")
    a.click("Yes, ")
    a.text("you cannot revert a new page")
    a.click("Edit latest version")
    a.wait("document.querySelector('textarea.mono')?.value.includes('is iets')", "bestaat nu")
    a.fill("New text of the page", "'''Iets''' is meer.")
    a.fill("Edit summary", "")
    a.click("Publish")
    a.wait("document.querySelector('[role=status]').innerText.includes('published')", "tweede")
    assert a.edits()[-1]["pageid"] == "501" and not a.edits()[-1].get("summary"), a.edits()[-1]
    a.close()


def translating():
    a = App(begin="New article", testmode=False, mainuser="Hoofd@x")
    a.click("Separate translations")
    a.text("Translate article")
    a.js(
        "[...document.querySelectorAll('.tab')].find(x=>x.innerText.trim().startsWith('New article')).querySelector('.close').click()"
    )
    time.sleep(0.3)
    a.fill("Address or title", "https://en.wikipedia.org/wiki/Example_tram")
    a.click("Get source")
    a.text("0 of 2 sections checked")
    a.text("AI draft for 2 empty sections")
    b = a.js("return document.querySelector('[aria-label=\"Source of Introduction\"]').value")
    print(b)
    assert (
        "[[Tram|tram]] in [[Gent|Ghent]]" in b
        and "{{Citeer web |achternaam=Doe" in b
        and "bezochtdatum=2009-05-03" in b
        and "Local.png" not in b
    )
    a.js("document.querySelector('details').open=true")
    a.text("Nowhere")
    a.text("Weird")
    a.shot("x1-bron")
    a.click("AI draft for 2")
    a.text("2 sections translated", timeout=60)
    a.text("Numbers from the source that are missing: 1972")
    a.text("Numbers that are not in the source: 1973")
    a.text("Links that are not in the source were removed: Nergens")
    a.text("They are at the bottom of this section")
    a.shot("x2-ontwerp")
    v = lambda k: a.js("return document.querySelector('[aria-label=\"Translation of " + k + "\"]').value")
    t = v("Introduction")
    print(t, "|", v("History"))
    assert "1950.<ref>{{Citeer web" in t and "bij Nergens." in t
    # in the sandbox it may be unfinished
    a.fill("Title on this wiki", "Voorbeeldtram (Gent)")
    a.click("Publish")
    a.text("Gebruiker:Hoofd/Voorbeeldtram (Gent): published.")
    e = a.edits()[0]
    print(e)
    assert (
        "[[:Categorie:Tram]]" in e["text"]
        and "{{Bronvermelding anderstalige Wikipedia|taal=en|titel=Example tram|oldid=4242|datum=" in e["text"]
        and "nog niet volledig nagekeken" in e["summary"]
        and "[[:en:Example tram]]" in e["summary"]
    )
    assert a.js("return [...document.querySelectorAll('footer option')][1].disabled")
    a.fill("Translation of History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd.")
    time.sleep(0.6)
    a.js("[...document.querySelectorAll('article input[type=checkbox]')].forEach(x=>x.click())")
    a.text("2 of 2 sections checked")
    time.sleep(0.6)
    # is kept across tabs
    a.newtab("Log")
    a.text("Vertaald vanaf")
    a.tab("Voorbeeldtram")
    a.text("2 of 2 sections checked")
    (
        a.fill("Publish as", "false")
        if False
        else a.js(
            "const s=document.querySelector('footer select');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"
        )
    )
    time.sleep(0.3)
    a.click("Publish")
    a.wait(
        "document.querySelector('[role=status]').innerText.includes('Voorbeeldtram (Gent): published.')&&!document.querySelector('[role=status]').innerText.includes('User')",
        "article",
    )
    a.shot("x3-geplaatst")
    a.text("Link on Wikidata")
    e = a.edits()[-1]
    print(e)
    assert (
        e["title"] == "Voorbeeldtram (Gent)"
        and "\n[[Categorie:Tram]]" in e["text"]
        and "volledig nagekeken" in e["summary"]
        and "1972" in e["text"]
    )
    a.close()


def docshots():
    """Screenshots for the README and the manual: SHOTS=folder python3 test/e2e.py docshots
    The app is on the English Wikipedia here. The simulated server is the proxy for that address, so nothing reaches the real one.
    """
    os.environ["ENGLISH"] = "1"
    env.update(HTTP_PROXY=MOCK, http_proxy=MOCK)
    a = App(begin=None, testmode=False, mainuser="Editor@x", api_url="http://en.wikipedia.org/w/api.php")
    k, v, t = a.click, a.fill, a.text
    a.text("What do you want to do?")
    a.shot("start")
    a.pick("Fighting vandalism")
    a.text("HAHA cheese")
    time.sleep(1)
    a.shot("vandalism")
    a.newtab("Edit a single page")
    v("Title or address", "Tower Bridge")
    k("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.js(
        """const t=document.querySelector('textarea.mono');t.value="{{Infobox historic site\\n| name = Tower Bridge\\n| built = 1894<ref>{{Cite web|url=https://example.org/a|title=Bridges of London}}</ref>\\n}}\\n"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))"""
    )
    k("Wikidata")
    a.text("towerbridge.org.uk")
    k("Compare with the infobox")
    t("Different")
    a.shot("wikidata")
    k("+")
    v("Title or address", "Q84")
    k("Open page")
    t("population")
    a.shot("item")
    a.js("document.querySelector('button[aria-label^=\"Edit population\"]').click()")
    t("Add qualifier")
    a.js("document.querySelector('dd form').scrollIntoView({ block: 'center' })")
    time.sleep(0.3)
    a.shot("item-statement")
    a.newtab("Tasks")
    a.newtask()
    v("One per line, also as [[link]] or URL", "Paris\nLondon")
    k("Add")
    time.sleep(0.5)
    a.click("2. Edits")
    k("Add rule")
    a.fill("Find, rule 1", "definately")
    a.fill("Replace with, rule 1", "definitely")
    a.shot("rules")
    a.click("4. Review")
    k("Calculate proposals")
    a.wait("document.body.innerText.includes('definitely')", "proposal")
    a.shot("review")
    a.js("document.querySelectorAll('.tab .close').forEach(b=>b.click())")
    time.sleep(0.5)
    a.newtab("Watchlist")
    a.text("HAHA cheese")
    time.sleep(1)
    a.shot("watchlist")
    a.newtab("Assess and improve articles")
    v("Title or address", "London")
    k("Next")
    k("Check")
    a.text("Points to improve")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    time.sleep(1)
    a.shot("points")
    a.close()


def languages():
    """Another language starts, changes its writing direction, and leaves no Dutch text on the English screens."""
    a = App(begin=None)
    a.text("What do you want to do?")
    a.shot("80-engels")
    remnants = {}
    for b in [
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
        a.newtab(b)
        time.sleep(0.8)
        t = a.js("return document.querySelector('main, section')?.parentElement.innerText ?? ''")
        r = [
            z
            for z in t.split("\n")
            if __import__("re").search(r"\b(het|een|niet|geen|naar|voor|wordt|pagina's|deze|nog)\b", z)
        ]
        if r:
            remnants[b] = r
    print("Dutch remnants:", remnants)
    assert not remnants
    a.newtab("Tasks")
    a.newtask()
    a.text("Get pages")
    a.fill("Category", "Werk")
    a.click("Get")
    a.text("5 pages found, 5 new in the list.")
    a.shot("81-engels-lijst")
    a.newtab("Tasks")
    a.js("document.querySelector('.plus').click()")
    time.sleep(0.4)
    # Two from right to left and one from left to right; i18n-keys.mjs checks that every language is complete.
    for k, sentence in [
        ("ar", "ماذا تريد أن تفعل؟"),
        ("fa", "می‌خواهید چه کاری انجام دهید؟"),
        ("nl", "Wat wil je doen?"),
    ]:
        a.js(
            "const e=document.querySelector('form.wiki > label:last-of-type select');e.value=arguments[0];e.dispatchEvent(new Event('change',{bubbles:true}))",
            k,
        )
        a.text(sentence)
        assert k == "en" or "Tasks" not in a.tabs(), a.tabs()
        a.shot("82-" + k)
        assert a.js("return document.documentElement.dir") == ("rtl" if k in ("ar", "fa") else "ltr"), k
        assert a.js("return document.documentElement.scrollWidth<=innerWidth"), "too wide in " + k
    a.close()


def comfort():
    """Smaller conveniences: changing the list, putting back, undoing one change, all tabs, about the user, ideas and sections."""
    a = App(testmode=False)
    key = lambda k, ctrl=False, shift=False: a.js(
        "document.activeElement?.blur();document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],ctrlKey:arguments[1],shiftKey:arguments[2],bubbles:true}))",
        k,
        ctrl,
        shift,
    )
    rows = lambda: a.js("return [...document.querySelectorAll('.titles li span')].map(x=>x.innerText)")
    press = lambda n: (a.js('document.querySelector(`[aria-label="${arguments[0]}"]`).click()', n), time.sleep(0.4))
    a.newtask()
    a.fill("One per line", "Gent\nBrugge\nLeuven")
    a.click("Add")
    a.text("3 pages in this task")
    press("Move Leuven to the front")
    assert rows() == ["Leuven", "Gent", "Brugge"], rows()
    press("Remove Gent from the list")
    assert rows() == ["Leuven", "Brugge"], rows()
    a.click("Put back removed pages (1)")
    time.sleep(0.4)
    a.click("Reverse order")
    time.sleep(0.4)
    assert rows() == ["Brugge", "Gent", "Leuven"], rows()
    # a rejected proposal comes back; one change of a proposal is undone
    a.click("2. Edits")
    a.click("Add rule")
    a.fill("Find, rule 1", "definitif")
    a.fill("Replace with, rule 1", "definitief")
    a.click("Save")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.text("Approve and publish")
    first = a.js("return document.querySelector('.row[aria-current=true]').dataset.page")
    a.onkey("a")
    a.text(first + ": rejected.")
    a.text("Put back: " + first)
    key("z", ctrl=True)
    a.wait("document.querySelector('.row[aria-current=true]')?.dataset.page===" + json.dumps(first), "put back")
    assert a.db("select status from page where title='%s'" % first) == [("ready",)]
    a.click("↶")
    a.text("Every change is undone.")
    a.click("Back to the calculated text")
    a.text("definitief")
    # all tabs, also to open a page
    for n in ["Log", "Wikidata", "New article"]:
        a.newtab(n)
    a.js("const b=document.querySelector('header .goto');b.focus();b.click()")
    a.wait("document.activeElement.matches('.panel input')", "type right away")
    a.js("dispatchEvent(new Event('framepress'))")
    a.wait("!document.querySelector('.panel')", "a click in a frame closes the list")
    key("A", ctrl=True, shift=True)
    a.wait("!!document.querySelector('.panel input')", "list of tabs")
    a.fill("Search tabs, tasks, settings and pages", "wikid")
    assert a.js("return document.querySelectorAll('.tabname').length") == 2
    a.js("document.querySelector('.tabname').click()")
    a.wait("document.querySelector('.tab[data-active=true]').innerText.includes('Wikidata')", "chosen tab")
    key("p", ctrl=True)
    a.fill("Search tabs, tasks, settings and pages", "new art")
    assert not a.js(
        "return [...document.querySelectorAll('.tabname')].some(x=>x.innerText.startsWith('New article\\nWith AI'))"
    ), "searching begins nothing new"
    a.fill("Search tabs, tasks, settings and pages", "stora")
    a.wait("[...document.querySelectorAll('.tabname')].some(x=>x.innerText.startsWith('Storage'))", "setting")
    a.js("document.querySelector('.tabname').click()")
    a.text("The database is")
    a.js("document.querySelector('.tab[data-active=true] .close').click()")
    # subjects for an article
    a.tab("New article")
    a.fill("Page with wanted articles", "Wikipedia:Wensen")
    a.click("Show subjects")
    a.text("2 articles that do not exist yet")
    a.text("Zweefbrug van X")
    a.text("Translate from English")
    a.click("Most linked")
    a.click("Show subjects")
    a.text("Weesje")
    a.text("42 links")
    # who made the change
    a.newtab("Fighting vandalism")
    a.wait("document.querySelectorAll('nav .row').length>1", "changes")
    a.text("No talk page yet")
    assert "Account since" not in a.js("return document.body.innerText"), "a temporary account is no account"
    a.js("[...document.querySelectorAll('nav .row')].find(x=>x.innerText.includes('Nieuweling')).click()")
    a.text("Account since 20 Dec 2026")
    a.text("Reverted: 2 of the last 4 edits")
    a.text("Ask for a block")
    a.text("Fiets · Welkom")
    # to a section
    a.newtab("Edit a single page")
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.fill("New text of the page", "Intro\n\n== Een ==\na\n=== Twee ===\nb\n== Drie ==\nc")
    a.wait("!!document.querySelector('.jump')", "sections")
    assert (
        a.js(
            "const s=document.querySelector('.jump');s.value='1';s.dispatchEvent(new Event('change',{bubbles:true}));const f=document.querySelector('textarea.mono');return f.value.slice(f.selectionStart,f.selectionEnd)"
        )
        == "=== Twee ==="
    )
    # a footnote from an address, the same source again, footnotes with only an address, and a page nobody can read
    val = lambda: a.js("return document.querySelector('textarea.mono').value")
    C = (
        "{{Citeer web |url=https://krant.example/tram |titel=Tram rijdt |werk=De Krant |bezochtdatum="
        + time.strftime("%Y-%m-%d")
        + "}}"
    )
    L = "\n\n{{Appendix}}"
    cur = lambda t: a.js(
        "const f=document.querySelector('textarea.mono');f.focus();const i=f.value.indexOf(arguments[0])+arguments[0].length;f.setSelectionRange(i,i)",
        t,
    )
    src = "Web address, DOI, ISBN or PMID of the source"
    a.fill("New text of the page", "Een tram.\nEen bus." + L)
    cur("tram.")
    a.click("Footnote")
    a.fill(src, "krant.example/tram")
    a.click("Insert footnote")
    a.text("Footnote added.")
    assert val() == "Een tram.<ref>" + C + "</ref>\nEen bus." + L, val()
    cur("bus.")
    a.click("Footnote")
    a.fill(src, "https://krant.example/tram")
    a.click("Insert footnote")
    a.text("This source was already in the text")
    assert val() == 'Een tram.<ref name="krant">' + C + '</ref>\nEen bus.<ref name="krant" />' + L, val()
    # whoever adds the first footnote gets a list of footnotes too
    a.fill("New text of the page", "Een tram.\n\n[[Categorie:Tram]]")
    cur("tram.")
    a.click("Footnote")
    a.fill(src, "krant.example/tram")
    a.click("Insert footnote")
    a.text("with a list of footnotes at the end")
    assert val() == "Een tram.<ref>" + C + "</ref>" + L + "\n\n[[Categorie:Tram]]", val()
    dead = MOCK + "/dood"
    a.fill("New text of the page", "A<ref>[https://krant.example/x]</ref> B<ref name=b>" + dead + "</ref>")
    a.click("Footnote")
    a.click("Complete these")
    a.text("Footnotes completed: 1.")
    a.text("because the page cannot be read: 1")
    assert val() == "A<ref>" + C + "</ref> B<ref name=b>" + dead + "</ref>", val()
    # titles while you type a link or a template
    key2 = lambda k: a.js(
        "document.querySelector('textarea.mono').dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true,cancelable:true}))",
        k,
    )
    typing = lambda t: a.js(
        "const f=document.querySelector('textarea.mono');f.focus();document.execCommand('insertText',false,arguments[0])",
        t,
    )
    a.fill("New text of the page", "Een ")
    cur("Een ")
    typing("[[merc")
    a.wait("!!document.querySelector('.offer li')", "suggested titles")
    a.shot("c0-titles")
    key2("Enter")
    assert val() == "Een [[mercurius]]", val()
    typing(" en {{info")
    a.wait("!!document.querySelector('.offer li')", "suggested templates")
    key2("Escape")
    assert not a.js("return !!document.querySelector('.offer')")
    typing("b")
    a.wait("!!document.querySelector('.offer li')", "again")
    key2("Tab")
    assert val() == "Een [[mercurius]] en {{infobox plaats}}", val()
    # the history: what an edit changed, that edit undone, and an older version put back
    a.fill("New text of the page", "Nul\nEen\nTwee fout\nDrie")
    a.click("History")
    a.text("→ Kop: link")
    a.js("document.querySelectorAll('.history li button')[1].click()")
    a.wait("document.querySelector('.history del,.history ins')?.innerText.includes('fout')", "change")
    a.click("Undo this edit")
    a.text("The edit is undone in the editor.")
    a.click("Edit")
    assert val() == "Nul\nEen\nTwee\nDrie", val()
    a.click("History")
    a.text("→ Kop: link")
    a.js("document.querySelectorAll('.history li button')[2].click()")
    a.click("Restore this version")
    a.click("Yes, replace my text")
    a.text("The older version is in the editor.")
    a.click("Edit")
    assert val() == "Een\nTwee\nDrie", val()
    assert "teruggezet" in a.js(
        "return [...document.querySelectorAll('label')].find(x=>x.innerText.startsWith('Edit summary')).querySelector('input').value"
    )
    # an image from Commons, and bold
    a.fill("New text of the page", "Een stad.")
    cur("stad.")
    a.click("Image")
    a.text("Een toren")
    a.click("Een toren")
    a.fill("Caption", "De toren")
    a.click("Insert at the cursor")
    assert val() == "Een stad.[[Bestand:Toren.jpg|mini|De toren]]", val()
    a.js("const f=document.querySelector('textarea.mono');f.focus();f.setSelectionRange(4,8)")
    a.js("document.querySelector('[aria-label=Bold]').click()")
    assert val().startswith("Een '''stad'''."), val()
    # a replacement becomes a task
    a.fill("New text of the page", "Dit is teh huis")
    a.click("Find and replace")
    a.fill("Search in text", "teh")
    a.fill("Replace in text with", "the")
    a.click("On other pages too")
    a.text("A new task with this rule.")
    a.wait("document.querySelector('input[required]')?.value==='insource:\"teh\"'", "search filled in")
    r = json.loads(a.db("select config from task order by id desc limit 1")[0][0])["rules"]
    assert len(r) == 1 and (r[0]["find"], r[0]["door"]) == ("teh", "the"), r
    a.newtab("Edit a single page")
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.click("Link from other articles")
    a.wait("document.querySelector('input[required]')?.value==='\"Gent\" -linksto:\"Gent\"'", "search for links")
    assert json.loads(a.db("select config from task order by id desc limit 1")[0][0])["rules"][0]["once"]
    # the settings of AWB, with an advanced rule and a list
    a.click("2. Edits")
    a.js(
        "const i=document.querySelector('input[accept*=xml]'),d=new DataTransfer();d.items.add(new File([arguments[0]],'a.xml'));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))",
        '<AutoWikiBrowserPreferences xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><List><ArticleList><Article><Name>Brugge</Name></Article></ArticleList></List><FindAndReplace><AdvancedReps><IRule xsi:type="InTemplateRule"><enabled_>true</enabled_><Children /><TemplateNames_><string>Oud</string></TemplateNames_><ReplaceWith_>Nieuw</ReplaceWith_><DoReplace_>true</DoReplace_></IRule></AdvancedReps></FindAndReplace><Module><Enabled>true</Enabled></Module></AutoWikiBrowserPreferences>',
    )
    a.text("Rules read: 1.")
    a.text("module with program code")
    a.text("1 title read")
    a.click("Save")
    a.text("Task saved.")
    r = json.loads(a.db("select config from task order by id desc limit 1")[0][0])["rules"]
    assert len(r) == 2 and r[1]["in_template"] == "Oud" and r[1]["sub"], r
    # or as a new task, from the list of tasks
    a.click("All tasks")
    a.text("Tasks")
    a.js(
        "const i=document.querySelector('input[aria-label=\"Import a task or AWB settings\"]'),d=new DataTransfer();d.items.add(new File([arguments[0]],'mijn regels.xml'));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))",
        "<AutoWikiBrowserPreferences><FindAndReplace><Replacements><Replacement><Find>aa</Find><Replace>b</Replace></Replacement></Replacements></FindAndReplace></AutoWikiBrowserPreferences>",
    )
    a.text("Rules read: 1.")
    a.wait("document.querySelector('.name input')?.value === 'mijn regels'", "name of the file")
    a.click("Save")
    a.text("Task saved.")
    assert a.db("select count(*) from task where name='mijn regels' and config like '%\"aa\"%'")[0][0] == 1
    # a broken file makes no task, and a text file is a list of titles
    imp = lambda text, name: a.js(
        "const i=document.querySelector('input[aria-label=\"Import a task or AWB settings\"]'),d=new DataTransfer();d.items.add(new File([arguments[0]],arguments[1]));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}))",
        text,
        name,
    )
    n = a.db("select count(*) from task")[0][0]
    a.click("All tasks")
    a.text("Tasks")
    imp("<kapot", "kapot.xml")
    a.text("No rules found.")
    assert a.db("select count(*) from task")[0][0] == n
    imp("Gent\nBrugge", "steden.txt")
    a.text("2 pages in this task")
    assert a.db("select count(*) from task where name='steden'")[0][0] == 1
    a.js("[...document.querySelectorAll('.tab .name')].find(b=>b.innerText.trim()==='Gent').click()")
    time.sleep(0.6)
    # the text is checked while you type; a link to a disambiguation page gets the page that is meant
    a.fill("New text of the page", "De [[Mercurius|planeet]] is [[Gent]] en [[Gent|stad]].\n[[Categorie:Onzin]] {{weg")
    a.text("Check text (1)")
    a.click("Check text (1)")
    a.text("{{ is not closed with }}.")
    a.text("Linked more than once: 1")
    a.wait("!!document.querySelector('[aria-label=\"Intended page for Mercurius\"]')", "meanings")
    a.js(
        "const s=document.querySelector('[aria-label=\"Intended page for Mercurius\"]');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    a.wait(
        "document.querySelector('textarea.mono').value.startsWith('De [[Mercurius (planeet)|planeet]] is')",
        "meaning chosen",
    )
    a.js("document.querySelectorAll('section details').forEach(d=>d.open=true)")
    time.sleep(0.6)
    a.click("Remove link")
    assert "[[Gent]] en stad." in val(), val()
    a.shot("c1-check")
    a.click("Footnote")
    a.fill(src, dead + "?x")
    a.click("Insert footnote")
    a.text("Enter the title yourself.")
    a.fill("Title", "Zelf")
    a.click("Insert footnote")
    a.wait("document.querySelector('textarea.mono').value.includes('|titel=Zelf |')", "a title of your own")
    # the preview next to the text, for which the AI chat has to make room, and in the log an edit that somebody else undid
    a.fill("New text of the page", "Een stad die ongewenst")
    a.click("Ask AI")
    a.click("Preview beside the text")
    a.wait("!!document.querySelector('.together iframe')", "preview beside")
    a.shot("c2-beside")
    a.click("Preview beside the text")
    a.fill("Edit summary", "Proef")
    a.click("Publish")
    a.text("Gent: published.")
    a.newtab("Log")
    a.text("Edits undone by somebody else: 1")
    a.text("Undone by somebody else")
    a.shot("c3-log")
    a.close()


def ailanguage():
    """The AI is told the interface language for its explanation, and nothing extra for Dutch."""
    for language, button, topic, sentence in [
        ("en", "Start with AI chat", "What is it about?", "Write these fields in English"),
        ("nl", "Beginnen met AI-chat", "Waarover gaat het", None),
    ]:
        a = App(begin="New article" if language == "en" else "Nieuw artikel", language=language)
        a.fill(topic, "testtram")
        a.click(button)
        a.shot("85-chat-" + language)
        a.fill("Message to the AI" if language == "en" else "Bericht aan de AI", "Zoek bronnen")
        a.click("Send" if language == "en" else "Versturen")
        a.text("Ik vond een jaarverslag.", timeout=60)
        s = " ".join(http("GET", MOCK + "/systeem"))
        assert (sentence in s) if sentence else "The editor reads" not in s
        a.close()


def sentences_all():
    r, h = sentences("a-claude", False, "3 sentences assessed, 2 proposals")
    # Some versions of Claude Code send more than one request per sentence.
    each = r.count("claude_code") // 3
    r, h = sentences("b-terugval", True, "the rest went through the API", fallback_api=True)
    assert 1 <= r.count("claude_code") <= each and {x[1] for x in h} == {"Anthropic API"}
    r, h = sentences("c-limiet", True, "The Claude Code limit has been reached")
    assert "api" not in r and {x[0] for x in h} == {"candidate"}
    r, h = sentences("d-api", False, "3 sentences assessed", ai_route="api")
    assert "claude_code" not in r
    r, h = sentences(
        "e-openai",
        False,
        "3 sentences assessed, 2 proposals",
        ai_route="openai",
        model="gpt-6.2-sol",
        price_in=2,
        price_out=10,
    )
    assert set(r) == {"openai"} and {x[1] for x in h if x[1]} == {"OpenAI API"}, (r, h)


def righttoleft():
    a = App(begin=None, language="ar", testmode=False)
    a.text("ماذا تريد أن تفعل؟")
    a.newtab("مقالة جديدة")
    time.sleep(0.6)
    a.shot("83-arabisch-artikel")
    a.newtab("تعديل صفحة واحدة")
    time.sleep(0.6)
    a.fill("عنوان أو رابط", "Gent")
    a.click("فتح")
    a.wait("!!document.querySelector('textarea.mono')", "wikitext")
    assert a.js("return getComputedStyle(document.querySelector('textarea.mono')).direction") == "ltr"
    a.shot("84-arabisch-pagina")
    a.close()


def other_wikis():
    """One wiki per tab. The simulated wikis have the same titles, page numbers and revisions, so every mix-up shows."""
    a = App(begin=None, testmode=False, mainuser="Hoofd@x")
    W = "Wiki for this tab"
    ed = lambda: a.edits()[-1]
    status = lambda t: a.wait("document.querySelector('[role=status]').innerText.includes(%s)" % json.dumps(t), t)
    empty = lambda: a.js("document.querySelector('.plus').click()") or time.sleep(0.4)
    a.text("What do you want to do?")
    a.fill(W, "+")
    a.fill("Language code or address", "https://en.wikipedia.org.kwaad.com/")
    a.click("Choose")
    a.text("This is not a Wikimedia wiki")
    a.fill("Language code or address", "en")
    a.shot("m0-toevoegen")
    a.click("Choose")
    a.wait("document.querySelector('.wiki select')?.value==='en.wikipedia.org'", "en gekozen")
    a.wait("document.querySelector('header .mode').title.includes('en.wikipedia.org')", "wiki bij de schakelaar")
    a.shot("m1-start-en")
    assert a.js("return [...document.querySelectorAll('section li button')].filter(b=>b.disabled).length") == 0
    # task on enwiki
    a.pick("Tasks")
    a.newtask()
    a.fill("Category", "category:Work")
    a.click("Get")
    a.text("1 page found, 1 new")
    a.click("2. Edits")
    a.unfold()
    t = a.js("return document.body.innerText")
    assert not [
        x
        for x in (
            "Tidy categories",
            "Replace identical sort keys",
            "Add a list of footnotes",
            "Skip disambiguation pages",
            "Add an archive link",
        )
        if x not in t
    ]
    a.click("Add rule")
    a.fill("Find, rule 1", "teh")
    a.fill("Replace with, rule 1", "the")
    a.fill("Add, one per line", "New")
    a.click("Save")
    a.shot("m2-regels")
    a.text("Task saved.")
    a.click("4. Review")
    a.click("Calculate proposals")
    a.wait("document.querySelector('.tab[data-active=true] .wiki')?.innerText==='en'", "merk en")
    a.text("Approve and publish", timeout=40)
    a.shot("m3-voorstel")
    a.click("Approve and publish")
    a.text("Your bot is not approved on en.wikipedia.org")
    assert a.edits() == []
    a.click("Settings")
    a.click("Publish")
    a.text("Other wikis")
    a.fill("Bot is approved on en.wikipedia.org", True)
    a.shot("m4-instellingen")
    a.click("Save")
    a.text("Settings saved.")
    a.tab("Category: ")
    a.click("Approve and publish")
    a.text("Gent: published.")
    e = ed()
    print(e)
    assert (
        e["wiki"] == "en.wikipedia.org"
        and "is the city. [[File:teh.jpg|thumb|x]]" in e["text"]
        and e["text"].rstrip().endswith("[[Category:Old]]\n[[Category:New]]")
        and e["summary"] == "teh → the; category New added"
    ), e
    # dezelfde titel los bewerkt op twee wiki's
    T = "document.querySelector('textarea.mono')?.value"
    a.newtab("Edit a single page")
    a.fill("Title or address", "Gent")
    assert "en.wikipedia.org" not in a.js("return document.querySelector('header .mode').title")
    a.click("Open page")
    a.wait(T + "?.includes('is een stad')", "nl-tekst")
    a.fill("New text of the page", "NL-tekst")
    a.fill("Edit summary", "x")
    a.click("Publish")
    status("published")
    assert "wiki" not in ed() and ed()["text"] == "NL-tekst", ed()
    empty()
    assert (
        a.js("return document.querySelector('.wiki select').value") == ""
    ), "een nieuw tabblad begint op de standaardwiki"
    a.fill(W, "en.wikipedia.org")
    a.pick("Edit a single page")
    a.fill("Title or address", "https://fr.wikipedia.org/wiki/Gent")
    a.click("Open page")
    a.text("This address belongs to fr.wikipedia.org")
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.wait(T + "?.includes('Ghent')", "en-tekst")
    a.shot("m5-pagina-en")
    assert "Repair dead links" in a.js("return document.body.innerText")
    a.fill("New text of the page", "EN-text")
    a.fill("Edit summary", "y")
    a.click("Publish")
    status("published")
    assert ed()["wiki"] == "en.wikipedia.org" and ed()["text"] == "EN-text" and "bot" not in ed(), ed()
    # vandalisme op twee wiki's, met dezelfde revisienummers
    empty()
    a.fill(W, "+")
    a.fill("Language code or address", "fr")
    a.click("Choose")
    a.wait("document.querySelector('.wiki select')?.value==='fr.wikipedia.org'", "fr")
    a.pick("Fighting vandalism")
    a.text("Tram 1")
    a.wait(
        "document.querySelector('.sam input')?.value==='Annulation de la modification 3103 de ~2026-77'",
        "Franse samenvatting",
    )
    a.shot("m6-vandalisme-fr")
    a.click("Revert")
    a.text("Tram 1: reverted.")
    assert ed()["wiki"] == "fr.wikipedia.org" and ed()["undo"] == "3103", ed()
    a.click("Write message")
    assert a.js("return document.querySelector('.message input').value") == "Votre modification de Tram 1"
    a.click("Do not send")
    a.newtab("Fighting vandalism")
    a.text("Tram 1")
    a.wait(
        "document.querySelector('.sam input')?.value.startsWith('Wijziging door')",
        "op nlwiki staat revisie 3103 er nog",
    )
    # log and restart
    a.newtab("Log")
    a.text("fr.wikipedia.org")
    a.shot("m7-logboek")
    assert [r[0] for r in a.db("SELECT DISTINCT wiki FROM task ORDER BY 1")] == ["127.0.0.1", "en.wikipedia.org"]
    marker = lambda: a.js("return [...document.querySelectorAll('.tab .wiki')].map(b=>b.innerText.trim())")
    m = marker()
    assert m == ["en", "en", "fr"], m
    time.sleep(0.6)
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.wait("document.querySelectorAll('.tab .wiki').length===3", "tabbladen houden hun wiki")
    a.close()


def every_part():
    """Every part opens on another wiki, and another default wiki leaves the open tabs where they are."""
    a = App(begin=None, testmode=False, mainuser="Hoofd@x")
    W = "Wiki for this tab"
    body = lambda: a.js("return document.body.innerText")
    there = lambda: a.js("return document.querySelector('.tab[data-active=true] .wiki')?.innerText.trim()??''")
    a.fill(W, "+")
    a.fill("Language code or address", "en")
    a.click("Choose")
    a.wait("document.querySelector('.wiki select')?.value==='en.wikipedia.org'", "en")
    for n, part in enumerate(
        ["Outdated sentences", "Assess and improve articles", "Wikidata", "Link maintenance", "New article"]
    ):
        if n:
            a.js("document.querySelector('.plus').click()")
            time.sleep(0.4)
            a.fill(W, "en.wikipedia.org")
        a.pick(part)
        time.sleep(0.8)
        a.shot(f"w{n}-en")
        assert there() == "en" and not a.js(
            "return document.querySelector('[role=status] .error, .status .error')?.innerText"
        ), (part, there(), body()[:600])
        assert "Dutch" not in body() and "Citeer" not in body(), (part, body())
        if n == 0:
            a.wait(
                "[...document.querySelectorAll('textarea')].some(t=>t.value.includes('currently'))",
                "English signal words",
            )
            a.shot("w0-en-words")
    a.fill("What is it about", "Testtram")
    a.click("Write it myself")
    a.wait("!!document.querySelector(\"[aria-label='Article text']\")", "article")
    assert a.js("return document.querySelector(\"[aria-label='Article text']\").lang") == "en"
    assert a.db("SELECT title,wiki FROM article") == [("Testtram", "en.wikipedia.org")], a.db(
        "SELECT title,wiki FROM article"
    )
    # The English Wikipedia as the default one: its tabs lose their mark, the others keep the wiki they were on.
    a.newtab("Tasks")
    a.click("Settings")
    a.click("General")
    a.fill("Default wiki", "en.wikipedia.org")
    a.click("Save")
    a.text("Settings saved.")
    marks = a.js("return [...document.querySelectorAll('.tab .wiki')].map(b=>b.innerText.trim())")
    print(marks)
    assert len(marks) == 1 and marks[0] != "en", marks
    a.close()


def customs():
    """The app learns the customs of a wiki that is not built in; and the German import of a history, up to the article."""
    a = App(begin=None, testmode=False, mainuser="Hoofd@x")
    W = "Wiki for this tab"
    add = lambda code: (
        a.fill(W, "+"),
        a.fill("Language code or address", code),
        a.click("Choose"),
        a.wait(f"document.querySelector('.wiki select')?.value==='{code}.wikipedia.org'", code),
    )
    add("fi")
    a.pick("Link maintenance")
    time.sleep(1.5)
    a.click("Settings")
    a.click("Publish")
    a.text("Customs learned from 50 articles.")
    a.text("== Lähteet == {{Viitteet}}")
    a.text("3. toukokuuta 2009")
    a.shot("g1-learned")
    assert len(a.db("select key from setting where key='habits fi.wikipedia.org'")) == 1
    a.js("document.querySelector('.plus').click()")
    time.sleep(0.4)
    add("de")
    a.pick("New article")
    a.click("Separate translations")
    a.fill("Address or title", "https://en.wikipedia.org/wiki/Example_tram")
    a.click("Get source")
    a.text("0 of 2 sections checked")
    a.text("for the page Benutzer:Hoofd/Example tram")
    a.click("Ask for the import")
    a.click("Yes, place the request")
    a.text("The request is on Wikipedia:Importwünsche.")
    e = a.edits()[-1]
    print(e)
    assert "|Fremdlemma=Example tram\n|Ziel=Benutzer:Hoofd/Example tram\n" in e["appendtext"]
    a.shot("g2-asked")
    a.click("Check whether it is there")
    a.text("The app puts your translation on top")
    a.shot("g3-there")
    a.fill("Title on this wiki", "Beispielbahn")
    a.fill("Translation of Introduction", "Die '''Beispielbahn''' ist eine Bahn von 1950.")
    a.fill("Translation of History", "== Geschichte ==\nSeit 1972.")
    time.sleep(0.6)
    a.click("Update")
    a.text("Benutzer:Hoofd/Example tram: published.")
    assert (a.edits()[-1]["pageid"], a.edits()[-1]["baserevid"]) == ("88", "8801")
    a.js("[...document.querySelectorAll('article input[type=checkbox]')].forEach(x=>x.click())")
    a.text("2 of 2 sections checked")
    time.sleep(0.6)
    a.js(
        "const s=document.querySelector('footer select');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    time.sleep(0.3)
    a.click("Publish")
    a.wait("document.querySelector('[role=status]').innerText.includes('Beispielbahn: published.')", "article")
    e = a.edits()[-2:]
    print(e)
    assert e[0]["baserevid"] == "8802" and (e[1]["from"], e[1]["to"]) == ("Benutzer:Hoofd/Example tram", "Beispielbahn")
    assert "Ask for the import" not in a.js("return document.body.innerText")
    a.shot("g4-article")
    a.close()


def own_summaries():
    """Edit summaries in a language that the app does not know, and the button to report a problem."""
    a = App(begin=None)
    W = "Wiki for this tab"
    a.fill(W, "+")
    a.fill("Language code or address", "mt")
    a.click("Choose")
    a.wait("document.querySelector('.wiki select')?.value==='mt.wikipedia.org'", "mt")
    a.click("Settings")
    a.click("Publish")
    a.text("The app has summaries in the language of this wiki.")
    a.fill("Wiki", "mt.wikipedia.org")
    a.text("uses this language: English")
    a.unfold()
    a.fill("title in bold", "titlu")
    a.click("Let the AI translate them")
    a.text("The AI left out 2.")
    a.js("document.querySelector('.lines').scrollIntoView({block:'center'})")
    a.shot("s1-asked")
    a.fill("category {0} removed", "bla")
    a.click("Save the summaries")
    a.text("Keep the marks between braces")
    a.text("Report a problem")
    a.shot("s2-error")
    a.fill("category {0} removed", "kategorija {0} mnehhija")
    a.click("Save the summaries")
    a.text("Edit summaries saved.")
    a.text("with your own words")
    w = json.loads(a.db("select value from setting where key='wording mt'")[0][0])
    print(len(w))
    assert (
        w["title in bold"] == "titlu"
        and w["category {0} removed"] == "kategorija {0} mnehhija"
        and w["spelling: "] == "MT spelling: "
    )
    a.click("About WikiManitas")
    a.text("Does something not work?")
    a.shot("s3-about")
    a.close()


def backups():
    """A backup put back from Settings, a damaged database, and one from a newer version."""
    import sqlite3

    a = App()
    a.newtask()
    a.fill("One per line", "Gent\nBrugge")
    a.click("Add")
    a.text("2 pages in this task")
    time.sleep(0.6)
    http("DELETE", a.u)
    time.sleep(1)
    db = os.path.join(DATA, "wikimanitas.db")
    os.makedirs(os.path.join(DATA, "backups"), exist_ok=True)
    c = sqlite3.connect(db)
    c.execute("VACUUM INTO ?", (os.path.join(DATA, "backups", "wikimanitas-2026-12-01.db"),))
    c.close()
    a.start()
    a.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    a.newtab("Tasks")
    a.newtask()
    a.fill("One per line", "Leuven")
    a.click("Add")
    a.text("1 page in this task")
    a.click("Settings")
    a.click("Storage")
    a.text("keeps the last seven")
    a.shot("reserve-1")
    a.click("Put this backup back")
    a.click("Yes, replace what I have now")
    a.text("What you had before is in the list of backups.")
    assert (
        a.db("select title from page order by id") == [("Gent",), ("Brugge",)]
        and len(os.listdir(os.path.join(DATA, "backups"))) == 2
    ), os.listdir(os.path.join(DATA, "backups"))
    # a damaged file: the newest good copy comes in its place
    time.sleep(0.6)
    http("DELETE", a.u)
    time.sleep(1)
    open(db, "wb").write(b"kapot" * 2000)
    for x in ("-wal", "-shm"):
        if os.path.exists(db + x):
            os.remove(db + x)
    a.start()
    a.text("was damaged. WikiManitas put back the backup of")
    a.shot("reserve-2")
    assert ("Leuven",) in a.db("select title from page")
    a.click("Close")
    assert "was damaged" not in a.js("return document.body.innerText")
    # a question before something is replaced is in the language of the app
    a.tab("Home")
    a.wait("!!document.querySelector('form.wiki > label:last-of-type select')", "the start screen")
    a.js(
        "const e=document.querySelector('form.wiki > label:last-of-type select');e.value='nl';e.dispatchEvent(new Event('change',{bubbles:true}))"
    )
    a.text("Wat wil je doen?")
    time.sleep(1)
    a.click("Instellingen")
    a.click("Opslag")
    a.click("Deze reservekopie terugzetten")
    a.text("Ja, vervang wat ik nu heb")
    a.text("Wat je nu hebt, wordt ook een reservekopie.")
    # a newer version made it: the app says so and touches nothing
    time.sleep(0.6)
    http("DELETE", a.u)
    time.sleep(1)
    c = sqlite3.connect(db)
    c.execute("PRAGMA user_version=99")
    c.commit()
    c.close()
    a.start()
    a.wait("!!document.querySelector('.failed.fatal')", "the message, in the language of the system")
    assert not a.js("return !!document.querySelector('header, .choices')")
    a.shot("reserve-3")
    a.close()


def reviewing():
    """Find points in a list of articles, bring in the AI and solve them in the editor."""
    a = App(begin="Assess and improve", testmode=False, mainuser="Hoofd@x")
    ed = lambda: a.edits()[-1]
    a.click("Several articles")
    a.click("From a category or Quarry")
    a.fill("Add from a category", "Werk")
    a.click("Add")
    a.text("5 titles added.")
    a.fill(
        "Articles, one title per line",
        a.js("return document.querySelector('textarea').value") + "\nVoorbeeldtram\nBestaat niet",
    )
    a.click("Next")
    a.text("Articles to check: 7")
    a.click("Check")
    a.text("7 articles checked.", timeout=40)
    a.wait(
        "!!document.querySelector('aside') && !!document.querySelector('textarea.mono')",
        "the first article in the editor",
    )
    a.tab("Assess articles")
    choose = (
        lambda t: a.js(
            "[...document.querySelectorAll('nav .rowbutton')].find(b=>b.innerText.startsWith(arguments[0])).click()", t
        )
        or time.sleep(1)
        or a.tab("Assess articles")
        or time.sleep(0.3)
    )  # a click opens the editor
    choose("Omleiding")
    a.text("Redirect")
    choose("Voorbeeldtram")
    a.text('This sentence seems outdated, because of "momenteel".')
    choose("Brugge")
    a.text("There is no image in it.")
    a.text("No other article links to this one.")
    cur = lambda: a.js("return document.querySelector('nav [aria-current=true]').dataset.page")
    a.wait("document.querySelector('section iframe')?.srcdoc.includes('<b>Brugge</b>')", "the article below its points")
    a.click("All right")
    assert cur() != "Brugge"
    assert a.js("return !document.querySelector('nav [data-page=Brugge]')"), "folded away"
    a.js("document.querySelector('nav .done').click()")
    time.sleep(0.2)
    choose("Brugge")
    a.text("Undo")
    a.click("Undo")
    a.wait("!document.querySelector('li.fine')", "open again")
    a.click("Have the AI check it too")
    a.text("1 point was left out", timeout=60)
    a.text("Netjes is een waardeoordeel.")
    assert "Verzonnen punt" not in a.js("return document.body.innerText")
    a.shot("o1-punten")
    a.click("Improve")
    a.wait("!!document.querySelector('aside') && !!document.querySelector('textarea.mono')", "editor met werkpunten")
    a.text("Still open: ")
    a.click("Show")
    assert (
        a.js("const t=document.querySelector('textarea.mono');return t.value.slice(t.selectionStart,t.selectionEnd)")
        == "Brugge is netjes."
    )
    a.click("AI suggestion")
    a.wait("document.querySelectorAll('.edits > li').length === 1", "proposal", timeout=60)
    a.click("Apply")
    a.wait("document.querySelector('textarea.mono').value.includes('Brugge is een stad.')", "voorstel in de tekst")
    a.shot("o2-editor")
    p = http("GET", MOCK + "/prompts")[-1]
    assert "Only change this part" in p and "Brugge is netjes." in p
    assert a.edits() == [], "niets opgeslagen zonder goedkeuring"
    n = a.js("return [...document.querySelectorAll('aside li')].length")
    a.text(f"Still open: {n - 1}")
    assert a.js("return document.querySelector('aside .checkrow input').checked"), "the applied edit ticks its point"
    a.tab("Assess articles")
    assert "Netjes is een waardeoordeel." not in a.js(
        "return document.querySelector('section[aria-label=Brugge]').innerText"
    ), "the point is out of the list"
    a.tab("Brugge")
    a.click("AI suggestion")
    a.text("This passage is no longer like this in your text.")
    a.js("[...document.querySelectorAll('aside button')].find(b=>b.innerText==='Template').click()")
    a.text("Show parameters")
    a.click("Publish")
    a.wait("document.querySelector('[role=status]').innerText.includes('published')", "published")
    print(ed())
    assert "Brugge is een stad." in ed()["text"] and "nagekeken door mens" not in ed()["summary"]
    a.tab("Assess articles")
    choose("Gent")
    a.fill("Also look for dead links", True)
    a.click("Check again")
    a.text("Dead links with an archived version: 1.", timeout=40)
    choose("Brugge")
    a.tab("Brugge")
    # points stay with the tab and survive a restart
    time.sleep(0.6)
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    a.tab("Brugge")
    a.text(f"Still open: {n - 1}")
    a.text("Netjes is een waardeoordeel.")
    a.close()


# What a bot password looks like, and pasting a text in the field for the username.
SECRET = "secret" * 6
PASTE = "const d=new DataTransfer();d.setData('text/plain',arguments[0]);document.querySelector('input[placeholder^=Name]').dispatchEvent(new ClipboardEvent('paste',{clipboardData:d,bubbles:true,cancelable:true}))"


def login_later():
    """Without an account: look around first, and log in at the moment you want to publish. What you typed stays."""
    a = App(begin=None, user="", welcomed=False, language="en")
    a.click("Next")
    a.text("Look around first, or log in?")
    a.fill("Look around first", True)
    a.click("Next")
    a.text("Step 3 of 3")
    a.click("Get started")
    a.text("What do you want to do?")
    a.newtab("Edit a single page")
    a.fill("Title or address", "Damme")
    a.click("Open page")
    a.fill("New text of the page", "Mine.")
    a.click("Test mode")
    a.click("Start publishing")
    a.wait("!!document.querySelector('dialog[open]')", "the login")
    a.shot("w6-login")
    mode = lambda: json.loads(a.db("select value from setting where key='all'")[0][0])["testmode"]
    a.click("Not now")
    a.wait("!document.querySelector('dialog[open]')", "closed")
    assert mode() is True
    a.click("Start publishing")
    a.wait("!!document.querySelector('dialog[open]')", "the login again")
    a.js(PASTE, f"Jan@app {SECRET}")
    a.js("[...document.querySelectorAll('dialog .login button')].find(b=>b.innerText==='Log in').click()")
    a.wait(
        "!document.querySelector('dialog[open]') && document.querySelector('header .mode').ariaChecked === 'false'",
        "publishing",
    )
    assert (
        mode() is False and a.js("return document.querySelector('textarea.mono').value") == "Mine." and a.edits() == []
    )
    a.close()


def welcome():
    """The welcome screens: language, account, AI model and test mode; then switching accounts and mode from the header."""
    a = App(begin=None, user="", welcomed=False, language="")
    a.wait("document.querySelectorAll('.languages button').length===20", "languages")
    a.shot("w1-language")
    a.click("Nederlands")
    a.text("Stap 2 van 3")
    a.click("Vorige")
    a.click("English")
    a.text("Look around first, or log in?")
    a.shot("w2-choice")
    a.fill("Log in now", True)
    a.text("You don't need a bot.")
    a.text("Edit existing pages")
    a.shot("w2-account")
    a.fill("Username", "Jan")
    a.fill("App password", "secret")
    a.click("Log in")
    a.text("That looks like your normal username.")
    assert a.js("return document.querySelector('input[type=password]').value") == ""
    a.fill("Username", "Jan@app")
    a.fill("App password", "secret")
    a.click("Log in")
    a.text("That is not a bot password")
    a.fill("App password", "fout" * 8)
    a.click("Log in")
    a.text("Login failed")
    # The text of the page on Wikipedia fills in both fields.
    a.js(
        PASTE,
        f"The new password to log in with Jan@app is {SECRET}. (For old bots you can also use Jan as username and app@{SECRET} as password.)",
    )
    a.text("Both fields are filled in.")
    assert a.js("return document.querySelector('input[placeholder^=Name]').value") == "Jan@app"
    a.click("Log in")
    a.text("Logged in")
    a.click("Next")
    a.js(
        "[...document.querySelectorAll('label')].find(l=>l.innerText.includes('OpenAI API, with')).querySelector('input').click()"
    )
    a.wait("[...document.querySelectorAll('option')].some(o=>o.text.includes('GPT-6.2 Sol'))", "GPT-6.2 Sol")
    a.text("A ChatGPT subscription is not enough")
    a.shot("w3-openai")
    a.js(
        "[...document.querySelectorAll('label')].find(l=>l.innerText.includes('Claude Code on')).querySelector('input').click()"
    )
    a.wait("[...document.querySelectorAll('option')].some(o=>o.text.includes('Claude Sonnet'))", "Claude Sonnet")
    a.fill("Model", "claude-opus-5-6")
    a.shot("w3-ai")
    a.click("Next")
    a.text("Try first or publish")
    a.shot("w4-mode")
    a.click("Get started")
    a.text("What do you want to do?")
    s = lambda: json.loads(a.db("select value from setting where key='all'")[0][0])
    i = s()
    print(i)
    assert (i["language"], i["model"], i["price_in"], i["testmode"], i["user"], i["mainuser"]) == (
        "en",
        "claude-opus-5-6",
        4,
        True,
        "Jan@app",
        "Jan@app",
    )
    a.click("Jan")
    a.text("Talk page")
    a.click("Switch accounts or log out")
    a.click("Add another account")
    a.fill("Username", "JanBot@app")
    a.fill("App password", SECRET)
    a.click("Log in")
    a.text("JanBot@app")
    a.shot("w5-accounts")
    i = s()
    assert (i["user"], i["mainuser"]) == ("JanBot@app", "Jan@app")
    a.click("Test mode")
    a.click("Start publishing")
    a.wait("document.querySelector('header .mode').ariaChecked === 'false'", "publishing")
    assert s()["testmode"] is False
    a.newtab("Tasks")
    a.wait("document.querySelector('.account').innerText==='JanBot'", "bot account in the header")
    # a favourite tab stays in the menu after closing it, and opens again from there
    a.newtab("Link maintenance")
    a.click("Jan")
    a.click("Add this tab to favourites")
    a.js("document.querySelector('.tab[data-active=true] .close').click()")
    time.sleep(0.3)
    assert "Link maintenance" not in a.tabs()
    a.click("Link maintenance")
    assert (
        "Link maintenance" in a.tabs() and '"links"' in a.db("select value from setting where key='favourites'")[0][0]
    )
    a.close()


def sections():
    """Settings: a change survives another section, and a wrong value opens its own section."""
    a = App(begin=None)
    a.text("What do you want to do?")
    a.click("Settings")
    a.text("App language")
    a.fill("Single letters as shortcuts", False)
    a.click("Publish")
    a.text("Minimum number of seconds")
    a.fill("Minimum number of seconds", "999")
    a.click("Storage")
    a.click("Save")
    a.text("Minimum number of seconds")
    pause = lambda: json.loads(a.db("select value from setting where key='all'")[0][0])
    assert pause()["pause"] == 0
    a.fill("Minimum number of seconds", "7")
    a.click("Storage")
    a.click("Save")
    a.text("Settings saved.")
    i = pause()
    assert (i["pause"], i["letters"]) == (7, False)
    a.shot("s1-sections")
    a.close()


def recover():
    """Mistakes can be put right: an emptied list, a revert, and settings that were not saved yet."""
    a = App(testmode=False)
    a.newtask()
    a.fill("One per line", "Brugge\nDamme")
    a.click("Add")
    a.text("2 pages in this task")
    a.click("Empty the list")
    a.text("0 pages in this task")
    a.click("Put back removed pages (2)")
    a.text("2 pages put back in the list.")
    a.text("2 pages in this task")
    a.click("2. Edits")
    a.click("Remove")
    a.click("Trash (1)")
    a.click("Restore")
    a.text("is back in its place.")
    assert a.db("select count(*) from task where single=0")[0][0] == 1
    a.click("Open")
    a.click("2. Edits")
    a.click("Settings")
    a.fill("Single letters as shortcuts", False)
    a.text("Not saved yet.")
    a.tab("Brugge and 1 more")
    a.tab("Settings")
    a.text("Not saved yet.")
    a.click("Discard")
    assert "Not saved yet." not in a.js("return document.body.innerText")
    a.newtab("Fighting vandalism")
    a.text("HAHA kaas")
    a.click("Revert")
    a.text("Tram 1: reverted.")
    a.click("Undo")
    a.text("Tram 1: your revert has been undone.")
    e = a.edits()
    assert len(e) == 2 and e[1]["undo"] != "3103" and "undoafter" not in e[1], e
    assert a.db("select decision from vandal where rev=3103") == [("undone",)]
    who = a.js("return document.querySelector('.row[aria-current=true] .muted').innerText")
    n = a.js("return document.querySelectorAll('.row').length")
    a.click("Thank")
    a.click("Thank")
    assert len(a.edits()) == 2
    a.click("Yes, thank")
    a.text(who + " has been thanked.")
    assert "thank" in a.edits()[-1] and a.js("return document.querySelectorAll('.row').length") == n - 1
    a.close()


def testmode():
    """A tested revert leaves the edit in the list, and an approved test text can be changed and approved again."""
    a = App(begin="Fighting vandalism", testmode=True)
    a.click("Get changes")
    a.text("HAHA kaas")
    n = "return document.querySelectorAll('.row').length"
    k = a.js(n)
    a.click("Revert (test)")
    a.text("nothing was reverted")
    assert a.js(n) == k and "an explanation?" not in a.js("return document.body.innerText")
    a.newtab("Edit a single page")
    a.fill("Title or address", "Damme")
    a.click("Open page")
    a.fill("New text of the page", "Een.")
    a.fill("Edit summary", "korter")
    a.click("Save (test)")
    a.text("approved in test mode")
    a.click("Edit")
    a.fill("New text of the page", "Twee.")
    a.click("Save (test)")
    time.sleep(1)
    assert a.db("select updated,status from page") == [("Twee.", "trial")] and a.edits() == []
    a.close()


def outdated():
    """Somebody was faster: the screen says what happened and offers the next step."""
    a = App(begin="Fighting vandalism", testmode=False)
    a.text("HAHA kaas")
    a.wait("document.querySelector('iframe')?.srcdoc.includes('Voorbeeld van')", "preview below the difference")
    http("GET", MOCK + "/bewerk_tram")
    a.click("Revert")
    a.text("Snelle edited this page after this change")
    a.text("Compare with before")
    a.shot("u1-edited")
    a.wait("[...document.querySelectorAll('footer button')].some(b=>b.innerText==='All right')", "still to judge")
    a.click("Undo it in the editor")
    a.text("The edit is undone in the editor.")
    a.click("Edit")
    assert a.js("return document.querySelector('textarea.mono').value") == "Tram 1 rijdt.\nHAHA kaas\nMeer."
    a.tab("Vandalism")
    a.click("View newest change")
    a.text("Meer.")
    assert (
        a.js("return document.querySelector('.row[aria-current=true] .muted').innerText") == "Snelle"
        and a.edits() == []
    )
    http("GET", MOCK + "/herstel_tram")
    a.js("const r=[...document.querySelectorAll('.row')];r.find(x=>x.ariaCurrent!=='true').click()")
    time.sleep(0.5)
    a.js("[...document.querySelectorAll('.row')].find(x=>x.innerText.includes('Tram 1')).click()")
    a.text("edited this page after this change")
    a.close()
    a = App(begin="Fighting vandalism", testmode=False)
    a.text("HAHA kaas")
    http("GET", MOCK + "/herstel_tram")
    a.click("Revert")
    a.text("Snelle put the page back as it was")
    a.shot("u2-undone")
    n = a.js("return document.querySelectorAll('.row').length")
    a.click("Remove from list")
    assert a.js("return document.querySelectorAll('.row').length") == n - 1
    a.close()


def dark():
    """Screens with a dark system theme and in a narrow window."""
    env["GTK_THEME"] = "Adwaita:dark"
    a = App(begin=None, user="")
    a.text("No Wikipedia account has been")
    a.shot("d1-start")
    a.pick("Fighting vandalism")
    a.text("HAHA kaas")
    a.shot("d2-vandalisme")
    a.newtab("Edit a single page")
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea')", "field")
    a.shot("d3-editor")
    a.click("Settings")
    a.click("Accounts")
    a.text("App password")
    a.shot("d5-inst")
    http("POST", a.u + "/window/rect", {"width": 760, "height": 560})
    time.sleep(0.6)
    a.tab("Vandalism")
    a.text("HAHA")
    a.shot("d4-smal")
    a.close()
    del env["GTK_THEME"]


def updates():
    """Downloads a newer version and installs it when the app closes, or at once. Never one with a wrong signature."""
    body = lambda: a.js("return document.body.innerText")
    start = "What do you want to do?"

    def about():
        a.click("Settings")
        a.click("About WikiManitas")
        a.click("Check now")

    tried = lambda: a.db("select value from setting where key='update_tried'")
    a = App(begin=None)
    a.text(start)
    time.sleep(1)
    assert "is available" not in body() and "9.9.9" not in body()
    http("GET", MOCK + "/new_release")
    about()
    a.text("Version 9.9.9 is ready. It is installed when you close the app.")
    a.shot("y1-about")
    a.newtab("Log")
    a.js("document.querySelector('.plus').click()")
    a.text("Version 9.9.9 is ready.")
    a.shot("y2-start")
    assert not tried()
    a.click("Restart now")
    a.wait(
        "!document.body.innerText.includes('is ready')||document.body.innerText.includes('Restart now')", "installed"
    )
    time.sleep(2)
    assert tried(), body()
    a.close()
    # by hand, and not by itself again after an attempt that did not work
    a = App(begin=None, auto_update=False)
    a.text(start)
    http("GET", MOCK + "/new_release")
    about()
    a.text("Version 9.9.9 of WikiManitas is available.")
    time.sleep(1)
    assert "is ready" not in body() and not tried()
    a.click("Install now")
    time.sleep(3)
    assert tried()
    a.click("Check now")
    a.text("Installing it did not work last time.")
    a.shot("y4-again")
    a.close()
    # changed on the way
    a = App(begin=None, auto_update=False)
    a.text(start)
    http("GET", MOCK + "/damaged_release")
    about()
    a.click("Install now")
    a.text("The new version could not be downloaded")
    time.sleep(0.5)
    assert not tried()
    a.shot("y5-damaged")
    a.close()
    a = App(begin=None, updates=False)
    a.text(start)
    http("GET", MOCK + "/new_release")
    a.newtab("Log")
    a.js("document.querySelector('.plus').click()")
    time.sleep(1)
    assert "9.9.9" not in body()
    a.close()


def merging():
    """Somebody edits the page in another place: both edits end up in the text, and nothing is lost."""
    val = lambda: a.js("return document.querySelector('textarea.mono')?.value ?? ''")
    a = App(begin="Edit a single page", testmode=False)
    a.fill("Title or address", "Leuven")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    first = val()
    a.fill("New text of the page", "Van mij. " + first)
    a.fill("Edit summary", "aanvulling")
    http("GET", MOCK + "/bewerk_leuven")
    a.click("Publish")
    a.text("Both edits are in your text now: check it")
    a.text("in another place")
    assert not a.edits() and val() == "Van mij. " + first + "\nExtra definitif.", val()
    a.shot("z1-merged")
    a.click("Publish")
    a.text("Leuven: published.")
    assert a.edits()[0]["text"] == "Van mij. " + first + "\nExtra definitif."
    # unfinished work that is opened again later
    a.click("Edit latest version")
    a.wait("!!document.querySelector('textarea.mono')", "again")
    before = val()
    a.fill("New text of the page", "Later. " + before)
    time.sleep(1)
    a.js("document.querySelector('.tab[data-active=true] .close').click()")
    http("GET", MOCK + "/bewerk_leuven")
    a.newtab("Edit a single page")
    a.fill("Title or address", "Leuven")
    a.click("Open page")
    a.text("in another place")
    assert val() == "Later. " + before + "\nExtra definitif.", val()
    # the section in the summary
    a.newtab("Edit a single page")
    a.fill("Title or address", "Voorbeeldtram")
    a.click("Open page")
    a.wait("(document.querySelector('textarea.mono')?.value??'').includes('1950')", "field")
    a.fill("New text of the page", val().replace("1950", "1951"))
    a.text("Name the section: Geschiedenis")
    a.fill("Name the section", True)
    a.fill("Edit summary", "jaartal")
    a.click("Publish")
    a.text("Voorbeeldtram: published.")
    assert a.edits()[-1]["summary"] == "/* Geschiedenis */ jaartal", a.edits()[-1]
    # from the list straight to the proposals
    a.newtab("Tasks")
    a.newtask()
    a.fill("One per line", "Gent")
    a.click("Add")
    a.text("1 page in this task")
    a.click("2. Edits")
    a.click("Add rule")
    a.fill("Find, rule 1", "mooiste")
    a.fill("Replace with, rule 1", "grootste")
    a.click("Save")
    a.text("Task saved.")
    a.click("1. List")
    a.click("Start task")
    a.text("1 page processed, 1 with changes")
    a.text("Approve and publish")
    a.close()


def losing():
    """The connection is lost just after the wiki saved the edit: publishing again notices that it is there already."""
    a = App(begin="Edit a single page", testmode=False)
    a.fill("Title or address", "Leuven")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.fill("New text of the page", "Van mij.")
    a.fill("Edit summary", "korter")
    http("GET", MOCK + "/lose_answer")
    a.click("Publish")
    a.text("cannot be reached")
    assert len(a.edits()) == 1
    a.click("Publish")
    a.text("Leuven: published.")
    assert len(a.edits()) == 1 and a.db("select status from page") == [("published",)]
    a.close()


def long_list():
    """The list on the review screen holds 500 pages; searching looks through all of them."""
    a = App()
    a.newtask()
    a.fill("One per line", "\n".join(f"Pagina {n}" for n in range(1200)))
    a.click("Add")
    a.wait("/1[.,]?200 pages in this task/.test(document.body.innerText)", "1200 pages")
    c = sqlite3.connect(DATA + "/wikimanitas.db")
    c.execute("UPDATE page SET status='skipped',reason='Nothing to change'")
    c.commit()
    c.close()
    a.click("All tasks")
    a.pick("Pagina 0")
    a.click("4. Review")
    a.fill("Skipped", True)
    count = "document.querySelectorAll('.row').length"
    a.wait(count + "===500", "the first 500")
    a.text("500 of 1200")
    a.fill("Search in these pages", "pagina 1187")
    a.wait(count + "===1", "found")
    a.text("Pagina 1187")
    a.fill("Search in these pages", "")
    a.wait(count + "===500", "all of them")
    a.close()


def extensions():
    """Installing the example, using its button and its check; a script that never stops is ended and switched off."""
    import zipfile

    package = os.path.join(tempfile.gettempdir(), f"wikimanitas-extension-{os.getpid()}.zip")
    env["WIKIMANITAS_EXTENSION"] = package

    def pack(files):
        with zipfile.ZipFile(package, "w") as z:
            [z.writestr(n, t) for n, t in files.items()]

    top = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "examples", "units")
    pack(
        {
            os.path.relpath(os.path.join(d, f), top)
            .replace(os.sep, "/"): open(os.path.join(d, f), encoding="utf-8")
            .read()
            for d, _, fs in os.walk(top)
            for f in fs
        }
    )

    def install(n):
        a.click("Install from a file")
        a.click("Install and allow")
        a.text("The extension is installed.")
        assert n in a.js("return document.querySelector('[data-section=extensions]').innerText")

    a = App(begin="Edit a single page")
    a.fill("Title or address", "Leuven")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    buttons = "[...document.querySelectorAll('.tools button')].map(x=>x.innerText.trim())"
    assert "Extensions" not in a.js("return " + buttons)
    a.click("Settings")
    a.click("Extensions")
    a.click("Install from a file")
    a.text("It does not use the internet itself.")
    unfold(a)
    a.text("Proposes changes, which you see before you publish")
    a.shot("z1-extension")
    a.click("Cancel")
    install("Units")
    a.tab("Leuven")
    a.fill("New text of the page", "😀 Het is 5km ver en weegt 3,5kg.")
    a.click("Extensions")
    a.click("Space before units")
    a.text("Places changed: 2. In all pages so far: 2.")
    value = "document.querySelector('textarea.mono').value"
    assert a.js("return " + value) == "😀 Het is 5 km ver en weegt 3,5 kg."
    assert a.db("select 1 from page where draft like '%5 km%'") is not None
    a.shot("z2-extension")
    a.click("Space before units")
    a.text("Every unit has a space already.")
    a.fill("New text of the page", "😀 Het is 5km ver.<ref>x</ref><ref name=a>y</ref><ref name=a />")
    a.click("Check text")
    a.text("2 footnotes")
    a.text("There is no space before the unit")
    a.shot("z3-extension")
    a.click("Apply")
    a.wait(value + "?.startsWith('😀 Het is 5 km ver.<')", "applied")
    # one that never stops: the engine cannot end this loop itself
    pack(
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
        }
    )
    a.click("Settings")
    install("Endless")
    a.tab("Leuven")
    a.click("Check text") if not a.js("return !!document.querySelector('section[aria-label=\"Check text\"]')") else None
    failures = lambda: a.db("select failures from extension where id like 'endless%'")[0][0]
    for n in (1, 2):
        a.text("Endless took too long and was stopped.", timeout=20)
        time.sleep(2)
        assert failures() == n
        a.fill("New text of the page", f"Tekst {n}")
        end = time.time() + 20
        while failures() == n and time.time() < end:
            time.sleep(0.3)
    a.text("failed three times in a row", timeout=20)
    assert a.db("select enabled from extension where id like 'endless%'") == [(0,)]
    a.click("Settings")
    a.js(
        "[...document.querySelectorAll('[data-section=extensions] section[aria-label=Units] button')].find(x=>x.innerText==='Remove').click()"
    )
    a.click("Yes, remove it")
    a.text("Deleted.")
    assert a.db("select id from extension") == [("endless@example.org",)]
    a.close()
    del env["WIKIMANITAS_EXTENSION"]
    os.remove(package)


def message():
    """A new message on your own talk page shows in the header until you have read it."""
    a = App(begin=None)
    a.text("What do you want to do?")
    time.sleep(1)
    assert not a.js("return !!document.querySelector('header .message')")
    http("GET", MOCK + "/new_message")
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.wait("!!document.querySelector('header .message')", "message")
    a.js("document.querySelector('header .message').click()")
    a.text("wrote on your talk page")
    a.shot("y3-message")
    a.click("Mark as read")
    a.wait("!document.querySelector('header .message')", "read")
    a.close()


def archive_by_year():
    """Your own talk page by year: the archives first, then the talk page, then the list of archives."""
    a = App(begin=None, testmode=False)
    a.text("What do you want to do?")
    time.sleep(1)
    http("GET", MOCK + "/years")
    http("GET", MOCK + "/new_message")
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.wait("!!document.querySelector('header .message')", "message")
    a.js("document.querySelector('header .message').click()")
    a.text("wrote on your talk page")
    a.click("Open talk page")
    a.click("Archive by year")
    a.text("Topics that stay on the talk page: 1")
    a.text("Archief 2024")
    # one topic stays after all
    a.js("document.querySelectorAll('.archive details').forEach(d=>d.open=true)")
    a.js(
        "[...document.querySelectorAll('.archive details label')].find(l=>l.innerText.includes('Keep')).querySelector('input').click()"
    )
    a.text("Topics that stay on the talk page: 2")
    a.shot("archive-by-year")
    assert a.edits() == []
    a.click("Archive")
    a.text("Archived 2 topics in 2 pages.")
    e = {x["title"].removeprefix("User talk:TestBot"): x["text"] for x in a.edits()}
    print(e)
    assert list(e) == ["/Archief 2024", "/Archief 2025", "", "/Archief"], list(e)
    assert (
        e["/Archief 2024"].startswith("== Old ==")
        and "== Later ==" in e["/Archief 2025"]
        and "Keep" not in e["/Archief 2025"]
    )
    assert (
        e[""].startswith("{{Welcome}}\n\n== Undated ==")
        and "== Keep ==" in e[""]
        and "Old" not in e[""]
        and "Later" not in e[""]
    )
    assert e["/Archief"].splitlines()[1:3] == [
        "* [[User talk:TestBot/Archief 2024|Archief 2024]]",
        "* [[User talk:TestBot/Archief 2025|Archief 2025]]",
    ] and e["/Archief"].endswith("[[Category:An]]")
    a.close()


def handing_over():
    """The browser opens a page in the app with wikimanitas://open?url=…"""
    link = lambda u: "wikimanitas://open?url=" + urllib.parse.quote(u, safe="")
    a = App(begin=None)
    http("DELETE", a.u)
    time.sleep(1)
    # started with an address: any other argument is ignored
    a.start(link("https://nl.wikipedia.org/wiki/Gent"), "--task", "x")
    a.wait("!!document.querySelector('textarea.mono')", "editor")
    assert "Gent" in a.tabs(), a.tabs()
    assert "no task" not in a.js("return document.body.innerText")

    # a second copy hands its address to the app that is open, and stops
    def again(u):
        t = time.time()
        assert subprocess.run([APP, u], env=env, timeout=20).returncode == 0
        print("handed over in", round(time.time() - t, 2))

    again(link("https://nl.m.wikipedia.org/w/index.php?title=Brugge&action=edit"))
    a.wait("[...document.querySelectorAll('.tab .name')].some(x=>x.innerText.trim()==='Brugge')", "second page")
    n = len(a.tabs())
    again(link("https://nl.wikipedia.org/wiki/Gent"))
    a.wait("document.querySelector('.tab[data-active=true]').innerText.includes('Gent')", "back to the first page")
    assert len(a.tabs()) == n, a.tabs()
    again(link("https://de.wikipedia.org/wiki/Gent"))
    a.wait(
        "document.querySelector('.tab[data-active=true]').innerText.includes('Gent') && document.querySelectorAll('.tab').length === %d"
        % (n + 1),
        "a wiki that is new is added",
    )
    n += 1
    again(link("https://www.wikidata.org/wiki/Q100"))
    a.text("Open on Wikidata")
    a.click("+")
    n += 1
    again(link("https://example.org/wiki/Gent"))
    a.text("This is not the address of a page on a wiki.")
    assert len(a.tabs()) == n and a.edits() == []
    a.close()


def screens():
    a = App(begin=None, testmode=False, mainuser="Hoofd@x")
    a.text("What do you want to do?")
    a.shot("s1-start")
    a.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'é',code:'Digit2',bubbles:true}))")
    a.text("3 changes fetched.")
    a.text("These are 2 consecutive changes by ~2026-77")
    a.text("HAHA kaas")
    assert a.js("return [...document.querySelectorAll('.risk')].map(x=>x.innerText)") == ["97%", "71%", "8%"]
    a.click("Let AI look at 2")
    a.text("2 changes assessed", timeout=60)
    a.text("Vandalism according to the AI.")
    a.shot("s2-vandalisme")
    a.click("Other changes by")
    a.text("Fietspad")
    a.text("reverted. grapje")
    a.onkey("t")
    a.text("Tram 1: reverted.")
    e = a.edits()
    print(e)
    assert e[0]["undo"] == "3103" and e[0]["undoafter"] == "3101" and "~2026-77" in e[0]["summary"]
    a.text("Nieuweling, edits: 3")
    a.text("beste vervoermiddel")
    a.click("Revert")
    a.text("Give Nieuweling an explanation?")
    a.click("Write message")
    a.shot("s3-bericht")
    a.click("Post on talk page")
    a.text("Message posted")
    e = a.edits()[-1]
    print(e)
    assert e["title"] == "User talk:Nieuweling" and e["text"].endswith("artikel. ~~~~")
    # tabs: the list stays after switching
    a.newtab("Edit a single page")
    a.fill("Title or address", "https://nl.wikipedia.org/wiki/Leuven")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "bewerkveld")
    a.fill("New text of the page", "Leuven is een stad in Vlaams-Brabant.")
    n = len(a.edits())
    a.js(
        "document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'s',ctrlKey:true,bubbles:true,cancelable:true}))"
    )
    a.text("Nothing has been published.")
    assert len(a.edits()) == n and a.db("select 1 from page where draft like '%Vlaams-Brabant%'")
    a.shot("s4-pagina")
    print(a.tabs())
    a.tab("Vandalism")
    a.text("Een bus rijdt op straat.")
    a.onkey("o")
    a.text("No changes in the list")
    a.click("Put back: ")
    a.text("Een bus rijdt op straat.")
    assert not a.db("select 1 from vandal where decision='fine'")
    a.onkey("o")
    a.text("No changes in the list")
    a.click("Get changes")
    a.text("changes fetched.")
    assert "Bus" not in a.js("return document.querySelector('nav ul,main nav').innerText")
    a.tab("Leuven")
    a.wait("document.querySelector('textarea.mono')?.value.includes('Vlaams-Brabant')", "draft")
    # conflict: your own text stays, compared with the newest revision
    a.fill("Edit summary", "herschreven")
    http("GET", MOCK + "/bewerk_leuven")
    a.click("Publish")
    a.wait(
        "[...document.querySelectorAll('.error,.failed')].some(x=>x.innerText.includes('your text is kept'))",
        "conflictmelding",
    )
    a.onkey("d")
    a.text("Extra definitif.")
    a.shot("s5-conflict")
    a.click("Edit")
    assert a.js("return document.querySelector('textarea.mono').value") == "Leuven is een stad in Vlaams-Brabant."
    a.fill("Edit summary", "herschreven")
    a.click("Publish")
    a.text("Leuven: published.")
    a.click("Edit latest version")
    a.wait("!!document.querySelector('textarea.mono')", "again")
    # links and IABot
    a.newtab("Link maintenance")
    a.click("Suggest pages")
    a.text("2 pages added to the list.")
    assert a.js("return document.querySelector('textarea').value") == "Gent\nBrugge"
    a.click("Suggest pages")
    a.text("No new pages found.")
    a.fill("One title or address", "Gent\nBrugge")
    a.shot("s6-links")
    a.click("Open IABot")
    time.sleep(2)
    assert "IABot" in a.tabs(), a.tabs()
    h = http("GET", a.u + "/window/handles")["value"]
    print(h, http("GET", MOCK + "/iabot-log"))
    here = http("GET", a.u + "/window")["value"]
    other = [x for x in h if x != here]
    if other:
        http("POST", a.u + "/window", {"handle": other[0]})
        print(a.js("return [document.querySelector('textarea').value, typeof window.__TAURI_INTERNALS__]"))
        assert a.js("return document.querySelector('textarea').value") == "Gent\nBrugge"
        a.js(
            "window.R='waiting';window.__TAURI_INTERNALS__.invoke('settings').then(()=>window.R='ALLOWED',e=>window.R='refused: '+e)"
        )
        time.sleep(1)
        r = a.js("return window.R")
        print(r)
        assert r.startswith("refused")
        http("POST", a.u + "/window", {"handle": here})
    a.tab("Link maintenance")
    http("GET", MOCK + "/iabot-klaar")
    a.click("See what changed")
    a.text("InternetArchiveBot: 1 bron gered")
    assert "Brugge:" not in a.js("return document.body.innerText")
    a.click("Find dead links")
    a.text("2 pages processed", timeout=40)
    print(a.tabs())
    assert "Dead links: Gent and 1 more" in a.tabs()
    a.shot("s7-dodelinks")
    # restart: the tabs are back, on the one that was open
    n = len(a.tabs())
    time.sleep(0.6)
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    print(a.tabs())
    assert len(a.tabs()) == n and "Dead links" in a.js(
        "return document.querySelector('.tab[data-active=true]').innerText"
    ), a.tabs()
    a.shot("s8-herstart")
    a.tab("Dead links")
    a.text("Approve and publish")
    a.close()


def unfold(a):
    """Opens what an extension may do besides the main thing."""
    a.js("document.querySelectorAll('details').forEach(d=>d.open=true)")


# The longest ones first: then nothing long is left at the end, when the other places are empty.
def catalog():
    """The catalog shows what is on our list, installs it after you agree, and refuses a file that is not the right one."""
    a = App(begin=None)
    a.click("Settings")
    a.click("Catalog")
    a.text("About Closer")
    assert "Unknown" not in a.js("return document.body.innerText")
    a.shot("z7-catalog")
    press = lambda n: a.js(
        'document.querySelector(`[data-section=catalog] button[aria-label="${arguments[0]}"]`).click()', n
    )
    press("Install Damaged")
    a.text("The download of this extension is not right.")
    assert a.db("select id from extension") == []
    press("Install Closer")
    a.text("Install and allow")
    unfold(a)
    a.text("Works in previews")
    a.shot("z8-catalog")
    a.click("Install and allow")
    a.text("The extension is installed.")
    a.text("✓ Installed")
    assert a.db("select id from extension") == [("deletetabnorestart@hugsmile.eu",)]
    a.close()


def handled():
    """× takes something off "Continue"; it comes back after Undo, and when you work on it again, not after a restart."""
    a = App(begin="Edit a single page")
    listed = lambda: a.js("return [...document.querySelectorAll('.work bdi')].map(b=>b.innerText)")
    home = lambda: (time.sleep(1), a.tab("Home"), time.sleep(1))
    field = "New text of the page"
    a.fill("Title or address", "Gent")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.fill(field, "Een nieuwe tekst.")
    time.sleep(2)
    a.newtab("Watchlist")
    home()
    a.wait("[...document.querySelectorAll('.work bdi')].some(b=>b.innerText==='Gent')", "Gent")
    a.shot("z11-continue")
    away = lambda: (
        a.js("document.querySelector('.work [aria-label=\"Take Gent off the list\"]').click()"),
        a.text("is off this list until something changes."),
    )
    away()
    assert "Gent" not in listed()
    a.shot("z12-continue")
    a.click("Undo")
    assert "Gent" in listed()
    away()
    time.sleep(1)
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    home()
    a.text("What do you want to do?")
    assert "Gent" not in listed()
    a.tab("Gent")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    assert "nieuwe tekst" in a.js("return document.querySelector('textarea.mono').value")
    a.fill(field, "Een andere tekst.")
    time.sleep(2)
    home()
    a.wait("[...document.querySelectorAll('.work bdi')].some(b=>b.innerText==='Gent')", "Gent is back")
    a.close()


HEADS = {
    "description": "What is this about, in a few words?",
    "meaning": "Which one is meant here?",
    "orphan": "No other article leads here",
    "deadlink": "This source is gone",
    "markup": "Something is wrong in this line",
}
SMALL = {
    "description": "Kleinstad",
    "meaning": "Zonnestelsel",
    "orphan": "Dorpskern",
    "deadlink": "Veerpont",
    "markup": "Hangbrug",
}


def kept_round(a):
    """The round of five small things as the app keeps it, or nothing."""
    r = a.db("select value from setting where key like 'five %' and key not like 'five found %'")
    return json.loads(r[0][0]) if r and r[0][0] else {}


def restart_five(a):
    a.until(
        lambda: '"five"' in (a.db("select value from setting where key='tabs'") or [("",)])[0][0], "the tab is kept"
    )
    http("DELETE", a.u)
    time.sleep(1)
    a.start()
    a.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    a.tab("Five small things")


def five_things():
    """Five small things: each is looked at and saved in test mode or skipped, the round survives a restart, and Stop clears it."""
    a = App(begin="Five small things", testmode=True)
    body = lambda: a.js("return document.body.innerText")
    shown = lambda: next(
        (
            k
            for k, h in HEADS.items()
            if h in a.js("return [...document.querySelectorAll('h2')].map(h=>h.innerText.trim())")
        ),
        None,
    )

    def find():
        a.fill("Subject", "kleine dingen")
        a.click("Find five")
        a.until(shown, "the first one", timeout=60)

    # Stop: nothing is left of the round, and nothing counts as done.
    find()
    a.until(lambda: len(kept_round(a).get("list") or []) == 5, "the round is kept")
    assert {x["kind"]: x["title"] for x in kept_round(a)["list"]} == SMALL, kept_round(a)
    a.click("Stop")
    a.text("Choose a subject you like.")
    a.until(lambda: not kept_round(a).get("list"), "the round is cleared")
    assert a.db("select * from small") == []
    find()
    handled = []
    save = lambda: a.click("Save (test)")

    def description():
        a.text("Er wonen 900 mensen.")
        a.fill("Description", "stad in het oosten")
        save()

    def meaning():
        a.js("document.querySelector('input[name=meaning][value=\"Mercurius (planeet)\"]').click()")
        a.text("What changes")
        save()

    def orphan():
        a.text("Oude molenweg")
        a.text("What changes")
        a.click("Skip")

    def deadlink():
        a.text("The saved copy")
        a.text("What changes")
        a.click("Skip")

    def markup():
        a.text("Bold text is not closed on this line.")
        a.fill("The line", "Een '''hangbrug''' is een brug die aan kabels hangt.")
        a.text("The mistake is gone.")
        a.click("Preview")
        a.wait("!!document.querySelector('iframe')?.srcdoc", "preview")
        a.shot("f1-line")
        save()

    for _ in SMALL:
        a.until(lambda: shown() not in (None, *handled), "the next one")
        kind = shown()
        a.text(SMALL[kind])
        if len(handled) == 2:
            a.until(lambda: kept_round(a).get("nr") == 2, "the place in the round is kept")
            restart_five(a)
            a.until(shown, "the round is back")
            assert shown() == kind, (shown(), kind, handled)
            a.text(SMALL[kind])
        {"description": description, "meaning": meaning, "orphan": orphan, "deadlink": deadlink, "markup": markup}[
            kind
        ]()
        handled.append(kind)
    a.text("That was the last one")
    a.text("You tried these in test mode")
    a.shot("f2-end")
    t = body()
    assert all((SMALL[k] in t) == (k not in ("orphan", "deadlink")) for k in SMALL), t
    a.until(lambda: len(a.db("select * from small")) == 5, "all five are remembered")
    assert a.db("select title from small where rev is not null") == [] and a.edits() == [], a.edits()
    texts = dict(a.db("select title,updated from page"))
    assert "[[Mercurius (planeet)|Mercurius]]" in texts["Zonnestelsel"] and texts["Hangbrug"].startswith(
        "Een '''hangbrug''' is"
    ), texts
    # What you did or skipped does not come back.
    a.click("Five more")
    a.text("Nothing found.", timeout=60)
    a.close()


def five_ai():
    """The AI works out five small things; ticks and changes survive a restart without asking again, and only what has a tick is saved."""
    a = App(begin="Five small things", testmode=True)
    find = "[...document.querySelectorAll('li')].filter(l=>l.querySelector('bdi')&&l.querySelector('input[type=checkbox]'))"
    asked = lambda: len(http("GET", MOCK + "/routes"))
    ticks = lambda: dict(
        a.js(
            "return "
            + find
            + ".map(l=>[l.querySelector('bdi').innerText.trim(),l.querySelector('input[type=checkbox]').checked])"
        )
    )
    tick = lambda title: a.js(
        "[..."
        + find
        + "].find(l=>l.querySelector('bdi').innerText.trim()===arguments[0]).querySelector('input[type=checkbox]').click()",
        title,
    )
    value = lambda title, field: a.js(
        "return [..."
        + find
        + "].find(l=>l.querySelector('bdi').innerText.trim()===arguments[0]).querySelector(arguments[1]).value",
        title,
        field,
    )
    a.fill("Subject", "vier dingen")
    a.click("Find five with AI")
    a.text("The AI is not sure.", timeout=120)
    a.shot("f3-ai")
    given = {"Kleinstad": True, "Zonnestelsel": True, "Dorpskern": False, "Hangbrug": True}
    a.until(lambda: ticks() == given, "what the AI is sure of has a tick")
    assert (
        value("Kleinstad", "input:not([type=checkbox])") == "stad in het oosten"
        and value("Zonnestelsel", "select") == "Mercurius (planeet)"
        and "'''hangbrug'''" in value("Hangbrug", "textarea")
    )
    # You do not agree with everything.
    tick("Zonnestelsel")
    tick("Dorpskern")
    a.fill("Description", "plaats in het oosten")
    mine = {**given, "Zonnestelsel": False, "Dorpskern": True}
    a.until(lambda: ticks() == mine, "your ticks")

    def saved():
        r = kept_round(a)
        m = r.get("marks") or []
        return {x["title"]: y["on"] for x, y in zip(r.get("list") or [], m)} == mine and "plaats in het oosten" in [
            y["choice"] for y in m
        ]

    a.until(saved, "your ticks are kept")
    n = asked()
    restart_five(a)
    a.until(lambda: ticks() == mine, "your ticks are back")
    assert (
        value("Kleinstad", "input:not([type=checkbox])") == "plaats in het oosten" and asked() == n
    ), "nothing was asked again"
    a.click("Save (test)")
    a.newtab("Log")
    a.tab("Five small things")
    a.text("That was the last one")
    a.text("You tried these in test mode")
    t = a.js("return document.body.innerText")
    assert all((x in t) == on for x, on in mine.items()), t
    texts = dict(a.db("select title,updated from page"))
    assert (
        "De [[Oude molenweg]] loopt" in texts["Dorpskern"]
        and "'''hangbrug''' is" in texts["Hangbrug"]
        and "Zonnestelsel" not in texts
        and a.edits() == []
    ), texts
    a.click("Done")
    a.text("Choose a subject you like.")
    a.until(lambda: not kept_round(a).get("list"), "the round is cleared")
    a.close()


def context_menu():
    """Right-click: Copy on selected text, the menu of a link, the ordinary menu in a field and with Shift, and nothing of the browser elsewhere."""
    a = App(begin="Five small things")
    a.text("Choose a subject you like.")
    items = lambda: a.js("return [...document.querySelectorAll('.menu [role=menuitem]')].map(b=>b.innerText.trim())")
    # The real clipboard only takes something after a real click, and the driver has none for the right button. So this looks at what the app hands over.
    a.js(
        "Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:(t)=>{window.COPIED=t;return Promise.resolve()}}})"
    )

    def right(at, **more):
        """Right-clicks. True if the menu of the browser stays away."""
        return a.js(
            "const e="
            + at
            + ",r=e.getBoundingClientRect(),o={bubbles:true,cancelable:true,button:2,clientX:r.left+3,clientY:r.top+3,...arguments[0]};e.dispatchEvent(new PointerEvent('pointerdown',o));return !e.dispatchEvent(new MouseEvent('contextmenu',o))",
            more,
        )

    def choose(what):
        a.until(lambda: what in items(), "in the menu: " + what)
        a.js(
            "[...document.querySelectorAll('.menu [role=menuitem]')].find(b=>b.innerText.trim()===arguments[0]).click()",
            what,
        )
        a.wait("!document.querySelector('.menu')", "the menu is closed")

    def copied(what, text):
        a.js("window.COPIED=null")
        choose(what)
        a.wait("window.COPIED!==null", "something is copied")
        assert a.js("return window.COPIED") == text, a.js("return window.COPIED")

    def shut():
        a.js("document.body.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))")
        a.wait("!document.querySelector('.menu')", "the menu is closed")

    text = "[...document.querySelectorAll('.screen p')].find(p=>p.innerText.startsWith('Choose a subject you like.'))"
    field = "document.querySelector('.screen form input')"
    select = lambda at, doc="document": a.js(
        f"document.activeElement?.blur();const s={doc}.getSelection();s.selectAllChildren({at});return String(s)"
    )
    was = select(text)
    assert was.startswith("Choose a subject you like."), was
    assert right(text)
    a.until(lambda: "Copy" in items(), "Copy on selected text")
    a.shot("m1-copy")
    copied("Copy", was)
    select(text)
    assert not right(text, shiftKey=True) and items() == [], "Shift gives the ordinary menu"
    # An empty part, and a field with and without a link in it.
    a.js("getSelection().removeAllRanges()")
    assert right("document.querySelector('.screen section')"), "no menu of the browser"
    assert "Copy" not in items(), items()
    shut()
    a.fill("Subject", "treinen")
    assert not right(field) and items() == [], "a field keeps the ordinary menu"
    a.fill("Subject", "[[Gent]]")
    assert right(field)
    a.until(lambda: "Open link in new tab" in items(), "the menu of a link")
    copied("Copy link", "[[Gent]]")
    # In the preview of an article.
    a.newtab("Edit a single page")
    a.fill("Title or address", "Brugge")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.onkey("v")
    doc = "document.querySelector('iframe[srcdoc]').contentDocument"
    bold = doc + ".querySelector('b')"
    link = doc + ".querySelector('a[href=\"/wiki/Gent\"]')"
    a.wait(
        f"!!document.querySelector('iframe[srcdoc]')?.contentDocument?.querySelector('a[href=\"/wiki/Gent\"]') && {doc}.readyState==='complete'",
        "the article",
    )
    # Some versions of WebKit give no events from a document without scripts; there the app leaves the preview alone (see followLinks).
    if a.js(
        f"let heard=false;const d={doc};d.addEventListener('wm-test',()=>{{heard=true}});d.dispatchEvent(new Event('wm-test'));return heard"
    ):
        a.wait(doc + ".documentElement.hasAttribute('data-links')", "the preview gets the clicks")
        assert select(bold, doc) == "Brugge"
        assert right(bold)
        a.shot("m2-preview")
        copied("Copy", "Brugge")
        select(bold, doc)
        assert not right(bold, shiftKey=True) and items() == [], "Shift gives the ordinary menu"
        a.js(doc + ".getSelection().removeAllRanges()")
        assert right(link)
        a.until(lambda: "Open link in new tab" in items(), "the menu of a link")
        copied("Copy link", "[[Gent]]")
        assert right(link)
        choose("Open link in new tab")
        a.wait(
            "[...document.querySelectorAll('.tab .name')].some(b=>b.innerText.trim()==='Gent')", "the page of the link"
        )
    else:
        assert not WINDOWS
        print("This WebKit gives no events from a preview, so the menu there was not tested.")
    a.close()


def userscript():
    """A user script from the catalog patrols and thanks on the watchlist, only after a key, and thanks once for each edit."""
    a = App(begin=None, testmode=False)
    http("GET", MOCK + "/patrol")
    a.click("Settings")
    a.click("Extensions")
    a.text("Install from a file")
    a.click("Catalog")
    a.text("About Firepatrol")
    a.text("View on greasyfork.org")
    a.shot("z9-script")
    a.js("document.querySelector('[data-section=catalog] button[aria-label=\"Install Firepatrol\"]').click()")
    a.text("On your watchlist it can mark a change")
    a.click("Install and allow")
    a.text("The extension is installed.")
    a.newtab("Watchlist")
    chosen = "document.querySelector('.row[aria-current=true] .name')?.innerText"
    a.wait(chosen + "==='Tram 1'", "the first change")
    a.wait("!!document.querySelector('iframe.after-change')", "preview below the difference")
    frame = "!!document.querySelector('section iframe[hidden]')"
    a.wait(frame, "the script")
    time.sleep(1.5)
    assert a.edits() == [], "without a key nothing happens"
    a.onkey("t")
    a.text("has been thanked.")
    a.text("✓ Thanked")
    a.onkey("t")
    time.sleep(1)
    assert a.edits() == [{"thank": "3103"}], a.edits()
    a.shot("z10-script")
    a.onkey("m")
    a.text("Tram 1: marked as patrolled.")
    a.wait(chosen + "==='Fiets'", "the next change")
    assert a.edits()[-1] == {"patrol": "3103"} and "Tram 1" not in a.js(
        "return document.querySelector('nav').innerText"
    )
    a.wait(frame, "the script")
    a.onkey("m")
    a.text("Fiets: marked as patrolled.")
    a.wait(chosen + "==='Bus'", "the last change")
    a.wait(frame, "the script")
    n = len(a.edits())
    a.onkey("m")
    time.sleep(1)
    assert a.js("return " + chosen) == "Bus" and "Watchlist" in a.tabs() and len(a.edits()) == n
    # After a restart it still knows whom you thanked.
    assert a.db("select rev from thanked") == [(3103,)]
    a.close()


def pages_extension():
    """An extension for a browser works in a preview: it closes and opens tabs, remembers something, and cannot reach the app."""
    import zipfile

    package = os.path.join(tempfile.gettempdir(), f"wikimanitas-pages-{os.getpid()}.zip")
    env["WIKIMANITAS_EXTENSION"] = package
    manifest = {
        "manifest_version": 3,
        "name": "Closer",
        "version": "1.0",
        "browser_specific_settings": {"gecko": {"id": "closer@example.org"}},
        "background": {"scripts": ["b.js"]},
        "content_scripts": [{"matches": ["<all_urls>"], "js": ["a.js", "c.js"]}],
        "options_ui": {"page": "o.html"},
        "permissions": ["storage", "tabs", "notifications"],
    }
    files = {
        "manifest.json": json.dumps(manifest),
        "a.js": "var shared = 'here'",
        "b.js": "browser.runtime.onMessage.addListener(async (m, s) => { if (m.close) { const [t] = await browser.tabs.query({ active: true, currentWindow: true }); await browser.tabs.remove(t.id); } else if (m.open) await browser.tabs.create({ url: m.open, active: false, index: s.tab.index + 1 }); return { from: s.tab.title }; });",
        "c.js": """let reach = []; try { reach.push(document.defaultView.parent.document ? 'own' : ''); } catch { reach.push('app closed'); }
               fetch('https://example.org').then(() => reach.push('internet'), () => reach.push('no internet')).then(async () => {
                 // On Windows the functions of Tauri are in every frame, but nobody listens to them there.
                 const inside = document.defaultView.__TAURI_INTERNALS__, command = await Promise.race([(async () => inside.invoke('settings'))().then(() => 'COMMANDS', () => 'no commands'), new Promise((r) => setTimeout(() => r('no commands'), 1500))]);
                 const r = await browser.runtime.sendMessage({ hello: 1 }); await browser.storage.sync.set({ seen: r.from }); const s = await browser.storage.sync.get({ seen: '', other: 5 });
                 document.body.append([shared, ...reach, location.pathname, s.seen, s.other, command, origin].join(' | ')); await browser.notifications.create({ title: 'Closer', message: document.body.textContent.split('here').pop() }); });
               window.addEventListener('auxclick', (e) => { if (e.button === 1) { e.preventDefault(); browser.runtime.sendMessage(e.target.closest('a') ? { open: e.target.closest('a').href } : { close: true }); } });""",
        "o.html": "<!doctype html><title>x</title><p id=p></p><script src=/o.js></script>",
        "o.js": "browser.storage.sync.get('seen').then((s) => browser.notifications.create({ title: 'Options', message: s.seen + '!' }));",
    }
    with zipfile.ZipFile(package, "w") as z:
        [z.writestr(n, t) for n, t in files.items()]
    a = App(begin="Edit a single page")
    a.click("Settings")
    a.click("Extensions")
    a.click("Install from a file")
    a.text("It does not use the internet itself.")
    unfold(a)
    a.text("Works in previews")
    a.shot("z4-pages")
    a.click("Install and allow")
    a.text("The extension is installed.")
    a.newtab("Edit a single page")
    a.fill("Title or address", "Brugge")
    a.click("Open page")
    a.wait("!!document.querySelector('textarea.mono')", "field")
    a.onkey("v")
    a.wait("!!document.querySelector('iframe.in-page:not([srcdoc])')", "closed-off frame")
    a.text(
        "| app closed | no internet | /wiki/Brugge | Brugge | 5 | no commands | "
        + ("http://wmext.page.localhost" if WINDOWS else "wmext://page.localhost")
    )
    a.shot("z5-pages")
    at = lambda: a.js(
        "const r=document.querySelector('iframe.in-page').getBoundingClientRect();return [Math.round(r.left),Math.round(r.top)]"
    )
    x, y = at()
    # Only on Windows: the driver of WebKit presses the middle button, and then lets go of the left one.
    if WINDOWS:
        # The first link is in the list below the first paragraph.
        a.mouse(x + 60, y + 72, 1)
        a.wait("document.querySelectorAll('.tab').length>=4", "a tab in the background")
        n = a.tabs()
        assert n[n.index("Brugge") + 1] == "Gent", n
        assert a.js("return document.querySelector('.tab[data-active=true]').innerText").strip().startswith("Brugge")
        a.mouse(x + 400, y + 30, 1)
        a.wait("![...document.querySelectorAll('.tab .name')].some(b=>b.innerText.trim()==='Brugge')", "tab closed")
        assert "Gent" in a.tabs()
    a.tab("Settings")
    a.click("Extensions")
    a.js(
        "document.querySelector('[data-section=extensions] section[aria-label=Closer] p + p button, [data-section=extensions] section[aria-label=Closer] details + p button').click()"
    )
    a.wait("!!document.querySelector('dialog iframe')", "its settings")
    a.text("Options: Brugge!")
    a.shot("z6-pages")
    # Outside previews only after you allow it.
    a.js("document.querySelector('dialog button').click()")
    places = lambda: a.db("select places from extension")[0][0]
    assert places() is None and a.js("return document.querySelectorAll('iframe[title=WikiManitas]').length") == 0
    a.js(
        "[...document.querySelectorAll('[data-section=extensions] section[aria-label=Closer] label.screens')].find(l=>l.innerText.includes('other screens')).querySelector('input').click()"
    )
    a.wait("!!document.querySelector('iframe[title=WikiManitas]')", "a frame for the screen")
    assert json.loads(places()) == ["screens"]
    if WINDOWS:
        x, y = a.js(
            "const r=document.querySelector('.screen').getBoundingClientRect();return [Math.round(r.right-40),Math.round(r.bottom-80)]"
        )
        time.sleep(1)
        a.mouse(x, y, 1)
        a.wait(
            "![...document.querySelectorAll('.tab .name')].some(b=>b.innerText.trim()==='Settings')", "Settings closed"
        )
    a.close()
    del env["WIKIMANITAS_EXTENSION"]
    os.remove(package)


TESTS = [
    automatic,
    docshots,
    parity,
    comfort,
    editor,
    toolbar,
    startscreen,
    chatting,
    chat_names,
    keeping,
    updates,
    extensions,
    pages_extension,
    catalog,
    userscript,
    handled,
    five_things,
    five_ai,
    context_menu,
    screens,
    archive_by_year,
    backups,
    data,
    sentences_all,
    other_wikis,
    every_part,
    customs,
    own_summaries,
    further,
    languages,
    workbench,
    reviewing,
    fresh,
    items,
    software,
    planned,
    at_login,
    reverting,
    translating,
    fresh_article,
    merging,
    problemlist,
    plugins,
    classes,
    handing_over,
    welcome,
    login_later,
    recover,
    outdated,
    statements,
    keyboard,
    ailanguage,
    testmode,
    righttoleft,
    message,
    dark,
    new_page,
    sections,
    long_list,
    losing,
]
# More at once is hardly faster and makes the waiting times unreliable: each has an app, a WebView and sometimes Claude Code.
JOBS = int(os.environ.get("JOBS") or max(1, min(4, (os.cpu_count() or 2) // 2)))


def one(name):
    """Runs one test in this process."""
    global TEST
    TEST = name
    start = time.time()
    try:
        globals()[name]()
    except Exception:
        traceback.print_exc()
        print("FAILED", name, f"{time.time() - start:.0f}s", flush=True)
        if App.last:
            App.last.shot("error-" + name)
            App.last.close()
        return False
    print("OK", name, f"{time.time() - start:.0f}s", flush=True)
    return True


def apart(name):
    """Runs one test in a process of its own, and keeps what it prints together."""
    # Programs on one X display share one primary selection: text selected in one test would take away the selection in the other.
    own = (
        ["xvfb-run", "-n", str(200 + list(globals()).index(name)), "-s", "-screen 0 1280x840x24"]
        if shutil.which("xvfb-run")
        else []
    )
    r = subprocess.run(
        [*own, sys.executable, os.path.abspath(__file__), name],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        encoding="utf-8",
        errors="replace",
        env={**os.environ, "PYTHONUTF8": "1"},
    )
    return name, r.returncode == 0, r.stdout


def remove_leftovers(folder=tempfile.gettempdir() if WINDOWS else "/tmp"):
    """Removes the data folders of earlier runs, which Windows often still holds when a test ends. Another run can be busy, so what was used in the last hour stays."""

    def used(path):
        try:
            return os.path.getmtime(path)
        except OSError:
            return 0

    def old(name):
        data = os.path.join(folder, name.removesuffix("-webview"))
        return (
            time.time()
            - max(map(used, [data, data + "/wikimanitas.db", data + "/wikimanitas.db-wal", data + "-webview"]))
            > 3600
        )

    names = [
        e.name
        for e in os.scandir(folder)
        if re.fullmatch(r"wikimanitas-e2e-\d+(-\d+)?(-webview)?", e.name) and e.is_dir(follow_symlinks=False)
    ]
    names = [n for n in names if old(n)]
    with ThreadPoolExecutor(8) as pool:
        list(pool.map(lambda n: shutil.rmtree(os.path.join(folder, n), ignore_errors=True), names))
    if names:
        print(f"Removed the data of earlier runs: {len(names)} folders", flush=True)


if __name__ == "__main__":
    names = sys.argv[1:] or [t.__name__ for t in TESTS]
    start = time.time()
    unknown = [n for n in names if not callable(globals().get(n))]
    if unknown:
        sys.exit("Unknown: " + ", ".join(unknown))
    remove_leftovers()
    if len(names) == 1:
        sys.exit(0 if one(names[0]) else 1)
    # All tests run, also after a failure, so that one run shows everything that is wrong.
    failed = []
    with ThreadPoolExecutor(JOBS) as pool:
        for f in as_completed([pool.submit(apart, n) for n in names]):
            name, good, output = f.result()
            print(output, end="", flush=True)
            if not good:
                failed.append(name)
    print(
        "FAILED: " + ", ".join(failed) if failed else "ALL TESTS PASSED",
        f"({len(names)} tests, {JOBS} at once, {time.time() - start:.0f}s)",
    )
    sys.exit(1 if failed else 0)
