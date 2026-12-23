"""Bedient de echte app via tauri-driver tegen test/nep_server.py. Zie README."""
import atexit, json, os, shutil, sqlite3, subprocess, sys, time, urllib.request, base64
HIER = os.path.dirname(os.path.abspath(__file__)); APP = os.path.join(HIER, "../src-tauri/target/debug/wikimanitas")
DATA = "/tmp/wikimanitas-e2e"; BEELD = os.environ.get("BEELDEN")
env = {**os.environ, "WIKIMANITAS_DATA": DATA, "WIKIMANITAS_TEST": "1", "WIKIMANITAS_WIKIDATA": "http://127.0.0.1:8099/wd", "WIKIMANITAS_QUARRY": "http://127.0.0.1:8099", "WIKIMANITAS_IABOT": "http://127.0.0.1:8099/iabot/index.php", "WIKIMANITAS_WIKI_HOOFD": "geheim", "WIKIMANITAS_API_KEY": "k", "WIKIMANITAS_WIKI_PASS": "geheim", "ANTHROPIC_API_KEY": "sk-test",
       "ANTHROPIC_BASE_URL": "http://127.0.0.1:8099", "WIKIMANITAS_ARCHIEF": "http://127.0.0.1:8099/archief", "NO_PROXY": "127.0.0.1,localhost", "no_proxy": "127.0.0.1,localhost",
       "WEBKIT_DISABLE_COMPOSITING_MODE": "1", "LIBGL_ALWAYS_SOFTWARE": "1", "XDG_DOWNLOAD_DIR": DATA}
op = urllib.request.build_opener(urllib.request.ProxyHandler({}))
def http(m, u, b=None):
    r = urllib.request.Request(u, method=m, data=None if b is None else json.dumps(b).encode(), headers={"content-type": "application/json"})
    try: return json.loads(op.open(r, timeout=60).read() or b"null")
    except urllib.error.HTTPError as e: raise RuntimeError(e.read().decode()[:600])
class App:
    def __init__(s, begin="Botwijzigingen", **inst):
        shutil.rmtree(DATA, ignore_errors=True); os.makedirs(DATA)
        c = sqlite3.connect(DATA + "/wikimanitas.db"); c.execute("CREATE TABLE instelling(sleutel TEXT PRIMARY KEY, waarde TEXT NOT NULL)")
        c.execute("INSERT INTO instelling VALUES('alles',?)", [json.dumps({"api_url": "http://127.0.0.1:8099/w/api.php", "gebruiker": "TestBot@x", "pauze": 0, "risico_url": "http://127.0.0.1:8099/risico", "wikidata_query": "http://127.0.0.1:8099/sparql", "taal": "nl", **inst})]); c.commit()
        s.mock = subprocess.Popen([sys.executable, HIER + "/nep_server.py", "8099"])
        s.drv = subprocess.Popen([os.environ.get("TAURI_DRIVER", "tauri-driver")], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(60):
            time.sleep(.25)
            try: http("GET", "http://127.0.0.1:8099/edits"); http("GET", "http://127.0.0.1:4444/status"); break
            except Exception: pass
        atexit.register(s.sluit)
        s.start()
        if begin: s.keuze(begin)
    def start(s):
        s.u = "http://127.0.0.1:4444/session"
        s.u += "/" + http("POST", s.u, {"capabilities": {"alwaysMatch": {"tauri:options": {"application": APP}, "browserName": "wry"}}})["value"]["sessionId"]
    def keuze(s, n):
        s.wacht("[...document.querySelectorAll('section li button')].some(b=>b.innerText.includes(%s))" % json.dumps(n), n)
        s.js("[...document.querySelectorAll('section li button')].find(b=>b.innerText.includes(arguments[0])).click()", n); time.sleep(.4)
    def tab(s, n): s.js("[...document.querySelectorAll('.tab .naam')].find(b=>b.innerText.startsWith(arguments[0])).click()", n); time.sleep(.4)
    def tabs(s): return s.js("return [...document.querySelectorAll('.tab .naam')].map(b=>b.innerText)")
    def nieuwtab(s, n): s.js("document.querySelector('.plus').click()"); time.sleep(.2); s.keuze(n)
    def js(s, code, *a): return http("POST", s.u + "/execute/sync", {"script": code, "args": list(a)})["value"]
    def wacht(s, code, wat, duur=25):
        eind = time.time() + duur
        while time.time() < eind:
            if s.js("return (" + code + ")"): return
            time.sleep(.15)
        s.beeld("fout"); raise AssertionError(f"wachtte vergeefs op: {wat}\n" + s.js("return document.body.innerText")[:1500])
    def tekst(s, t, **k): s.wacht("document.body.innerText.includes(%s)" % json.dumps(t), t, **k)
    def klik(s, t):
        s.wacht("[...document.querySelectorAll('button')].some(b=>b.innerText.trim().startsWith(%s)&&!b.disabled)" % json.dumps(t), "knop " + t)
        s.js("[...document.querySelectorAll('button')].filter(b=>!b.disabled&&b.innerText.trim().startsWith(arguments[0])).sort((a,b)=>(b.innerText.trim()===arguments[0])-(a.innerText.trim()===arguments[0]))[0].click()", t); time.sleep(.25)
    def vul(s, label, w):
        for _ in range(40):
            if s._vul(label, w): time.sleep(.1); return
            time.sleep(.15)
        raise AssertionError("veld " + label)
    def _vul(s, label, w):
        return s.js("""const a=arguments[0],ls=[...document.querySelectorAll('label')],l=ls.find(l=>l.innerText.trim().split('\\n')[0].trim()===a)??ls.find(l=>l.innerText.trim().startsWith(a));const e=l?.querySelector('input,select,textarea')??document.querySelector(`[aria-label="${arguments[0]}"]`);if(!e)return false;
          if(e.type==='checkbox'||e.type==='radio'){if(e.checked!==arguments[1])e.click();return true}
          e.value=arguments[1];e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}));return true""", label, w)
    def toets(s, k): s.js("document.activeElement?.blur();window.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true}))", k) if False else s.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true}))", k); time.sleep(.6)
    def beeld(s, n):
        if BEELD: open(f"{BEELD}/{n}.png", "wb").write(base64.b64decode(http("GET", s.u + "/screenshot")["value"]))
    def db(s, q): return sqlite3.connect(DATA + "/wikimanitas.db").execute(q).fetchall()
    def lees_export(s):
        p = s.js("return document.querySelector('[role=status]').innerText").split("Bewaard als ")[1].strip(); print(open(p).read()); os.remove(p)
    def edits(s): return http("GET", "http://127.0.0.1:8099/edits")
    def sluit(s):
        if s.drv.poll() is not None: return
        try: http("DELETE", s.u)
        except Exception: pass
        s.drv.terminate(); s.mock.terminate(); s.drv.wait(); s.mock.wait(); time.sleep(.5)

def werkbank():
    a = App(proefmodus=False)
    a.beeld("1-leeg"); a.klik("Nieuwe taak"); a.tekst("Pagina's ophalen")
    a.vul("Categorie", "Werk"); a.klik("Ophalen"); a.tekst("5 pagina's gevonden, 5 nieuw")
    a.vul("Eén per regel", "[[Bestaat niet]]"); a.klik("Toevoegen"); a.tekst("6 pagina's in deze taak"); a.beeld("2-lijst")
    a.klik("2. Bewerkingen"); a.klik("Regel toevoegen")
    a.vul("Zoek, regel 1", r"\b([Dd])efinitif\b"); a.vul("Vervang door, regel 1", "$1efinitief"); a.vul("Regex, regel 1", True)
    a.vul("Dubbele woorden", True); a.vul("Spaties rond kopjes", True); a.vul("Dode links", True)
    a.vul("Vervangen, per regel", "Oud > Nieuw")
    a.vul("Voorbeeldtekst", "een definitif plan"); a.klik("Uitproberen"); a.tekst("een definitief plan"); a.beeld("3-regels")
    a.vul("Vervang door, regel 1", "$1efinitief"); a.klik("Opslaan"); a.tekst("Taak opgeslagen.")
    a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.tekst("6 pagina's bekeken, 3 met wijzigingen"); a.tekst("Goedkeuren en publiceren"); a.beeld("4-beoordelen")
    st = dict(a.db("select titel,status||':'||reden from pagina")); print(st)
    assert st["Omleiding"] == "overgeslagen:Doorverwijzing" and st["Bestaat niet"].endswith("bestaat niet") and "meebezig" in st["Bezig"]
    a.toets("v"); a.wacht("!!document.querySelector('iframe')?.srcdoc", "voorbeeld"); a.beeld("5-voorbeeld"); assert a.js("return document.title") == "WikiManitas"; a.toets("v")
    a.toets("g"); a.tekst("Gent: gepubliceerd."); e = a.edits(); assert len(e) == 1, e
    t = e[0]["text"]; print(t, e[0]["summary"])
    for x in ["definitief de mooiste", "== Kop ==", "|archiefurl=https://web.archive.org/web/20090601120000/", "|archiefdatum=1 juni 2009 |dodeurl=ja}}</ref>", "[[Categorie:Nieuw]]"]: assert x in t, x
    a.toets("a"); a.tekst("Brugge: afgekeurd.")
    # conflict: iemand bewerkt Leuven net voor het opslaan
    http("GET", "http://127.0.0.1:8099/bewerk_leuven"); a.toets("g"); a.tekst("intussen gewijzigd"); assert len(a.edits()) == 1
    a.klik("Voorstellen berekenen"); a.tekst("1 pagina's bekeken, 1 met"); a.tekst("Goedkeuren en publiceren"); a.toets("b"); a.wacht("!!document.querySelector('textarea')", "bewerkveld")
    a.vul("Nieuwe tekst van de pagina", a.js("return document.querySelector('textarea').value") + "\nMet de hand."); time.sleep(.5); a.beeld("6-bewerken")
    a.klik("Goedkeuren en publiceren"); a.tekst("Leuven: gepubliceerd."); t = a.edits()[1]["text"]; print(t)
    assert "Extra definitief." in t and "{{x|definitif}}" in t and t.endswith("Met de hand.")
    a.klik("Logboek exporteren"); a.tekst("Bewaard als"); a.lees_export()
    # AI-opdracht via de geïnstalleerde Claude Code CLI
    a.klik("2. Bewerkingen"); a.klik("Exporteren"); a.tekst(".json"); a.lees_export(); a.klik("Kopiëren"); a.wacht("document.querySelector('.naam input').value.startsWith('Kopie van')", 'Kopie van'); a.vul("Wat moet de AI", "Maak de toon neutraal."); a.klik("Opslaan")
    a.klik("1. Lijst"); a.vul("Eén per regel", "Brugge\nOmleiding"); a.klik("Toevoegen"); a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.tekst("2 pagina's bekeken, 1 met", duur=60)
    a.tekst("neutrale formulering"); a.tekst("paste niet precies"); a.beeld("7-ai"); assert a.js("return [...document.querySelectorAll('.sam input')][0].value").endswith("(AI-voorstel, nagekeken door mens)")
    a.klik("2. Bewerkingen"); a.klik("Verwijderen"); a.klik("Definitief"); a.tekst("Taak verwijderd."); assert a.db("select count(*) from taak")[0][0] == 1
    a.sluit()

def zinnen(naam, limiet, verwacht, **inst):
    a = App(begin="Verouderde zinnen", **inst)
    if limiet: http("GET", "http://127.0.0.1:8099/limiet")
    a.klik("Artikelen doorzoeken"); a.tekst("3 nieuwe kandidaten"); a.klik("Voorstellen maken"); a.tekst(verwacht, duur=60); a.beeld(naam)
    r = http("GET", "http://127.0.0.1:8099/routes"); h = a.db("select status,herkomst from item"); print(naam, r, h)
    if naam == "a-claude":
        a.toets("g"); a.tekst("goedgekeurd in proefmodus"); assert a.edits() == []
        a.klik("Instellingen"); a.tekst("Claude Code)"); a.beeld("8-instellingen")
    a.sluit(); return r, h

def nieuw():
    a = App(proefmodus=False)
    a.klik("Nieuwe taak"); a.vul("Eén per regel", "Astronomie"); a.klik("Toevoegen"); a.tekst("1 pagina's in deze taak")
    a.klik("2. Bewerkingen"); a.vul("Wikipagina met", "Gebruiker:T/Typo"); a.klik("Laden"); a.tekst("1 spellingregels geladen. 1 regels zijn ongeldig")
    a.vul("Links naar doorverwijspagina's", True); a.vul("Laat de AI per link", True)
    a.klik("Sjabloonactie toevoegen"); a.vul("Sjabloon 1", "Infobox hemel"); a.vul("Parameter 1", "straal"); a.vul("Waarde 1", "5 km")
    a.vul("Bestanden vervangen", "Oud.jpg > Nieuw.jpg")
    a.klik("Regel toevoegen"); a.vul("Zoek, regel 1", "zon"); a.klik("Meer"); a.vul("Alleen binnen sjabloon, regel 1", "Infobox hemel"); a.vul("Hoofdlettergevoelig, regel 1", False)
    a.klik("Subregel bij 1"); a.vul("Zoek, regel 1.1", "z"); a.vul("Vervang door, regel 1.1", "Z"); a.vul("Hoofdlettergevoelig, regel 1.1", False); a.vul("Vervang door, regel 1.1", "S"); a.beeld("n1-regels")
    a.klik("Opslaan"); a.tekst("Taak opgeslagen."); a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.tekst("1 pagina's bekeken, 1 met", duur=60); a.tekst("Voorstel van de AI: Mercurius (planeet)")
    assert a.js("return [...document.querySelectorAll('select')].filter(s=>s.ariaLabel?.startsWith('Bedoelde')).map(s=>s.value)") == ["Mercurius (planeet)", ""]
    a.js("const s=[...document.querySelectorAll('select')].filter(s=>s.ariaLabel?.startsWith('Bedoelde'))[1];s.value='Mercurius (god)';s.dispatchEvent(new Event('change',{bubbles:true}))"); time.sleep(.5); a.beeld("n2-doorverwijs")
    s = a.js("return document.querySelector('.sam input').value"); print(s); assert "[[Mercurius]] → [[Mercurius (planeet)]], [[Mercurius]] → [[Mercurius (god)]]" in s and s.endswith("mens)")
    # noodrem: eerst vertrekpunt vastleggen met een andere pagina is niet nodig; hier met een bericht na de eerste controle
    a.db("select 1"); c = sqlite3.connect(DATA + "/wikimanitas.db"); c.execute("INSERT INTO instelling VALUES('overleg:http://127.0.0.1:8099/w/api.php:TestBot','700')"); c.commit(); c.close()
    http("GET", "http://127.0.0.1:8099/bericht"); a.klik("Goedkeuren en publiceren"); a.tekst("Moderator schreef op je overlegpagina (Stop even)"); a.beeld("n3-noodrem"); assert a.edits() == []
    a.klik("Gelezen, verdergaan"); a.tekst("Opslaan kan weer."); a.klik("Goedkeuren en publiceren"); a.tekst("Astronomie: gepubliceerd.")
    t = a.edits()[0]["text"]; print(t)
    assert t == "De [[Mercurius (planeet)|Mercurius]] draait om de zon. De god [[Mercurius (god)|Mercurius]] is wiens naam hij draagt, zie [[Gent]]. Een definitief besluit.\n\n{{Infobox hemel\n| naam = Son\n| straal = 5 km\n}}\n[[Bestand:Nieuw.jpg|mini|Tekst]]\n\n[[Categorie:Hemel]]"
    # lijsten: dump, sorteren, vergelijken, splitsen
    import bz2
    d = DATA + "/nlwiki-test-pages-articles.xml.bz2"
    pag = "".join(f"<page><title>{t}</title><ns>0</ns><id>{i}</id><revision><id>1</id><text>{x}</text></revision></page>" for i, (t, x) in enumerate([("Zeeland", "Het telt momenteel 40 mooie winkels in totaal."), ("Aalst", "momenteel ja"), ("Mechelen", "momenteel ook"), ("Niets", "leeg")], 50))
    open(d, "wb").write(bz2.compress(f"<mediawiki>{pag}</mediawiki>".encode()))
    a.klik("Nieuwe taak"); a.vul("Bron", "dump"); a.vul("Dumpbestand", d); a.vul("Tekst bevat", "momenteel"); a.klik("Dump doorzoeken"); a.tekst("4 pagina's gelezen, 3 gevonden, 3 nieuw in de lijst"); a.beeld("n4-lijst")
    volg = lambda: a.js("return [...document.querySelectorAll('.kolommen ul li')].map(x=>x.innerText)")
    assert volg() == ["Zeeland", "Aalst", "Mechelen"], volg()
    a.klik("Alfabetisch sorteren"); a.tekst("alfabetisch gesorteerd"); time.sleep(.5); assert volg() == ["Aalst", "Mechelen", "Zeeland"]
    a.klik("Lijst exporteren"); a.tekst(".txt"); a.lees_export()
    a.vul("Pagina's per deel", "2"); a.klik("Splitsen in taken"); a.tekst("Verdeeld over 2 taken"); print(a.db("select t.naam,p.titel from pagina p join taak t on t.id=p.taak_id"))
    a.vul("Eén per regel", "Astronomie"); a.klik("Toevoegen"); a.tekst("3 pagina's in deze taak")
    eerste = str(a.db("select id from taak order by id")[0][0]); a.vul("Andere taak", eerste); a.klik("Vergelijken"); a.tekst("1 pagina's vergeleken, 2 uit de lijst gehaald")
    # bron vergelijken: weghalen
    a.vul("Bron", "categorie"); a.vul("Categorie", "Werk"); a.vul("Wat met de resultaten", "houden"); a.klik("Ophalen"); a.tekst("5 pagina's vergeleken, 1 uit de lijst")
    a.nieuwtab("Verouderde zinnen"); a.klik("Databasedump"); a.vul("Dumpbestand", d); a.klik("Dump doorzoeken"); a.tekst("1 nieuwe kandidaten"); a.klik("Voorstellen maken"); a.tekst("1 zinnen beoordeeld, 0 voorstellen")
    assert a.db("select status from item") == [("conflict",)] and http("GET", "http://127.0.0.1:8099/routes") == ["claude_code"]
    a.sluit()

def verder():
    a = App(proefmodus=False)
    titel = lambda: a.js("return document.querySelector('section h2').innerText")
    a.klik("Nieuwe taak"); a.vul("Eén per regel", "Linkpagina\nBrugge\nDamme"); a.klik("Toevoegen"); a.tekst("3 pagina's in deze taak")
    a.klik("2. Bewerkingen"); a.vul("Dode gewone externe links", True); a.klik("Opslaan"); a.tekst("Taak opgeslagen."); a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.tekst("3 pagina's bekeken, 1 met")
    a.tekst("Stuurt door naar een start- of foutpagina"); a.beeld("v1-links")
    # concept blijft bewaard na wisselen van scherm
    a.toets("b"); a.wacht("!!document.querySelector('textarea')", "bewerkveld"); t = a.js("return document.querySelector('textarea').value"); print(t)
    W = "https://web.archive.org/web/20090601120000/http://x/dood"
    assert t == f"Zie [{W} Titel 2009].<ref>[{W} http://127.0.0.1:8099/diep/pagina]</ref> En [http://127.0.0.1:8099/bron Goed]."
    a.vul("Nieuwe tekst van de pagina", t + " Eigen zin."); a.klik("Instellingen"); time.sleep(.4); a.tab("Taak 1"); a.tekst("Je eerdere aanpassingen zijn teruggezet"); a.tekst("Concept."); a.beeld("v2-concept")
    # een gewijzigde taak gooit het concept niet weg
    a.klik("2. Bewerkingen"); a.vul("Wat moet de AI", "Maak de toon neutraal."); a.klik("Opslaan"); a.tekst("Taak opgeslagen."); a.klik("3. Beoordelen"); a.tekst("Je eerdere aanpassingen zijn teruggezet")
    a.klik("Goedkeuren en publiceren"); a.tekst("Linkpagina: gepubliceerd."); assert a.edits()[0]["text"].endswith("Eigen zin.")
    # terugdraaien
    a.vul("Toon", "gepubliceerd"); a.klik("Terugdraaien"); a.klik("Definitief terugdraaien"); a.tekst("Linkpagina: teruggedraaid."); e = a.edits(); print(e[1]); assert e[1]["undo"] == "900" and e[1]["summary"].startswith("Eigen bewerking teruggedraaid: ")
    # afkeuren met reden, daarna leert de AI ervan; grens per ronde
    a.db("select 1"); c = sqlite3.connect(DATA + "/wikimanitas.db"); d = json.loads(c.execute("select waarde from instelling where sleutel='alles'").fetchone()[0]); d["max_tokens"] = 1; c.execute("update instelling set waarde=? where sleutel='alles'", [json.dumps(d)]); c.commit(); c.close()
    a.klik("Voorstellen berekenen"); a.tekst("1 pagina's bekeken, 1 met wijzigingen. Je grens per ronde is bereikt", duur=60); a.vul("Reden bij afkeuren", "te kort door de bocht"); a.beeld("v3-grens"); a.klik("Afkeuren"); a.tekst("Brugge: afgekeurd.")
    a.klik("Voorstellen berekenen"); a.tekst("Damme"); a.tekst("neutrale formulering", duur=60); p = http("GET", "http://127.0.0.1:8099/prompts"); print(p[-1]); assert "te kort door de bocht" in p[-1] and "te kort" not in p[0] and "Brugge is een stad" in p[-1]
    a.klik("Goedkeuren en publiceren"); a.tekst("Damme: gepubliceerd.")
    a.klik("Inzicht"); a.tekst("Meteen goed"); a.tekst("te kort door de bocht"); r = a.js("return [...document.querySelectorAll('tbody tr')].map(r=>r.innerText)"); print(r); a.beeld("v4-inzicht")
    assert "AI-opdracht\t1\t0\t1\t0\t50%" in r and "Dode links\t0\t0\t0\t1\t0%" in r
    a.klik("Instellingen"); a.tekst("Claude Code: "); a.js("[...document.querySelectorAll('legend')].find(l=>l.innerText==='AI-verbruik').scrollIntoView()"); a.beeld("v5-verbruik"); print(a.db("select route,invoer,uitvoer,kosten from verbruik"))
    a.sluit()
    # zinnen: concept, aanpassen en terugdraaien
    a = App(begin="Verouderde zinnen", proefmodus=False, ai_route="api", prijs_in=2, prijs_uit=10)
    a.klik("Artikelen doorzoeken"); a.tekst("3 nieuwe kandidaten"); a.klik("Voorstellen maken"); a.tekst("3 zinnen beoordeeld"); a.tekst("$0,00")
    a.toets("b"); a.vul("Nieuwe zin in wikitekst", "De nieuwe versie stond gepland voor 2009."); time.sleep(.6); a.nieuwtab("Botwijzigingen"); a.tab("Verouderde zinnen"); a.tekst("Je eerdere aanpassingen zijn teruggezet"); a.klik("Goedkeuren en publiceren"); a.tekst("gepubliceerd.")
    assert "stond gepland voor 2009" in a.edits()[0]["text"]; assert a.db("select ai_nieuw from item where status='gepubliceerd'") == [("De nieuwe versie was aangekondigd voor 2009.",)]
    a.vul("Toon", "gepubliceerd"); a.klik("Terugdraaien"); a.klik("Definitief"); a.tekst("teruggedraaid."); a.klik("Inzicht"); a.tekst("zal in [jaar]"); a.beeld("v6-zinnen")
    a.sluit()

def toetsen():
    a = App(proefmodus=False)
    k = lambda key, code="", el="document.body", **m: (a.js("const e=" + el + ";e.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],code:arguments[1],bubbles:true,cancelable:true,...arguments[2]}))", key, code, m), time.sleep(.4))
    a.klik("Nieuwe taak"); a.vul("Eén per regel", "Leuven\nGent"); a.klik("Toevoegen"); a.tekst("2 pagina's in deze taak"); a.beeld("w1-lijst")
    # azerty: Alt+2 en Ctrl+3 geven daar geen cijfer als teken
    k("é", "Digit2", altKey=True); a.tekst("Zoeken en vervangen"); a.klik("Regel toevoegen"); a.vul("Zoek, regel 1", "definitif"); a.vul("Vervang door, regel 1", "definitief")
    k("s", "KeyS", ctrlKey=True); a.tekst("Taak opgeslagen."); k("F5"); a.tekst("2 pagina's bekeken, 2 met"); a.beeld("w2-beoordelen")
    k("b"); a.wacht("!!document.querySelector('textarea')", "bewerkveld"); k("g", el="document.querySelector('textarea')"); assert a.edits() == []
    k("Enter", el="document.querySelector('textarea')", ctrlKey=True); a.tekst("Leuven: gepubliceerd."); assert len(a.edits()) == 1
    k("F1"); a.tekst("Taak opslaan"); a.beeld("w3-sneltoetsen"); k("Escape"); a.wacht("!document.body.innerText.includes('Taak opslaan')", "hulp dicht")
    a.klik('Instellingen'); a.vul("Losse letters als sneltoets", False); a.klik("Opslaan"); a.tekst("Instellingen opgeslagen."); k("&", "Digit1", ctrlKey=True); a.tekst("Goedkeuren en publiceren")
    k("g"); k("a"); assert len(a.edits()) == 1 and a.db("select status from pagina where titel='Gent'") == [("klaar",)]
    a.sluit()

def probleemlijst():
    a = App(proefmodus=False)
    a.klik("Nieuwe taak"); a.vul("Bron", "probleemlijst"); a.vul("Wikipagina met de lijst", "https://nl.wikipedia.org/wiki/Wikipedia:Werklijst"); a.vul("Alleen onder", "toon"); a.klik("Lijst ophalen"); a.tekst("2 pagina's op de probleemlijst, 2 nieuw"); a.tekst("Brugge: klinkt als reclame"); a.beeld("p1-lijst")
    a.vul("Alleen onder", ""); a.klik("Lijst bijwerken"); a.tekst("3 pagina's op de probleemlijst, 1 nieuw")
    a.klik("2. Bewerkingen"); a.vul("Wat moet de AI", "Los het probleem op."); a.klik("Opslaan"); a.tekst("Taak opgeslagen."); a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.tekst("3 pagina's bekeken, 2 met", duur=60); a.tekst("klinkt als reclame"); a.beeld("p2-beoordelen")
    assert "klinkt als reclame" in http("GET", "http://127.0.0.1:8099/prompts")[0]
    a.klik("Goedkeuren en publiceren"); a.tekst("Brugge: gepubliceerd."); a.klik("1. Lijst"); a.klik("Van de lijst halen"); a.tekst("het voorstel staat klaar"); a.klik("3. Beoordelen")
    a.js("[...document.querySelectorAll('.rij')].find(r=>r.innerText.includes('Werklijst')).click()"); a.tekst("Voorstel weggooien"); a.beeld("p3-afvinken"); a.klik("Goedkeuren en publiceren"); a.tekst("Wikipedia:Werklijst: gepubliceerd.")
    e = a.edits()[-1]; print(e); assert e["text"] == "== Toon ==\n* [[Damme]] idem\n== Spelling ==\n* [[leuven]]: tikfout\n" and "van de lijst gehaald" in e["summary"]
    a.klik("1. Lijst"); a.klik("Lijst bijwerken"); a.tekst("2 pagina's op de probleemlijst, 0 nieuw")
    a.sluit()

def geheugen():
    """Meet het geheugen met één tabblad en met 25 tabbladen vol grote pagina's."""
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
        a.nieuwtab("Eén pagina bewerken") if n else a.keuze("Eén pagina bewerken")
        a.vul("Titel of adres", f"Groot {n}"); a.klik("Pagina openen"); a.wacht("document.querySelector('textarea')?.value.length>150000", "tekst")
        if n in (0, 4, 9, 24): time.sleep(2); print(n + 1, "tabbladen", mb(), "MB")
    a.beeld("g1-tabs"); a.sluit()

def editor():
    a = App(begin="Eén pagina", proefmodus=False)
    a.vul("Titel of adres", "Gent"); a.klik("Pagina openen"); a.wacht("!!document.querySelector('textarea')", "bewerkveld"); v = lambda: a.js("return document.querySelector('textarea').value")
    a.js("window.dispatchEvent(new KeyboardEvent('keydown',{key:'f',ctrlKey:true,bubbles:true,cancelable:true}))"); a.wacht("!!document.querySelector('[aria-label=\"Zoek in tekst\"]')", "zoekbalk")
    a.vul("Zoek in tekst", "STAD"); a.tekst("Gevonden: 3"); a.vul("Vervang in tekst door", "gemeente"); a.klik("Volgende"); assert a.js("const t=document.querySelector('textarea');return t.value.slice(t.selectionStart,t.selectionEnd)") == "stad"
    a.klik("Vervangen"); assert v().count("gemeente") == 1, v(); a.klik("Alles vervangen"); a.tekst("2 keer vervangen."); assert "stad" not in v().lower()
    a.js("document.querySelector('textarea').focus();document.execCommand('undo')"); time.sleep(.3); assert v().count("gemeente") == 1, v()
    a.klik("Opmaak opruimen"); a.tekst("Toegepast in je tekst"); assert "de de" not in v() and "== Kop ==" in v(); a.klik("Dode links herstellen"); a.wacht("document.querySelector('textarea').value.includes('archiefurl')", "archieflink")
    print(a.js("return document.querySelector('.los .sam input').value")); a.beeld("e1-editor")
    a.vul("Nieuwe tekst van de pagina", v() + "\nGent is netjes."); a.klik("AI vragen"); a.vul("Opdracht voor de AI", "Maak neutraal."); a.klik("Voorstel toepassen"); a.wacht("document.querySelector('textarea').value.includes('Gent is een stad')", "AI", duur=60)
    assert "nagekeken door mens" in a.js("return document.querySelector('.los .sam input').value"); a.klik("Verschil"); a.tekst("Nieuw"); a.beeld("e2-verschil"); assert a.edits() == []
    a.klik("Publiceren"); a.tekst("Gent: gepubliceerd.")
    a.nieuwtab("Logboek"); a.tekst("Bewerking"); a.beeld("e3-logboek"); a.klik("Terugdraaien"); a.klik("Zeker terugdraaien"); a.tekst("Gent: teruggedraaid."); a.tekst("Teruggedraaid")
    # tabblad sluiten en terughalen, live volgen
    k = lambda key, **m: (a.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:arguments[0],bubbles:true,cancelable:true,...arguments[1]}))", key, m), time.sleep(.4))
    k("w", ctrlKey=True); assert a.tabs() == ["Gent"]; k("T", ctrlKey=True, shiftKey=True); assert a.tabs() == ["Gent", "Logboek"], a.tabs()
    a.js("window.__liveMs=500"); a.nieuwtab("Vandalismebestrijding"); a.vul("Live volgen", True); a.tekst("Tram 1"); a.tekst("HAHA kaas"); time.sleep(1.2); assert a.js("return document.querySelectorAll('.risico').length") == 3
    a.vul("Live volgen", False); a.js("const s=document.querySelector('.bron');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"); a.klik("Wijzigingen ophalen"); a.tekst("1 wijzigingen opgehaald."); a.tekst("beste vervoermiddel")
    # oude teksten opruimen
    c = sqlite3.connect(DATA + "/wikimanitas.db"); c.execute("UPDATE pagina SET gewijzigd=datetime('now','-40 days')"); c.commit(); c.close()
    a.klik("Instellingen"); a.klik("Oude teksten wissen"); a.tekst("Teksten van 1 pagina's gewist."); assert a.db("select oud,nieuw,titel from pagina") == [("", "", "Gent")]
    a.sluit()

def terugdraaien():
    """Proeftekst blijft bewaard, en een hele taak terugdraaien."""
    a = App(begin="Eén pagina", proefmodus=True)
    a.vul("Titel of adres", "Damme"); a.klik("Pagina openen"); a.vul("Nieuwe tekst van de pagina", "Damme is klein."); a.vul("Bewerkingssamenvatting", "korter"); a.klik("Opslaan (proef)"); a.tekst("goedgekeurd in proefmodus")
    a.js("document.querySelector('.tab .dicht').click()"); a.tekst("Wat wil je doen?"); a.keuze("Eén pagina"); a.tekst("Onafgewerkt"); a.klik("Damme"); a.tekst("Damme is klein."); assert a.edits() == []
    a.klik("Bewerken"); a.klik("Opnieuw beginnen"); a.klik("Zeker, mijn"); a.wacht("document.querySelector('textarea')?.value==='Damme is netjes.'", "nieuwe versie")
    a.klik("Instellingen"); a.vul("Proefmodus", False); a.klik("Opslaan"); a.tekst("Instellingen opgeslagen.")
    a.nieuwtab("Botwijzigingen"); a.klik("Nieuwe taak"); a.vul("Eén per regel", "Brugge\nDamme"); a.klik("Toevoegen"); a.klik("2. Bewerkingen"); a.vul("Vervangen, per regel", "Oud > Nieuw"); a.klik("Regel toevoegen"); a.vul("Zoek, regel 1", "netjes"); a.vul("Vervang door, regel 1", "fraai"); a.klik("Opslaan"); a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.tekst("2 pagina's bekeken, 2 met")
    a.klik("Goedkeuren en publiceren"); a.tekst("Brugge: gepubliceerd."); a.klik("Goedkeuren en publiceren"); a.tekst("Damme: gepubliceerd."); a.vul("Toon", "gepubliceerd"); a.klik("Alles terugdraaien (2)"); a.beeld("t1-alles"); a.klik("Zeker: alle 2"); a.tekst("2 van 2 bewerkingen teruggedraaid.")
    a.klik("Nieuwe taak"); a.vul("Bron", "speciaal"); a.vul("Lijst", "Lonelypages"); a.klik("Ophalen"); a.tekst("1 pagina's gevonden, 1 nieuw"); a.tekst("Weesje"); a.vul("Bron", "volglijst"); a.klik("Ophalen"); a.tekst("2 pagina's gevonden, 2 nieuw"); a.beeld("t2-bronnen")
    e = a.edits(); print([x.get("undo") for x in e]); assert [bool(x.get("undo")) for x in e] == [False, False, True, True]
    a.sluit()

def nieuw_artikel():
    a = App(begin="Nieuw artikel", proefmodus=False, hoofdgebruiker="Hoofd@x"); T = "[aria-label='Tekst van het artikel']"; v = lambda: a.js("return document.querySelector(arguments[0]).value", T)
    a.vul("Waarover gaat het", "testtram"); a.klik("Beginnen met AI-chat"); a.tekst("Zoek betrouwbare bronnen"); a.beeld("z1-begin"); a.klik("Zoek betrouwbare bronnen"); a.tekst("Ik vond een jaarverslag.", duur=60)
    a.klik("Als bron toevoegen"); a.tekst("Bron 1 toegevoegd."); a.tekst("Toegevoegd"); a.vul("Bericht aan de AI", "Schrijf een eerste versie."); a.klik("Versturen"); a.tekst("Voorstel van de AI", duur=60)
    for x in ["Getallen die in geen enkele bron staan: 1887", "dus geen link: Nergenshuizen", "schreef zelf voetnoten", "onbekende bron"]: a.tekst(x)
    a.beeld("z2-voorstel"); a.klik("Overnemen"); a.wacht("document.querySelector(\"" + T + "\")?.value.length>50", "tekst"); t = v(); print(t)
    assert t.startswith("'''Testtram''' is een") and '<ref name="bron1">{{Citeer web |url=http://127.0.0.1:8099/bron |titel=Jaarverslag 2025 |bezochtdatum=' in t and '<ref name="bron1" />' in t and "verzonnen" not in t and "[[Nergenshuizen" not in t and "{{Appendix" in t
    # verder schrijven, voetnoot op de cursor, en opnieuw vragen
    a.klik("Bronnen (1)"); a.js("const t=document.querySelector(arguments[0]);const i=t.value.indexOf(' Het bestaat');t.focus();t.setSelectionRange(i,i)", T); a.klik("Voetnoot"); a.wacht("document.querySelector(\"" + T + "\").value.split('bron1').length-2===2", "tweede verwijzing")
    a.klik("AI-chat"); a.vul("Bericht aan de AI", "Maak het korter."); a.klik("Versturen"); a.tekst("vormt een", duur=60); a.klik("Later beslissen"); a.js("const t=document.querySelector(arguments[0]);t.value+='\\nMijn zin.';t.dispatchEvent(new Event('input',{bubbles:true}))", T); a.klik("Voorstel bekijken"); a.klik("Overnemen"); a.tekst("mijn latere wijzigingen vervallen"); a.klik("Niet overnemen"); a.wacht("document.querySelector(\"" + T + "\")?.value.includes('Mijn zin.')", "eigen tekst")
    # vertaling erbij
    a.klik("Vertaling"); a.vul("Adres of titel van", "https://en.wikipedia.org/wiki/Example_tram"); a.klik("Vertaling beginnen"); a.tekst("0 van 2 secties nagekeken"); a.vul("Vertaling van History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd."); a.js("document.querySelectorAll('article input[type=checkbox]')[1].click()"); a.tekst("1 van 2 secties"); a.klik("Nagekeken secties in het artikel"); a.tekst("1 sectie in het artikel gezet."); t = v(); print(t)
    assert t.index("Geschiedenis") < t.index("{{Appendix") < t.index("Bronvermelding anderstalige Wikipedia|taal=en") and t.rstrip().endswith("[[Categorie:Tram]]") and "Mijn zin." in t
    a.beeld("z3-samen"); a.klik("Plaatsen"); a.tekst("Gebruiker:Hoofd/Testtram: geplaatst."); e = a.edits()[-1]; print(e["summary"]); assert "[[:Categorie:Tram]]" in e["text"] and "deels vertaald vanaf [[:en:Example tram]]" in e["summary"] and "nog niet volledig nagekeken" in e["summary"]
    a.vul("Hele tekst nagekeken", True); a.js("const s=document.querySelector('footer select');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"); time.sleep(.3); a.klik("Plaatsen"); a.wacht("document.querySelector('[role=status]').innerText.startsWith('Testtram: geplaatst')", "artikel"); assert a.edits()[-1]["title"] == "Testtram" and ", volledig nagekeken" in a.edits()[-1]["summary"]
    a.sluit()

def gegevens():
    """Sjabloonhulp, Wikidata en Quarry."""
    a = App(begin="Eén pagina", proefmodus=False, hoofdgebruiker="Hoofd@x"); v = lambda: a.js("return document.querySelector('[aria-label=\"Nieuwe tekst van de pagina\"]').value")
    a.vul("Titel of adres", "Gent"); a.klik("Pagina openen"); a.wacht("!!document.querySelector('textarea')", "veld"); a.js("const t=document.querySelector('textarea');t.focus();t.setSelectionRange(0,0)")
    a.klik("Sjabloon"); a.vul("Sjabloon", "Infobox"); a.klik("Infobox plaats"); a.tekst("Gegevens over een plaats"); a.tekst("verplicht"); a.tekst("Nog in te vullen: Naam"); a.klik("Voorstellen van Wikidata"); a.klik("inwonertal: 265.086 (1 januari 2024)"); a.klik("land: België"); a.vul("naam", "Gent"); a.beeld("q1-sjabloon")
    assert not a.js("return !!document.querySelector('[aria-label=burgemeester]')"); a.klik("Alle 5 parameters"); a.wacht("!!document.querySelector('[aria-label=burgemeester]')", "alle"); a.klik("Sjabloon invoegen"); t = v(); print(t[:90]); assert t.startswith("{{Infobox plaats\n| naam = Gent\n| land = België\n| inwoners = 265.086\n}}'''Gent")
    a.js("const t=document.querySelector('textarea');t.focus();t.setSelectionRange(25,25)"); a.klik("Sjabloon"); a.wacht("document.querySelector('[aria-label=naam]')?.value==='Gent'", "bestaand"); a.vul("naam", "Gent (stad)"); a.klik("Sjabloon bijwerken"); assert "| naam = Gent (stad)\n| land = België" in v(), v()[:90]
    a.klik("Wikidata"); a.tekst("inwonertal"); a.beeld("q2-wikidata"); a.klik("België"); assert "[[België]]" in v()
    # lijst van Wikidata, met gegevens in een sjabloon
    a.nieuwtab("Botwijzigingen"); a.klik("Nieuwe taak"); a.vul("Bron", "wikidata"); a.vul("Voorwaarden of SPARQL", "P31=Q515; P18="); a.klik("Ophalen"); a.tekst("2 pagina's gevonden, 2 nieuw"); a.tekst("Damme (stad)")
    a.vul("Bron", "probleemlijst"); a.vul("Wikipagina met de lijst", "https://quarry.wmcloud.org/query/1234"); a.tekst("page_title wordt de pagina"); a.klik("Lijst ophalen"); a.tekst("2 pagina's op de probleemlijst, 1 nieuw"); a.tekst("Gent: aantal_links: 3"); a.beeld("q3-quarry")
    a.klik("2. Bewerkingen"); a.klik("Sjabloonactie toevoegen"); a.vul("Sjabloon 1", "X"); a.vul("Parameter 1", "inwoners"); a.vul("Waarde 1", "%%wikidata:P1082%%"); a.vul("Tekst achteraan", "Land: %%wikidata:P17%%"); a.klik("Opslaan"); a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.tekst("3 pagina's bekeken, 1 met"); a.tekst("Land: [[België]]")
    # labels en beschrijvingen
    a.nieuwtab("Wikidata"); a.vul("Artikelen, één", "Gent\nDamme\nNergens"); a.klik("Nakijken op Wikidata"); a.tekst("3 pagina's nagekeken: 2 zonder item, 0 zonder Nederlands label, 1 zonder Nederlandse beschrijving."); a.klik("AI-beschrijving voor 1"); a.tekst("1 beschrijvingen voorgesteld", duur=60); a.beeld("q4-labels"); a.klik("Bewaren"); a.tekst("Q100: opgeslagen op Wikidata.")
    e = a.edits()[-1]; print(e); assert e["baserevid"] == "1000" and e["summary"] and json.loads(e["data"]) == {"descriptions": {"nl": {"language": "nl", "value": "stad in Oost-Vlaanderen, België"}}}
    a.klik("Item zoeken"); a.klik("Koppelen"); a.tekst("Q200: opgeslagen"); assert json.loads(a.edits()[-1]["data"])["sitelinks"]["nlwiki"]["title"] == "Damme"
    a.nieuwtab("Logboek"); a.tekst("Nederlandse beschrijving: stad"); n = len(a.edits())
    a.klik("Terugdraaien"); a.klik("Zeker terugdraaien"); a.tekst("teruggedraaid"); e = a.edits()[-1]; print(e); assert len(a.edits()) == n + 1 and e["action"] == "edit" and e["title"] in ("Q100", "Q200") and e["undo"] == "1001"; a.sluit()

def uitspraken():
    """Infobox en Wikidata naast elkaar, en een uitspraak met bron toevoegen."""
    a = App(begin="Eén pagina", proefmodus=False, hoofdgebruiker="Hoofd@x"); v = lambda: a.js("return document.querySelector('[aria-label=\"Nieuwe tekst van de pagina\"]').value")
    a.vul("Titel of adres", "Gent"); a.klik("Pagina openen"); a.wacht("!!document.querySelector('textarea')", "veld")
    a.js("""const t=document.querySelector('textarea');t.value="{{Infobox plaats\\n| naam = Gent\\n| land = [[België]]\\n| inwoners = 270.000<ref>{{Citeer web|url=https://bron.be/a|titel=Bron A}}</ref>\\n}}\\n"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))""")
    a.klik("Wikidata"); a.tekst("Bron: stad.gent"); a.tekst("1 januari 2024."); a.beeld("u1-gegevens")
    a.klik("Vergelijken met de infobox"); a.tekst("Verschilt"); a.tekst("Gelijk: 1."); a.tekst("Alleen op Wikidata"); a.beeld("u2-vergelijken")
    # van het artikel naar Wikidata: eerst de waarschuwing, dan pas de tweede waarde
    n = len(a.edits()); a.klik("Toevoegen op Wikidata"); a.tekst("Uitspraak toevoegen aan Q100"); a.tekst("https://bron.be/a"); a.vul("Geldt op", "1 januari 2025"); a.beeld("u3-uitspraak")
    a.js("[...document.querySelectorAll('.uitspraak button')].find(b=>b.innerText.trim()==='Toevoegen op Wikidata').click()"); a.tekst("Er staat al een andere waarde: 265086 (2024-01-01)"); assert len(a.edits()) == n; a.beeld("u4-botst")
    a.js("document.querySelector('.uitspraak input[type=checkbox]').click()"); a.klik("Toch toevoegen"); a.tekst("Q100: opgeslagen op Wikidata."); e = a.edits()[-1]; oud, c = json.loads(e["data"])["claims"]; assert oud["id"] == "Q100$1" and oud["rank"] == "normal" and oud["references"] and c["rank"] == "preferred"
    assert c["mainsnak"]["datavalue"]["value"] == {"amount": "+270000", "unit": "1"} and c["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] == "+2025-01-01T00:00:00Z" and c["references"][0]["snaks"]["P854"][0]["datavalue"]["value"] == "https://bron.be/a"
    a.tekst("Gelijk: 2.")
    # van Wikidata naar het artikel
    a.js("[...document.querySelectorAll('tr')].find(r=>r.innerText.startsWith('burgemeester')).querySelector('button').click()"); a.wacht("document.querySelector('[aria-label=\"Nieuwe tekst van de pagina\"]').value.includes('burgemeester = Mathias')", "overgenomen"); print(v()[:220]); assert "Bron A" in v()
    # vanuit de lijst meteen naar de vergelijking
    a.nieuwtab("Wikidata"); a.vul("Artikelen, één", "Brugge\nGent"); a.klik("Nakijken op Wikidata"); a.klik("Infobox vergelijken"); a.tekst("Gelijk: 3."); a.beeld("u6-uit-lijst"); a.klik("Wikidata")
    # nieuw item: zonder "wat is het" kan het niet
    a.nieuwtab("Wikidata"); a.vul("Artikelen, één", "Damme"); a.klik("Nakijken op Wikidata"); a.klik("Item zoeken"); a.tekst("Het nieuwe item is een")
    assert a.js("return [...document.querySelectorAll('button')].find(b=>b.innerText.trim().startsWith('Nieuw item maken')).disabled")
    a.vul("Het nieuwe item is een", "mens"); a.klik("mens"); a.beeld("u5-nieuw-item"); a.klik("Nieuw item maken"); a.js("[...document.querySelectorAll('button')].find(b=>/^(Toch|Zeker|Ja|Nieuw item maken)/.test(b.innerText.trim()))?.click()"); a.tekst("Q300: nieuw item"); d = json.loads(a.edits()[-1]["data"]); print(d); assert d["claims"][0]["mainsnak"]["datavalue"]["value"]["id"] == "Q5"
    a.nieuwtab("Logboek"); a.tekst("nieuw item voor Damme"); a.sluit()

def nieuwe_pagina():
    a = App(begin="Eén pagina", proefmodus=False, hoofdgebruiker="Hoofd@x")
    a.vul("Titel of adres", "gloednieuw onderwerp"); a.klik("Pagina openen"); a.tekst("gloednieuw onderwerp bestaat nog niet."); a.tekst("Nieuw artikel beginnen"); a.vul("Titel of adres", "Wikipedia:gloednieuw onderwerp"); a.klik("Pagina openen"); a.klik("Nieuwe pagina maken"); a.wacht("!!document.querySelector('textarea')", "bewerkveld")
    a.vul("Nieuwe tekst van de pagina", "'''Iets''' is iets."); a.vul("Bewerkingssamenvatting", "nieuw artikel"); a.klik("Publiceren"); a.tekst("Wikipedia:gloednieuw onderwerp: gepubliceerd."); e = a.edits(); print(e); assert e == [{"title": "Wikipedia:gloednieuw onderwerp", "text": "'''Iets''' is iets.", "summary": "nieuw artikel"}]
    a.klik("Terugdraaien"); a.klik("Definitief"); a.tekst("een nieuwe pagina kun je niet terugdraaien"); a.klik("Nieuwste versie bewerken"); a.wacht("document.querySelector('textarea')?.value.includes('is iets')", "bestaat nu")
    a.vul("Nieuwe tekst van de pagina", "'''Iets''' is meer."); a.vul("Bewerkingssamenvatting", "beter"); a.klik("Publiceren"); a.wacht("document.querySelector('[role=status]').innerText.includes('gepubliceerd')", "tweede"); assert a.edits()[-1]["pageid"] == "501"
    a.sluit()

def vertalen():
    a = App(begin="Nieuw artikel", proefmodus=False, hoofdgebruiker="Hoofd@x"); a.klik("Losse vertalingen"); a.tekst("Artikel vertalen")
    a.js("[...document.querySelectorAll('.tab')].find(x=>x.innerText.startsWith('Nieuw artikel')).querySelector('.dicht').click()"); time.sleep(.3)
    a.vul("Adres of titel", "https://en.wikipedia.org/wiki/Example_tram"); a.klik("Bron ophalen"); a.tekst("0 van 2 secties nagekeken"); a.tekst("AI-ontwerp voor 2 lege secties")
    b = a.js("return document.querySelector('[aria-label=\"Bron van Inleiding\"]').value"); print(b); assert "[[Tram|tram]] in [[Gent|Ghent]]" in b and "{{Citeer web |achternaam=Doe" in b and "bezochtdatum=2009-05-03" in b and "Local.png" not in b
    a.js("document.querySelector('details').open=true"); a.tekst("Nowhere"); a.tekst("Weird"); a.beeld("x1-bron")
    a.klik("AI-ontwerp voor 2"); a.tekst("2 secties vertaald", duur=60); a.tekst("Getallen uit de bron die ontbreken: 1972"); a.tekst("Getallen die niet in de bron staan: 1973"); a.tekst("Links die niet in de bron staan zijn weggehaald: Nergens"); a.tekst("Ze staan onderaan deze sectie"); a.beeld("x2-ontwerp")
    v = lambda k: a.js("return document.querySelector('[aria-label=\"Vertaling van " + k + "\"]').value"); t = v("Inleiding"); print(t, "|", v("History")); assert "1950.<ref>{{Citeer web" in t and "bij Nergens." in t
    # als kladblok mag het onaf
    a.vul("Titel op de", "Voorbeeldtram (Gent)"); a.klik("Plaatsen"); a.tekst("Gebruiker:Hoofd/Voorbeeldtram (Gent): geplaatst."); e = a.edits()[0]; print(e)
    assert "[[:Categorie:Tram]]" in e["text"] and "{{Bronvermelding anderstalige Wikipedia|taal=en|titel=Example tram|oldid=4242|datum=" in e["text"] and "nog niet volledig nagekeken" in e["summary"] and "[[:en:Example tram]]" in e["summary"]
    assert a.js("return [...document.querySelectorAll('footer option')][1].disabled")
    a.vul("Vertaling van History", "== Geschiedenis ==\nDe lijn werd in 1972 met 5,5 km verlengd."); time.sleep(.6); a.js("[...document.querySelectorAll('article input[type=checkbox]')].forEach(x=>x.click())"); a.tekst("2 van 2 secties nagekeken"); time.sleep(.6)
    # blijft bewaard over tabbladen heen
    a.nieuwtab("Logboek"); a.tekst("Vertaald vanaf"); a.tab("Voorbeeldtram"); a.tekst("2 van 2 secties nagekeken")
    a.vul("Plaatsen als", "false") if False else a.js("const s=document.querySelector('footer select');s.selectedIndex=1;s.dispatchEvent(new Event('change',{bubbles:true}))"); time.sleep(.3); a.klik("Plaatsen"); a.wacht("document.querySelector('[role=status]').innerText.includes('Voorbeeldtram (Gent): geplaatst.')&&!document.querySelector('[role=status]').innerText.includes('Gebruiker')", "artikel"); a.beeld("x3-geplaatst"); a.tekst("Koppelen op Wikidata")
    e = a.edits()[-1]; print(e); assert e["title"] == "Voorbeeldtram (Gent)" and "\n[[Categorie:Tram]]" in e["text"] and "volledig nagekeken" in e["summary"] and "1972" in e["text"]
    a.sluit()

def docsbeelden():
    """Schermafdrukken voor de README, in het Engels: BEELDEN=map python3 test/e2e.py docsbeelden"""
    en = json.load(open(HIER + "/../src/talen/en.json")); a = App(begin=None, taal="en", proefmodus=False, hoofdgebruiker="Hoofd@x")
    k = lambda n: a.klik(en.get(n, n)); v = lambda n, w: a.vul(en.get(n, n), w); t = lambda n: a.tekst(en.get(n, n))
    echt = lambda naam: (a.js("document.querySelectorAll('option').forEach(o=>{if(o.textContent==='127.0.0.1')o.textContent='nl.wikipedia.org'})"), a.beeld(naam))
    a.tekst("What do you want to do?"); echt("start")
    a.keuze(en["Vandalismebestrijding"]); k("Wijzigingen ophalen"); a.tekst("HAHA kaas"); a.beeld("vandalism")
    a.nieuwtab(en["Eén pagina bewerken"]); v("Titel of adres", "Gent"); k("Pagina openen"); a.wacht("!!document.querySelector('textarea')", "veld")
    a.js("""const t=document.querySelector('textarea');t.value="{{Infobox plaats\\n| naam = Gent\\n| land = [[België]]\\n| inwoners = 270.000<ref>{{Citeer web|url=https://voorbeeld.be/a|titel=Bevolkingscijfers}}</ref>\\n}}\\n"+t.value;t.dispatchEvent(new Event('input',{bubbles:true}))""")
    k("Wikidata"); a.tekst("stad.gent"); k("Vergelijken met de infobox"); t("Verschilt"); a.beeld("wikidata")
    a.nieuwtab(en["Botwijzigingen"]); k("Nieuwe taak"); v("Eén per regel, ook als [[link]] of URL", "Leuven\nGent"); k("Toevoegen"); time.sleep(.5); a.klik("2. Edits"); k("Regel toevoegen")
    a.vul("Find, rule 1", "definitif"); a.vul("Replace with, rule 1", "definitief")
    a.klik("3. Review"); k("Voorstellen berekenen"); a.wacht("document.body.innerText.includes('definitief')", "voorstel"); a.beeld("review"); a.sluit()

def talen():
    """Elke taal start, wisselt van schrijfrichting, en laat geen Nederlandse schermtekst achter."""
    nl = json.load(open(HIER + "/../src/talen/en.json"))
    a = App(begin=None, taal="en"); a.tekst("What do you want to do?"); a.beeld("80-engels")
    resten = {}
    for b in ["Bot edits", "Fighting vandalism", "Link maintenance", "Edit a single page", "Assess and improve articles", "New article", "Wikidata", "Outdated sentences", "Log"]:
        a.nieuwtab(b); time.sleep(.8)
        t = a.js("return document.querySelector('main, section')?.parentElement.innerText ?? ''")
        r = [z for z in t.split("\n") if __import__('re').search(r"\b(het|een|niet|geen|naar|voor|wordt|pagina's|deze|nog)\b", z)]
        if r: resten[b] = r
    print("Nederlandse resten:", resten); assert not resten
    a.nieuwtab("Bot edits"); a.klik("New task"); a.tekst("Get pages"); a.vul("Category", "Werk"); a.klik("Get"); a.tekst("5 pages found, 5 new in the list."); a.beeld("81-engels-lijst")
    a.nieuwtab("Bot edits")
    a.js("document.querySelector('.plus').click()"); time.sleep(.4)
    for k, zin in [("ar", "ماذا تريد أن تفعل؟"), ("zh", "你想做什么？"), ("hi", "आप क्या करना चाहते हैं?"), ("es", "¿Qué quieres hacer?"), ("fr", "Que voulez-vous faire ?"), ("bn", "আপনি কী করতে চান?"), ("pt", "O que quer fazer?"), ("id", "Apa yang ingin Anda lakukan?"), ("ur", "آپ کیا کرنا چاہتے ہیں؟"), ("nl", "Wat wil je doen?")]:
        a.js("const e=document.querySelector('header select');e.value=arguments[0];e.dispatchEvent(new Event('change',{bubbles:true}))", k)
        a.tekst(zin); assert k == 'en' or 'Bot edits' not in a.tabs(), a.tabs(); a.beeld("82-" + k)
        assert a.js("return document.documentElement.dir") == ("rtl" if k in ("ar", "ur") else "ltr"), k
        assert a.js("return document.documentElement.scrollWidth<=innerWidth"), "te breed in " + k
    a.sluit()

def aitaal():
    """De AI krijgt de schermtaal mee voor haar uitleg, en bij Nederlands niets extra."""
    for taal, knop, onderwerp, zin in [("en", "Start with AI chat", "What is it about?", "Schrijf deze velden in het Engels"), ("nl", "Beginnen met AI-chat", "Waarover gaat het", None)]:
        a = App(begin="New article" if taal == "en" else "Nieuw artikel", taal=taal)
        a.vul(onderwerp, "testtram"); a.klik(knop); a.beeld("85-chat-" + taal); a.vul("Message to the AI" if taal == "en" else "Bericht aan de AI", "Zoek bronnen"); a.klik("Send" if taal == "en" else "Versturen"); a.tekst("Ik vond een jaarverslag.", duur=60)
        s = " ".join(http("GET", "http://127.0.0.1:8099/systeem")); assert (zin in s) if zin else "De redacteur leest" not in s; a.sluit()

def zinnen_alle():
    zinnen("a-claude", False, "3 zinnen beoordeeld, 2 voorstellen")
    r, h = zinnen("b-terugval", True, "de rest ging via de API", terugval_api=True); assert r.count("claude_code") == 1 and {x[1] for x in h} == {"Anthropic API"}
    r, h = zinnen("c-limiet", True, "De limiet van Claude Code is bereikt"); assert "api" not in r and {x[0] for x in h} == {"kandidaat"}
    r, h = zinnen("d-api", False, "3 zinnen beoordeeld", ai_route="api"); assert "claude_code" not in r

def rechtsnaarlinks():
    a = App(begin=None, taal="ar", proefmodus=False); a.tekst("ماذا تريد أن تفعل؟")
    a.nieuwtab("مقالة جديدة"); time.sleep(.6); a.beeld("83-arabisch-artikel")
    a.nieuwtab("تعديل صفحة واحدة"); time.sleep(.6); a.vul("عنوان أو رابط", "Gent"); a.klik("فتح"); a.wacht("!!document.querySelector('textarea.mono')", "wikitekst")
    assert a.js("return getComputedStyle(document.querySelector('textarea.mono')).direction") == "ltr"
    a.beeld("84-arabisch-pagina"); a.sluit()

def andere_wikis():
    """Per tabblad een wiki. De nepwiki's hebben dezelfde titels, paginanummers en revisies, dus elke verwisseling valt op."""
    a = App(begin=None, proefmodus=False, hoofdgebruiker="Hoofd@x"); W = "Wiki voor dit tabblad"; ed = lambda: a.edits()[-1]
    status = lambda t: a.wacht("document.querySelector('[role=status]').innerText.includes(%s)" % json.dumps(t), t)
    leeg = lambda: a.js("document.querySelector('.plus').click()") or time.sleep(.4)
    a.tekst("Wat wil je doen?"); a.vul(W, "+"); a.vul("Taalcode of adres", "https://en.wikipedia.org.kwaad.com/"); a.klik("Toevoegen"); a.tekst("Dit is geen wiki van Wikimedia"); a.vul("Taalcode of adres", "en"); a.beeld("m0-toevoegen"); a.klik("Toevoegen")
    a.wacht("document.querySelector('.wiki select')?.value==='en.wikipedia.org'", "en gekozen"); a.tekst("Alleen op"); a.tekst(": en.wikipedia.org"); a.beeld("m1-start-en")
    assert a.js("return [...document.querySelectorAll('section li button')].filter(b=>b.disabled).length") == 4
    # taak op enwiki
    a.keuze("Botwijzigingen"); a.klik("Nieuwe taak"); a.vul("Categorie", "category:Work"); a.klik("Ophalen"); a.tekst("1 pagina's gevonden, 1 nieuw")
    a.klik("2. Bewerkingen"); a.tekst("Correcties voor Nederlandse tekst en sjablonen staan hier niet"); assert "DEFAULTSORT" not in a.js("return document.body.innerText")
    a.klik("Regel toevoegen"); a.vul("Zoek, regel 1", "teh"); a.vul("Vervang door, regel 1", "the"); a.vul("Toevoegen, één per regel", "New"); a.klik("Opslaan"); a.beeld("m2-regels")
    a.tekst("Taak opgeslagen."); a.klik("3. Beoordelen"); a.klik("Voorstellen berekenen"); a.wacht("document.querySelector('.tab[data-actief=true] .wiki')?.innerText==='en'", "merk en"); a.tekst("Goedkeuren en publiceren", duur=40); a.beeld("m3-voorstel")
    a.klik("Goedkeuren en publiceren"); a.tekst("Je bot heeft nog geen toestemming op en.wikipedia.org"); assert a.edits() == []
    a.klik("Instellingen"); a.tekst("Andere wiki's"); a.vul("Bot heeft toestemming op en.wikipedia.org", True); a.beeld("m4-instellingen"); a.klik("Opslaan"); a.tekst("Instellingen opgeslagen."); a.tab("Taak 1")
    a.klik("Goedkeuren en publiceren"); a.tekst("Gent: gepubliceerd."); e = ed(); print(e)
    assert e["wiki"] == "en.wikipedia.org" and "is the city. [[File:teh.jpg|thumb|x]]" in e["text"] and e["text"].rstrip().endswith("[[Category:Old]]\n[[Category:New]]") and e["summary"] == "teh → the; category New added", e
    # dezelfde titel los bewerkt op twee wiki's
    T = "document.querySelector('textarea.mono')?.value"
    a.nieuwtab("Eén pagina bewerken"); a.vul("Titel of adres", "Gent"); assert "en.wikipedia.org" not in a.js("return document.querySelector('header .modus').innerText")
    a.klik("Pagina openen"); a.wacht(T + "?.includes('is een stad')", "nl-tekst"); a.vul("Nieuwe tekst van de pagina", "NL-tekst"); a.vul("Bewerkingssamenvatting", "x"); a.klik("Publiceren"); status("gepubliceerd")
    assert "wiki" not in ed() and ed()["text"] == "NL-tekst", ed()
    leeg(); assert a.js("return document.querySelector('.wiki select').value") == "", "een nieuw tabblad begint op de standaardwiki"
    a.vul(W, "en.wikipedia.org"); a.keuze("Eén pagina bewerken"); a.vul("Titel of adres", "https://fr.wikipedia.org/wiki/Gent"); a.klik("Pagina openen"); a.tekst("Dit adres hoort bij fr.wikipedia.org")
    a.vul("Titel of adres", "Gent"); a.klik("Pagina openen"); a.wacht(T + "?.includes('Ghent')", "en-tekst"); a.beeld("m5-pagina-en"); assert "Dode links herstellen" not in a.js("return document.body.innerText")
    a.vul("Nieuwe tekst van de pagina", "EN-text"); a.vul("Bewerkingssamenvatting", "y"); a.klik("Publiceren"); status("gepubliceerd")
    assert ed()["wiki"] == "en.wikipedia.org" and ed()["text"] == "EN-text" and "bot" not in ed(), ed()
    # vandalisme op twee wiki's, met dezelfde revisienummers
    leeg(); a.vul(W, "+"); a.vul("Taalcode of adres", "fr"); a.klik("Toevoegen"); a.wacht("document.querySelector('.wiki select')?.value==='fr.wikipedia.org'", "fr"); a.keuze("Vandalismebestrijding"); a.klik("Wijzigingen ophalen"); a.tekst("Tram 1")
    a.wacht("document.querySelector('.sam input')?.value==='Annulation de la modification 3103 de ~2026-77'", "Franse samenvatting"); a.beeld("m6-vandalisme-fr"); a.klik("Terugdraaien"); a.tekst("Tram 1: teruggedraaid.")
    assert ed()["wiki"] == "fr.wikipedia.org" and ed()["undo"] == "3103", ed()
    a.klik("Bericht schrijven"); assert a.js("return document.querySelector('.bericht input').value") == "Your edit to Tram 1"; a.klik("Niet sturen")
    a.nieuwtab("Vandalismebestrijding"); a.klik("Wijzigingen ophalen"); a.tekst("Tram 1"); a.wacht("document.querySelector('.sam input')?.value.startsWith('Wijziging door')", "op nlwiki staat revisie 3103 er nog")
    # logboek en herstarten
    a.nieuwtab("Logboek"); a.tekst("fr.wikipedia.org"); a.beeld("m7-logboek"); assert [r[0] for r in a.db("SELECT DISTINCT wiki FROM taak ORDER BY 1")] == ["127.0.0.1", "en.wikipedia.org"]
    merk = lambda: a.js("return [...document.querySelectorAll('.tab .wiki')].map(b=>b.innerText)")
    m = merk(); assert m == ["en", "en", "fr"], m
    time.sleep(.6); http("DELETE", a.u); time.sleep(1); a.start(); a.tekst("Wat wil je doen?"); a.wacht("document.querySelectorAll('.tab .wiki').length===3", "tabbladen houden hun wiki"); a.sluit()

def beoordelen():
    """Werkpunten zoeken in een lijst artikelen, de AI erbij halen en ze in de editor oplossen."""
    a = App(begin="Artikelen beoordelen", proefmodus=False, hoofdgebruiker="Hoofd@x"); ed = lambda: a.edits()[-1]
    a.vul("Toevoegen uit een categorie", "Werk"); a.klik("Toevoegen"); a.tekst("5 titels toegevoegd."); a.vul("Artikelen, één titel per regel", a.js("return document.querySelector('textarea').value") + "\nVoorbeeldtram\nBestaat niet"); a.klik("Nakijken"); a.tekst("7 artikelen nagekeken.", duur=40)
    kies = lambda t: a.js("[...document.querySelectorAll('nav .rijknop')].find(b=>b.innerText.startsWith(arguments[0])).click()", t) or time.sleep(.3)
    kies("Omleiding"); a.tekst("Doorverwijzing"); kies("Voorbeeldtram"); a.tekst("Deze zin lijkt verouderd, door \"momenteel\"."); kies("Brugge"); a.tekst("Er staat geen afbeelding in.")
    a.klik("Ook door de AI laten nakijken"); a.tekst("1 punten zijn weggelaten", duur=60); a.tekst("Netjes is een waardeoordeel."); assert "Verzonnen punt" not in a.js("return document.body.innerText"); a.beeld("o1-punten")
    a.klik("Verbeteren"); a.wacht("!!document.querySelector('aside') && !!document.querySelector('textarea.mono')", "editor met werkpunten"); a.tekst("Nog open: ")
    a.klik("Tonen"); assert a.js("const t=document.querySelector('textarea.mono');return t.value.slice(t.selectionStart,t.selectionEnd)") == "Brugge is netjes."
    a.klik("AI-voorstel"); a.wacht("document.querySelector('textarea.mono').value.includes('Brugge is een stad.')", "voorstel in de tekst", duur=60); a.beeld("o2-editor")
    p = http("GET", "http://127.0.0.1:8099/prompts")[-1]; assert "Wijzig alleen dit stuk" in p and "Brugge is netjes." in p; assert a.edits() == [], "niets opgeslagen zonder goedkeuring"
    n = a.js("return [...document.querySelectorAll('aside li')].length"); a.js("document.querySelector('aside .vink input').click()"); a.tekst(f"Nog open: {n - 1}")
    a.klik("AI-voorstel"); a.tekst("Dit stuk staat niet meer zo in je tekst."); a.js("[...document.querySelectorAll('aside button')].find(b=>b.innerText==='Sjabloon').click()"); a.tekst("Parameters tonen")
    a.klik("Publiceren"); a.wacht("document.querySelector('[role=status]').innerText.includes('gepubliceerd')", "gepubliceerd"); print(ed()); assert "Brugge is een stad." in ed()["text"] and "nagekeken door mens" in ed()["summary"]
    a.tab("Artikelen beoordelen"); kies("Gent"); a.vul("Ook dode links zoeken", True); a.klik("Opnieuw nakijken"); a.tekst("Dode links met een archiefversie: 1.", duur=40); kies("Brugge"); a.tab("Brugge")
    # werkpunten blijven bij het tabblad en overleven een herstart
    time.sleep(.6); http("DELETE", a.u); time.sleep(1); a.start(); a.tekst("Wat wil je doen?"); a.tab("Brugge"); a.tekst(f"Nog open: {n - 1}"); a.tab("Artikelen beoordelen"); a.tekst("Netjes is een waardeoordeel.")
    a.sluit()

def donker():
    """Schermen met een donker systeemthema en in een smal venster."""
    env["GTK_THEME"] = "Adwaita:dark"
    a = App(begin=None, gebruiker=""); a.tekst("nog geen Wikipedia-account"); a.beeld("d1-start"); a.keuze("Vandalisme"); a.klik("Wijzigingen ophalen"); a.tekst("HAHA kaas"); a.beeld("d2-vandalisme")
    a.nieuwtab("Eén pagina"); a.vul("Titel of adres", "Gent"); a.klik("Pagina openen"); a.wacht("!!document.querySelector('textarea')", "veld"); a.beeld("d3-editor")
    a.klik("Instellingen"); a.tekst("Botaccount"); a.beeld("d5-inst")
    http("POST", a.u + "/window/rect", {"width": 760, "height": 560}); time.sleep(.6); a.tab("Vandalisme"); a.tekst("HAHA"); a.beeld("d4-smal"); a.sluit(); del env["GTK_THEME"]

def schermen():
    a = App(begin=None, proefmodus=False, hoofdgebruiker="Hoofd@x"); a.tekst("Wat wil je doen?"); a.beeld("s1-start")
    a.js("document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'é',code:'Digit2',bubbles:true}))"); a.tekst("Geen wijzigingen in de lijst")
    a.klik("Wijzigingen ophalen"); a.tekst("3 wijzigingen opgehaald."); a.tekst("Dit zijn 2 opeenvolgende wijzigingen van ~2026-77"); a.tekst("HAHA kaas")
    assert a.js("return [...document.querySelectorAll('.risico')].map(x=>x.innerText)") == ["97%", "71%", "8%"]
    a.klik("Laat AI 2 bekijken"); a.tekst("2 wijzigingen beoordeeld", duur=60); a.tekst("Vandalisme volgens de AI."); a.beeld("s2-vandalisme")
    a.klik("Andere wijzigingen van"); a.tekst("Fietspad"); a.tekst("teruggedraaid. grapje")
    a.toets("t"); a.tekst("Tram 1: teruggedraaid."); e = a.edits(); print(e); assert e[0]["undo"] == "3103" and e[0]["undoafter"] == "3101" and "~2026-77" in e[0]["summary"]
    a.tekst("Nieuweling, bewerkingen: 3"); a.tekst("beste vervoermiddel"); a.klik("Terugdraaien"); a.tekst("Uitleg geven aan Nieuweling?"); a.klik("Bericht schrijven"); a.beeld("s3-bericht")
    a.klik("Plaatsen op overlegpagina"); a.tekst("Bericht geplaatst"); e = a.edits()[-1]; print(e); assert e["title"] == "User talk:Nieuweling" and e["text"].endswith("artikel. ~~~~")
    # tabbladen: lijst blijft staan na wisselen
    a.nieuwtab("Eén pagina bewerken"); a.vul("Titel of adres", "https://nl.wikipedia.org/wiki/Leuven"); a.klik("Pagina openen"); a.wacht("!!document.querySelector('textarea')", "bewerkveld")
    a.vul("Nieuwe tekst van de pagina", "Leuven is een stad in Vlaams-Brabant."); time.sleep(.5); a.beeld("s4-pagina"); print(a.tabs())
    a.tab("Vandalisme"); a.tekst("Een bus rijdt op straat."); a.toets("o"); a.tekst("Geen wijzigingen in de lijst"); a.klik("Wijzigingen ophalen"); a.tekst("wijzigingen opgehaald.")
    assert "Bus" not in a.js("return document.querySelector('nav ul,main nav').innerText")
    a.tab("Leuven"); a.wacht("document.querySelector('textarea')?.value.includes('Vlaams-Brabant')", "concept")
    # conflict: eigen tekst blijft, vergeleken met de nieuwste versie
    a.vul("Bewerkingssamenvatting", "herschreven"); http("GET", "http://127.0.0.1:8099/bewerk_leuven"); a.klik("Publiceren"); a.wacht("[...document.querySelectorAll('.fout')].some(x=>x.innerText.includes('je tekst is bewaard'))", "conflictmelding"); a.toets("d"); a.tekst("Extra definitif."); a.beeld("s5-conflict"); a.klik("Bewerken")
    assert a.js("return document.querySelector('textarea').value") == "Leuven is een stad in Vlaams-Brabant."
    a.vul("Bewerkingssamenvatting", "herschreven"); a.klik("Publiceren"); a.tekst("Leuven: gepubliceerd."); a.klik("Nieuwste versie bewerken"); a.wacht("!!document.querySelector('textarea')", "opnieuw")
    # links en IABot
    a.nieuwtab("Linkonderhoud"); a.vul("Eén titel of adres", "Gent\nBrugge"); a.beeld("s6-links"); a.klik("IABot openen"); a.tekst("apart venster"); time.sleep(2)
    h = http("GET", a.u + "/window/handles")["value"]; print(h, http("GET", "http://127.0.0.1:8099/iabot-log"))
    hier = http("GET", a.u + "/window")["value"]; ander = [x for x in h if x != hier]
    if ander:
        http("POST", a.u + "/window", {"handle": ander[0]}); print(a.js("return [document.querySelector('textarea').value, typeof window.__TAURI_INTERNALS__]")); assert a.js("return document.querySelector('textarea').value") == "Gent\nBrugge"
        a.js("window.R='wacht';window.__TAURI_INTERNALS__.invoke('instellingen').then(()=>window.R='TOEGELATEN',e=>window.R='geweigerd: '+e)"); time.sleep(1); r = a.js("return window.R"); print(r); assert r.startswith("geweigerd"); http("DELETE", a.u + "/window"); http("POST", a.u + "/window", {"handle": hier})
    http("GET", "http://127.0.0.1:8099/iabot-klaar"); a.klik("Nakijken wat er wijzigde"); a.tekst("InternetArchiveBot: 1 bron gered"); assert "Brugge:" not in a.js("return document.body.innerText")
    a.klik("Dode links zoeken"); a.tekst("2 pagina's bekeken", duur=40); print(a.tabs()); a.beeld("s7-dodelinks")
    # herstarten: startscherm vooraan, tabbladen terug
    n = len(a.tabs()); time.sleep(.6); http("DELETE", a.u); time.sleep(1); a.start(); a.tekst("Wat wil je doen?"); print(a.tabs()); assert len(a.tabs()) == n + 1; a.beeld("s8-herstart")
    a.tab("Dode links"); a.tekst("Goedkeuren en publiceren"); a.sluit()

if __name__ == "__main__":
    if sys.argv[1:]: [globals()[n]() for n in sys.argv[1:]]; print("GEKOZEN TESTS GOED"); sys.exit()
    editor()
    schermen()
    donker()
    beoordelen()
    andere_wikis()
    talen()
    rechtsnaarlinks()
    terugdraaien()
    vertalen()
    nieuwe_pagina()
    nieuw_artikel()
    gegevens()
    uitspraken()
    probleemlijst()
    toetsen()
    verder()
    nieuw()
    werkbank()
    aitaal()
    zinnen_alle()
    print("ALLES GOED")
