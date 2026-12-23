"""Operates the real app through tauri-driver against test/mock_server.py. See docs/development.md."""
import traceback, atexit, json, os, shutil, sqlite3, subprocess, sys, time, urllib.request, base64
HERE = os.path.dirname(os.path.abspath(__file__)); APP = os.environ.get("APP_BIN") or os.path.join(HERE, "../src-tauri/target/debug/wikimanitas")
DATA = "/tmp/wikimanitas-e2e"; SHOTS = os.environ.get("SHOTS")
env = {**os.environ, "WIKIMANITAS_DATA": DATA, "WIKIMANITAS_TEST": "1", "WIKIMANITAS_RELEASES": "http://127.0.0.1:8099/release", "WIKIMANITAS_WIKIDATA": "http://127.0.0.1:8099/wd", "WIKIMANITAS_QUARRY": "http://127.0.0.1:8099", "WIKIMANITAS_IABOT": "http://127.0.0.1:8099/iabot/index.php", "WIKIMANITAS_WIKI_MAIN": "secret", "WIKIMANITAS_API_KEY": "k", "WIKIMANITAS_WIKI_PASS": "secret", "ANTHROPIC_API_KEY": "sk-test",
       "ANTHROPIC_BASE_URL": "http://127.0.0.1:8099", "WIKIMANITAS_ARCHIVE": "http://127.0.0.1:8099/archief", "NO_PROXY": "127.0.0.1,localhost", "no_proxy": "127.0.0.1,localhost",
       "WEBKIT_DISABLE_COMPOSITING_MODE": "1", "LIBGL_ALWAYS_SOFTWARE": "1", "XDG_DOWNLOAD_DIR": DATA}
op = urllib.request.build_opener(urllib.request.ProxyHandler({}))
def http(m, u, b=None, timeout=60):
    r = urllib.request.Request(u, method=m, data=None if b is None else json.dumps(b).encode(), headers={"content-type": "application/json"})
    try: return json.loads(op.open(r, timeout=timeout).read() or b"null")
    except urllib.error.HTTPError as e: raise RuntimeError(e.read().decode()[:600])
class App:
    last = None
    def __init__(s, begin="Bot edits", **inst):
        App.last = s
        shutil.rmtree(DATA, ignore_errors=True); os.makedirs(DATA)
        c = sqlite3.connect(DATA + "/wikimanitas.db"); c.execute("CREATE TABLE setting(key TEXT PRIMARY KEY, value TEXT NOT NULL)")
        c.execute("INSERT INTO setting VALUES('all',?)", [json.dumps({"api_url": "http://127.0.0.1:8099/w/api.php", "user": "TestBot@x", "pause": 0, "risk_url": "http://127.0.0.1:8099/risico", "wikidata_query": "http://127.0.0.1:8099/sparql", "language": "en", "welcomed": True, **inst})]); c.commit()
        s.mock = subprocess.Popen([sys.executable, HERE + "/mock_server.py", "8099"])
        s.drv = subprocess.Popen([os.environ.get("TAURI_DRIVER", "tauri-driver")], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(60):
            time.sleep(.25)
            try: http("GET", "http://127.0.0.1:8099/edits"); http("GET", "http://127.0.0.1:4444/status"); break
            except Exception: pass
        atexit.register(s.close)
        s.start()
        if begin: s.pick(begin)
    def start(s):
        s.u = "http://127.0.0.1:4444/session"
        s.u += "/" + http("POST", s.u, {"capabilities": {"alwaysMatch": {"tauri:options": {"application": APP}, "browserName": "wry"}}})["value"]["sessionId"]
    def pick(s, n):
        s.wait("[...document.querySelectorAll('.choices li button, .tasks li button')].some(b=>b.innerText.includes(%s))" % json.dumps(n), n)
        s.js("[...document.querySelectorAll('.choices li button, .tasks li button')].find(b=>b.innerText.includes(arguments[0])).click()", n); time.sleep(.4)
    def tab(s, n): s.js("[...document.querySelectorAll('.tab .name')].find(b=>b.innerText.trim().startsWith(arguments[0])).click()", n); time.sleep(.4)
    def tabs(s): return s.js("return [...document.querySelectorAll('.tab .name')].map(b=>b.innerText.trim())")
    def newtab(s, n): s.js("document.querySelector('.plus').click()"); time.sleep(.2); s.pick(n)
    def js(s, code, *a): return http("POST", s.u + "/execute/sync", {"script": code, "args": list(a)})["value"]
    def wait(s, code, what, timeout=25):
        end = time.time() + timeout
        while time.time() < end:
            if s.js("return (" + code + ")"): return
            time.sleep(.15)
        s.shot("error"); raise AssertionError(f"waited in vain for: {what}\n" + s.js("return document.body.innerText")[:2500])
    def text(s, t, **k): s.wait("document.body.innerText.includes(%s)" % json.dumps(t), t, **k)
    def click(s, t):
        s.wait("[...document.querySelectorAll('button')].some(b=>b.innerText.trim().startsWith(%s)&&!b.disabled)" % json.dumps(t), "button " + t)
        s.js("[...document.querySelectorAll('button')].filter(b=>!b.disabled&&b.innerText.trim().startsWith(arguments[0])).sort((a,b)=>(b.innerText.trim()===arguments[0])-(a.innerText.trim()===arguments[0]))[0].click()", t); time.sleep(.25)
    def fill(s, label, w):
        for _ in range(40):
            if s._fill(label, w): time.sleep(.1); return
            time.sleep(.15)
        raise AssertionError(f"field {label}\n" + s.js("return document.body.innerText")[:2500])
    def _fill(s, label, w):
        return s.js("""const a=arguments[0],ls=[...document.querySelectorAll('label')],l=ls.find(l=>l.innerText.trim().split('\\n')[0].trim()===a)??ls.find(l=>l.innerText.trim().startsWith(a));const e=l?.querySelector('input,select,textarea')??document.querySelector(`[aria-label="${arguments[0]}"]`);if(!e)return false;
          if(e.type==='checkbox'||e.type==='radio'){if(e.checked!==arguments[1])e.click();return true}
          e.value=arguments[1];e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}));return true""", label, w)
    def onkey(s, k): s.js("document.activeElement?.blur();window.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true}))", k) if False else s.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true}))", k); time.sleep(.6)
    def shot(s, n):
        """A picture in the folder SHOTS. With ONLY_ERRORS only when a test fails. A failing screenshot never fails the test."""
        if not SHOTS or (not n.startswith("error") and os.environ.get("ONLY_ERRORS")): return
        try: open(f"{SHOTS}/{n}.png", "wb").write(base64.b64decode(http("GET", s.u + "/screenshot", timeout=20)["value"]))
        except Exception as e: print("no screenshot", n, e)
    def db(s, q): return sqlite3.connect(DATA + "/wikimanitas.db").execute(q).fetchall()
    def read_export(s):
        p = s.js("return document.querySelector('[role=status]').innerText").split("Saved as ")[1].strip(); print(open(p).read()); os.remove(p)
    def edits(s): return http("GET", "http://127.0.0.1:8099/edits")
    def close(s):
        if s.drv.poll() is not None: return
        try: http("DELETE", s.u)
        except Exception: pass
        s.drv.terminate(); s.mock.terminate(); s.drv.wait(); s.mock.wait(); time.sleep(.5)

def workbench():
    a = App(testmode=False)
    a.shot("1-leeg"); a.click("New task"); a.text("Get pages")
    a.fill("Category", "Werk"); a.click("Get"); a.text("5 pages found, 5 new")
    a.fill("One per line", "[[Bestaat niet]]"); a.click("Add"); a.text("6 pages in this task"); a.shot("2-lijst")
    a.click("2. Edits"); a.click("Add rule")
    a.fill("Find, rule 1", r"\b([Dd])efinitif\b"); a.fill("Replace with, rule 1", "$1efinitief"); a.fill("Regex, rule 1", True)
    a.fill("Remove double words", True); a.fill("Even out spaces around", True); a.fill("Add an archive link", True)
    a.fill("Replace, per line", "Oud > Nieuw")
    a.fill("Example text", "een definitif plan"); a.click("Try out"); a.text("een definitief plan"); a.shot("3-regels")
    a.fill("Replace with, rule 1", "$1efinitief"); a.click("Save"); a.text("Task saved.")
    a.click("3. Review"); a.click("Calculate proposals"); a.text("6 pages processed, 3 with changes"); a.text("Approve and publish"); a.shot("4-beoordelen")
    st = dict(a.db("select title,status||':'||reason from page")); print(st)
    assert st["Omleiding"] == "skipped:Redirect" and st["Bestaat niet"].endswith("does not exist") and "meebezig" in st["Bezig"]
    a.onkey("v"); a.wait("!!document.querySelector('iframe')?.srcdoc", "example"); a.shot("5-voorbeeld"); assert a.js("return document.title") == "WikiManitas"; a.onkey("v")
    a.onkey("g"); a.text("Gent: published."); e = a.edits(); assert len(e) == 1, e
    t = e[0]["text"]; print(t, e[0]["summary"])
    for x in ["definitief de mooiste", "== Kop ==", "|archiefurl=https://web.archive.org/web/20090601120000/", "|archiefdatum=1 juni 2009 |dodeurl=ja}}</ref>", "[[Categorie:Nieuw]]"]: assert x in t, x
    a.onkey("a"); a.text("Brugge: rejected.")
    # conflict: somebody edits Leuven just before saving
    http("GET", "http://127.0.0.1:8099/bewerk_leuven"); a.onkey("g"); a.text("changed in the meantime"); assert len(a.edits()) == 1
    a.click("Calculate proposals"); a.text("1 pages processed, 1 with"); a.text("Approve and publish"); a.onkey("b"); a.wait("!!document.querySelector('textarea')", "bewerkveld")
    a.fill("New text of the page", a.js("return document.querySelector('textarea').value") + "\nMet de hand."); time.sleep(.5); a.shot("6-bewerken")
    a.click("Approve and publish"); a.text("Leuven: published."); t = a.edits()[1]["text"]; print(t)
    assert "Extra definitief." in t and "{{x|definitif}}" in t and t.endswith("Met de hand.")
    a.click("Export log"); a.text("Saved as"); a.read_export()
    # AI instruction through the installed Claude Code CLI
    a.click("2. Edits"); a.click("Export"); a.text(".json"); a.read_export(); a.click("Copy"); a.wait("document.querySelector('.name input').value.startsWith('Copy of')", 'Copy of'); a.fill("What should the AI", "Maak de toon neutraal."); a.click("Save")
    a.click("1. List"); a.fill("One per line", "Brugge\nOmleiding"); a.click("Add"); a.click("3. Review"); a.click("Calculate proposals"); a.text("2 pages processed, 1 with", timeout=60)
    a.text("neutrale formulering"); a.text("did not fit exactly"); a.shot("7-ai"); assert a.js("return [...document.querySelectorAll('.sam input')][0].value").endswith("(AI-voorstel, nagekeken door mens)")
    a.click("2. Edits"); a.click("Remove"); a.click("Yes, "); a.text("Task deleted."); assert a.db("select count(*) from task")[0][0] == 1
    # Without a task the tab shows all tasks; a task that is open elsewhere is not opened twice.
    a.wait("!!document.querySelector('.tasks')", "list of tasks"); assert "Bot edits" in a.tabs(), a.tabs(); n = len(a.tabs()); a.pick("Category: Werk"); assert "Bot edits" not in a.tabs() and len(a.tabs()) == n - 1, a.tabs()
    a.click("All tasks"); a.pick("Category: Werk"); a.text("1. List"); a.shot("8-taken"); a.js("document.querySelector('.title button').click()"); a.fill("Name of the task", "Spelling"); a.js("document.activeElement.blur()"); a.wait("document.querySelector('.tab[data-active=true] .name').innerText.trim()==='Spelling'", "renamed"); assert a.db("select name from task") == [("Spelling",)]
    a.close()

def sentences(name, quota, expected, **inst):
    a = App(begin="Outdated sentences", **inst)
    if quota: http("GET", "http://127.0.0.1:8099/limiet")
    a.click("Search articles"); a.text("3 new candidates"); a.click("Make proposals"); a.text(expected, timeout=60); a.shot(name)
    r = http("GET", "http://127.0.0.1:8099/routes"); h = a.db("select status,origin from item"); print(name, r, h)
    if name == "a-claude":
        a.onkey("g"); a.text("approved in test mode"); assert a.edits() == []
        a.click("Settings"); a.click("AI"); a.text("Claude Code)"); a.shot("8-instellingen")
    a.close(); return r, h

def fresh():
    a = App(testmode=False)
    a.click("New task"); a.fill("One per line", "Astronomie"); a.click("Add"); a.text("1 pages in this task")
    a.click("2. Edits"); a.fill("Wiki page with <Typo>", "Gebruiker:T/Typo"); a.click("Load"); a.text("1 spelling rules loaded. 1 rules are invalid")
    a.fill("Resolve links", True); a.fill("Let the AI propose", True)
    a.click("Add template action"); a.fill("Template 1", "Infobox hemel"); a.fill("Parameter 1", "straal"); a.fill("Value 1", "5 km")
    a.fill("Replace files", "Oud.jpg > Nieuw.jpg")
    a.click("Add rule"); a.fill("Find, rule 1", "zon"); a.click("More"); a.fill("Only within template, rule 1", "Infobox hemel"); a.fill("Case sensitive, rule 1", False)
    a.click("Subrule for 1"); a.fill("Find, rule 1.1", "z"); a.fill("Replace with, rule 1.1", "Z"); a.fill("Case sensitive, rule 1.1", False); a.fill("Replace with, rule 1.1", "S"); a.shot("n1-regels")
    a.click("Save"); a.text("Task saved."); a.click("3. Review"); a.click("Calculate proposals"); a.text("1 pages processed, 1 with", timeout=60); a.text("AI proposal: Mercurius (planeet)")
    assert a.js("return [...document.querySelectorAll('select')].filter(s=>s.ariaLabel?.startsWith('Intended')).map(s=>s.value)") == ["Mercurius (planeet)", ""]
    a.js("const s=[...document.querySelectorAll('select')].filter(s=>s.ariaLabel?.startsWith('Intended'))[1];s.value='Mercurius (god)';s.dispatchEvent(new Event('change',{bubbles:true}))"); time.sleep(.5); a.shot("n2-doorverwijs")
    s = a.js("return document.querySelector('.sam input').value"); print(s); assert "[[Mercurius]] → [[Mercurius (planeet)]], [[Mercurius]] → [[Mercurius (god)]]" in s and s.endswith("mens)")
    # stop switch: with a message after the first check
    a.db("select 1"); c = sqlite3.connect(DATA + "/wikimanitas.db"); c.execute("INSERT INTO setting VALUES('talk:http://127.0.0.1:8099/w/api.php:TestBot','700')"); c.commit(); c.close()
    http("GET", "http://127.0.0.1:8099/bericht"); a.click("Approve and publish"); a.text("Moderator wrote on your talk page (Stop even)"); a.shot("n3-noodrem"); assert a.edits() == []
    a.click("Read, continue"); a.text("Saving works again."); a.click("Approve and publish"); a.text("Astronomie: published.")
    t = a.edits()[0]["text"]; print(t)
    assert t == "De [[Mercurius (planeet)|Mercurius]] draait om de zon. De god [[Mercurius (god)|Mercurius]] is wiens naam hij draagt, zie [[Gent]]. Een definitief besluit.\n\n{{Infobox hemel\n| naam = Son\n| straal = 5 km\n}}\n[[Bestand:Nieuw.jpg|mini|Tekst]]\n\n[[Categorie:Hemel]]"
    # lists: dump, sort, compare, split
    import bz2
    d = DATA + "/nlwiki-test-pages-articles.xml.bz2"
    pag = "".join(f"<page><title>{t}</title><ns>0</ns><id>{i}</id><revision><id>1</id><text>{x}</text></revision></page>" for i, (t, x) in enumerate([("Zeeland", "Het telt momenteel 40 mooie winkels in totaal."), ("Aalst", "momenteel ja"), ("Mechelen", "momenteel ook"), ("Niets", "empty")], 50))
    open(d, "wb").write(bz2.compress(f"<mediawiki>{pag}</mediawiki>".encode()))
    a.click("New task"); a.fill("Source", "dump"); a.fill("Dump file", d); a.fill("Text contains", "momenteel"); a.click("Search dump"); a.text("4 pages read, 3 found, 3 new in the list"); a.shot("n4-lijst")
    follow = lambda: a.js("return [...document.querySelectorAll('.columns ul li')].map(x=>x.innerText)")
    assert follow() == ["Zeeland", "Aalst", "Mechelen"], follow()
    a.click("Sort alphabetically"); a.text("sorted alphabetically"); time.sleep(.5); assert follow() == ["Aalst", "Mechelen", "Zeeland"]
    a.click("Export list"); a.text(".txt"); a.read_export()
    a.fill("Pages per part", "2"); a.click("Split into tasks"); a.text("Divided over 2 tasks"); print(a.db("select t.name,p.title from page p join task t on t.id=p.task_id"))
    a.fill("One per line", "Astronomie"); a.click("Add"); a.text("3 pages in this task")
    first = str(a.db("select id from task order by id")[0][0]); a.fill("Other task", first); a.click("Compare"); a.text("1 pages compared, 2 removed from the list")
    # compare with a source: remove
    a.fill("Source", "category"); a.fill("Category", "Werk"); a.fill("What to do with", "keep"); a.click("Get"); a.text("5 pages compared, 1 removed")
    a.newtab("Outdated sentences"); a.js("[...document.querySelectorAll('button[aria-expanded]')].find(b=>b.innerText.trim()==='Database dump').click()"); a.fill("Dump file", d); a.click("Search dump"); a.text("1 new candidates"); a.click("Make proposals"); a.text("1 sentences assessed, 0 proposals")
    assert a.db("select status from item") == [("conflict",)] and http("GET", "http://127.0.0.1:8099/routes") == ["claude_code"]
    a.close()

def further():
    a = App(testmode=False)
    title = lambda: a.js("return document.querySelector('section h2').innerText")
    a.click("New task"); a.fill("One per line", "Linkpagina\nBrugge\nDamme"); a.click("Add"); a.text("3 pages in this task")
    a.click("2. Edits"); a.fill("Replace dead plain", True); a.click("Save"); a.text("Task saved."); a.click("3. Review"); a.click("Calculate proposals"); a.text("3 pages processed, 1 with")
    a.text("Redirects to a home or error page"); a.shot("v1-links")
    # a draft is kept after switching screens
    a.onkey("b"); a.wait("!!document.querySelector('textarea')", "bewerkveld"); t = a.js("return document.querySelector('textarea').value"); print(t)
    W = "https://web.archive.org/web/20090601120000/http://x/dood"
    assert t == f"Zie [{W} Titel 2009].<ref>[{W} http://127.0.0.1:8099/diep/pagina]</ref> En [http://127.0.0.1:8099/bron Goed]."
    a.fill("New text of the page", t + " Eigen zin."); a.click("Settings"); time.sleep(.4); a.tab("Linkpagina and 2 more"); a.text("Your earlier edits have been restored"); a.text("Draft."); a.shot("v2-concept")
    # a changed task does not throw away the draft
    a.click("2. Edits"); a.fill("What should the AI", "Maak de toon neutraal."); a.click("Save"); a.text("Task saved."); a.click("3. Review"); a.text("Your earlier edits have been restored")
    a.click("Approve and publish"); a.text("Linkpagina: published."); assert a.edits()[0]["text"].endswith("Eigen zin.")
    # revert
    a.wait("!!document.querySelector('option[value=published]')", "published pages"); a.fill("Show", "published"); a.click("Revert"); a.click("Yes, revert"); a.text("Linkpagina: reverted."); e = a.edits(); print(e[1]); assert e[1]["undo"] == "900" and e[1]["summary"].startswith("Eigen bewerking teruggedraaid: ")
    # reject with a reason, then the AI learns from it; limit per run
    a.db("select 1"); c = sqlite3.connect(DATA + "/wikimanitas.db"); d = json.loads(c.execute("select value from setting where key='all'").fetchone()[0]); d["max_tokens"] = 1; c.execute("update setting set value=? where key='all'", [json.dumps(d)]); c.commit(); c.close()
    a.click("Calculate proposals"); a.text("1 pages processed, 1 with changes. Your limit per round", timeout=60); a.fill("Reason for rejecting", "te kort door de bocht"); a.shot("v3-grens"); a.click("Reject"); a.text("Brugge: rejected.")
    a.click("Calculate proposals"); a.text("Damme"); a.text("neutrale formulering", timeout=60); p = http("GET", "http://127.0.0.1:8099/prompts"); print(p[-1]); assert "te kort door de bocht" in p[-1] and "te kort" not in p[0] and "Brugge is een stad" in p[-1]
    a.click("Approve and publish"); a.text("Damme: published.")
    a.click("Insight"); a.text("Right at once"); a.text("te kort door de bocht"); r = a.js("return [...document.querySelectorAll('tbody tr')].map(r=>r.innerText)"); print(r); a.shot("v4-inzicht")
    assert "AI instruction\t1\t0\t1\t0\t50%" in r and "Dead links\t0\t0\t0\t1\t0%" in r
    a.click("Settings"); a.click("AI"); a.text("Claude Code: "); a.js("[...document.querySelectorAll('legend')].find(l=>l.innerText==='AI usage').scrollIntoView()"); a.shot("v5-verbruik"); print(a.db("select route,input,output,cost from usage"))
    a.close()
    # sentences: draft, adjust and revert
    a = App(begin="Outdated sentences", testmode=False, ai_route="api", price_in=2, price_out=10)
    a.click("Search articles"); a.text("3 new candidates"); a.click("Make proposals"); a.text("3 sentences assessed"); a.text("$0,00")
    a.onkey("b"); a.fill("New sentence in wikitext", "De nieuwe versie stond gepland voor 2009."); time.sleep(.6); a.newtab("Bot edits"); a.tab("Outdated sentences"); a.text("Your earlier edits have been restored"); a.click("Approve and publish"); a.text("published.")
    assert "stond gepland voor 2009" in a.edits()[0]["text"]; assert a.db("select ai_new from item where status='published'") == [("De nieuwe versie was aangekondigd voor 2009.",)]
    a.wait("!!document.querySelector('option[value=published]')", "published pages"); a.fill("Show", "published"); a.click("Revert"); a.click("Yes, "); a.text("reverted."); a.click("Insight"); a.text("zal in [jaar]"); a.shot("v6-zinnen")
    a.close()

def keyboard():
    a = App(testmode=False)
    k = lambda key, code="", el="document.body", **m: (a.js("const e=" + el + ";e.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],code:arguments[1],bubbles:true,cancelable:true,...arguments[2]}))", key, code, m), time.sleep(.4))
    a.click("New task"); a.fill("One per line", "Leuven\nGent"); a.click("Add"); a.text("2 pages in this task"); a.shot("w1-lijst")
    # azerty: Alt+2 and Ctrl+3 give no digit there
    k("é", "Digit2", altKey=True); a.text("Find and replace"); a.click("Add rule"); a.fill("Find, rule 1", "definitif"); a.fill("Replace with, rule 1", "definitief")
    k("s", "KeyS", ctrlKey=True); a.text("Task saved."); k("F5"); a.text("2 pages processed, 2 with"); a.shot("w2-beoordelen")
    k("b"); a.wait("!!document.querySelector('textarea')", "bewerkveld"); k("g", el="document.querySelector('textarea')"); assert a.edits() == []
    k("Enter", el="document.querySelector('textarea')", ctrlKey=True); a.text("Leuven: published."); assert len(a.edits()) == 1
    k("F1"); a.text("Save task"); a.shot("w3-sneltoetsen"); k("Escape"); a.wait("!document.body.innerText.includes('Save task')", "hulp dicht")
    a.click('Settings'); a.fill("Single letters as shortcuts", False); a.click("Save"); a.text("Settings saved."); k("&", "Digit1", ctrlKey=True); a.text("Approve and publish")
    k("g"); k("a"); assert len(a.edits()) == 1 and a.db("select status from page where title='Gent'") == [("ready",)]
    a.close()

def problemlist():
    a = App(testmode=False)
    a.click("New task"); a.fill("Source", "problemlist"); a.fill("Wiki page with the list", "https://nl.wikipedia.org/wiki/Wikipedia:Werklijst"); a.fill("Only under", "toon"); a.click("Get list"); a.text("2 pages on the problem list, 2 new"); a.text("Brugge: klinkt als reclame"); a.shot("p1-lijst")
    a.fill("Only under", ""); a.click("Update list"); a.text("3 pages on the problem list, 1 new")
    a.click("2. Edits"); a.fill("What should the AI", "Los het probleem op."); a.click("Save"); a.text("Task saved."); a.click("3. Review"); a.click("Calculate proposals"); a.text("3 pages processed, 2 with", timeout=60); a.text("klinkt als reclame"); a.shot("p2-beoordelen")
    assert "klinkt als reclame" in http("GET", "http://127.0.0.1:8099/prompts")[0]
    a.click("Approve and publish"); a.text("Brugge: published."); a.click("1. List"); a.click("Remove from the list"); a.text("the proposal is ready"); a.click("3. Review")
    a.js("[...document.querySelectorAll('.row')].find(r=>r.innerText.includes('Werklijst')).click()"); a.text("Discard proposal"); a.shot("p3-afvinken"); a.click("Approve and publish"); a.text("Wikipedia:Werklijst: published.")
    e = a.edits()[-1]; print(e); assert e["text"] == "== Toon ==\n* [[Damme]] idem\n== Spelling ==\n* [[leuven]]: tikfout\n" and "van de lijst gehaald" in e["summary"]
    a.click("1. List"); a.click("Update list"); a.text("2 pages on the problem list, 0 new")
    a.close()

def memory():
    """Measures memory with one tab and with 25 tabs full of large pages."""
    def mb():
        n = 0
        for p in os.listdir("/proc"):
            try:
                c = open(f"/proc/{p}/comm").read()
                if p.isdigit() and ("WebKitWeb" in c or c.startswith("wikimanitas")) and "Driver" not in open(f"/proc/{p}/cmdline").read(): n += int(next(l for l in open(f"/proc/{p}/smaps_rollup") if l.startswith("Pss:")).split()[1])
            except Exception: pass
        return round(n / 1024)
    a = App(begin=None); time.sleep(2); print("start", mb(), "MB")
    for n in range(25):
        a.newtab("Edit a single page") if n else a.pick("Edit a single page")
        a.fill("Title or address", f"Groot {n}"); a.click("Open page"); a.wait("document.querySelector('textarea')?.value.length>150000", "text")
        if n in (0, 4, 9, 24): time.sleep(2); print(n + 1, "tabbladen", mb(), "MB")
    a.shot("g1-tabs"); a.close()

def editor():
    a = App(begin="Edit a single page", testmode=False)
    a.fill("Title or address", "Gent"); a.click("Open page"); a.wait("!!document.querySelector('textarea.mono')", "bewerkveld"); v = lambda: a.js("return document.querySelector('textarea.mono').value")
    a.js("window.dispatchEvent(new KeyboardEvent('keydown',{key:'f',ctrlKey:true,bubbles:true,cancelable:true}))"); a.wait("!!document.querySelector('[aria-label=\"Search in text\"]')", "zoekbalk")
    a.fill("Search in text", "STAD"); a.text("Found: 3"); a.fill("Replace in text with", "gemeente"); a.click("Next"); assert a.js("const t=document.querySelector('textarea.mono');return t.value.slice(t.selectionStart,t.selectionEnd)") == "stad"
    a.click("Replace"); assert v().count("gemeente") == 1, v(); a.click("Replace all"); a.text("Replaced 2 times."); assert "stad" not in v().lower()
    a.js("document.querySelector('textarea.mono').focus();document.execCommand('undo')"); time.sleep(.3); assert v().count("gemeente") == 1, v()
    a.click("Clean up markup"); a.text("Applied to your text"); assert "de de" not in v() and "== Kop ==" in v(); a.click("Repair dead links"); a.wait("document.querySelector('textarea.mono').value.includes('archiefurl')", "archieflink")
    print(a.js("return document.querySelector('.single .sam input').value")); a.shot("e1-editor")
    # Only cosmetic work: the button must apply that too.
    earlier = v(); a.fill("New text of the page", "{{Infobox plaats\n| locatie=\n| soort = Buurtschap\n| naam= Vriezelaar\n| web= \n|lat=51\n}}\nGent.")
    a.click("Clean up markup"); a.wait("document.querySelector('textarea.mono').value.includes('naam = Vriezelaar')", "spaties")
    assert v() == "{{Infobox plaats\n| locatie =\n| soort = Buurtschap\n| naam = Vriezelaar\n| web =\n| lat = 51\n}}\nGent.", v(); a.fill("New text of the page", earlier)
    a.fill("New text of the page", v() + "\nGent is netjes."); a.click("Ask AI"); a.fill("Message to the AI", "Maak neutraal."); a.click("Send"); a.wait("document.querySelectorAll('.edits > li').length === 1", "AI", timeout=60)
    assert "Gent is netjes." in v(), "nothing changes before you decide"; a.click("Apply"); a.wait("document.querySelector('textarea.mono').value.includes('Gent is een stad')", "applied")
    # An answer without an edit gets its own place, with lists and links.
    before = v(); a.fill("Message to the AI", "Wat ontbreekt er?"); a.click("Send"); a.wait("document.querySelectorAll('.answer li').length === 2", "answer", timeout=60)
    assert v() == before and "**" not in a.js("return document.querySelector('.answer').innerText") and "Voorzitter" not in a.js("return document.querySelector('.status').innerText")
    assert a.js("return document.querySelector('.answer .link').title") == "https://example.org/a_(b)"; a.shot("e2-antwoord"); 
    # The next question can refer to the earlier ones, also after switching tabs.
    a.newtab("Log"); a.tab("Gent"); a.wait("document.querySelectorAll('.turn').length === 2", "conversation kept"); a.fill("Message to the AI", "En het eerste punt?"); a.click("Send"); a.text("Dat ging over de voorzitter.")
    # Each edit is decided apart; Ctrl+Z takes back the decision, and the summary only names what was applied.
    a.fill("New text of the page", v() + "\nEerste zin. Tweede zin. Derde zin."); a.fill("Message to the AI", "Drie dingen."); a.click("Send"); a.wait("document.querySelectorAll('.turn:last-child .edits > li').length === 3", "three edits", timeout=60); a.shot("e2-keuze")
    edit = lambda n, what: (a.js("[...document.querySelectorAll('.turn:last-child .edits > li')[arguments[0]].querySelectorAll('button')].find(b=>b.innerText===arguments[1]).click()", n, what), time.sleep(.3))
    summ = lambda: a.js("return document.querySelector('.single .sam input').value")
    edit(0, "Apply"); edit(1, "Do not apply"); assert v().endswith("Zin een. Tweede zin. Derde zin."), v(); assert "eerste" in summ() and "drie zinnen" not in summ() and "tweede" not in summ(), summ()
    a.js("document.querySelector('textarea.mono').focus();document.execCommand('undo')"); time.sleep(.3); assert v().endswith("Eerste zin. Tweede zin. Derde zin.") and "eerste" not in summ(), summ()
    edit(0, "Apply"); edit(2, "Apply"); assert v().endswith("Zin een. Tweede zin. Zin drie."), v()
    a.tab("Log"); a.js("document.querySelector('.tab[data-active=true] .close').click()"); time.sleep(.4)
    assert "nagekeken door mens" in a.js("return document.querySelector('.single .sam input').value"); a.click("Difference"); a.text("New"); a.shot("e2-verschil"); assert a.edits() == []
    # Enter in the summary publishes, and then the article itself is shown.
    a.js("document.querySelector('.single .sam input').dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true}))"); a.text("Gent: published."); a.wait("!!document.querySelector('iframe[srcdoc]')", "article"); assert len(a.edits()) == 1
    a.newtab("Log"); a.text("View change"); a.fill("Type", "vandalism"); a.text("Nothing found."); a.fill("Type", ""); a.text("View change"); a.shot("e3-logboek"); a.click("Revert"); a.click("Yes, revert"); a.text("Gent: reverted."); a.text("Reverted")
    # close and reopen a tab, follow live
    k = lambda key, **m: (a.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true,cancelable:true,...arguments[1]}))", key, m), time.sleep(.4))
    k("w", ctrlKey=True); assert a.tabs() == ["Gent"]; k("T", ctrlKey=True, shiftKey=True); assert a.tabs() == ["Gent", "Log"], a.tabs()
    a.js("window.__liveMs=500"); a.newtab("Fighting vandalism"); a.fill("Follow live", True); a.text("Tram 1"); a.text("HAHA kaas"); time.sleep(1.2); assert a.js("return document.querySelectorAll('.risk').length") == 3
    a.fill("Follow live", False); a.js("const s=document.querySelector('.source');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"); a.click("Get changes"); a.text("1 changes fetched."); a.text("beste vervoermiddel")
    # the menu of a tab: duplicate, refresh, close
    menu = lambda n, what: (a.js("[...document.querySelectorAll('.tab')].find(x=>x.innerText.trim().startsWith(arguments[0])).dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:60,clientY:20}))", n), a.wait("!!document.querySelector('.menu')", "tab menu"), a.js("[...document.querySelectorAll('.menu button')].find(b=>b.innerText===arguments[0]).click()", what), time.sleep(.4))
    n = a.tabs(); menu("Log", "Duplicate"); assert a.tabs().count("Log") == 2 and len(a.tabs()) == len(n) + 1, a.tabs()
    menu("Log", "Refresh"); a.text("Reverted"); menu("Log", "Close"); assert a.tabs() == n, a.tabs()
    first = lambda: a.js("return document.querySelector('.tab[data-active=true]')?.previousElementSibling === null"); a.tab("Log"); [k("PageUp", ctrlKey=True, shiftKey=True) for _ in n]; assert first() and sorted(a.tabs()) == sorted(n), a.tabs(); n = a.tabs()
    menu("Log", "Tabs at the side"); a.wait("!!document.querySelector('aside .tab')", "tabs at the side"); assert a.tabs() == n, a.tabs(); a.shot("e3-tabs-side"); menu("Log", "Tabs at the top"); a.wait("!!document.querySelector('header .tab')", "tabs at the top")
    # clear old texts
    c = sqlite3.connect(DATA + "/wikimanitas.db"); c.execute("UPDATE page SET changed=datetime('now','-40 days')"); c.commit(); c.close()
    a.click("Settings"); a.click("Storage"); a.click("Delete old texts"); a.text("Texts of 1 pages cleared."); assert a.db("select old,updated,title from page") == [("", "", "Gent")]
    a.close()

def reverting():
    """Test text is kept, and reverting a whole task."""
    a = App(begin="Edit a single page", testmode=True)
    a.fill("Title or address", "Damme"); a.click("Open page"); a.fill("New text of the page", "Damme is klein."); a.fill("Edit summary", "korter"); a.click("Save (test)"); a.text("approved in test mode")
    a.js("document.querySelector('.tab .close').click()"); a.text("What do you want to do?"); a.pick("Edit a single page"); a.text("Unfinished"); a.click("Damme"); a.text("Damme is klein."); assert a.edits() == []
    a.click("Edit"); a.click("Start over"); a.click("Yes, discard my"); a.wait("document.querySelector('textarea')?.value==='Damme is netjes.'", "nieuwe versie")
    a.click("Settings"); a.click("Publish"); a.fill("Test mode", False); a.text("Settings saved.")
    a.newtab("Bot edits"); a.click("New task"); a.fill("One per line", "Brugge\nDamme"); a.click("Add"); a.click("2. Edits"); a.fill("Replace, per line", "Oud > Nieuw"); a.click("Add rule"); a.fill("Find, rule 1", "netjes"); a.fill("Replace with, rule 1", "fraai"); a.click("Save"); a.click("3. Review"); a.click("Calculate proposals"); a.text("2 pages processed, 2 with")
    a.click("Approve and publish"); a.text("Brugge: published."); a.click("Approve and publish"); a.text("Damme: published."); a.wait("!!document.querySelector('option[value=published]')", "published pages"); a.fill("Show", "published"); a.click("Revert everything (2)"); a.shot("t1-alles"); a.click("Yes: revert all 2"); a.text("2 of 2 edits reverted.")
    a.click("New task"); a.fill("Source", "special"); a.fill("List", "Lonelypages"); a.click("Get"); a.text("1 pages found, 1 new"); a.text("Weesje"); a.fill("Source", "watchlist"); a.click("Get"); a.text("2 pages found, 2 new"); a.shot("t2-bronnen")
    e = a.edits(); print([x.get("undo") for x in e]); assert [bool(x.get("undo")) for x in e] == [False, False, True, True]
    a.close()

def fresh_article():
    a = App(begin="New article", testmode=False, mainuser="Hoofd@x"); T = "[aria-label='Article text']"; v = lambda: a.js("return document.querySelector(arguments[0]).value", T)
    a.fill("What is it about", "testtram"); a.click("Start with AI chat"); a.text("Find reliable sources"); a.shot("z1-begin"); a.click("Find reliable sources"); a.text("Ik vond een jaarverslag.", timeout=60)
    a.click("Add as source"); a.text("Source 1 added."); a.text("Added"); a.fill("Message to the AI", "Schrijf een eerste versie."); a.click("Send"); a.text("AI proposal", timeout=60)
    for x in ["Numbers that are in none of the sources: 1887", "so no link: Nergenshuizen", "wrote its own footnotes", "an unknown source"]: a.text(x)
    a.shot("z2-voorstel"); a.click("Accept"); a.wait("document.querySelector(\"" + T + "\")?.value.length>50", "text"); t = v(); print(t)
    assert t.startswith("'''Testtram''' is een") and '<ref name="bron1">{{Citeer web |url=http://127.0.0.1:8099/bron |titel=Jaarverslag 2025 |bezochtdatum=' in t and '<ref name="bron1" />' in t and "invented" not in t and "[[Nergenshuizen" not in t and "{{Appendix" in t
    # write on, footnote at the cursor, and ask again
    a.click("Sources (1)"); a.js("const t=document.querySelector(arguments[0]);const i=t.value.indexOf(' Het present');t.focus();t.setSelectionRange(i,i)", T); a.click("Footnote"); a.wait("document.querySelector(\"" + T + "\").value.split('bron1').length-2===2", "tweede verwijzing")
    a.click("AI chat"); a.fill("Message to the AI", "Maak het korter."); a.click("Send"); a.text("vormt een", timeout=60); a.click("Decide later"); a.js("const t=document.querySelector(arguments[0]);t.value+='\\nMijn zin.';t.dispatchEvent(new Event('input',{bubbles:true}))", T); a.click("View proposal"); a.click("Accept"); a.text("my later changes are lost"); a.click("Do not accept"); a.wait("document.querySelector(\"" + T + "\")?.value.includes('Mijn zin.')", "eigen tekst")
    # add a translation
    a.click("Translation"); a.fill("Address or title of an", "https://en.wikipedia.org/wiki/Example_tram"); a.click("Start translation"); a.text("0 of 2 sections checked"); a.fill("Translation of History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd."); a.js("document.querySelectorAll('article input[type=checkbox]')[1].click()"); a.text("1 of 2 sections"); a.click("Put checked sections"); a.text("1 section added to the article."); t = v(); print(t)
    assert t.index("Geschiedenis") < t.index("{{Appendix") < t.index("Bronvermelding anderstalige Wikipedia|taal=en") and t.rstrip().endswith("[[Categorie:Tram]]") and "Mijn zin." in t
    a.shot("z3-samen"); a.click("Publish"); a.text("Gebruiker:Hoofd/Testtram: published."); e = a.edits()[-1]; print(e["summary"]); assert "[[:Categorie:Tram]]" in e["text"] and "deels vertaald vanaf [[:en:Example tram]]" in e["summary"] and "nog niet volledig nagekeken" in e["summary"]
    a.fill("Whole text checked", True); a.js("const s=document.querySelector('footer select');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"); time.sleep(.3); a.click("Publish"); a.wait("document.querySelector('[role=status]').innerText.startsWith('Testtram: published')", "article"); assert a.edits()[-1]["title"] == "Testtram" and ", volledig nagekeken" in a.edits()[-1]["summary"]
    a.close()

def data():
    """Template help, Wikidata and Quarry."""
    a = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x"); v = lambda: a.js("return document.querySelector('[aria-label=\"New text of the page\"]').value")
    a.fill("Title or address", "Gent"); a.click("Open page"); a.wait("!!document.querySelector('textarea')", "field"); a.js("const t=document.querySelector('textarea');t.focus();t.setSelectionRange(0,0)")
    a.click("Template"); a.fill("Template", "Infobox"); a.click("Infobox plaats"); a.text("Gegevens over een plaats"); a.text("required"); a.text("Still to fill in: Naam"); a.click("Suggestions from Wikidata"); a.click("inwonertal: 265.086 (1 januari 2024)"); a.click("land: België"); a.fill("naam", "Gent"); a.shot("q1-sjabloon")
    assert not a.js("return !!document.querySelector('[aria-label=burgemeester]')"); a.click("All 5 parameters"); a.wait("!!document.querySelector('[aria-label=burgemeester]')", "every"); a.click("Insert template"); t = v(); print(t[:90]); assert t.startswith("{{Infobox plaats\n| naam = Gent\n| land = België\n| inwoners = 265.086\n}}'''Gent")
    a.js("const t=document.querySelector('textarea');t.focus();t.setSelectionRange(25,25)"); a.click("Template"); a.wait("document.querySelector('[aria-label=naam]')?.value==='Gent'", "existing"); a.fill("naam", "Gent (stad)"); a.click("Update template"); assert "| naam = Gent (stad)\n| land = België" in v(), v()[:90]
    a.click("Wikidata"); a.text("inwonertal"); a.shot("q2-wikidata"); a.click("België"); assert "[[België]]" in v()
    # list from Wikidata, with its data in a template
    a.newtab("Bot edits"); a.click("New task"); a.fill("Source", "wikidata"); a.fill("Conditions or SPARQL", "P31=Q515; P18="); a.click("Get"); a.text("2 pages found, 2 new"); a.text("Damme (stad)")
    a.fill("Source", "quarry"); a.fill("Address or number", "99"); a.click("View result"); a.text("still running on Quarry")
    # an address in the wrong form moves to the right one
    a.fill("Source", "problemlist"); a.fill("Wiki page with the list", "https://quarry.wmcloud.org/query/1234"); a.wait("[...document.querySelectorAll('button')].some(b=>b.textContent==='View result')", "form for Quarry"); a.click("View result")
    a.text("Steden met weinig links"); a.text("This query is about dewiki"); a.text("days old"); a.text("%%quarry:aantal_links%%"); a.click("Get list"); a.text("2 pages on the problem list, 1 new"); a.text("Gent: aantal_links: 3; aantal_links: 8"); a.shot("q3-quarry")
    # another table without page_title only narrows the list
    a.fill("Table", "1"); a.fill("Column with the page", "artikelnaam"); a.fill("What to do with the results", "keep"); a.click("Get list"); a.text("1 pages compared, 2 removed from the list."); a.fill("Table", "0"); a.fill("What to do with the results", "add"); a.click("Get list"); a.text("2 pages on the problem list, 1 new")
    a.js("document.querySelector('details').open=true"); a.fill("Articles in the category", "Categorie:Plaats in België"); a.fill("Which articles", "short"); a.click("Make query"); a.text("filled in for nlwiki_p"); assert "p.page_len < 1500" in a.js("return document.querySelector('details textarea').value"); a.shot("q3b-query")
    # running it: Quarry's own window, filled in by the app; the page in the mock logs in and clicks as the user
    a.click("Run on Quarry"); a.text("Click \"Submit Query\" in Quarry's window"); assert not http("GET", "http://127.0.0.1:8099/quarry-log"), "the app may not run it itself"
    a.text("Query 77"); q = http("GET", "http://127.0.0.1:8099/quarry-log"); assert len(q) == 1 and q[0]["db"] == "nlwiki_p" and "p.page_len < 1500" in q[0]["text"], q; a.shot("q3c-run")
    a.fill("What to do with the results", "keep"); a.click("Get list"); a.text("1 pages compared, 1 removed from the list.")
    # someone else's query is not run; your own is run again
    a.js("document.querySelector('details').open=false"); a.fill("Address or number", "1234"); a.click("View result"); a.text("Steden met weinig links"); a.click("Run again on Quarry"); a.text("Submit Query"); a.wait("!document.body.innerText.includes('Submit Query')&&document.body.innerText.includes('Steden met weinig links')", "result after running again")
    q = http("GET", "http://127.0.0.1:8099/quarry-log"); assert len(q) == 2 and q[1]["id"] == 1234 and q[1]["text"] == "SELECT 1", q;
    a.fill("Address or number", "55"); a.click("View result"); a.text("Steden met weinig links"); a.click("Run again on Quarry"); a.text("belongs to someone else"); assert len(http("GET", "http://127.0.0.1:8099/quarry-log")) == 2; a.fill("Address or number", "1234"); a.click("View result"); a.text("Steden met weinig links")
    a.fill("What to do with the results", "add"); a.click("Get list"); a.text("2 pages on the problem list, 1 new")
    a.click("2. Edits"); a.click("Add template action"); a.fill("Template 1", "X"); a.fill("Parameter 1", "inwoners"); a.fill("Value 1", "%%wikidata:P1082%%"); a.fill("Text at the end", "Land: %%wikidata:P17%%, %%quarry:aantal_links%% links"); a.click("Save"); a.click("3. Review"); a.click("Calculate proposals"); a.text("2 pages processed, 1 with"); a.text("Land: [[België]], 3 links")
    # labels and descriptions
    a.newtab("Wikidata"); a.fill("Articles, one", "Gent\nDamme\nNergens"); a.click("Check on Wikidata"); a.text("3 pages checked: 2 without item, 0 without a Dutch label, 1 without a Dutch description."); a.click("AI description for 1"); a.text("1 descriptions suggested", timeout=60); a.shot("q4-labels"); a.click("Save"); a.text("Q100: saved on Wikidata.")
    e = a.edits()[-1]; print(e); assert e["baserevid"] == "1000" and e["summary"] and json.loads(e["data"]) == {"descriptions": {"nl": {"language": "nl", "value": "stad in Oost-Vlaanderen, België"}}}
    a.click("Find item"); a.click("Link"); a.text("Q200: saved"); assert json.loads(a.edits()[-1]["data"])["sitelinks"]["nlwiki"]["title"] == "Damme"
    a.newtab("Log"); a.text("Dutch description: stad"); n = len(a.edits())
    a.click("Revert"); a.click("Yes, revert"); a.text("reverted"); e = a.edits()[-1]; print(e); assert len(a.edits()) == n + 1 and e["action"] == "edit" and e["title"] in ("Q100", "Q200") and e["undo"] == "1001"; a.close()

def statements():
    """Infobox and Wikidata side by side, and adding a statement with a source."""
    a = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x"); v = lambda: a.js("return document.querySelector('[aria-label=\"New text of the page\"]').value")
    a.fill("Title or address", "Gent"); a.click("Open page"); a.wait("!!document.querySelector('textarea')", "field")
    a.js("""const t=document.querySelector('textarea');t.value="{{Infobox plaats\\n| naam = Gent\\n| land = [[België]]\\n| inwoners = 270.000<ref>{{Citeer web|url=https://bron.be/a|titel=Bron A}}</ref>\\n}}\\n"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))""")
    a.click("Wikidata"); a.text("Source: stad.gent"); a.text("1 januari 2024."); a.shot("u1-gegevens")
    a.click("Compare with the infobox"); a.text("Different"); a.text("Same: 1."); a.text("Only on Wikidata"); a.shot("u2-vergelijken")
    # from the article to Wikidata: first the warning, only then the second value
    n = len(a.edits()); a.click("Add to Wikidata"); a.text("Add statement to Q100"); a.text("https://bron.be/a"); a.fill("Valid on", "1 januari 2025"); a.shot("u3-uitspraak")
    a.js("[...document.querySelectorAll('.statement button')].find(b=>b.innerText.trim()==='Add to Wikidata').click()"); a.text("There is already another value: 265086 (2024-01-01)"); assert len(a.edits()) == n; a.shot("u4-botst")
    a.js("document.querySelector('.statement input[type=checkbox]').click()"); a.click("Add anyway"); a.text("Q100: saved on Wikidata."); e = a.edits()[-1]; old, c = json.loads(e["data"])["claims"]; assert old["id"] == "Q100$1" and old["rank"] == "normal" and old["references"] and c["rank"] == "preferred"
    assert c["mainsnak"]["datavalue"]["value"] == {"amount": "+270000", "unit": "1"} and c["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] == "+2025-01-01T00:00:00Z" and c["references"][0]["snaks"]["P854"][0]["datavalue"]["value"] == "https://bron.be/a"
    a.text("Same: 2.")
    # from Wikidata to the article
    a.js("[...document.querySelectorAll('tr')].find(r=>r.innerText.startsWith('burgemeester')).querySelector('button').click()"); a.wait("document.querySelector('[aria-label=\"New text of the page\"]').value.includes('burgemeester = Mathias')", "accepted"); print(v()[:220]); assert "Bron A" in v()
    # from the list straight to the comparison
    a.newtab("Wikidata"); a.fill("Articles, one", "Brugge\nGent"); a.click("Check on Wikidata"); a.click("Compare infobox"); a.text("Same: 3."); a.shot("u6-uit-lijst"); a.click("Wikidata")
    # new item: not possible without saying what it is
    n = len(a.edits())
    a.newtab("Wikidata"); a.fill("Articles, one", "Damme"); a.click("Check on Wikidata"); a.click("Find item"); a.text("The new item is a")
    assert a.js("return [...document.querySelectorAll('button')].find(b=>b.innerText.trim().startsWith('Create new item')).disabled")
    a.fill("The new item is a", "human"); a.click("human"); a.shot("u5-nieuw-item"); a.click("Create new item"); a.click("Create new item"); assert len(a.edits()) == n, "a double click makes nothing"; a.click("Yes, does not exist"); a.text("Q300: new item"); d = json.loads(a.edits()[-1]["data"]); print(d); assert d["claims"][0]["mainsnak"]["datavalue"]["value"]["id"] == "Q5"
    a.newtab("Log"); a.text("new item for Damme"); a.close()

def new_page():
    a = App(begin="Edit a single page", testmode=False, mainuser="Hoofd@x")
    a.fill("Title or address", "gloednieuw onderwerp"); a.click("Open page"); a.text("gloednieuw onderwerp does not exist yet."); a.text("Start new article"); a.fill("Title or address", "Wikipedia:gloednieuw onderwerp"); a.click("Open page"); a.click("Create new page"); a.wait("!!document.querySelector('textarea')", "bewerkveld")
    a.fill("New text of the page", "'''Iets''' is iets."); a.fill("Edit summary", "nieuw artikel"); a.click("Publish"); a.text("Wikipedia:gloednieuw onderwerp: published."); e = a.edits(); print(e); assert e == [{"title": "Wikipedia:gloednieuw onderwerp", "text": "'''Iets''' is iets.", "summary": "nieuw artikel"}]
    a.click("Revert"); a.click("Yes, "); a.text("you cannot revert a new page"); a.click("Edit latest version"); a.wait("document.querySelector('textarea')?.value.includes('is iets')", "bestaat nu")
    a.fill("New text of the page", "'''Iets''' is meer."); a.fill("Edit summary", "beter"); a.click("Publish"); a.wait("document.querySelector('[role=status]').innerText.includes('published')", "tweede"); assert a.edits()[-1]["pageid"] == "501"
    a.close()

def translating():
    a = App(begin="New article", testmode=False, mainuser="Hoofd@x"); a.click("Separate translations"); a.text("Translate article")
    a.js("[...document.querySelectorAll('.tab')].find(x=>x.innerText.trim().startsWith('New article')).querySelector('.close').click()"); time.sleep(.3)
    a.fill("Address or title", "https://en.wikipedia.org/wiki/Example_tram"); a.click("Get source"); a.text("0 of 2 sections checked"); a.text("AI draft for 2 empty sections")
    b = a.js("return document.querySelector('[aria-label=\"Source of Introduction\"]').value"); print(b); assert "[[Tram|tram]] in [[Gent|Ghent]]" in b and "{{Citeer web |achternaam=Doe" in b and "bezochtdatum=2009-05-03" in b and "Local.png" not in b
    a.js("document.querySelector('details').open=true"); a.text("Nowhere"); a.text("Weird"); a.shot("x1-bron")
    a.click("AI draft for 2"); a.text("2 sections translated", timeout=60); a.text("Numbers from the source that are missing: 1972"); a.text("Numbers that are not in the source: 1973"); a.text("Links that are not in the source were removed: Nergens"); a.text("They are at the bottom of this section"); a.shot("x2-ontwerp")
    v = lambda k: a.js("return document.querySelector('[aria-label=\"Translation of " + k + "\"]').value"); t = v("Introduction"); print(t, "|", v("History")); assert "1950.<ref>{{Citeer web" in t and "bij Nergens." in t
    # in the sandbox it may be unfinished
    a.fill("Title on Dutch", "Voorbeeldtram (Gent)"); a.click("Publish"); a.text("Gebruiker:Hoofd/Voorbeeldtram (Gent): published."); e = a.edits()[0]; print(e)
    assert "[[:Categorie:Tram]]" in e["text"] and "{{Bronvermelding anderstalige Wikipedia|taal=en|titel=Example tram|oldid=4242|datum=" in e["text"] and "nog niet volledig nagekeken" in e["summary"] and "[[:en:Example tram]]" in e["summary"]
    assert a.js("return [...document.querySelectorAll('footer option')][1].disabled")
    a.fill("Translation of History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd."); time.sleep(.6); a.js("[...document.querySelectorAll('article input[type=checkbox]')].forEach(x=>x.click())"); a.text("2 of 2 sections checked"); time.sleep(.6)
    # is kept across tabs
    a.newtab("Log"); a.text("Vertaald vanaf"); a.tab("Voorbeeldtram"); a.text("2 of 2 sections checked")
    a.fill("Publish as", "false") if False else a.js("const s=document.querySelector('footer select');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"); time.sleep(.3); a.click("Publish"); a.wait("document.querySelector('[role=status]').innerText.includes('Voorbeeldtram (Gent): published.')&&!document.querySelector('[role=status]').innerText.includes('User')", "article"); a.shot("x3-geplaatst"); a.text("Link on Wikidata")
    e = a.edits()[-1]; print(e); assert e["title"] == "Voorbeeldtram (Gent)" and "\n[[Categorie:Tram]]" in e["text"] and "volledig nagekeken" in e["summary"] and "1972" in e["text"]
    a.close()

def docshots():
    """Screenshots for the README: SHOTS=folder python3 test/e2e.py docshots"""
    a = App(begin=None, testmode=False, mainuser="Hoofd@x")
    k, v, t = a.click, a.fill, a.text
    real = lambda name: (a.js("document.querySelectorAll('option').forEach(o=>{if(o.textContent==='127.0.0.1')o.textContent='nl.wikipedia.org'})"), a.shot(name))
    a.text("What do you want to do?"); real("start")
    a.pick("Fighting vandalism"); a.text("HAHA kaas"); a.shot("vandalism")
    a.newtab("Edit a single page"); v("Title or address", "Gent"); k("Open page"); a.wait("!!document.querySelector('textarea')", "field")
    a.js("""const t=document.querySelector('textarea');t.value="{{Infobox plaats\\n| naam = Gent\\n| land = [[België]]\\n| inwoners = 270.000<ref>{{Citeer web|url=https://voorbeeld.be/a|titel=Bevolkingscijfers}}</ref>\\n}}\\n"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))""")
    k("Wikidata"); a.text("stad.gent"); k("Compare with the infobox"); t("Different"); a.shot("wikidata")
    a.newtab("Bot edits"); k("New task"); v("One per line, also as [[link]] or URL", "Leuven\nGent"); k("Add"); time.sleep(.5); a.click("2. Edits"); k("Add rule")
    a.fill("Find, rule 1", "definitif"); a.fill("Replace with, rule 1", "definitief")
    a.click("3. Review"); k("Calculate proposals"); a.wait("document.body.innerText.includes('definitief')", "proposal"); a.shot("review"); a.close()

def languages():
    """Every language starts, changes its writing direction, and leaves no Dutch text on the English screens."""
    a = App(begin=None); a.text("What do you want to do?"); a.shot("80-engels")
    remnants = {}
    for b in ["Bot edits", "Fighting vandalism", "Link maintenance", "Edit a single page", "Assess and improve articles", "New article", "Wikidata", "Outdated sentences", "Log"]:
        a.newtab(b); time.sleep(.8)
        t = a.js("return document.querySelector('main, section')?.parentElement.innerText ?? ''")
        r = [z for z in t.split("\n") if __import__('re').search(r"\b(het|een|niet|geen|naar|voor|wordt|pagina's|deze|nog)\b", z)]
        if r: remnants[b] = r
    print("Dutch remnants:", remnants); assert not remnants
    a.newtab("Bot edits"); a.click("New task"); a.text("Get pages"); a.fill("Category", "Werk"); a.click("Get"); a.text("5 pages found, 5 new in the list."); a.shot("81-engels-lijst")
    a.newtab("Bot edits")
    a.js("document.querySelector('.plus').click()"); time.sleep(.4)
    for k, sentence in [("ar", "ماذا تريد أن تفعل؟"), ("zh", "你想做什么？"), ("hi", "आप क्या करना चाहते हैं?"), ("es", "¿Qué quieres hacer?"), ("fr", "Que voulez-vous faire ?"), ("bn", "আপনি কী করতে চান?"), ("pt", "O que quer fazer?"), ("id", "Apa yang ingin Anda lakukan?"), ("ur", "آپ کیا کرنا چاہتے ہیں؟"), ("nl", "Wat wil je doen?")]:
        a.js("const e=document.querySelector('header select');e.value=arguments[0];e.dispatchEvent(new Event('change',{bubbles:true}))", k)
        a.text(sentence); assert k == 'en' or 'Bot edits' not in a.tabs(), a.tabs(); a.shot("82-" + k)
        assert a.js("return document.documentElement.dir") == ("rtl" if k in ("ar", "ur") else "ltr"), k
        assert a.js("return document.documentElement.scrollWidth<=innerWidth"), "too wide in " + k
    a.close()

def ailanguage():
    """The AI is told the interface language for its explanation, and nothing extra for Dutch."""
    for language, button, topic, sentence in [("en", "Start with AI chat", "What is it about?", "Write these fields in English"), ("nl", "Beginnen met AI-chat", "Waarover gaat het", None)]:
        a = App(begin="New article" if language == "en" else "Nieuw artikel", language=language)
        a.fill(topic, "testtram"); a.click(button); a.shot("85-chat-" + language); a.fill("Message to the AI" if language == "en" else "Bericht aan de AI", "Zoek bronnen"); a.click("Send" if language == "en" else "Versturen"); a.text("Ik vond een jaarverslag.", timeout=60)
        s = " ".join(http("GET", "http://127.0.0.1:8099/systeem")); assert (sentence in s) if sentence else "The editor reads" not in s; a.close()

def sentences_all():
    sentences("a-claude", False, "3 sentences assessed, 2 proposals")
    r, h = sentences("b-terugval", True, "the rest went through the API", fallback_api=True); assert r.count("claude_code") == 1 and {x[1] for x in h} == {"Anthropic API"}
    r, h = sentences("c-limiet", True, "The Claude Code limit has been reached"); assert "api" not in r and {x[0] for x in h} == {"candidate"}
    r, h = sentences("d-api", False, "3 sentences assessed", ai_route="api"); assert "claude_code" not in r

def righttoleft():
    a = App(begin=None, language="ar", testmode=False); a.text("ماذا تريد أن تفعل؟")
    a.newtab("مقالة جديدة"); time.sleep(.6); a.shot("83-arabisch-artikel")
    a.newtab("تعديل صفحة واحدة"); time.sleep(.6); a.fill("عنوان أو رابط", "Gent"); a.click("فتح"); a.wait("!!document.querySelector('textarea.mono')", "wikitext")
    assert a.js("return getComputedStyle(document.querySelector('textarea.mono')).direction") == "ltr"
    a.shot("84-arabisch-pagina"); a.close()

def other_wikis():
    """One wiki per tab. The simulated wikis have the same titles, page numbers and revisions, so every mix-up shows."""
    a = App(begin=None, testmode=False, mainuser="Hoofd@x"); W = "Wiki for this tab"; ed = lambda: a.edits()[-1]
    status = lambda t: a.wait("document.querySelector('[role=status]').innerText.includes(%s)" % json.dumps(t), t)
    empty = lambda: a.js("document.querySelector('.plus').click()") or time.sleep(.4)
    a.text("What do you want to do?"); a.fill(W, "+"); a.fill("Language code or address", "https://en.wikipedia.org.kwaad.com/"); a.click("Add"); a.text("This is not a Wikimedia wiki"); a.fill("Language code or address", "en"); a.shot("m0-toevoegen"); a.click("Add")
    a.wait("document.querySelector('.wiki select')?.value==='en.wikipedia.org'", "en gekozen"); a.text("Only on"); a.text(": en.wikipedia.org"); a.shot("m1-start-en")
    assert a.js("return [...document.querySelectorAll('section li button')].filter(b=>b.disabled).length") == 4
    # task on enwiki
    a.pick("Bot edits"); a.click("New task"); a.fill("Category", "category:Work"); a.click("Get"); a.text("1 pages found, 1 new")
    a.click("2. Edits"); a.text("Corrections for Dutch text and templates are not listed here"); assert "DEFAULTSORT" not in a.js("return document.body.innerText")
    a.click("Add rule"); a.fill("Find, rule 1", "teh"); a.fill("Replace with, rule 1", "the"); a.fill("Add, one per line", "New"); a.click("Save"); a.shot("m2-regels")
    a.text("Task saved."); a.click("3. Review"); a.click("Calculate proposals"); a.wait("document.querySelector('.tab[data-active=true] .wiki')?.innerText==='en'", "merk en"); a.text("Approve and publish", timeout=40); a.shot("m3-voorstel")
    a.click("Approve and publish"); a.text("Your bot is not approved on en.wikipedia.org"); assert a.edits() == []
    a.click("Settings"); a.click("Publish"); a.text("Other wikis"); a.fill("Bot is approved on en.wikipedia.org", True); a.shot("m4-instellingen"); a.click("Save"); a.text("Settings saved."); a.tab("Category: ")
    a.click("Approve and publish"); a.text("Gent: published."); e = ed(); print(e)
    assert e["wiki"] == "en.wikipedia.org" and "is the city. [[File:teh.jpg|thumb|x]]" in e["text"] and e["text"].rstrip().endswith("[[Category:Old]]\n[[Category:New]]") and e["summary"] == "teh → the; category New added", e
    # dezelfde titel los bewerkt op twee wiki's
    T = "document.querySelector('textarea.mono')?.value"
    a.newtab("Edit a single page"); a.fill("Title or address", "Gent"); assert "en.wikipedia.org" not in a.js("return document.querySelector('header .mode').innerText")
    a.click("Open page"); a.wait(T + "?.includes('is een stad')", "nl-tekst"); a.fill("New text of the page", "NL-tekst"); a.fill("Edit summary", "x"); a.click("Publish"); status("published")
    assert "wiki" not in ed() and ed()["text"] == "NL-tekst", ed()
    empty(); assert a.js("return document.querySelector('.wiki select').value") == "", "een nieuw tabblad begint op de standaardwiki"
    a.fill(W, "en.wikipedia.org"); a.pick("Edit a single page"); a.fill("Title or address", "https://fr.wikipedia.org/wiki/Gent"); a.click("Open page"); a.text("This address belongs to fr.wikipedia.org")
    a.fill("Title or address", "Gent"); a.click("Open page"); a.wait(T + "?.includes('Ghent')", "en-tekst"); a.shot("m5-pagina-en"); assert "Repair dead links" not in a.js("return document.body.innerText")
    a.fill("New text of the page", "EN-text"); a.fill("Edit summary", "y"); a.click("Publish"); status("published")
    assert ed()["wiki"] == "en.wikipedia.org" and ed()["text"] == "EN-text" and "bot" not in ed(), ed()
    # vandalisme op twee wiki's, met dezelfde revisienummers
    empty(); a.fill(W, "+"); a.fill("Language code or address", "fr"); a.click("Add"); a.wait("document.querySelector('.wiki select')?.value==='fr.wikipedia.org'", "fr"); a.pick("Fighting vandalism"); a.text("Tram 1")
    a.wait("document.querySelector('.sam input')?.value==='Annulation de la modification 3103 de ~2026-77'", "Franse samenvatting"); a.shot("m6-vandalisme-fr"); a.click("Revert"); a.text("Tram 1: reverted.")
    assert ed()["wiki"] == "fr.wikipedia.org" and ed()["undo"] == "3103", ed()
    a.click("Write message"); assert a.js("return document.querySelector('.message input').value") == "Your edit to Tram 1"; a.click("Do not send")
    a.newtab("Fighting vandalism"); a.text("Tram 1"); a.wait("document.querySelector('.sam input')?.value.startsWith('Wijziging door')", "op nlwiki staat revisie 3103 er nog")
    # log and restart
    a.newtab("Log"); a.text("fr.wikipedia.org"); a.shot("m7-logboek"); assert [r[0] for r in a.db("SELECT DISTINCT wiki FROM task ORDER BY 1")] == ["127.0.0.1", "en.wikipedia.org"]
    marker = lambda: a.js("return [...document.querySelectorAll('.tab .wiki')].map(b=>b.innerText.trim())")
    m = marker(); assert m == ["en", "en", "fr"], m
    time.sleep(.6); http("DELETE", a.u); time.sleep(1); a.start(); a.text("What do you want to do?"); a.wait("document.querySelectorAll('.tab .wiki').length===3", "tabbladen houden hun wiki"); a.close()

def reviewing():
    """Find points in a list of articles, bring in the AI and solve them in the editor."""
    a = App(begin="Assess and improve", testmode=False, mainuser="Hoofd@x"); ed = lambda: a.edits()[-1]
    a.fill("Add from a category", "Werk"); a.click("Add"); a.text("5 titles added."); a.fill("Articles, one title per line", a.js("return document.querySelector('textarea').value") + "\nVoorbeeldtram\nBestaat niet"); a.click("Check"); a.text("7 articles checked.", timeout=40)
    choose = lambda t: a.js("[...document.querySelectorAll('nav .rowbutton')].find(b=>b.innerText.startsWith(arguments[0])).click()", t) or time.sleep(.3)
    choose("Omleiding"); a.text("Redirect"); choose("Voorbeeldtram"); a.text("This sentence seems outdated, because of \"momenteel\"."); choose("Brugge"); a.text("There is no image in it.")
    a.click("Have the AI check it too"); a.text("1 points were left out", timeout=60); a.text("Netjes is een waardeoordeel."); assert "Verzonnen punt" not in a.js("return document.body.innerText"); a.shot("o1-punten")
    a.click("Improve"); a.wait("!!document.querySelector('aside') && !!document.querySelector('textarea.mono')", "editor met werkpunten"); a.text("Still open: ")
    a.click("Show"); assert a.js("const t=document.querySelector('textarea.mono');return t.value.slice(t.selectionStart,t.selectionEnd)") == "Brugge is netjes."
    a.click("AI suggestion"); a.wait("document.querySelectorAll('.edits > li').length === 1", "proposal", timeout=60); a.click("Apply"); a.wait("document.querySelector('textarea.mono').value.includes('Brugge is een stad.')", "voorstel in de tekst"); a.shot("o2-editor")
    p = http("GET", "http://127.0.0.1:8099/prompts")[-1]; assert "Only change this part" in p and "Brugge is netjes." in p; assert a.edits() == [], "niets opgeslagen zonder goedkeuring"
    n = a.js("return [...document.querySelectorAll('aside li')].length"); a.js("document.querySelector('aside .checkrow input').click()"); a.text(f"Still open: {n - 1}")
    a.click("AI suggestion"); a.text("This passage is no longer like this in your text."); a.js("[...document.querySelectorAll('aside button')].find(b=>b.innerText==='Template').click()"); a.text("Show parameters")
    a.click("Publish"); a.wait("document.querySelector('[role=status]').innerText.includes('published')", "published"); print(ed()); assert "Brugge is een stad." in ed()["text"] and "nagekeken door mens" in ed()["summary"]
    a.tab("Assess articles"); choose("Gent"); a.fill("Also look for dead links", True); a.click("Check again"); a.text("Dead links with an archived version: 1.", timeout=40); choose("Brugge"); a.tab("Brugge")
    # points stay with the tab and survive a restart
    time.sleep(.6); http("DELETE", a.u); time.sleep(1); a.start(); a.text("What do you want to do?"); a.tab("Brugge"); a.text(f"Still open: {n - 1}"); a.tab("Assess articles"); a.text("Netjes is een waardeoordeel.")
    a.close()

def welcome():
    """The welcome screens: language, account, AI model and test mode; then switching accounts and mode from the header."""
    a = App(begin=None, user="", welcomed=False, language=""); a.wait("document.querySelectorAll('.languages button').length===11", "languages"); a.shot("w1-language"); a.click("Nederlands"); a.text("Stap 2 van 4")
    a.click("Vorige"); a.click("English"); a.text("Log in to Wikipedia"); a.shot("w2-account")
    a.fill("Username", "Jan"); a.fill("App password", "secret"); a.click("Log in"); a.text("Use a bot password")
    a.fill("Username", "Jan@app"); a.fill("App password", "fout"); a.click("Log in"); a.text("Login failed")
    a.fill("App password", "secret"); a.click("Log in"); a.text("Logged in"); a.click("Next")
    a.fill("Model", "claude-opus-5-6"); a.shot("w3-ai"); a.click("Next"); a.text("Try first or publish"); a.shot("w4-mode"); a.click("Get started"); a.text("What do you want to do?")
    s = lambda: json.loads(a.db("select value from setting where key='all'")[0][0]); i = s(); print(i)
    assert (i["language"], i["model"], i["price_in"], i["testmode"], i["user"], i["mainuser"]) == ("en", "claude-opus-5-6", 4, True, "Jan@app", "Jan@app")
    a.click("Jan"); a.click("Add another account"); a.fill("Username", "JanBot@app"); a.fill("App password", "secret"); a.click("Log in"); a.text("JanBot@app"); a.shot("w5-accounts")
    i = s(); assert (i["user"], i["mainuser"]) == ("JanBot@app", "Jan@app")
    a.click("Close"); a.click("Test mode"); a.click("Start publishing"); a.text("Publishing on"); assert s()["testmode"] is False
    a.pick("Bot edits"); a.wait("document.querySelector('.account').innerText==='JanBot'", "bot account in the header"); a.close()

def sections():
    """Settings: a change survives another section, and a wrong value opens its own section."""
    a = App(begin=None); a.click("Settings"); a.text("App language"); a.fill("Single letters as shortcuts", False)
    a.click("Publish"); a.text("Minimum number of seconds"); a.fill("Minimum number of seconds", "999"); a.click("Storage"); a.click("Save"); a.text("Minimum number of seconds")
    pause = lambda: json.loads(a.db("select value from setting where key='all'")[0][0]); assert pause()["pause"] == 0
    a.fill("Minimum number of seconds", "7"); a.click("Storage"); a.click("Save"); a.text("Settings saved."); i = pause(); assert (i["pause"], i["letters"]) == (7, False); a.shot("s1-sections"); a.close()

def recover():
    """Mistakes can be put right: an emptied list, a revert, and settings that were not saved yet."""
    a = App(testmode=False); a.click("New task"); a.fill("One per line", "Brugge\nDamme"); a.click("Add"); a.text("2 pages in this task")
    a.click("Empty the list"); a.text("0 pages in this task"); a.click("Put back removed pages (2)"); a.text("2 pages put back in the list."); a.text("2 pages in this task")
    a.click("2. Edits"); a.click("Remove"); a.click("Remove"); assert a.db("select count(*) from task")[0][0] == 1; a.click("Cancel")
    a.click("Settings"); a.fill("Single letters as shortcuts", False); a.text("Not saved yet."); a.tab("Brugge and 1 more"); a.tab("Settings"); a.text("Not saved yet."); a.click("Discard"); assert "Not saved yet." not in a.js("return document.body.innerText")
    a.newtab("Fighting vandalism"); a.text("HAHA kaas"); a.click("Revert"); a.text("Tram 1: reverted."); a.click("Undo"); a.text("Tram 1: your revert has been undone.")
    e = a.edits(); assert len(e) == 2 and e[1]["undo"] != "3103" and "undoafter" not in e[1], e
    assert a.db("select decision from vandal where rev=3103") == [("undone",)]
    who = a.js("return document.querySelector('.row[aria-current=true] .muted').innerText"); n = a.js("return document.querySelectorAll('.row').length"); a.click("Thank"); a.click("Thank"); assert len(a.edits()) == 2
    a.click("Yes, thank"); a.text(who + " has been thanked."); assert "thank" in a.edits()[-1] and a.js("return document.querySelectorAll('.row').length") == n - 1; a.close()

def testmode():
    """A tested revert leaves the edit in the list, and an approved test text can be changed and approved again."""
    a = App(begin="Fighting vandalism", testmode=True); a.click("Get changes"); a.text("HAHA kaas"); n = "return document.querySelectorAll('.row').length"; k = a.js(n)
    a.click("Revert (test)"); a.text("nothing was reverted"); assert a.js(n) == k and "an explanation?" not in a.js("return document.body.innerText")
    a.newtab("Edit a single page"); a.fill("Title or address", "Damme"); a.click("Open page"); a.fill("New text of the page", "Een."); a.fill("Edit summary", "korter"); a.click("Save (test)"); a.text("approved in test mode")
    a.click("Edit"); a.fill("New text of the page", "Twee."); a.click("Save (test)"); time.sleep(1); assert a.db("select updated,status from page") == [("Twee.", "trial")] and a.edits() == []; a.close()

def outdated():
    """Somebody was faster: the screen says what happened and offers the next step."""
    a = App(begin="Fighting vandalism", testmode=False); a.text("HAHA kaas"); a.wait("document.querySelector('iframe')?.srcdoc.includes('Voorbeeld van')", "preview below the difference"); http("GET", "http://127.0.0.1:8099/bewerk_tram"); a.click("Revert")
    a.text("Snelle edited this page after this change"); a.text("Compare with before"); a.shot("u1-edited"); a.wait("[...document.querySelectorAll('footer button')].some(b=>b.innerText==='All right')", "still to judge"); a.click("View newest change"); a.text("Meer."); assert a.js("return document.querySelector('.row[aria-current=true] .muted').innerText") == "Snelle" and a.edits() == []
    http("GET", "http://127.0.0.1:8099/herstel_tram"); a.js("const r=[...document.querySelectorAll('.row')];r.find(x=>x.ariaCurrent!=='true').click()"); time.sleep(.5); a.js("[...document.querySelectorAll('.row')].find(x=>x.innerText.includes('Tram 1')).click()")
    a.text("edited this page after this change"); a.close()
    a = App(begin="Fighting vandalism", testmode=False); a.text("HAHA kaas"); http("GET", "http://127.0.0.1:8099/herstel_tram"); a.click("Revert"); a.text("Snelle put the page back as it was"); a.shot("u2-undone"); n = a.js("return document.querySelectorAll('.row').length")
    a.click("Remove from list"); assert a.js("return document.querySelectorAll('.row').length") == n - 1; a.close()

def dark():
    """Screens with a dark system theme and in a narrow window."""
    env["GTK_THEME"] = "Adwaita:dark"
    a = App(begin=None, user=""); a.text("No Wikipedia account has been"); a.shot("d1-start"); a.pick("Fighting vandalism"); a.text("HAHA kaas"); a.shot("d2-vandalisme")
    a.newtab("Edit a single page"); a.fill("Title or address", "Gent"); a.click("Open page"); a.wait("!!document.querySelector('textarea')", "field"); a.shot("d3-editor")
    a.click("Settings"); a.click("Accounts"); a.text("By hand: fighting"); a.shot("d5-inst")
    http("POST", a.u + "/window/rect", {"width": 760, "height": 560}); time.sleep(.6); a.tab("Vandalism"); a.text("HAHA"); a.shot("d4-smal"); a.close(); del env["GTK_THEME"]

def updates():
    """Tells about a newer version once a day, and not at all when that is switched off."""
    a = App(begin=None); a.text("What do you want to do?"); time.sleep(1); assert "is available" not in a.js("return document.body.innerText")
    http("GET", "http://127.0.0.1:8099/new_release"); a.click("Settings"); a.click("About WikiManitas"); a.text("Version "); a.click("Check now"); a.text("Version 9.9.9 is available."); a.shot("y1-about")
    a.newtab("Log"); a.js("document.querySelector('.plus').click()"); a.text("Version 9.9.9 of WikiManitas is available."); a.shot("y2-start"); a.close()
    a = App(begin=None, updates=False); a.text("What do you want to do?"); http("GET", "http://127.0.0.1:8099/new_release"); a.newtab("Log"); a.js("document.querySelector('.plus').click()"); time.sleep(1); assert "is available" not in a.js("return document.body.innerText"); a.close()

def screens():
    a = App(begin=None, testmode=False, mainuser="Hoofd@x"); a.text("What do you want to do?"); a.shot("s1-start")
    a.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'é',code:'Digit2',bubbles:true}))")
    a.text("3 changes fetched."); a.text("These are 2 consecutive changes by ~2026-77"); a.text("HAHA kaas")
    assert a.js("return [...document.querySelectorAll('.risk')].map(x=>x.innerText)") == ["97%", "71%", "8%"]
    a.click("Let AI look at 2"); a.text("2 changes assessed", timeout=60); a.text("Vandalism according to the AI."); a.shot("s2-vandalisme")
    a.click("Other changes by"); a.text("Fietspad"); a.text("reverted. grapje")
    a.onkey("t"); a.text("Tram 1: reverted."); e = a.edits(); print(e); assert e[0]["undo"] == "3103" and e[0]["undoafter"] == "3101" and "~2026-77" in e[0]["summary"]
    a.text("Nieuweling, edits: 3"); a.text("beste vervoermiddel"); a.click("Revert"); a.text("Give Nieuweling an explanation?"); a.click("Write message"); a.shot("s3-bericht")
    a.click("Post on talk page"); a.text("Message posted"); e = a.edits()[-1]; print(e); assert e["title"] == "User talk:Nieuweling" and e["text"].endswith("artikel. ~~~~")
    # tabs: the list stays after switching
    a.newtab("Edit a single page"); a.fill("Title or address", "https://nl.wikipedia.org/wiki/Leuven"); a.click("Open page"); a.wait("!!document.querySelector('textarea')", "bewerkveld")
    a.fill("New text of the page", "Leuven is een stad in Vlaams-Brabant."); n = len(a.edits()); a.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'s',ctrlKey:true,bubbles:true,cancelable:true}))"); a.text("Nothing has been published."); assert len(a.edits()) == n and a.db("select 1 from page where draft like '%Vlaams-Brabant%'"); a.shot("s4-pagina"); print(a.tabs())
    a.tab("Vandalism"); a.text("Een bus rijdt op straat."); a.onkey("o"); a.text("No changes in the list"); a.click("Put back: "); a.text("Een bus rijdt op straat."); assert not a.db("select 1 from vandal where decision='fine'"); a.onkey("o"); a.text("No changes in the list"); a.click("Get changes"); a.text("changes fetched.")
    assert "Bus" not in a.js("return document.querySelector('nav ul,main nav').innerText")
    a.tab("Leuven"); a.wait("document.querySelector('textarea')?.value.includes('Vlaams-Brabant')", "draft")
    # conflict: your own text stays, compared with the newest revision
    a.fill("Edit summary", "herschreven"); http("GET", "http://127.0.0.1:8099/bewerk_leuven"); a.click("Publish"); a.wait("[...document.querySelectorAll('.error,.failed')].some(x=>x.innerText.includes('your text is kept'))", "conflictmelding"); a.onkey("d"); a.text("Extra definitif."); a.shot("s5-conflict"); a.click("Edit")
    assert a.js("return document.querySelector('textarea').value") == "Leuven is een stad in Vlaams-Brabant."
    a.fill("Edit summary", "herschreven"); a.click("Publish"); a.text("Leuven: published."); a.click("Edit latest version"); a.wait("!!document.querySelector('textarea')", "again")
    # links and IABot
    a.newtab("Link maintenance"); a.click("Suggest pages"); a.text("2 pages added to the list."); assert a.js("return document.querySelector('textarea').value") == "Gent\nBrugge"; a.click("Suggest pages"); a.text("No new pages found.")
    a.fill("One title or address", "Gent\nBrugge"); a.shot("s6-links"); a.click("Open IABot"); a.text("separate window"); time.sleep(2)
    h = http("GET", a.u + "/window/handles")["value"]; print(h, http("GET", "http://127.0.0.1:8099/iabot-log"))
    here = http("GET", a.u + "/window")["value"]; other = [x for x in h if x != here]
    if other:
        http("POST", a.u + "/window", {"handle": other[0]}); print(a.js("return [document.querySelector('textarea').value, typeof window.__TAURI_INTERNALS__]")); assert a.js("return document.querySelector('textarea').value") == "Gent\nBrugge"
        a.js("window.R='waiting';window.__TAURI_INTERNALS__.invoke('settings').then(()=>window.R='ALLOWED',e=>window.R='refused: '+e)"); time.sleep(1); r = a.js("return window.R"); print(r); assert r.startswith("refused"); http("DELETE", a.u + "/window"); http("POST", a.u + "/window", {"handle": here})
    http("GET", "http://127.0.0.1:8099/iabot-klaar"); a.click("See what changed"); a.text("InternetArchiveBot: 1 bron gered"); assert "Brugge:" not in a.js("return document.body.innerText")
    a.click("Find dead links"); a.text("2 pages processed", timeout=40); print(a.tabs()); assert "Dead links: Gent and 1 more" in a.tabs(); a.shot("s7-dodelinks")
    # restart: start screen first, tabs back
    n = len(a.tabs()); time.sleep(.6); http("DELETE", a.u); time.sleep(1); a.start(); a.text("What do you want to do?"); print(a.tabs()); assert len(a.tabs()) == n + 1; a.shot("s8-herstart")
    a.tab("Dead links"); a.text("Approve and publish"); a.close()

if __name__ == "__main__":
    if sys.argv[1:]: [globals()[n]() for n in sys.argv[1:]]; print("CHOSEN TESTS PASSED"); sys.exit()
    # All tests run, also after a failure, so that one run shows everything that is wrong.
    failed = []
    for test in [editor, screens, welcome, testmode, recover, outdated, sections, dark, reviewing, other_wikis, languages, righttoleft, reverting, translating, new_page, fresh_article, data, statements, problemlist, keyboard, further, fresh, workbench, ailanguage, sentences_all, updates]:
        try: test(); print("OK", test.__name__, flush=True)
        except Exception:
            failed.append(test.__name__); traceback.print_exc(); print("FAILED", test.__name__, flush=True)
            if App.last: App.last.shot("error-" + test.__name__); App.last.close()
    print("FAILED: " + ", ".join(failed) if failed else "ALL TESTS PASSED"); sys.exit(1 if failed else 0)
