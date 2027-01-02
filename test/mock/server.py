"""The server itself: which address gets which answer."""

import hashlib
import json
import time
from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse

from mock.ai import (
    AI_ROUTES,
    PROMPTS,
    QUOTA_USED_UP,
    SYSTEM_PROMPTS,
    claude_api,
    claude_code,
    openai,
)
from mock.content import (
    CHANGED_PAGES,
    EDITS,
    IABOT_EDITS,
    LAST_TALK_MESSAGE,
    LOSE_NEXT_ANSWER,
    NEW_MESSAGES,
    PAGES,
    PORT,
    REVISIONS,
    UNPATROLLED,
)
from mock.other_wikis import RATED_PAGES, other_wiki
from mock.packages import PACKAGE, RELEASES, SIGNATURE, USER_SCRIPT, extension_package
from mock.talk_archive import start_talk_archive
from mock.wiki import main_wiki
from mock.wikidata import wikidata

# Quarry's page as in its source: vars, a CodeMirror editor, and a status that goes from queued to complete.
# The page plays the user: it logs in, and clicks once the app has finished filling in.
QUARRY_PAGE = """<title>Untitled - Quarry</title><script>var vars=%s</script>%s<input id=query-db value="%s"><textarea id=code>%s</textarea><div class=CodeMirror></div><a href="#" id=run-code>Submit Query</a><h4 id=query-status>-</h4>
<script>const e=document.querySelector('.CodeMirror'),c=document.getElementById('code');setTimeout(()=>{e.CodeMirror={getValue:()=>c.value,setValue:v=>{c.value=v}}},400);
const st=s=>{document.getElementById('query-status').innerHTML='Query status: <strong>'+s+'</strong>'};if(vars.qrun_id)st('complete');
document.getElementById('run-code').onclick=()=>{fetch('/api/query/run',{method:'POST',body:JSON.stringify({text:e.CodeMirror.getValue(),db:document.getElementById('query-db').value,id:vars.query_id})}).then(()=>{vars.qrun_id=(vars.qrun_id||5)+1;st('queued');setTimeout(()=>st('running'),300);setTimeout(()=>st('complete'),900)});return false};
let done=0;setInterval(()=>{if(!done&&document.title.startsWith('wikimanitas ready')){done=1;setTimeout(()=>document.getElementById('run-code').click(),1500)}},100)</script>"""
QUARRY_RUNS = []  # the queries that were run
QUARRY_LOGINS = []  # holds something once the user logged in
IABOT_REQUESTS = []  # the addresses of IABot that were opened
AWAY_UNTIL = [0]  # the time at which the wiki answers again, after /away


def parameters(query):
    """The parameters of an address or a form. Of each only the first value."""
    return {name: values[0] for name, values in parse_qs(query).items()}


class Handler(BaseHTTPRequestHandler):
    """Answers one request. The methods for a group of addresses say whether they knew the address."""

    def log_message(self, *a):
        pass

    def send(self, answer, kind="application/json"):
        """Sends an answer: bytes, a text, or something to send as JSON."""
        if isinstance(answer, bytes):
            data = answer
        elif isinstance(answer, str):
            data = answer.encode()
        else:
            data = json.dumps(answer).encode()
        self.send_response(200)
        self.send_header("content-type", kind + "; charset=utf-8")
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)
        return True

    def refuse(self, status):
        """An answer without content."""
        self.send_response(status)
        self.end_headers()
        return True

    def redirect(self, address):
        self.send_response(302)
        self.send_header("location", address)
        self.send_header("content-length", "0")
        self.end_headers()
        return True

    def parse_request(self):
        # As a proxy, the server gets whole addresses.
        ok = super().parse_request()
        if ok:
            self.path = self.path.removeprefix("http://en.wikipedia.org")
        return ok

    def gone(self):
        """For a few seconds the wiki hangs up without an answer."""
        if time.time() > AWAY_UNTIL[0] or not self.path.startswith("/w/api.php"):
            return False
        self.close_connection = True
        return True

    def do_GET(self):
        if self.gone():
            return
        url = urlparse(self.path)
        known = (
            self.answer_test(url.path)
            or self.answer_wiki(url)
            or self.answer_website(url)
            or self.answer_quarry(url)
            or self.answer_download(url.path)
        )
        if not known:
            self.send(main_wiki(parameters(url.query)))

    def answer_test(self, path):
        """What only the tests ask: what happened, or to do something."""
        if path == "/lose_answer":
            LOSE_NEXT_ANSWER.append(1)
            return self.send({})
        if path == "/away":
            AWAY_UNTIL[0] = time.time() + 9
            return self.send({})
        if path == "/quarry-log":
            return self.send(QUARRY_RUNS)
        if path == "/patrol":
            UNPATROLLED[:] = [3103, 3202]
            return self.send({})
        if path == "/new_message":
            NEW_MESSAGES.append(1)
            return self.send({})
        if path == "/damaged_release":
            RELEASES[:] = ["damaged", "9.9.9"]
            return self.send({})
        if path == "/new_release":
            RELEASES.append("9.9.9")
            return self.send({})
        if path == "/iabot-log":
            return self.send(IABOT_REQUESTS)
        if path == "/iabot-klaar":
            IABOT_EDITS["Gent"] = 1
            return self.send({})
        if path == "/prompts":
            return self.send(PROMPTS)
        if path == "/years":
            start_talk_archive()
            return self.send({})
        if path == "/bericht":
            LAST_TALK_MESSAGE[:] = [LAST_TALK_MESSAGE[0] + 1, "Moderator", "Stop even"]
            return self.send({})
        if path in ("/bewerk_tram", "/herstel_tram"):  # somebody else edits on, or puts the page back
            tram = CHANGED_PAGES["Tram 1"]
            revision = tram.history[0][0] + 1
            tram.history.insert(0, (revision, "Snelle"))
            tram.texts[revision] = tram.texts[3101] if path == "/herstel_tram" else tram.texts[3103] + "\nMeer."
            return self.send({})
        if path == "/bewerk_leuven":
            PAGES[15][1] += "\nExtra definitif."
            REVISIONS[15] += 1
            return self.send({})
        if path == "/edits":
            return self.send(EDITS)
        if path == "/systeem":
            return self.send(SYSTEM_PROMPTS)
        if path == "/limiet":
            QUOTA_USED_UP.append(1)
            return self.send({})
        if path == "/routes":
            return self.send(AI_ROUTES)
        if path == "/verander":
            PAGES[2][1] = PAGES[2][1].replace("verschijnen", "uitkomen")
            return self.send({})
        return False

    def answer_wiki(self, url):
        """The wikis other than the main one."""
        if url.path == "/wd":
            return self.send(wikidata(parameters(url.query)))
        if url.path.startswith("/ander/"):
            return self.send(other_wiki(url.path.split("/")[2], parameters(url.query)))
        return False

    def answer_website(self, url):
        """Other websites: sources for articles, an archive, a search engine and IABot."""
        if url.path == "/meuktracker":

            def item(number, title):
                return f"<item><title>Software-update - {title}</title><link>https://tweakers.net/downloads/{number}/x.html</link><pubDate>Sun, 27 Dec 2026 08:00:00 +0100</pubDate></item>"

            return self.send(
                "<rss><channel>"
                + item(1, "qBittorrent 5.3.2")
                + item(2, "Damme 1.0")
                + item(3, "Coffee 2.0 beta 1")
                + "</channel></rss>",
                "text/xml",
            )
        if url.path == "/repos/qbittorrent/qBittorrent/releases":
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
        if url.path == "/bron":
            return self.send(
                "<title>Jaarverslag 2025</title><p>In 2025 telde het net <b>52</b>&nbsp;haltes.</p>"
                + "<p>Gewone woorden over het jaar.</p>" * 9,
                "text/html",
            )
        if url.path.startswith("/api/rest_v1/data/citation/mediawiki/"):
            if "krant" in url.path:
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
            return self.refuse(404)
        if url.path.endswith("/checkwiki.cgi"):
            assert parse_qs(url.query)["id"] == ["16"]
            return self.send("<html><pre>\nGent\nBrugge\n</pre>", "text/html")
        if url.path == "/tabel":
            return self.send("<table><td>Gent</td><td>Leuven</td></table>", "text/html")
        if url.path == "/dood":
            return self.refuse(404)
        if url.path == "/archief":
            assert parse_qs(url.query).get("timestamp") in (["2009"], None)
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
        if url.path == "/diep/pagina":
            self.send_response(302)
            self.send_header("location", "/")
            self.end_headers()
            return True
        if url.path == "/":
            return self.send("<p>Start</p>", "text/html")
        if url.path == "/iabot/index.php":
            asked = parse_qs(url.query)
            IABOT_REQUESTS.append(self.path)
            return self.send(
                "<h1>IABot</h1><textarea name=pagelist></textarea><input name=pagesearch value='%s'>"
                % asked.get("pagesearch", [""])[0],
                "text/html",
            )
        if url.path == "/zoek":
            return self.send(
                "<title>Results</title><p>"
                + parse_qs(url.query).get("q", ["?"])[0]
                + "</p>"
                + "".join(
                    f'<a href="{address}">x</a> '
                    for address in (
                        "https://nl.wikipedia.org/wiki/Gent",
                        "https://nl.m.wikipedia.org/wiki/Gent",
                        "/url?q=https%3A%2F%2Fnl.wikipedia.org%2Fwiki%2FBrugge_(stad)&sa=U",
                        "https://nl.wikipedia.org/wiki/Gent#Geschiedenis",
                        "https://example.org/",
                    )
                ),
                "text/html",
            )
        return False

    def answer_quarry(self, url):
        """Quarry, which runs queries on the database of a wiki."""
        if url.path == "/query/new":
            return self.redirect("/query/77" if QUARRY_LOGINS else "/login?next=/query/new")
        if url.path == "/login":
            QUARRY_LOGINS.append(1)
            return self.redirect(parse_qs(url.query)["next"][0])
        if url.path in ("/query/77", "/query/1234", "/query/55"):
            number = int(url.path[7:])
            is_own = bool(QUARRY_LOGINS) and number != 55
            return self.send(
                QUARRY_PAGE
                % (
                    json.dumps({"query_id": number, "can_edit": is_own, **({} if number == 77 else {"qrun_id": 5})}),
                    "" if QUARRY_LOGINS else "<a href='/login?next=/'>Login</a>",
                    "" if number == 77 else "dewiki_p",
                    "" if number == 77 else "SELECT 1",
                ),
                "text/html",
            )
        if url.path == "/query/77/meta":
            if not QUARRY_RUNS:
                return self.refuse(500)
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
        if url.path == "/query/77/result/latest/0/json":
            return self.send(
                {"meta": {}, "headers": ["page_namespace", "page_title", "bytes"], "rows": [[0, "Brugge", 700]]}
            )
        if url.path in ("/query/1234/meta", "/query/99/meta", "/query/55/meta"):
            run = {
                "id": 5,
                "status": "running" if "99" in url.path else "complete",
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
        if url.path == "/query/1234/result/latest/0/json":
            return self.send(
                {
                    "meta": {},
                    "headers": ["page_namespace", "page_title", "aantal_links"],
                    "rows": [[0, "Gent", 3], [0, "Brugge", 1], [0, "Gent", 8]],
                }
            )
        if url.path == "/query/1234/result/latest/1/json":
            return self.send({"meta": {}, "headers": ["artikelnaam", "jaar"], "rows": [["Gent", 1900]]})
        return False

    def answer_download(self, path):
        """Extensions, a user script, and a new version of the app."""
        if path == "/scripts/8135/Firepatrol.user.js":
            return self.send(USER_SCRIPT.encode(), "text/javascript")
        if path == "/release":
            return self.send({"tag_name": RELEASES[-1]})
        if path == "/api/v5/addons/search/":
            address = f"http://127.0.0.1:{PORT}"

            def extension(extension_id, name, checksum):
                return {
                    "guid": extension_id,
                    "name": {"en-US": name},
                    "summary": {"en-US": "About " + name},
                    "authors": [{"name": "Maker"}],
                    "average_daily_users": 5,
                    "ratings": {"average": 4.5},
                    "url": address + "/addon",
                    "icon_url": address + "/addon.png",
                    "previews": [],
                    "current_version": {
                        "version": "1.0",
                        "file": {"url": address + "/addon.xpi", "hash": "sha256:" + checksum},
                    },
                }

            return self.send(
                {
                    "results": [
                        extension(
                            "deletetabnorestart@hugsmile.eu", "Closer", hashlib.sha256(extension_package()).hexdigest()
                        ),
                        extension("multilinksplus@itsafeature.org", "Damaged", "00"),
                        extension("other@example.org", "Unknown", "00"),
                    ]
                }
            )
        if path == "/addon.xpi":
            return self.send(extension_package(), "application/x-xpinstall")
        if path == "/release/latest.json":
            return self.send(
                {
                    "version": RELEASES[-1],
                    "platforms": {"test": {"signature": SIGNATURE, "url": f"http://127.0.0.1:{PORT}/release/package"}},
                }
            )
        if path == "/release/package":
            return self.send(
                PACKAGE + ("changed on the way" if "damaged" in RELEASES else ""), "application/octet-stream"
            )
        return False

    def do_HEAD(self):
        self.refuse(404)

    def do_POST(self):
        body = self.rfile.read(int(self.headers["content-length"])).decode()
        if self.gone():
            return
        known = self.answer_ai(body) or self.answer_service(body)
        if known:
            return
        if LOSE_NEXT_ANSWER and "action=edit" in body:  # it is saved, but the answer never arrives
            LOSE_NEXT_ANSWER.clear()
            main_wiki(parameters(body))
            self.close_connection = True
            return
        self.send(main_wiki(parameters(body)))

    def answer_ai(self, body):
        """Claude and OpenAI."""
        if self.path == "/v1/responses":
            AI_ROUTES.append("openai")
            return self.send(openai(json.loads(body), self.headers["authorization"]))
        if not self.path.startswith("/v1/messages"):
            return False
        request = json.loads(body)
        SYSTEM_PROMPTS.append(json.dumps(request.get("system"), ensure_ascii=False))
        if request.get("stream"):
            return self.stream_claude_code(request)
        if self.path != "/v1/messages":
            return False
        AI_ROUTES.append("api")
        return self.send(claude_api(request))

    def stream_claude_code(self, request):
        """Streaming, as the real Claude Code CLI asks for."""
        AI_ROUTES.append("claude_code")
        if QUOTA_USED_UP:
            data = json.dumps({"type": "error", "error": {"type": "rate_limit_error", "message": "quota"}}).encode()
            self.send_response(429)
            self.send_header("x-should-retry", "false")
            self.send_header("content-length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return True
        events = claude_code(request)
        text = "".join(f"event: {event['type']}\ndata: {json.dumps(event)}\n\n" for event in events)
        return self.send(text, "text/event-stream")

    def answer_service(self, body):
        """Everything else that the app sends something to."""
        if self.path == "/api/query/run":
            QUARRY_RUNS.append(json.loads(body))
            return self.send({"qrun_id": 6})
        if self.path == "/sparql":
            query = parse_qs(body)["query"][0]
            assert "FILTER NOT EXISTS { ?item wdt:P18 [] }" in query and "json" in self.headers["accept"], query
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
            return self.send(other_wiki(self.path.split("/")[2], parameters(body)))
        if self.path == "/wd":
            return self.send(wikidata(parameters(body)))
        if self.path == "/models/enwiki-articlequality:predict":
            revision = json.loads(body)["rev_id"]
            assert revision == 5000 + list(RATED_PAGES).index("Grown"), revision
            return self.send(
                {"enwiki": {"scores": {str(revision): {"articlequality": {"score": {"prediction": "C"}}}}}}
            )
        if self.path == "/risico":
            asked = json.loads(body)
            assert asked["lang"] in ("nl", "fr", "en")
            risk = {3103: 0.97, 3202: 0.71, 3302: 0.08}.get(asked["rev_id"], 0.05)
            return self.send({"output": {"prediction": risk > 0.5, "probabilities": {"true": risk, "false": 1 - risk}}})
        return False
