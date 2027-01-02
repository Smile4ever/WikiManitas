"""Simulated Wikipedia and AI service for local tests: python3 test/mock_server.py 8099"""

import functools, hashlib, io, json, os, sys, threading, time, zipfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlparse

P = int(sys.argv[1]) if len(sys.argv) > 1 else 8099
Z1 = "Het netwerk telt momenteel 40 [[tramhalte|haltes]].<ref>{{Citeer web|url=http://oud.example|titel=Oud}}</ref>"
Z2 = "De nieuwe versie zal in 2009 verschijnen."
Z3 = "Het pakket wordt momenteel door 300 bedrijven gebruikt."
PAG = {
    1: [
        "Voorbeeldtram",
        "'''Voorbeeldtram''' is een tramnet. " + Z1 + "\n\n== Geschiedenis ==\nHet net opende in 1950.",
    ],
    2: ["Voorbeeldsoftware", "'''Voorbeeldsoftware''' is een programma. " + Z2 + " " + Z3],
}
CATS = {
    "Categorie:Informatica": ([2], []),
    "Categorie:Mobiliteit": ([], ["Categorie:Tram"]),
    "Categorie:Tram": ([1], ["Categorie:Mobiliteit"]),
}
# Does what Firepatrol does on the page of a change, and also tries to patrol without a key.
SCRIPT = """// ==UserScript==
// @name        Firepatrol
// @namespace   itsafeature.org
// @version     1.0
// @description About Firepatrol
// @match       https://*/*diff=*
// @match       http://*/*diff=*
// @grant       window.close
// @grant       GM_notification
// ==/UserScript==
document.querySelector('.patrollink a')?.click();
document.addEventListener('keydown', async (e) => {
  const next = document.querySelector('#differences-nextlink'), patrol = document.querySelector('.patrollink a');
  if (e.key === 'm' && location.href.includes('diff')) {
    if (patrol) { patrol.click(); await GM.notification({ text: 'Patrolled!', timeout: 1000 }); }
    if (next) window.location.href = next; else setTimeout(() => window.close(), 200);
  }
  if (e.key === 't') { document.querySelector('.mw-thanks-thank-link')?.click(); setTimeout(() => document.querySelectorAll('.mw-thanks-thank-link')[1]?.click(), 100); }
});
"""


@functools.cache
def addon():
    """The file of an extension on the simulated addons.mozilla.org."""
    b = io.BytesIO()
    m = {
        "manifest_version": 3,
        "name": "Closer",
        "version": "1.0",
        "browser_specific_settings": {"gecko": {"id": "deletetabnorestart@hugsmile.eu"}},
        "content_scripts": [{"matches": ["<all_urls>"], "js": ["a.js"]}],
        "permissions": ["tabs"],
    }
    with zipfile.ZipFile(b, "w") as z:
        z.writestr("manifest.json", json.dumps(m))
        z.writestr("a.js", "")
    return b.getvalue()


PATROL = []  # after /patrol: the changes that wait for a patroller
EDITS = []
AWAY = [0]
QUOTA = []
ROUTES = []
WORK = {
    11: [
        "Gent",
        "'''Gent''' is een stad. Het is definitif de de mooiste [[Stad|stad]].\n\n==Kop==\nTekst.<ref>{{Citeer web |url=http://127.0.0.1:%d/dood |titel=Oud |bezochtdatum=3 mei 2009}}</ref>\n\n[[Categorie:Oud]]"
        % P,
    ],
    12: ["Brugge", "Brugge is netjes.\n\n==Kop==\n[[Categorie:Oud]]"],
    13: ["Omleiding", "#DOORVERWIJZING [[Gent]]"],
    14: ["Bezig", "{{meebezig}} definitif"],
    15: ["Leuven", "Leuven heeft een definitif plan. {{x|definitif}}\n\n[[Categorie:Oud]]"],
}
WORK[16] = [
    "Astronomie",
    "De [[Mercurius]] draait om de zon. De god [[mercurius|Mercurius]] is wiens naam hij draagt, zie [[Gent]]. Een definitif besluit.\n\n{{Infobox hemel\n| naam = Zon\n| straal = \n}}\n[[Bestand:Oud.jpg|mini|Tekst]]\n\n[[Categorie:Hemel]]",
]
WORK[17] = [
    "Mercurius",
    "Mercurius kan zijn:\n* [[Mercurius (planeet)]], een planeet\n* [[Mercurius (god)]], een Romeinse god\n{{dp}}",
]
WORK[18] = [
    "Gebruiker:T/Typo",
    '<Typo word="x" find="\\b([Dd])efinitif\\b" replace="$1efinitief" />\n<Typo word="stuk" find="(" replace="" />',
]
WORK[19] = [
    "Linkpagina",
    "Zie [http://127.0.0.1:%d/dood Titel 2009].<ref>http://127.0.0.1:%d/diep/pagina</ref> En [http://127.0.0.1:%d/bron Goed]."
    % (P, P, P),
]
WORK[20] = ["Damme", "Damme is netjes."]
WORK[21] = [
    "Wikipedia:Werklijst",
    "== Toon ==\n* [[Brugge]]: klinkt als reclame\n* [[Damme]] idem\n== Spelling ==\n* [[leuven]]: tikfout\n",
]
for n in range(25):
    WORK[100 + n] = [
        f"Groot {n}",
        "\n\n".join(
            f"Alinea {k} van pagina {n}. " + "Een gewone zin met [[een link]] en wat tekst. " * 8 for k in range(400)
        ),
    ]
VAND = {  # rev: text; the history has the newest first
    "Tram 1": (
        31,
        [(3103, "~2026-77"), (3102, "~2026-77"), (3101, "Vaste")],
        {3103: "Tram 1 rijdt.\nHAHA kaas\nLOL", 3102: "Tram 1 rijdt.\nHAHA kaas", 3101: "Tram 1 rijdt.\nSinds 1950."},
    ),
    "Fiets": (
        32,
        [(3202, "Nieuweling"), (3201, "Vaste")],
        {3202: "Een fiets is het beste vervoermiddel.", 3201: "Een fiets is een vervoermiddel."},
    ),
    "Bus": (
        33,
        [(3302, "Vaste"), (3301, "Ander")],
        {3302: "Een bus rijdt op straat.", 3301: "Een bus rijdt op staat."},
    ),
}
QRUN = []
QLOGIN = []
# Quarry's page as in its source: vars, a CodeMirror editor, and a status that goes from queued to complete.
# The page plays the user: it logs in, and clicks once the app has finished filling in.
QPAGE = """<title>Untitled - Quarry</title><script>var vars=%s</script>%s<input id=query-db value="%s"><textarea id=code>%s</textarea><div class=CodeMirror></div><a href="#" id=run-code>Submit Query</a><h4 id=query-status>-</h4>
<script>const e=document.querySelector('.CodeMirror'),c=document.getElementById('code');setTimeout(()=>{e.CodeMirror={getValue:()=>c.value,setValue:v=>{c.value=v}}},400);
const st=s=>{document.getElementById('query-status').innerHTML='Query status: <strong>'+s+'</strong>'};if(vars.qrun_id)st('complete');
document.getElementById('run-code').onclick=()=>{fetch('/api/query/run',{method:'POST',body:JSON.stringify({text:e.CodeMirror.getValue(),db:document.getElementById('query-db').value,id:vars.query_id})}).then(()=>{vars.qrun_id=(vars.qrun_id||5)+1;st('queued');setTimeout(()=>st('running'),300);setTimeout(()=>st('complete'),900)});return false};
let done=0;setInterval(()=>{if(!done&&document.title.startsWith('wikimanitas ready')){done=1;setTimeout(()=>document.getElementById('run-code').click(),1500)}},100)</script>"""
IAB = []
IABREV = {}
FRESH = {}
WD = {
    "Q100": {
        "labels": {"nl": {"value": "Gent"}, "en": {"value": "Ghent"}},
        "descriptions": {"en": {"value": "city in Belgium"}},
        "sitelinks": {"nlwiki": {"title": "Gent"}},
        "claims": {
            "P17": [
                {
                    "rank": "normal",
                    "mainsnak": {
                        "snaktype": "value",
                        "datatype": "wikibase-item",
                        "datavalue": {"type": "wikibase-entityid", "value": {"id": "Q31"}},
                    },
                }
            ],
            "P1082": [
                {
                    "rank": "preferred",
                    "mainsnak": {
                        "snaktype": "value",
                        "datatype": "quantity",
                        "datavalue": {"type": "quantity", "value": {"amount": "+265086", "unit": "1"}},
                    },
                },
                {
                    "rank": "normal",
                    "mainsnak": {
                        "snaktype": "value",
                        "datatype": "quantity",
                        "datavalue": {"type": "quantity", "value": {"amount": "+1", "unit": "1"}},
                    },
                },
            ],
            "P214": [
                {
                    "rank": "normal",
                    "mainsnak": {
                        "snaktype": "value",
                        "datatype": "external-id",
                        "datavalue": {"type": "string", "value": "123"},
                    },
                }
            ],
        },
    },
    "Q31": {"labels": {"nl": {"value": "België"}}, "sitelinks": {"nlwiki": {"title": "België"}}},
    "P17": {"datatype": "wikibase-item", "labels": {"nl": {"value": "land"}}},
    "P1082": {"datatype": "quantity", "labels": {"nl": {"value": "inwonertal"}}},
    "P6": {"datatype": "wikibase-item", "labels": {"nl": {"value": "burgemeester"}}},
    "Q5": {"labels": {"nl": {"value": "human"}}, "descriptions": {"nl": {"value": "kind"}}},
    "Q400": {"labels": {"nl": {"value": "Mathias"}}},
    "Q200": {
        "labels": {"en": {"value": "Damme"}},
        "descriptions": {"en": {"value": "town"}},
        "sitelinks": {},
        "claims": {},
    },
    "Q600": {
        "labels": {"en": {"value": "qBittorrent"}},
        "descriptions": {"en": {"value": "BitTorrent client"}},
        "sitelinks": {},
        "claims": {
            "P1324": [
                {
                    "rank": "normal",
                    "mainsnak": {
                        "snaktype": "value",
                        "datatype": "url",
                        "datavalue": {"type": "string", "value": "https://github.com/qbittorrent/qBittorrent"},
                    },
                }
            ],
            "P348": [
                {
                    "rank": "preferred",
                    "mainsnak": {
                        "snaktype": "value",
                        "datatype": "string",
                        "datavalue": {"type": "string", "value": "5.3.1"},
                    },
                }
            ],
        },
    },
}
# The population has a date and a source; the mayor only "imported from Wikipedia".
_w = lambda x: [{"snaktype": "value", "datavalue": {"value": x}}]
WD["Q100"]["claims"]["P1082"][0].update(
    qualifiers={"P585": _w({"time": "+2024-01-01T00:00:00Z", "precision": 11})},
    references=[
        {"snaks": {"P854": _w("https://stad.gent/cijfers"), "P1476": _w({"text": "Gent in cijfers", "language": "nl"})}}
    ],
)
WD["Q100"]["claims"]["P6"] = [
    {
        "rank": "normal",
        "mainsnak": {"snaktype": "value", "datavalue": {"type": "wikibase-entityid", "value": {"id": "Q400"}}},
        "references": [{"snaks": {"P143": _w({"id": "Q10000"})}}],
    }
]
WD["Q100"]["claims"]["P1082"][0]["id"] = "Q100$1"
for _c in WD["Q100"]["claims"]["P1082"]:
    _c["mainsnak"]["property"] = "P1082"
WD["Q100"]["aliases"] = {"nl": [{"language": "nl", "value": "Arteveldestad"}]}
WD.update(
    {
        "P854": {"datatype": "url", "labels": {"en": {"value": "reference URL"}}},
        "P813": {"datatype": "time", "labels": {"en": {"value": "retrieved"}}},
        "P585": {"datatype": "time", "labels": {"en": {"value": "point in time"}}},
    }
)


def _name(claims):
    """As on Wikidata, every statement has a number and every value a hash and a datatype."""
    for p, l in claims.items():
        for n, c in enumerate(l):
            c.setdefault("id", f"Q100${p}-{n}")
            c["mainsnak"]["property"] = p
            for k, s in [(p, c["mainsnak"])] + [
                (k, s)
                for m in [c.get("qualifiers", {})] + [r["snaks"] for r in c.get("references", [])]
                for k, v in m.items()
                for s in v
            ]:
                s["property"] = k
                d = s.get("datavalue")
                if d and "type" not in d:
                    d["type"] = (
                        "string"
                        if isinstance(d["value"], str)
                        else {
                            "time": "time",
                            "text": "monolingualtext",
                            "id": "wikibase-entityid",
                            "amount": "quantity",
                        }[next(x for x in d["value"] if x in ("time", "text", "id", "amount"))]
                    )
                s.setdefault("snaktype", "value")
                s.setdefault("datatype", WD.get(k, {}).get("datatype", "string"))
                s["hash"] = str(abs(hash(json.dumps(s.get("datavalue"), sort_keys=True) + k)))


for _i, _n in {
    "P17": "country",
    "P1082": "population",
    "P6": "head of government",
    "Q31": "Belgium",
    "Q400": "Mathias De Clercq",
}.items():
    WD[_i]["labels"]["en"] = {"value": _n}
WD["P214"] = {"datatype": "external-id", "labels": {"en": {"value": "VIAF ID"}}}
WD["P1476"] = {"datatype": "monolingualtext", "labels": {"en": {"value": "title"}}}
WD["P143"] = {"datatype": "wikibase-item", "labels": {"en": {"value": "imported from Wikimedia project"}}}
WD["Q10000"] = {"labels": {"en": {"value": "Dutch Wikipedia"}}}
_name(WD["Q100"]["claims"])
_name(WD["Q600"]["claims"])
WDREV = {}
WDOUD = {}
WDID = {"Gent": "Q100"}
TD = {
    "title": "Sjabloon:Infobox plaats",
    "description": {"nl": "Gegevens over een plaats"},
    "format": "block",
    "paramOrder": ["naam", "land", "inwoners", "burgemeester", "oud"],
    "params": {
        "naam": {"label": {"nl": "Naam"}, "type": "string", "required": True},
        "land": {"type": "wiki-page-name", "suggested": True},
        "inwoners": {"type": "number", "suggested": True, "description": {"nl": "Aantal inwoners"}},
        "burgemeester": {"type": "string"},
        "oud": {"deprecated": True},
    },
}
EN = "The '''Voorbeeldtram''' is a [[tram]] in [[Ghent]], opened in 1950.<ref>{{cite web |last=Doe |title=Trams |url=http://x.be |access-date=3 May 2009}}</ref> It has 12 stops near [[Nowhere]].\n[[File:Local.png|thumb|A [[tram]]]]\n\n== History ==\nThe line was extended in 1972 by {{convert|5.5|km|mi}}. {{Weird|x}}\n\n== References ==\n{{reflist}}\n\n[[Category:Trams]]\n[[Category:Odd]]"
NLNAAM = {"Tram": "Tram", "Ghent": "Gent", "Category:Trams": "Categorie:Tram"}
# Five small things: one of each kind, and the same without the dead link, because the AI would read the saved copy on the real internet.
# Slotpoort has a mistake too, but not everybody can edit it.
SMALL = {
    961: ["Kleinstad", "'''Kleinstad''' is een stad in het oosten. Er wonen 900 mensen."],
    962: [
        "Zonnestelsel",
        "De planeet die het dichtst bij de zon staat is [[Mercurius]], en pas daarna komt de volgende.",
    ],
    963: ["Oude molenweg", "De '''Oude molenweg''' is een weg uit 1650."],
    964: ["Dorpskern", "In het dorp staat een kerk. De Oude molenweg loopt daar langs."],
    965: [
        "Veerpont",
        "De pont vaart elk uur.<ref>{{Citeer web |url=http://127.0.0.1:%d/dood |titel=Dienstregeling |bezochtdatum=3 mei 2009}}</ref>"
        % P,
    ],
    966: ["Hangbrug", "Een '''hangbrug is een brug die aan kabels hangt."],
    967: ["Slotpoort", "Een '''slotpoort is de poort van een slot."],
}
SUBJECTS = {
    "kleine dingen": ["Kleinstad", "Zonnestelsel", "Oude molenweg", "Veerpont", "Slotpoort", "Hangbrug"],
    "vier dingen": ["Kleinstad", "Zonnestelsel", "Oude molenweg", "Slotpoort", "Hangbrug"],
}
PAG.update(SMALL)
WDID["Kleinstad"] = "Q701"
WD["Q701"] = {"labels": {"nl": {"value": "Kleinstad"}}, "sitelinks": {"nlwiki": {"title": "Kleinstad"}}}
PREVIOUS = {}
PROMPTS = []
TALK = [700, "TestBot", ""]
PAG.update(WORK)
PAG[791] = ["Overleg:Brugge", "== Bron ==\nWaar komt dit vandaan? An\n\n== Ander ==\nTekst"]
PAG[790] = [
    "Wikipedia:Wensen",
    "== Vervoer ==\n* [[Gent]]\n* [[Zweefbrug van X]] ([[:en:Example bridge]])\n* [[Oude tram]]",
]
REV = {i: i * 100 + 9 for i in PAG}
CATS["Categorie:Werk"] = ([11, 12, 13, 14, 15], [])
# Other wikis, deliberately with the same titles, page numbers and revisions as above: only the address differs.
OTHER = {
    "mt.wikipedia.org": {11: ["Gent", "Belt."]},
    "en.wikipedia.org": {11: ["Gent", "'''Ghent''' is teh city. [[File:teh.jpg|thumb|x]]\n\n[[Category:Old]]"]},
    "fr.wikipedia.org": {11: ["Gent", "'''Gand''' est une ville."]},
    "fi.wikipedia.org": {11: ["Gent", "Kaupunki."]},
    "de.wikipedia.org": {11: ["Gent", "Stadt."]},
}
SPACE = {
    "mt.wikipedia.org": ("mt", "Kategorija", "Stampa"),
    "en.wikipedia.org": ("en", "Category", "File"),
    "fr.wikipedia.org": ("fr", "Catégorie", "Fichier"),
    "fi.wikipedia.org": ("fi", "Luokka", "Tiedosto"),
    "de.wikipedia.org": ("de", "Kategorie", "Datei"),
}
# Talk pages on enwiki, with their articles: a stub, one that only the model can judge, one with a class in the shell, and one rated by a project.
RATED = {
    "Small": "A village.\n{{Belgium-geo-stub}}",
    "Talk:Small": "",
    "Grown": "A river.",
    "Talk:Grown": "{{Talk header}}",
    "Shelled": "A lake.",
    "Talk:Shelled": "{{WPBS|class=B|1=\n{{WikiProject Lakes}}\n}}",
    "Rated": "A hill.",
    "Talk:Rated": "{{WikiProject Hills|class=start}}",
}
HIST = {7001: "Een\nTwee\nDrie", 7002: "Een\nTwee fout\nDrie", 7003: "Een\nTwee fout\nDrie\nVier"}
AREV = {h: 1109 for h in OTHER}


# The app puts its name behind every summary. The tests look at what comes before it; where a page is saved, below, the name has to be there.
def unnamed(s):
    return "" if s == "via WikiManitas" else s.removesuffix(" via WikiManitas")


def other(host, p):
    g = lambda k: unnamed(p.get(k, ""))
    pag = OTHER[host]
    language, cat, best = SPACE[host]
    if g("meta") == "siteinfo":
        return {
            "query": {
                "general": {"lang": language},
                "namespaces": {"6": {"name": best, "canonical": "File"}, "14": {"name": cat, "canonical": "Category"}},
                "namespacealiases": [{"id": 6, "alias": "Image"}],
            }
        }
    if g("inprop") == "associatedpage":
        return {"query": {"pages": [{"ns": 1, "title": t, "associatedpage": t[5:]} for t in g("titles").split("|")]}}
    if g("ppprop") == "disambiguation":
        return {"query": {"pages": [{"title": t} for t in g("titles").split("|")]}}
    if g("prop") == "revisions" and "content" in g("rvprop") and any(t in RATED for t in g("titles").split("|")):
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 50 + k,
                        "title": t,
                        "revisions": [{"revid": 5000 + k, "slots": {"main": {"content": x}}}],
                    }
                    for k, (t, x) in enumerate(RATED.items())
                    if t in g("titles").split("|")
                ]
            }
        }
    if g("meta") == "allmessages":
        if g("amlang") == "content":
            return {"error": {"code": "x", "info": "onbekende taal"}}
        r, u = g("amargs").split("|")
        return {
            "query": {"allmessages": [{"name": "undo-summary", "content": f"Annulation de la modification {r} de {u}"}]}
        }
    if (
        g("action") == "login"
        or g("meta") == "tokens"
        or g("list") in ("users", "recentchanges")
        or g("titles").startswith("User talk:")
        or g("action") == "parse"
    ):
        return q(p)
    if g("action") == "templatedata" or g("prop") in ("revisions|langlinks|pageprops", "langlinks", "imageinfo"):
        return q(p)
    if g("meta").startswith("siteinfo|allmessages"):  # the customs of a wiki that is not built in
        names = lambda n, own, en: {str(n): {"id": n, "name": own, "canonical": en}}
        month = "tammikuu helmikuu maaliskuu huhtikuu toukokuu kesäkuu heinäkuu elokuu syyskuu lokakuu marraskuu joulukuu".split()
        asked = g("ammessages").split("|")
        return {
            "query": {
                "general": {"lang": host.split(".")[0], "linktrail": "/^([a-zäö]+)(.*)$/sDu"},
                "namespaces": {
                    **names(2, "Käyttäjä", "User"),
                    **names(6, "Tiedosto", "File"),
                    **names(10, "Malline", "Template"),
                    **names(14, "Luokka", "Category"),
                },
                "namespacealiases": [],
                "magicwords": [{"name": "defaultsort", "aliases": ["AAKKOSTUS:", "DEFAULTSORT:"]}],
                "allmessages": [
                    {"name": m, "content": month[i % 12] + ("n" if i > 11 else "")} for i, m in enumerate(asked)
                ],
            }
        }
    if g("action") == "expandtemplates":
        return {"expandtemplates": {"wikitext": "1\u00a0234|1\u00a0234\u00a0567,5"}}
    if g("prop") == "redirects":
        return {"query": {"pages": [{"title": "Malline:Viitteet", "redirects": [{"title": "Malline:Reflist"}]}]}}
    if g("generator") == "search":
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {
                                "slots": {
                                    "main": {
                                        "content": "Alku.<ref>A</ref> 3. toukokuuta 2009.<ref>B</ref>\n\n== Lähteet ==\n{{Viitteet}}\n\n== Aiheesta muualla ==\n* X"
                                    }
                                }
                            }
                        ]
                    }
                ]
                * 50
            }
        }
    # The German Wikipedia: a request, an administrator who imports, and a page that moves to the articles.
    if g("titles") == "Wikipedia:Importwünsche":
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 77,
                        "title": g("titles"),
                        "revisions": [{"revid": 1, "slots": {"main": {"content": "{{/Intro}}"}}}],
                    }
                ]
            }
        }
    if g("list") == "logevents":
        assert g("letitle") == "Benutzer:Hoofd/Example tram", p
        return {
            "query": {
                "logevents": [{"user": "Admin", "params": {"count": 9, "interwiki_title": "en:Example tram"}}],
                "pages": [{"pageid": 88, "title": g("letitle"), "revisions": [{"revid": 8801, "user": "Admin"}]}],
            }
        }
    if g("pageids") == "88":
        return {
            "curtimestamp": "2026-12-23T00:00:00Z",
            "query": {
                "pages": [{"pageid": 88, "revisions": [{"revid": 8801 + sum(e.get("pageid") == "88" for e in EDITS)}]}]
            },
        }
    if g("action") == "move":
        assert g("token") == "C+\\" and g("assert") == "user"
        EDITS.append({k: g(k) for k in ("from", "to", "reason")})
        return {"move": {"from": g("from"), "to": g("to")}}
    if g("action") == "edit" and g("title") == "Wikipedia:Importwünsche":
        assert g("assert") == "user" and g("nocreate")
        EDITS.append({k: g(k) for k in ("title", "appendtext", "summary")})
        return {"edit": {"result": "Success", "newrevid": 2}}
    if g("action") == "edit" and g("pageid") == "88":
        EDITS.append({k: g(k) for k in ("pageid", "text", "summary", "baserevid")})
        return {"edit": {"result": "Success", "newrevid": int(g("baserevid")) + 1}}
    if g("action") == "edit":
        assert g("token") == "C+\\" and g("assert") == "user"
        EDITS.append({"wiki": host, **{k: g(k) for k in ("pageid", "text", "summary", "bot", "undo") if k in p}})
        if not g("undo"):
            assert g("baserevid") == str(AREV[host])
            pag[11][1] = g("text")
            AREV[host] += 1
        return {"edit": {"result": "Success", "newrevid": 1110}}
    if g("prop") == "categoryinfo":
        assert g("titles") == "Category:Work", p
        return {"query": {"pages": [{"title": "Category:Work", "categoryinfo": {"size": 1}}]}}
    if g("list") == "categorymembers":
        assert g("cmtitle") == "Category:Work", p
        return {"query": {"categorymembers": [{"title": "Gent"}] if g("cmtype") == "page|file" else []}}
    if g("titles") in VAND or (g("revids") and int(g("revids").split("|")[0]) > 3000):
        return q(p)
    if g("prop") == "revisions" and "content" in g("rvprop"):
        return {
            "query": {
                "pages": [
                    (
                        {
                            "pageid": 11,
                            "title": t,
                            "revisions": [{"revid": AREV[host], "slots": {"main": {"content": pag[11][1]}}}],
                        }
                        if t == "Gent"
                        else {"title": t, "missing": True}
                    )
                    for t in g("titles").split("|")
                ]
            }
        }
    if g("pageids"):
        return {
            "curtimestamp": "2026-12-23T00:00:00Z",
            "query": {
                "pages": [
                    {
                        "pageid": 11,
                        "title": "Gent",
                        "revisions": [{"revid": AREV[host], "slots": {"main": {"content": pag[11][1]}}}],
                    }
                ]
            },
        }
    if g("list") == "allpages":
        return {"query": {"allpages": []}}
    if g("prop") in ("revisions", "info") and g("titles"):
        return {
            "query": {
                "pages": [
                    {
                        "title": t,
                        **(
                            {"pageid": 11, "ns": 0, "revisions": [{"revid": AREV[host]}]}
                            if t == "Gent"
                            else {"missing": True}
                        ),
                    }
                    for t in g("titles").split("|")
                ]
            }
        }
    return {"error": {"code": "x", "info": "onbekende vraag aan " + host}}


def rev(pid, r):
    return PAG[pid][1] if r % 100 >= 4 else "Oude tekst zonder de zin."


def wd(p):
    g = lambda k: p.get(k, "")
    if g("action") == "login" or g("meta") == "tokens":
        return q(p)
    if g("action") == "wbgetentities" and g("titles"):
        return {"entities": {"-1": {"missing": ""}}}
    if g("action") == "wbgetentities":
        return {
            "entities": {
                i: {"id": i, "lastrevid": WDREV.get(i, 1000), **WD[i]} if i in WD else {"id": i, "missing": ""}
                for i in g("ids").split("|")
            }
        }
    if g("action") == "wbsearchentities" and g("search") in ("human", "Mathias"):
        i = {"human": "Q5", "Mathias": "Q400"}[g("search")]
        return {"search": [{"id": i, "label": g("search"), "description": "x"}]}
    if g("action") == "wbsearchentities" and g("type") == "property":
        return {"search": [{"id": "P1082", "label": "inwonertal", "description": "count"}]}
    if g("action") == "wbsearchentities" and g("search") == "qBittorrent":
        return {
            "search": [
                {
                    "id": "Q600",
                    "label": "qBittorrent",
                    "description": "BitTorrent client",
                    "match": {"text": "qBittorrent"},
                }
            ]
        }
    if g("action") == "wbsearchentities":
        return {"search": [{"id": "Q200", "label": "Damme", "description": "town"}] if g("search") == "Damme" else []}
    assert g("token") == "C+\\" and g("assert") == "user", p
    EDITS.append({k: g(k) for k in ("action", "id", "new", "baserevid", "data", "title", "undo", "summary") if g(k)})
    if g("action") == "edit":
        i = g("title")
        assert g("undo") == str(WDREV[i]) and g("nocreate")
        WD[i] = json.loads(WDOUD[i])
        WDREV[i] += 1
        return {"edit": {"result": "Success", "newrevid": WDREV[i]}}
    d = json.loads(g("data"))
    i = g("id")
    if g("new"):
        return {"success": 1, "entity": {"id": "Q300", "lastrevid": 1}}
    if g("baserevid") != str(WDREV.get(i, 1000)):
        return {"error": {"code": "editconflict", "info": "conflict"}}
    WDOUD[i] = json.dumps(WD[i])
    WDREV[i] = WDREV.get(i, 1000) + 1
    for k in ("labels", "descriptions", "sitelinks"):
        WD[i].setdefault(k, {}).update(d.get(k, {}))
    for k in ("labels", "descriptions", "sitelinks"):
        WD[i][k] = {l: v for l, v in WD[i][k].items() if v.get("value", v.get("title"))}
    WD[i].setdefault("aliases", {}).update(d.get("aliases", {}))
    for s in d.get("sitelinks", {}).values():
        WDID[s["title"]] = i
    for c in d.get("claims", []):
        if "remove" in c:
            [l.remove(x) for l in WD[i]["claims"].values() for x in l[:] if x["id"] == c["id"]]
            continue
        if c.get("id"):
            er = WD[i]["claims"][c["mainsnak"]["property"]]
            er[[x.get("id") for x in er].index(c["id"])] = c
            continue
        WD[i].setdefault("claims", {}).setdefault(c["mainsnak"]["property"], []).append(c)
    _name(WD[i].get("claims", {}))
    return {"success": 1, "entity": {"id": i, "lastrevid": WDREV[i]}}


MESSAGE = []
# A talk page to archive by year: title -> [page id, revision, text]. Empty unless a test asks for it.
YEARS = {}


def start_years():
    talk = "User talk:TestBot"
    c = lambda y: f"Hello [[User:An|An]] 10:00, 3 May {y} (UTC)"
    YEARS.update(
        {
            talk: [
                800,
                10,
                f"{{{{Welcome}}}}\n\n== Old ==\n{c(2024)}\n\n== Later ==\n{c(2024)}\n:{c(2025)}\n\n== Undated ==\nHello\n\n== Keep ==\n{c(2025)}",
            ],
            talk + "/Archief": [801, 11, f"* [[{talk}/ArchiefDeel1|Archief deel 1]]\n\n[[Category:An]]"],
            talk + "/ArchiefDeel1": [802, 12, f"== First ==\n{c(2011)}"],
        }
    )


def years(g):
    """The answer for that talk page, or nothing if the question is about something else."""
    page = next((t for t, x in YEARS.items() if t == g("titles") or str(x[0]) in (g("pageids"), g("pageid"))), None)
    if g("action") == "discussiontoolspageinfo":
        return {"error": {"code": "badvalue"}}
    if g("list") == "allpages" and g("apnamespace") == "3":
        return {"query": {"allpages": [{"ns": 3, "title": t} for t in YEARS if "/" in t]}}
    if g("siprop") == "namespaces|namespacealiases":
        return {
            "query": {
                "namespaces": {"2": {"id": 2, "name": "Gebruiker"}, "3": {"id": 3, "name": "Overleg gebruiker"}},
                "namespacealiases": [],
            }
        }
    if g("action") == "edit" and (page or g("title").startswith("User talk:TestBot/")):
        title = page or g("title")
        assert g("assert") == "user" and g("token") == "C+\\" and not g("bot")
        if page:
            assert g("baserevid") == str(YEARS[page][1])
            YEARS[page][1] += 100
            YEARS[page][2] = g("text")
        else:
            assert g("createonly") == "1"
            YEARS[title] = [800 + len(YEARS), 20, g("text")]
        EDITS.append({"title": title, "text": g("text"), "summary": g("summary")})
        return {"edit": {"result": "Success", "pageid": YEARS[title][0], "newrevid": YEARS[title][1]}}
    if g("inprop") == "associatedpage" and page:
        return {"query": {"pages": [{"ns": 3, "title": page, "contentmodel": "wikitext", "actions": {"edit": True}}]}}
    if g("prop") == "revisions" and ("content" in g("rvprop") or g("pageids")):
        if not page:
            return (
                {"query": {"pages": [{"title": g("titles"), "missing": True}]}}
                if g("titles").startswith("User talk:TestBot/")
                else None
            )
        n, rev, text = YEARS[page]
        return {
            "curtimestamp": "2027-01-01T00:00:00Z",
            "query": {
                "pages": [
                    {"pageid": n, "title": page, "revisions": [{"revid": rev, "slots": {"main": {"content": text}}}]}
                ]
            },
        }


def q(p):
    g = lambda k: unnamed(p.get(k, ""))
    if YEARS and (r := years(g)):
        return r
    if "grant-editpage" in g("ammessages"):
        return {"query": {"allmessages": [{"name": n, "missing": True} for n in g("ammessages").split("|")]}}
    if g("meta") == "userinfo|siteinfo":
        rights = ["edit", "createpage", "move"]
        return {
            "query": {
                "userinfo": {"name": "TestBot", "groups": ["*", "user"], "rights": rights},
                "usergroups": [{"name": "user", "rights": rights}],
            }
        }
    if os.environ.get("ENGLISH") and g("meta") == "allmessages":
        r, u = g("amargs").split("|")
        return {
            "query": {
                "allmessages": [
                    {
                        "name": "undo-summary",
                        "content": f"Undid revision {r} by [[Special:Contributions/{u}|{u}]] ([[User talk:{u}|talk]])",
                    }
                ]
            }
        }
    if g("rvprop") == "ids|tags":
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {
                                "revid": int(r),
                                "tags": (
                                    ["mw-reverted"]
                                    if any(e.get("text", "").endswith("ongewenst") for e in EDITS)
                                    else []
                                ),
                            }
                        ]
                    }
                    for r in g("revids").split("|")
                ]
            }
        }
    if g("action") == "templatedata" and g("titles") == "Template:Citeer web":
        return {
            "pages": {
                "2": {
                    "paramOrder": ["url", "titel", "werk", "bezochtdatum"],
                    "params": {"url": {}},
                    "maps": {
                        "citoid": {"title": "titel", "url": "url", "websiteTitle": "werk", "accessDate": "bezochtdatum"}
                    },
                }
            }
        }
    if g("action") == "templatedata":
        return (
            {"pages": {"1": TD}}
            if g("titles") == TD["title"].replace("Sjabloon:", "Template:")
            else {"pages": {"-1": {"title": g("titles"), "missing": True}}}
        )
    if g("titles") == "MediaWiki:Citoid-template-type-map.json":
        return {
            "query": {
                "pages": [
                    {
                        "title": g("titles"),
                        "revisions": [{"slots": {"main": {"content": '{"_default": "Citeer web"}'}}}],
                    }
                ]
            }
        }
    if g("generator") == "search" and g("gsrnamespace") == "6":
        return {
            "query": {
                "pages": [
                    {
                        "title": "File:Toren.jpg",
                        "index": 1,
                        "imageinfo": [
                            {
                                "thumburl": "https://upload.wikimedia.org/x.jpg",
                                "descriptionurl": "https://commons.wikimedia.org/wiki/File:Toren.jpg",
                                "width": 9,
                                "height": 9,
                                "extmetadata": {
                                    "ImageDescription": {"value": "<b>Een</b> toren"},
                                    "LicenseShortName": {"value": "CC0"},
                                },
                            }
                        ],
                    }
                ]
            }
        }
    if g("list") == "prefixsearch" and g("psnamespace") == "0":
        return {
            "query": {
                "prefixsearch": [
                    {"title": v[0]} for v in WORK.values() if v[0].lower().startswith(g("pssearch").lower())
                ][:8]
            }
        }
    if g("list") == "prefixsearch":
        return {
            "query": {"prefixsearch": [{"title": "Sjabloon:Infobox plaats"}, {"title": "Sjabloon:Infobox plaats/doc"}]}
        }
    if g("prop") == "linkshere":
        return {
            "query": {
                "pages": [
                    {
                        "title": x,
                        **({} if x in ("Brugge", "Oude molenweg") else {"linkshere": [{"title": "Een ander"}]}),
                    }
                    for x in g("titles").split("|")
                ]
            }
        }
    if g("ppprop") == "wikibase_item" and g("prop") == "pageprops":
        return {
            "query": {
                "pages": [
                    {"title": x, **({"pageprops": {"wikibase_item": WDID[x]}} if x in WDID else {})}
                    for x in g("titles").split("|")
                ]
            }
        }
    if g("action") == "login":
        ok = g("lgpassword") in ("secret", "secret" * 6) and g("lgtoken") == "T+\\"
        return {
            "login": (
                {"result": "Success", "lgusername": "TestBot"}
                if ok
                else {"result": "Failed", "reason": "Onjuist wachtwoord"}
            )
        }
    if g("uiprop") == "hasmsg":
        return {"query": {"userinfo": {"name": "TestBot", "messages": bool(MESSAGE)}}}
    if g("action") == "clearhasmsg":
        assert g("token") == "C+\\" and g("assert") == "user"
        MESSAGE.clear()
        return {"clearhasmsg": "success"}
    if g("action") == "thank":
        assert g("token") == "C+\\" and g("assert") == "user"
        EDITS.append({"thank": g("rev")})
        return {"result": {"success": 1, "recipient": "X"}}
    if g("action") == "edit":
        if g("section") == "new":
            assert g("title").startswith("User talk:") and g("token") and g("assert") == "user"
            EDITS.append({k: g(k) for k in ("title", "sectiontitle", "text")})
            return {"edit": {"result": "Success", "newrevid": 991}}
        if g("createonly"):
            assert g("assert") == "user" and "nocreate" not in p and ("bot" not in p or g("title").startswith("Nieuw"))
            if g("title") in FRESH:
                return {"error": {"code": "articleexists", "info": "present"}}
            FRESH[g("title")] = g("text")
            n = 500 + len(FRESH)
            PAG[n] = [g("title"), g("text")]
            REV[n] = 5000 + len(FRESH)
            EDITS.append({k: g(k) for k in ("title", "text", "summary")})
            return {"edit": {"result": "Success", "pageid": n, "newrevid": REV[n]}}
        pid = int(g("pageid"))
        if g("undoafter"):
            n = next(n for n in VAND if VAND[n][0] == pid)
            revs = VAND[n][1]
            assert str(revs[0][0]) == g("undo") == g("baserevid") and "bot" not in p
            EDITS.append({k: g(k) for k in ("undo", "undoafter", "summary")})
            revs.insert(0, (9999, "TestBot"))
            return {"edit": {"result": "Success", "newrevid": 9999}}
        if g("undo") == "9999":  # your own revert of vandalism
            revs = next(VAND[n][1] for n in VAND if VAND[n][0] == pid)
            assert revs[0][0] == 9999 and "bot" not in p
            EDITS.append({"undo": g("undo"), "summary": g("summary")})
            revs.insert(0, (10000, "TestBot"))
            return {"edit": {"result": "Success", "newrevid": 10000}}
        if g("undo"):
            assert g("undo") in PREVIOUS, PREVIOUS
            PAG[pid][1] = PREVIOUS.pop(g("undo"))
            REV[pid] += 1
            EDITS.append({"undo": g("undo"), "summary": g("summary")})
            return {"edit": {"result": "Success", "newrevid": 990}}
        assert (
            g("token") == "C+\\" and g("assert") == "user" and g("nocreate") == "1" and g("baserevid") == str(REV[pid])
        ), (g("baserevid"), REV[pid])
        assert ("minor" in p) != ("notminor" in p)
        PREVIOUS[str(900 + len(EDITS))] = PAG[pid][1]
        nr = 900 + len(EDITS)
        assert "via WikiManitas" in p.get("summary", ""), p
        PAG[pid][1] = g("text")
        REV[pid] += 1
        EDITS.append({k: g(k) for k in ("pageid", "text", "summary", "bot", "minor")})
        return {"edit": {"result": "Success", "newrevid": nr}}
    # AutoWikiBrowser parity: lists, page actions
    if g("action") in ("move", "delete", "protect", "watch"):
        assert g("assert") == "user" and g("token") == "C+\\"
        EDITS.append(
            {
                k: g(k)
                for k in (
                    "action",
                    "from",
                    "to",
                    "title",
                    "titles",
                    "reason",
                    "movetalk",
                    "protections",
                    "expiry",
                    "unwatch",
                )
                if g(k)
            }
        )
        return {g("action"): {}}
    if g("action") == "purge":
        assert g("forcelinkupdate") == "1"
        EDITS.append({"purge": g("titles")})
        return {"purge": []}
    if g("list") == "allpages" and g("apnamespace") == "4":
        return {"query": {"allpages": []}}
    if g("list") == "allpages":
        assert g("apnamespace") in ("0", "1")
        return {
            "query": {
                "allpages": [
                    {"ns": int(g("apnamespace")), "title": {"0": "Omleiding", "1": "Overleg:Gent"}[g("apnamespace")]}
                ]
            }
        }
    if g("generator") == "links":
        return {"query": {"pages": [{"ns": 0, "title": "Gent"}, {"ns": 0, "title": "Nieuwstad", "missing": True}]}}
    if g("prop") == "categories":
        return {
            "query": {
                "pages": [
                    {
                        "title": g("titles"),
                        "categories": [
                            {"ns": 14, "title": "Categorie:Verborgen" if g("clshow") == "hidden" else "Categorie:Stad"}
                        ],
                    }
                ]
            }
        }
    if g("list") == "backlinks" and g("blredirect"):
        return {
            "query": {
                "backlinks": [
                    {"title": "Brugge"},
                    {"title": "Omleiding", "redirect": True, "redirlinks": [{"title": "Leuven"}]},
                ]
            }
        }
    if g("prop") == "info":
        t = g("titles").split("|")
        name = {PAG[i][0] for i in PAG}
        return {
            "query": {
                "pages": [
                    {
                        "title": x,
                        "ns": (
                            1
                            if x.startswith("Overleg:")
                            else 3 if x.startswith("User talk:") else 2 if x.startswith("Gebruiker:Ander/") else 0
                        ),
                        **({"redirect": True} if x == "Omleiding" else {}),
                        **(
                            {"protection": [{"type": "edit", "level": "sysop", "expiry": "infinity"}]}
                            if x == "Slotpoort" and g("inprop") == "protection"
                            else {}
                        ),
                        **({} if x in name or ":" in x else {"missing": True}),
                    }
                    for x in t
                ]
            }
        }
    if g("redirects") == "1" and not g("prop"):
        return {
            "query": {
                "redirects": [{"from": "Omleiding", "to": "Gent"}] if "Omleiding" in g("titles").split("|") else [],
                "pages": [],
            }
        }
    if g("list") == "random":
        assert g("rnfilterredir") == "nonredirects" and g("rnnamespace") == "0"
        return {
            "continue": {"rncontinue": "0.1|0.2|3|0", "continue": "-||"},
            "query": {"random": [{"id": 11, "ns": 0, "title": "Gent"}, {"id": 12, "ns": 0, "title": "Brugge"}]},
        }
    if g("list") == "search" and "definitif" in g("srsearch"):
        assert g("srsearch") == '"definitif"', p
        return {"query": {"search": [{"title": "Gent"}, {"title": "Leuven"}]}}
    if g("list") == "search" and g("srsearch") in SUBJECTS:
        assert g("srnamespace") == "0"
        return {"query": {"search": [{"ns": 0, "title": t} for t in SUBJECTS[g("srsearch")]]}}
    if g("list") == "search" and "-linksto:" in g("srsearch"):
        assert g("srsearch") == '"Oude molenweg" -linksto:"Oude molenweg"', p
        return {"query": {"search": [{"ns": 0, "title": "Oude molenweg"}, {"ns": 0, "title": "Dorpskern"}]}}
    if g("list") == "search" and "insource:" in g("srsearch"):
        assert g("srsort") == "random"
        return {"query": {"search": []}}
    if g("list") == "querypage":
        return {
            "query": {
                "querypage": {
                    "name": g("qppage"),
                    "results": [{"ns": 0, "title": "Weesje", "value": "42"}, {"ns": 1, "title": "Overleg:Weesje"}],
                }
            }
        }
    if g("list") == "watchlistraw":
        assert g("assert") == "user"
        return {"watchlistraw": [{"ns": 0, "title": "Gent"}, {"ns": 0, "title": "Aalst"}]}
    if g("uiprop") == "rights":
        return {"query": {"userinfo": {"name": "TestBot", "rights": ["edit", *(["patrol"] if PATROL else [])]}}}
    if g("action") == "setnotificationtimestamp":
        assert g("token") and g("assert") == "user"
        return {"setnotificationtimestamp": [{"title": g("titles")}]}
    if g("action") == "patrol":
        assert g("token") and g("assert") == "user"
        EDITS.append({"patrol": g("revid")})
        PATROL.remove(int(g("revid")))
        return {"patrol": {"rcid": 1}}
    if g("list") == "recentchanges" and g("rctitle") in VAND:
        return {
            "query": {
                "recentchanges": [{"revid": r, "user": u, "unpatrolled": r in PATROL} for r, u in VAND[g("rctitle")][1]]
            }
        }
    if g("meta") == "notifications":
        return {"query": {"notifications": {"rawcount": 0, "list": []}}}
    if g("list") == "watchlist" and g("wlshow") == "unread":
        return {"query": {"watchlist": []}}
    if g("list") == "watchlist":
        assert g("assert") == "user"
        if PATROL:
            return {
                "query": {
                    "watchlist": [
                        {
                            "title": n,
                            "ns": 0,
                            "type": "edit",
                            "revid": r,
                            "user": VAND[n][1][0][1],
                            "timestamp": f"2026-12-23T08:0{m}:00Z",
                            "notificationtimestamp": "2026-12-23T08:00:00Z",
                            "unpatrolled": r in PATROL,
                            "comment": "",
                            "newlen": 30,
                            "oldlen": 20,
                        }
                        for m, n, r in ((9, "Tram 1", 3103), (8, "Fiets", 3202), (7, "Bus", 3302))
                    ]
                }
            }
        if os.environ.get("ENGLISH"):
            return {
                "query": {
                    "watchlist": [
                        {
                            "title": n,
                            "ns": 0,
                            "type": "edit",
                            "revid": VAND[n][1][0][0],
                            "user": VAND[n][1][0][1],
                            "timestamp": f"2026-12-23T08:0{9 - m}:00Z",
                            "notificationtimestamp": "2026-12-23T08:00:00Z",
                            "comment": "",
                            "newlen": 30,
                            "oldlen": 20,
                        }
                        for m, n in enumerate(VAND)
                    ]
                }
            }
        return {
            "query": {
                "watchlist": [
                    {
                        "title": "Fiets",
                        "revid": 3202,
                        "user": "Nieuweling",
                        "timestamp": "2026-12-23T08:00:00Z",
                        "comment": "",
                        "newlen": 30,
                        "oldlen": 20,
                    }
                ]
            }
        }
    if g("list") == "recentchanges" and g("rctoponly"):
        assert g("rcshow") == "!bot"
        return {
            "query": {
                "recentchanges": [
                    {
                        "title": n,
                        "revid": v[1][0][0],
                        "user": v[1][0][1],
                        "temp": v[1][0][1].startswith("~"),
                        "timestamp": "2026-12-23T08:0%d:00Z" % (v[0] % 10),
                        "comment": "",
                        "newlen": 30,
                        "oldlen": 20,
                    }
                    for n, v in VAND.items()
                ]
            }
        }
    if g("list") == "usercontribs" and g("uclimit") == "15":
        return {
            "query": {
                "usercontribs": [
                    {
                        "title": "Fietspad",
                        "revid": 5,
                        "timestamp": "2026-12-22T08:00:00Z",
                        "comment": "grapje",
                        "sizediff": 12,
                        "tags": ["mw-reverted"],
                    }
                ]
            }
        }
    if g("list") == "users|usercontribs":
        new = g("ususers") == "Nieuweling"
        return {
            "query": {
                "users": [
                    {"name": g("ususers"), "registration": "2026-12-20T08:00:00Z" if new else "2010-01-01T00:00:00Z"}
                ],
                "usercontribs": [{"tags": ["mw-reverted"] if new and i < 2 else []} for i in range(4)],
            }
        }
    if g("list") == "users":
        return {
            "query": {
                "users": [{"name": u, "editcount": 3 if u == "Nieuweling" else 5000} for u in g("ususers").split("|")]
            }
        }
    if g("titles") == "Gent" and g("rvlimit") == "15":  # the history that goes to the AI
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 11,
                        "revisions": [
                            {
                                "revid": n,
                                "parentid": n - 1 if n > 7001 else 0,
                                "user": u,
                                "timestamp": f"2026-12-{d}T08:00:00Z",
                                "comment": "",
                                "slots": {"main": {"content": HIST[n]}},
                            }
                            for n, u, d in [(7003, "An", 22), (7002, "Bea", 21), (7001, "An", 20)]
                        ],
                    }
                ]
            }
        }
    if g("titles") == "Gent" and g("rvlimit") == "50":
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 11,
                        "revisions": [
                            {
                                "revid": n,
                                "user": u,
                                "timestamp": f"2026-12-{d}T08:00:00Z",
                                "comment": c,
                                "size": len(HIST[n]),
                            }
                            for n, u, d, c in [
                                (7003, "An", 22, ""),
                                (7002, "Bea", 21, "/* Kop */ [[Gent|link]]"),
                                (7001, "An", 20, "nieuw"),
                            ]
                        ],
                    }
                ]
            }
        }
    if g("revids") and int(g("revids").split("|")[0]) in HIST and "content" in g("rvprop"):
        return {"query": {"pages": [{"revisions": [{"slots": {"main": {"content": HIST[int(g("revids"))]}}}]}]}}
    if g("titles") in VAND and "content" in g("rvprop") and not g("rvlimit"):
        v = VAND[g("titles")]
        return {
            "query": {
                "pages": [
                    {
                        "pageid": v[0],
                        "ns": 0,
                        "title": g("titles"),
                        "revisions": [
                            {
                                "revid": v[1][0][0],
                                "user": v[1][0][1],
                                "timestamp": "2026-12-23T08:09:00Z",
                                "slots": {"main": {"content": v[2][v[1][0][0]]}},
                            }
                        ],
                    }
                ]
            }
        }
    if g("titles") in VAND and g("rvlimit") in ("1", "50"):
        v = VAND[g("titles")]
        return {
            "query": {
                "pages": [
                    {
                        "pageid": v[0],
                        "revisions": [
                            {
                                "revid": a,
                                "user": b,
                                "temp": b.startswith("~"),
                                "timestamp": (
                                    "2026-12-22T17:30:00Z"
                                    if os.environ.get("ENGLISH") and a == v[1][-1][0]
                                    else "2026-12-23T08:09:00Z"
                                ),
                                "comment": "",
                                "size": len(v[2].get(a, "")),
                            }
                            for a, b in v[1]
                        ],
                    }
                ]
            }
        }
    if g("rvprop") == "ids|user|comment" and not g("rvlimit"):
        name = {PAG[i][0]: i for i in PAG}
        return {
            "query": {
                "pages": [
                    (
                        {
                            "title": t,
                            "revisions": [
                                {
                                    "revid": REV[name[t]] + IABREV.get(t, 0),
                                    "user": "InternetArchiveBot" if IABREV.get(t) else "A",
                                    "comment": "1 bron gered" if IABREV.get(t) else "",
                                }
                            ],
                        }
                        if t in name
                        else {"title": t, "missing": True}
                    )
                    for t in g("titles").split("|")
                ]
            }
        }
    if g("revids") and any(int(g("revids")) in v[2] for v in VAND.values()):
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {
                                "slots": {
                                    "main": {
                                        "content": next(
                                            v[2][int(g("revids"))] for v in VAND.values() if int(g("revids")) in v[2]
                                        )
                                    }
                                }
                            }
                        ]
                    }
                ]
            }
        }
    if g("meta") == "tokens":
        return {"query": {"tokens": {g("type") + "token": "T+\\" if g("type") == "login" else "C+\\"}}}
    if g("prop") == "revisions|langlinks|pageprops":
        if g("titles") != "Example tram":
            return {"query": {"pages": [{"title": g("titles"), "missing": True}]}}
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 900,
                        "title": "Example tram",
                        "revisions": [{"revid": 4242, "slots": {"main": {"content": EN}}}],
                        "pageprops": {"wikibase_item": "Q42"},
                    }
                ]
            }
        }
    if g("prop") == "langlinks":
        return {
            "query": {
                "pages": [
                    {"title": x, **({"langlinks": [{"lang": "nl", "title": NLNAAM[x]}]} if x in NLNAAM else {})}
                    for x in g("titles").split("|")
                ]
            }
        }
    if g("prop") == "imageinfo":
        return {"query": {"pages": [{"title": x, "missing": True} for x in g("titles").split("|")]}}
    if g("prop") == "categoryinfo":
        t = g("titles")
        return {
            "query": {"pages": [{"title": t, **({"categoryinfo": {"size": 5}} if t in CATS else {"missing": True})}]}
        }
    if g("action") == "parse":
        import html

        if os.environ.get("ENGLISH"):
            return {"parse": {"text": "<p><b>Coffee</b> is a drink.</p><p>HAHA cheese LOL</p>"}}
        return {
            "parse": {
                "text": "<p>Voorbeeld van <b>"
                + html.escape(g("title") or g("page"))
                + "</b> <script>document.title='ERROR'</script></p>"
                + (
                    '<ul><li><a href="/wiki/Gent">Gent</a></li><li><a href="/wiki/Leuven">Leuven</a></li><li><a href="/wiki/Speciaal:Voorkeuren">Voorkeuren</a></li></ul>'
                    if g("title") == "Brugge"
                    else ""
                )
            }
        }
    if g("list") == "categorymembers" and g("cmtype") == "page|file":
        # Two batches, to test the continuation.
        t = [PAG[i][0] for i in CATS[g("cmtitle")][0]]
        n = int(g("cmcontinue") or 0)
        return {
            "query": {"categorymembers": [{"title": x} for x in t[n : n + 3]]},
            **({"continue": {"cmcontinue": str(n + 3), "continue": "-||"}} if n + 3 < len(t) else {}),
        }
    if g("prop") == "pageprops":
        t = g("titles").split("|")
        assert g("redirects") == "1" and len(t) <= 50
        return {
            "query": {
                "pages": [
                    {"title": x, **({"pageprops": {"disambiguation": ""}} if x == "Mercurius" else {})} for x in t
                ]
            }
        }
    if g("titles").startswith("User talk:") and "content" in g("rvprop"):
        if g("titles") != "User talk:Nieuweling":
            return {"query": {"pages": [{"title": g("titles"), "missing": True}]}}
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 701,
                        "title": g("titles"),
                        "revisions": [
                            {"revid": 1, "slots": {"main": {"content": "== Welkom ==\nHallo\n== Fiets ==\nLet op."}}}
                        ],
                    }
                ]
            }
        }
    if g("titles").startswith("User talk:"):
        assert g("titles") == "User talk:TestBot"
        return {"query": {"pages": [{"revisions": [{"revid": TALK[0], "user": TALK[1], "comment": TALK[2]}]}]}}
    if g("prop") == "revisions" and "content" in g("rvprop") and g("titles"):
        name = {PAG[i][0]: i for i in PAG}
        return {
            "query": {
                "pages": [pg(name[t]) if t in name else {"title": t, "missing": True} for t in g("titles").split("|")]
            }
        }
    if g("list") == "categorymembers":
        return {"query": {"categorymembers": [{"title": t} for t in CATS[g("cmtitle")][1]]}}
    if g("generator"):
        return {"query": {"pages": [pg(i) for i in CATS[g("gcmtitle")][0]]}}
    if g("revids"):
        r = int(g("revids"))
        return {"query": {"pages": [{"revisions": [{"slots": {"main": {"content": rev(r // 100, r)}}}]}]}}
    if g("titles"):
        i = next(i for i in PAG if PAG[i][0] == g("titles"))
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {"revid": i * 100 + n, "timestamp": f"{2004 + n}-03-01T00:00:00Z"} for n in range(10)
                        ]
                    }
                ]
            }
        }
    if g("pageids"):
        return {"curtimestamp": "2026-12-23T00:00:00Z", "query": {"pages": [pg(int(g("pageids")))]}}
    return {"error": {"code": "x", "info": "onbekende vraag"}}


LOSE = []


def pg(i):
    return {
        "pageid": i,
        "title": PAG[i][0],
        "revisions": [
            {
                "revid": REV[i],
                "user": (
                    "TestBot" if any(e.get("pageid") == str(i) and e.get("text") == PAG[i][1] for e in EDITS) else ""
                ),
                "slots": {"main": {"content": PAG[i][1]}},
            }
        ],
    }


def ai(b):
    assert b["tools"][0]["name"] == "deliver_answer" and b["tools"][1]["type"] == "web_search_20250305"
    t = b["messages"][0]["content"]
    sentence = json.loads(t[t.index("{") :])["sentence"]
    if sentence == Z1 and len(b["messages"]) == 1:  # also tests the continuation after a pause
        return {
            "stop_reason": "pause_turn",
            "content": [{"type": "text", "text": "Ik zoek."}],
            "usage": {"input_tokens": 10, "output_tokens": 5},
        }
    return {
        "stop_reason": "tool_use",
        "content": [{"type": "tool_use", "id": "a", "name": "deliver_answer", "input": verdict(sentence)}],
        "usage": {"input_tokens": 100, "output_tokens": 50},
    }


def openai(b, key):
    """The same question in the words of OpenAI, with a search and reasoning that has to come back."""
    assert (
        key == "Bearer openai-secret"
        and b["store"] is False
        and b["max_tool_calls"] > 0
        and "web_search" in [x["type"] for x in b["tools"]]
        and b["tools"][0]["name"] == "deliver_answer"
    ), b
    t = b["input"][0]["content"]
    use = {"input_tokens": 1000, "output_tokens": 500}
    if len(b["input"]) == 1:
        return {
            "status": "completed",
            "usage": use,
            "output": [
                {"type": "reasoning", "id": "r", "summary": [], "encrypted_content": "x"},
                {
                    "type": "web_search_call",
                    "id": "w",
                    "status": "completed",
                    "action": {"type": "search", "queries": ["x"]},
                },
                {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "Ik zoek."}]},
            ],
        }
    assert b["input"][1]["encrypted_content"] == "x", b
    return {
        "status": "completed",
        "usage": use,
        "output": [
            {
                "type": "function_call",
                "call_id": "c",
                "name": "deliver_answer",
                "arguments": json.dumps(verdict(json.loads(t[t.index("{") :])["sentence"])),
            }
        ],
    }


def about_wiki(t, read):
    """The conversation about the wiki. First a tool, then an answer with what that tool gave."""
    w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
    v = w["question"]
    if v == "Wacht.":
        time.sleep(20)
        return {"answer": "Te laat.", "proposals": []}
    if v == "En nu?":
        c = w["conversation_so_far"]
        p = c[0]["your_proposals"]
        assert [x["decision"] for x in p] == ["posted", "posted", "opened", "opened", "refused"] and p[0][
            "text"
        ] == "Hallo, welkom.", c
        return {"answer": "Klaar.", "proposals": []}
    if v == "Maak en start de taak.":
        if "your_tasks" not in w:
            return {
                "answer": "Mag niet.",
                "proposals": [
                    {
                        "kind": "replace",
                        "find": "netjes",
                        "replace": "net",
                        "do": "start",
                        "name": "Nette taak",
                        "why": "vraag",
                    }
                ],
            }
        assert any(x["name"] == "Twee steden" and not x["starts_with_a_click"] for x in w["your_tasks"]), w
        return {
            "answer": "De app start de taak.",
            "proposals": [
                {
                    "kind": "replace",
                    "find": "netjes",
                    "replace": "net",
                    "do": "start",
                    "name": "Nette taak",
                    "why": "vraag",
                }
            ],
        }
    if v.startswith("Lees "):
        if not read:
            return ("read_web_page", {"url": v[5:]})
        p = json.loads(read[0])
        return {"answer": f"{p['title']}: {p['text'].splitlines()[1]}", "proposals": []}
    if v == "Wat deed Nieuweling?":
        assert w["about"] == {"page": "Fiets", "revision": 3202, "user": "Nieuweling"}, w
        if not read:
            return ("compare_revisions", {"revision": 3202, "older_revision": 3201})
        return {"answer": "Weg: " + json.loads(read[0])["removed_lines"], "proposals": []}
    assert w["your_editor"] == "TestBot" and w["wiki"] == "nl.wikipedia.org", w
    if len(read) == 0:
        return ("read_page", {"title": "User talk:Nieuweling"})
    if len(read) == 1:
        return ("search_pages", {"query": "netjes", "wiki": "example.org"})
    assert "not a Wikimedia wiki" in read[1], read
    return {
        "answer": "Op [[User talk:Nieuweling|het overleg]] staat: " + ", ".join(json.loads(read[0])["headings"]),
        "proposals": [
            {
                "kind": "message",
                "page": "User talk:Nieuweling",
                "heading": "Je bijdrage",
                "text": "Hallo. ~~~~",
                "why": "uitleg",
            },
            {"kind": "reply", "page": "Overleg:Brugge", "heading": "Bron", "text": ":Uit een boek.", "why": "antwoord"},
            {"kind": "open_page", "page": "Brugge", "instruction": "Maak neutraal.", "why": "waardeoordeel"},
            {"kind": "list", "titles": ["Gent", "Leuven"], "name": "Twee steden", "why": "spelling"},
            {"kind": "message", "page": "Overleg:Gent", "heading": "Kop", "text": "Tekst", "why": "niet nodig"},
            {"kind": "message", "page": "Overleg:Gent", "why": "zonder tekst"},
        ],
    }


def instruction(t):
    PROMPTS.append(t)
    if "Choose the right titles" in t:
        w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
        assert "[Mercurius]" in w["links"][0]["context"], w
        return {
            "answers": [
                {"nr": 0, "title": "Mercurius (planeet)", "reason": "draait om de zon"},
                {"nr": 1, "title": "Verzonnen", "reason": "x"},
            ]
        }
    if "Work out these improvements" in t:
        w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
        assert w["description_language"] == "Dutch", w

        def advice(x):
            if x["kind"] == "description":
                assert "900 mensen" in x["context"], x
                return "yes", "stad in het oosten.", "Dat staat in de tekst."
            if x["kind"] == "meaning":
                assert "[Mercurius]" in x["context"] and len(x["choices"]) == 2, x
                return "yes", "Mercurius (planeet)", "Het gaat over de zon."
            if x["kind"] == "markup":
                assert x["problem"].startswith("Bold text is not"), x
                return "yes", x["line"].replace("'''hangbrug is", "'''hangbrug''' is"), "Alleen de naam is vet."
            assert x["kind"] == "orphan" and x["target"] == "Oude molenweg", x
            return "unsure", "", "Er kan nog zo'n weg zijn."

        return {"answers": [{"nr": x["nr"], **dict(zip(("verdict", "choice", "why"), advice(x)))} for x in w["things"]]}
    if "Write descriptions for Wikidata" in t:
        return {
            "descriptions": [
                {"title": "Gent", "description": "stad in Oost-Vlaanderen, België."},
                {"title": "Onbekend", "description": "x"},
            ]
        }
    if "Check this article" in t:
        return {
            "points": [
                {
                    "kind": "neutrality",
                    "quote": "Brugge is netjes.",
                    "explanation": "Netjes is een waardeoordeel.",
                    "instruction": "Beschrijf wat Brugge is, zonder oordeel.",
                },
                {"kind": "readability", "quote": "staat er niet", "explanation": "Verzonnen punt", "instruction": ""},
                {
                    "kind": "missing",
                    "quote": "",
                    "explanation": "Er staat niets over de geschiedenis.",
                    "instruction": "x",
                },
            ]
        }
    if "Help with this new article" in t:
        w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
        v = w["question_from_the_editor"]
        if v == "Andere titel.":
            assert "Gebruiker:Hoofd/Testtram" in w["published_as"], w
            return {"answer": "Zo dan.", "kind": "none", "title": "Gebruiker:Hoofd/Nieuwe naam"}
        if v.startswith(("Zoek", "Find")):
            return {
                "answer": "Ik vond een jaarverslag.",
                "kind": "none",
                "sources": [
                    {
                        "url": "http://127.0.0.1:%d/bron" % P,
                        "title": "Jaarverslag 2025",
                        "why": "noemt het aantal haltes",
                    }
                ],
            }
        if v.startswith(("Schrijf", "Write")):
            assert (
                "In 2025 telde het net 52 haltes" in w["sources"][0]["text"] and w["sources"][0]["marker"] == "⟦B1⟧"
            ), w
            return {
                "answer": "Hier is een eerste versie.",
                "kind": "full",
                "wikitext": "'''Testtram''' is een [[tram]]net in [[Gent]] en [[Nergenshuizen]].⟦B1⟧<ref>verzonnen</ref> In 2025 telde het 52 haltes.⟦B1⟧ Het bestaat sinds 1887.⟦B7⟧",
            }
        assert (
            '<ref name="bron1">' in w["current_text"]
            and "⟦" not in w["current_text"]
            and w["sources"][0]["name_in_text"] == "bron1"
            and len(w["conversation_so_far"]) >= 4
        ), w
        return {"answer": "Korter gemaakt.", "kind": "edits", "edits": [{"old": "is een", "updated": "vormt een"}]}
    if "Translate this section" in t:
        w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
        s = w["section"]
        assert "<ref" not in s and "{{" not in s, s
        if "1972" in s:
            assert "tramlijn" in w["already_translated_for_terms"]
            return {
                "translation": "== Geschiedenis ==\nDe lijn werd in 1973 met 5,5 km verlengd.",
                "doubts": ["'extended' kan ook 'uitgebreid' zijn."],
            }
        assert "[[Tram|tram]]" in s and "Nowhere" in s and "Local.png" not in s, s
        return {
            "translation": "De '''Voorbeeldtram''' is een tramlijn, een [[Tram|tram]] in [[Gent|Gent]], geopend in 1950.⟦1⟧ Hij heeft 12 haltes bij [[Nergens]].",
            "doubts": [],
        }
    if "Translate these edit summaries" in t:
        w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
        assert w["wiki"] == "mt.wikipedia.org" and w["code"] == "mt", w
        # The second one loses its place, so the app must leave it out.
        return {
            "texts": [{"nr": x["nr"], "text": "MT " + x["english"]} for x in w["texts"][2:]]
            + [{"nr": 1, "text": ""}, {"nr": 2, "text": "{9}"}]
        }
    if "Estimate the risks of these rules" in t:
        w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
        r = w["rules"]
        assert len(r) == 1 and r[0]["find"] == "net" and w["pages_looked_at"] == 2 and r[0]["pages_changed"] == 1, w
        assert "netjes" in r[0]["samples"][0]["before"] and "netwerkjes" in r[0]["samples"][0]["after"], w
        return {
            "rules": [
                {
                    "nr": 1,
                    "risk": "low",
                    "explanation": "Raakt ook langere woorden.",
                    "wrong_samples": [1],
                    "example": "Het internet is groot.",
                    "safer": {"find": r"\bnet\b", "replace": "netwerk", "regex": True, "case_sensitive": True},
                }
            ],
            "comment": "",
        }
    if "Judge this edit" in t:
        w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
        if "HAHA" in w["added_lines"]:
            assert w["removed_lines"] == "Sinds 1950.", w
            return {"verdict": "vandalism", "explanation": "De regel over 1950 is vervangen door onzin.", "message": ""}
        return {
            "verdict": "goodfaith",
            "explanation": "Er is een mening toegevoegd.",
            "message": "Hallo, bedankt voor je bijdrage. Een mening hoort niet in een artikel.",
            "fix": "Haal de mening weg.",
        }
    if "Carry out the instruction" not in t:
        return None
    w = json.JSONDecoder().raw_decode(t[t.index("{") :])[0]
    if w["instruction"] == "Wat ontbreekt er?":
        return {
            "edits": [],
            "summary": "",
            "comment": "Dit ontbreekt:\n\n- **Voorzitter:** verouderd.\n- **Bron:** zie [de site](https://example.org/a_(b)).",
        }
    if w["instruction"] == "En het eerste punt?":
        c = w["conversation_so_far"]
        assert (
            len(c) == 2
            and c[0]["your_edits"] == [{"old": "is netjes", "updated": "is een stad", "decision": "applied"}]
            and "Voorzitter" in c[1]["you"]
        ), c
        return {"edits": [], "summary": "", "comment": "Dat ging over de voorzitter."}
    if w["instruction"] == "Wat deed Bea?":
        h = w["page_history"]
        assert (
            [x["user"] for x in h] == ["An", "Bea", "An"]
            and h[1]["removed_lines"] == "Twee"
            and h[1]["added_lines"] == "Twee fout"
        ), h
        return {"edits": [], "summary": "", "comment": "Bea verving Twee."}
    if w["instruction"] == "Drie dingen.":
        return {
            "edits": [
                {"old": "Eerste zin.", "updated": "Zin een.", "reason": "eerste"},
                {"old": "Tweede zin.", "updated": "Zin twee.", "reason": "tweede"},
                {"old": "Derde zin.", "updated": "Zin drie.", "reason": "derde"},
            ],
            "summary": "drie zinnen herschreven",
            "comment": "",
        }
    if "netjes" in w["wikitext"]:
        return {
            "edits": [
                {"old": "is netjes", "updated": "is een stad", "reason": "neutrale formulering"},
                {"old": "does not exist", "updated": "x", "reason": "y"},
            ],
            "summary": "a phrase that does not count, because an edit was left out",
            "comment": "",
        }
    return {"edits": [], "summary": "", "comment": "De opdracht is niet van toepassing."}


def verdict(sentence):
    if sentence == Z1:
        o = dict(
            verdict="outdated",
            reason="De jaarcijfers noemen een ander aantal haltes.",
            kind="refresh",
            new_sentence=Z1.replace("telt momenteel 40", "telde in 2025 52"),
            source_url=f"http://127.0.0.1:{P}/bron",
            source_title="Jaarverslag 2025",
            source_publisher="Voorbeeldtram",
            source_quote="In 2025 telde het net 52 haltes",
        )
    elif sentence == Z2:
        o = dict(
            verdict="outdated",
            reason="De verwachte datum ligt in het verleden. Ik vond geen bron voor de verschijning zelf.",
            kind="date",
            new_sentence="De nieuwe versie was aangekondigd voor 2009.",
        )
    else:
        o = dict(
            verdict="outdated",
            reason="Een recentere pagina noemt een ander aantal.",
            kind="refresh",
            new_sentence="Het pakket werd in 2025 door 900 bedrijven gebruikt.",
            source_url=f"http://127.0.0.1:{P}/bron",
            source_title="Klanten",
            source_quote="900 bedrijven gebruiken het pakket in 2025",
        )
    return o


SYSTEM = []
RELEASE = ["0.0.1"]
# A package of version 9.9.9, signed with a key that was made for this test and thrown away.
PACKAGE = "A new version of WikiManitas, only for the test.\n"
SIGNATURE = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUaDlmUmxyOGFudVRINDk1R3VoTjhhMXZBSndUMXh6VVV6V2FnREZZdzkxR1VJcHNJYWk5cE9OL3ZEYUJ6ZXRRTGZ6bWtvcWRKRktyTmZLeHp4TXVGSmt6eS91L2pSdndvPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MTIwODkzCWZpbGU6bmV3LmJpbgl2ZXJzaW9uOjkuOS45CkxUYTVQc0FKVHF1d3BFY3VrYU5aS0kzYUFLSFJic1pUSFZiK3JnOWVkL08xWFFMaGdiRC9USGNXbGJqMU1scXQ0U2dhaG1uUVBvVDZJQlNwQUgxbUJBPT0K"
if os.environ.get("ENGLISH"):
    # Pages for the screenshots in the documentation, as on the English Wikipedia.
    PAG[11] = [
        "London",
        "'''London''' is the capital of the [[United Kingdom]]. It is definately one of the most visited cities in the world.\n\n[[Category:Capitals in Europe]]",
    ]
    PAG[12] = [
        "Tower Bridge",
        "'''Tower Bridge''' is a bridge over the [[River Thames]] in [[London]].\n\n[[Category:Bridges in London]]",
    ]
    PAG[15] = [
        "Paris",
        "Paris has a plan that will definately change its traffic. {{Quote|definately}}\n\n[[Category:Capitals in Europe]]",
    ]
    VAND.clear()
    VAND.update(
        {
            "Coffee": (
                31,
                [(3103, "~2026-77"), (3102, "~2026-77"), (3101, "Regular")],
                {
                    3103: "Coffee is a drink.\nHAHA cheese\nLOL",
                    3102: "Coffee is a drink.\nHAHA cheese",
                    3101: "Coffee is a drink.\nIt is made from roasted beans.",
                },
            ),
            "Bicycle": (
                32,
                [(3202, "Newcomer"), (3201, "Regular")],
                {3202: "A bicycle is the best vehicle.", 3201: "A bicycle is a vehicle."},
            ),
            "Bus": (
                33,
                [(3302, "Regular"), (3301, "Other")],
                {3302: "A bus drives on the road.", 3301: "A bus drives on the raod."},
            ),
        }
    )
    TD = {
        "title": "Template:Infobox historic site",
        "description": {"en": "Facts about a historic site"},
        "format": "block",
        "paramOrder": ["name", "architect", "built"],
        "params": {
            "name": {"type": "string", "required": True},
            "architect": {"type": "wiki-page-name", "suggested": True},
            "built": {"type": "date", "suggested": True},
        },
    }
    WD["Q84"] = i = WD.pop("Q100")
    WDID = {"London": "Q84", "Tower Bridge": "Q83125"}
    i.update(
        labels={"en": {"value": "London"}, "fr": {"value": "Londres"}},
        descriptions={"en": {"value": "capital of the United Kingdom"}, "fr": {"value": "capitale du Royaume-Uni"}},
        aliases={"en": [{"language": "en", "value": "London, UK"}]},
        sitelinks={"enwiki": {"title": "London"}},
    )
    c = i["claims"]
    WD["Q145"] = {"labels": {"en": {"value": "United Kingdom"}}, "sitelinks": {"enwiki": {"title": "United Kingdom"}}}
    c["P17"][0]["mainsnak"]["datavalue"]["value"]["id"] = "Q145"
    for n, amount in enumerate(("+8799728", "+8173941")):
        c["P1082"][n]["mainsnak"]["datavalue"]["value"]["amount"] = amount
    c["P1082"][0]["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] = "+2021-03-21T00:00:00Z"
    s = c["P1082"][0]["references"][0]["snaks"]
    s["P854"][0]["datavalue"]["value"] = "https://www.ons.gov.uk/census"
    s["P1476"][0]["datavalue"]["value"] = {"text": "Census 2021", "language": "en"}
    WD["Q400"]["labels"] = {"en": {"value": "Sadiq Khan"}}
    WD["Q10000"]["labels"] = {"en": {"value": "English Wikipedia"}}
    WD.update(
        {
            "P84": {"datatype": "wikibase-item", "labels": {"en": {"value": "architect"}}},
            "P571": {"datatype": "time", "labels": {"en": {"value": "inception"}}},
            "Q500": {
                "labels": {"en": {"value": "Horace Jones"}},
                "sitelinks": {"enwiki": {"title": "Horace Jones (architect)"}},
            },
        }
    )
    WD["Q83125"] = {
        "labels": {"en": {"value": "Tower Bridge"}},
        "descriptions": {"en": {"value": "bridge in London"}},
        "sitelinks": {"enwiki": {"title": "Tower Bridge"}},
        "claims": {
            "P84": [{"rank": "normal", "mainsnak": {"snaktype": "value", "datavalue": {"value": {"id": "Q500"}}}}],
            "P571": [
                {
                    "rank": "normal",
                    "mainsnak": {
                        "snaktype": "value",
                        "datavalue": {"value": {"time": "+1886-00-00T00:00:00Z", "precision": 9}},
                    },
                    "references": [{"snaks": {"P854": _w("https://www.towerbridge.org.uk/history")}}],
                }
            ],
        },
    }
    _name(WD["Q83125"]["claims"])
    for e in WD.values():
        if "en" in e.get("labels", {}):
            e["labels"].pop("nl", None)


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def send(self, o, kind="application/json"):
        d = o if isinstance(o, bytes) else o.encode() if isinstance(o, str) else json.dumps(o).encode()
        self.send_response(200)
        self.send_header("content-type", kind + "; charset=utf-8")
        self.send_header("content-length", str(len(d)))
        self.end_headers()
        self.wfile.write(d)

    def parse_request(self):
        # As a proxy, the server gets whole addresses.
        ok = super().parse_request()
        if ok:
            self.path = self.path.removeprefix("http://en.wikipedia.org")
        return ok

    def gone(self):
        """For a few seconds the wiki hangs up without an answer."""
        if time.time() > AWAY[0] or not self.path.startswith("/w/api.php"):
            return False
        self.close_connection = True
        return True

    def do_GET(self):
        if self.gone():
            return
        u = urlparse(self.path)
        if u.path == "/lose_answer":
            LOSE.append(1)
            return self.send({})
        if u.path == "/away":
            AWAY[0] = time.time() + 9
            return self.send({})
        if u.path == "/meuktracker":
            item = (
                lambda n, t: f"<item><title>Software-update - {t}</title><link>https://tweakers.net/downloads/{n}/x.html</link><pubDate>Sun, 27 Dec 2026 08:00:00 +0100</pubDate></item>"
            )
            return self.send(
                "<rss><channel>"
                + item(1, "qBittorrent 5.3.2")
                + item(2, "Damme 1.0")
                + item(3, "Coffee 2.0 beta 1")
                + "</channel></rss>",
                "text/xml",
            )
        if u.path == "/repos/qbittorrent/qBittorrent/releases":
            return self.send(
                [
                    {
                        "tag_name": "release-5.3.2",
                        "name": "qBittorrent v5.3.2",
                        "html_url": "https://github.com/qbittorrent/qBittorrent/releases/tag/release-5.3.2",
                        "published_at": "2026-12-24T10:00:00Z",
                        "draft": False,
                        "prerelease": False,
                    }
                ]
            )
        if u.path == "/bron":
            return self.send(
                "<title>Jaarverslag 2025</title><p>In 2025 telde het net <b>52</b>&nbsp;haltes.</p>"
                + "<p>Gewone woorden over het jaar.</p>" * 9,
                "text/html",
            )
        if u.path.startswith("/api/rest_v1/data/citation/mediawiki/"):
            if "krant" in u.path:
                return self.send(
                    [
                        {
                            "itemType": "webpage",
                            "title": "Tram rijdt",
                            "websiteTitle": "De Krant",
                            "url": "https://krant.example/tram",
                            "language": "nl",
                        }
                    ]
                )
            self.send_response(404)
            self.end_headers()
            return
        if u.path.endswith("/checkwiki.cgi"):
            assert parse_qs(u.query)["id"] == ["16"]
            return self.send("<html><pre>\nGent\nBrugge\n</pre>", "text/html")
        if u.path == "/tabel":
            return self.send("<table><td>Gent</td><td>Leuven</td></table>", "text/html")
        if u.path == "/dood":
            self.send_response(404)
            self.end_headers()
            return
        if u.path == "/archief":
            assert parse_qs(u.query).get("timestamp") in (["2009"], None)
            return self.send(
                {
                    "archived_snapshots": {
                        "closest": {
                            "available": True,
                            "status": "200",
                            "timestamp": "20090601120000",
                            "url": "http://web.archive.org/web/20090601120000/http://x/dood",
                        }
                    }
                }
            )
        if u.path == "/diep/pagina":
            self.send_response(302)
            self.send_header("location", "/")
            self.end_headers()
            return
        if u.path == "/":
            return self.send("<p>Start</p>", "text/html")
        if u.path == "/iabot/index.php":
            g = parse_qs(u.query)
            IAB.append(self.path)
            return self.send(
                "<h1>IABot</h1><textarea name=pagelist></textarea><input name=pagesearch value='%s'>"
                % g.get("pagesearch", [""])[0],
                "text/html",
            )

        def to(where):
            self.send_response(302)
            self.send_header("location", where)
            self.send_header("content-length", "0")
            self.end_headers()

        if u.path == "/query/new":
            return to("/query/77" if QLOGIN else "/login?next=/query/new")
        if u.path == "/login":
            QLOGIN.append(1)
            return to(parse_qs(u.query)["next"][0])
        if u.path == "/quarry-log":
            return self.send(QRUN)
        if u.path in ("/query/77", "/query/1234", "/query/55"):
            nr = int(u.path[7:])
            own = bool(QLOGIN) and nr != 55
            return self.send(
                QPAGE
                % (
                    json.dumps({"query_id": nr, "can_edit": own, **({} if nr == 77 else {"qrun_id": 5})}),
                    "" if QLOGIN else "<a href='/login?next=/'>Login</a>",
                    "" if nr == 77 else "dewiki_p",
                    "" if nr == 77 else "SELECT 1",
                ),
                "text/html",
            )
        if u.path == "/query/77/meta":
            if not QRUN:
                self.send_response(500)
                self.end_headers()
                return
            return self.send(
                {
                    "latest_run": {
                        "id": 6,
                        "status": "complete",
                        "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime()),
                        "extra": {
                            "resultsets": [{"headers": ["page_namespace", "page_title", "bytes"], "rowcount": 1}]
                        },
                    },
                    "latest_rev": {"query_database": "nlwiki_p"},
                    "query": {"title": None, "description": None},
                }
            )
        if u.path == "/query/77/result/latest/0/json":
            return self.send(
                {"meta": {}, "headers": ["page_namespace", "page_title", "bytes"], "rows": [[0, "Brugge", 700]]}
            )
        if u.path in ("/query/1234/meta", "/query/99/meta", "/query/55/meta"):
            run = {
                "id": 5,
                "status": "running" if "99" in u.path else "complete",
                "timestamp": "2026-01-02T03:04:05",
                "extra": {
                    "resultsets": [
                        {"headers": ["page_namespace", "page_title", "aantal_links"], "rowcount": 3},
                        {"headers": ["artikelnaam", "jaar"], "rowcount": 1},
                    ]
                },
            }
            return self.send(
                {
                    "latest_run": run,
                    "latest_rev": {"id": 4, "sql": "SELECT 1", "query_database": "dewiki_p"},
                    "query": {"id": 1234, "title": "Steden met weinig links", "description": "Voor het onderhoud"},
                }
            )
        if u.path == "/query/1234/result/latest/0/json":
            return self.send(
                {
                    "meta": {},
                    "headers": ["page_namespace", "page_title", "aantal_links"],
                    "rows": [[0, "Gent", 3], [0, "Brugge", 1], [0, "Gent", 8]],
                }
            )
        if u.path == "/query/1234/result/latest/1/json":
            return self.send({"meta": {}, "headers": ["artikelnaam", "jaar"], "rows": [["Gent", 1900]]})
        if u.path == "/patrol":
            PATROL[:] = [3103, 3202]
            return self.send({})
        if u.path == "/scripts/8135/Firepatrol.user.js":
            return self.send(SCRIPT.encode(), "text/javascript")
        if u.path == "/release":
            return self.send({"tag_name": RELEASE[-1]})
        if u.path == "/new_message":
            MESSAGE.append(1)
            return self.send({})
        if u.path == "/api/v5/addons/search/":
            m = f"http://127.0.0.1:{P}"
            one = lambda i, n, h: {
                "guid": i,
                "name": {"en-US": n},
                "summary": {"en-US": "About " + n},
                "authors": [{"name": "Maker"}],
                "average_daily_users": 5,
                "ratings": {"average": 4.5},
                "url": m + "/addon",
                "icon_url": m + "/addon.png",
                "previews": [],
                "current_version": {"version": "1.0", "file": {"url": m + "/addon.xpi", "hash": "sha256:" + h}},
            }
            return self.send(
                {
                    "results": [
                        one("deletetabnorestart@hugsmile.eu", "Closer", hashlib.sha256(addon()).hexdigest()),
                        one("multilinksplus@itsafeature.org", "Damaged", "00"),
                        one("other@example.org", "Unknown", "00"),
                    ]
                }
            )
        if u.path == "/addon.xpi":
            return self.send(addon(), "application/x-xpinstall")
        if u.path == "/release/latest.json":
            return self.send(
                {
                    "version": RELEASE[-1],
                    "platforms": {"test": {"signature": SIGNATURE, "url": f"http://127.0.0.1:{P}/release/package"}},
                }
            )
        if u.path == "/release/package":
            return self.send(
                PACKAGE + ("changed on the way" if "damaged" in RELEASE else ""), "application/octet-stream"
            )
        if u.path == "/damaged_release":
            RELEASE[:] = ["damaged", "9.9.9"]
            return self.send({})
        if u.path == "/zoek":
            return self.send(
                "<title>Results</title><p>"
                + parse_qs(u.query).get("q", ["?"])[0]
                + "</p>"
                + "".join(
                    f'<a href="{h}">x</a> '
                    for h in (
                        "https://nl.wikipedia.org/wiki/Gent",
                        "https://nl.m.wikipedia.org/wiki/Gent",
                        "/url?q=https%3A%2F%2Fnl.wikipedia.org%2Fwiki%2FBrugge_(stad)&sa=U",
                        "https://nl.wikipedia.org/wiki/Gent#Geschiedenis",
                        "https://example.org/",
                    )
                ),
                "text/html",
            )
        if u.path == "/new_release":
            RELEASE.append("9.9.9")
            return self.send({})
        if u.path == "/iabot-log":
            return self.send(IAB)
        if u.path == "/iabot-klaar":
            IABREV["Gent"] = 1
            return self.send({})
        if u.path == "/wd":
            return self.send(wd({k: v[0] for k, v in parse_qs(u.query).items()}))
        if u.path == "/prompts":
            return self.send(PROMPTS)
        if u.path == "/years":
            start_years()
            return self.send({})
        if u.path == "/bericht":
            TALK[:] = [TALK[0] + 1, "Moderator", "Stop even"]
            return self.send({})
        if u.path in ("/bewerk_tram", "/herstel_tram"):  # somebody else edits on, or puts the page back
            v = VAND["Tram 1"]
            n = v[1][0][0] + 1
            v[1].insert(0, (n, "Snelle"))
            v[2][n] = v[2][3101] if u.path == "/herstel_tram" else v[2][3103] + "\nMeer."
            return self.send({})
        if u.path == "/bewerk_leuven":
            PAG[15][1] += "\nExtra definitif."
            REV[15] += 1
            return self.send({})
        if u.path.startswith("/ander/"):
            return self.send(other(u.path.split("/")[2], {k: v[0] for k, v in parse_qs(u.query).items()}))
        if u.path == "/edits":
            return self.send(EDITS)
        if u.path == "/systeem":
            return self.send(SYSTEM)
        if u.path == "/limiet":
            QUOTA.append(1)
            return self.send({})
        if u.path == "/routes":
            return self.send(ROUTES)
        if u.path == "/verander":
            PAG[2][1] = PAG[2][1].replace("verschijnen", "uitkomen")
            return self.send({})
        self.send(q({k: v[0] for k, v in parse_qs(u.query).items()}))

    def claude_code(self, b):
        """Streaming, as the real Claude Code CLI asks for."""
        ROUTES.append("claude_code")
        if QUOTA:
            d = json.dumps({"type": "error", "error": {"type": "rate_limit_error", "message": "quota"}}).encode()
            self.send_response(429)
            self.send_header("x-should-retry", "false")
            self.send_header("content-length", str(len(d)))
            self.end_headers()
            return self.wfile.write(d)
        assert {t["name"] for t in b["tools"]} <= {"StructuredOutput", "DeferredToolPlaceholder", "WebSearch"} | {
            t["name"] for t in b["tools"] if t["name"].startswith("mcp__wikimanitas__")
        }, b["tools"]
        t = next(
            x["text"]
            for m in b["messages"]
            if m["role"] == "user"
            for x in ([{"text": m["content"]}] if isinstance(m["content"], str) else m["content"])
            if "Work out these improvements" in x.get("text", "")
            or "Check this article" in x.get("text", "")
            or "Translate these edit" in x.get("text", "")
            or "Estimate the risks" in x.get("text", "")
            or "Judge the sentence" in x.get("text", "")
            or "Carry out the instruction" in x.get("text", "")
            or "Choose the right titles" in x.get("text", "")
            or "Judge this edit" in x.get("text", "")
            or "Translate this section" in x.get("text", "")
            or "Help with this new" in x.get("text", "")
            or "Write descriptions" in x.get("text", "")
            or "Answer the question of the editor" in x.get("text", "")
            or "Answer the question about the app" in x.get("text", "")
        )
        name = "StructuredOutput"
        if "Answer the question of the editor" in t:
            # What a tool gave back is text, or a list with text in it.
            read = [
                x["content"] if isinstance(x["content"], str) else x["content"][0]["text"]
                for m in b["messages"]
                if isinstance(m["content"], list)
                for x in m["content"]
                if x["type"] == "tool_result"
            ]
            o = about_wiki(t, read)
            if isinstance(o, tuple):
                name, o = "mcp__wikimanitas__" + o[0], o[1]
        elif "Answer the question about the app" in t:
            assert '<manual page="using-ai">' in t, t[:300]
            o = {"answer": "Click {{Settings}} first."}
        else:
            o = instruction(t) or verdict(json.JSONDecoder().raw_decode(t[t.index("{") :])[0]["sentence"])
        ev = [
            {
                "type": "message_start",
                "message": {
                    "id": "m",
                    "type": "message",
                    "role": "assistant",
                    "model": b["model"],
                    "content": [],
                    "stop_reason": None,
                    "usage": {"input_tokens": 100, "output_tokens": 1},
                },
            },
            {
                "type": "content_block_start",
                "index": 0,
                "content_block": {"type": "tool_use", "id": f"toolu_{len(b['messages'])}", "name": name, "input": {}},
            },
            {
                "type": "content_block_delta",
                "index": 0,
                "delta": {"type": "input_json_delta", "partial_json": json.dumps(o)},
            },
            {"type": "content_block_stop", "index": 0},
            {"type": "message_delta", "delta": {"stop_reason": "tool_use"}, "usage": {"output_tokens": 50}},
            {"type": "message_stop"},
        ]
        self.send("".join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in ev), "text/event-stream")

    def do_HEAD(self):
        self.send_response(404)
        self.end_headers()

    def do_POST(self):
        b = self.rfile.read(int(self.headers["content-length"])).decode()
        if self.gone():
            return
        if self.path == "/api/query/run":
            QRUN.append(json.loads(b))
            return self.send({"qrun_id": 6})
        if self.path == "/sparql":
            v = parse_qs(b)["query"][0]
            assert "FILTER NOT EXISTS { ?item wdt:P18 [] }" in v and "json" in self.headers["accept"], v
            return self.send(
                {
                    "results": {
                        "bindings": [
                            {"article": {"type": "uri", "value": "https://nl.wikipedia.org/wiki/Gent"}},
                            {"article": {"type": "uri", "value": "https://nl.wikipedia.org/wiki/Damme_%28stad%29"}},
                        ]
                    }
                }
            )
        if self.path.startswith("/ander/"):
            return self.send(other(self.path.split("/")[2], {k: v[0] for k, v in parse_qs(b).items()}))
        if self.path == "/wd":
            return self.send(wd({k: v[0] for k, v in parse_qs(b).items()}))
        if self.path == "/models/enwiki-articlequality:predict":
            r = json.loads(b)["rev_id"]
            assert r == 5000 + list(RATED).index("Grown"), r
            return self.send({"enwiki": {"scores": {str(r): {"articlequality": {"score": {"prediction": "C"}}}}}})
        if self.path == "/risico":
            v = json.loads(b)
            assert v["lang"] in ("nl", "fr", "en")
            k = {3103: 0.97, 3202: 0.71, 3302: 0.08}.get(v["rev_id"], 0.05)
            return self.send({"output": {"prediction": k > 0.5, "probabilities": {"true": k, "false": 1 - k}}})
        if self.path.startswith("/v1/messages"):
            SYSTEM.append(json.dumps(json.loads(b).get("system"), ensure_ascii=False))
        if self.path.startswith("/v1/messages") and json.loads(b).get("stream"):
            return self.claude_code(json.loads(b))
        if self.path == "/v1/messages":
            ROUTES.append("api")
        if self.path == "/v1/responses":
            ROUTES.append("openai")
            return self.send(openai(json.loads(b), self.headers["authorization"]))
        if LOSE and "action=edit" in b:  # it is saved, but the answer never arrives
            LOSE.clear()
            q({k: v[0] for k, v in parse_qs(b).items()})
            self.close_connection = True
            return
        self.send(ai(json.loads(b)) if self.path == "/v1/messages" else q({k: v[0] for k, v in parse_qs(b).items()}))


if sys.platform == "win32":
    ThreadingHTTPServer.allow_reuse_address = False  # there it would share the port with a server that is still running
ThreadingHTTPServer(("127.0.0.1", P), H).serve_forever()
