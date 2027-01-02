"""The main wiki: nl.wikipedia.org, or the English Wikipedia for the screenshots in the documentation."""

import html
import os

from mock.content import (
    CATEGORIES,
    CHANGED_PAGES,
    DUTCH_TITLES,
    EDITS,
    ENGLISH_ARTICLE,
    HISTORY_TEXTS,
    IABOT_EDITS,
    ITEM_OF_PAGE,
    LAST_TALK_MESSAGE,
    NEW_MESSAGES,
    NEW_PAGES,
    PAGES,
    PREVIOUS_TEXTS,
    REVISIONS,
    SUBJECTS,
    TEMPLATE_DATA,
    UNPATROLLED,
    WORK_PAGES,
)
from mock.question import Question
from mock.talk_archive import TALK_ARCHIVE, talk_archive


def main_wiki(parameters):
    """The answer of the wiki to a question."""
    question = Question(parameters)
    if TALK_ARCHIVE and (answer := talk_archive(question)):
        return answer
    for part in PARTS:
        answer = part(question)
        if answer is not None:
            return answer
    return {"error": {"code": "x", "info": "onbekende vraag"}}


def answer_about_rights(question):
    """What the bot may do, and the texts of the interface."""
    if "grant-editpage" in question("ammessages"):
        return {
            "query": {"allmessages": [{"name": name, "missing": True} for name in question("ammessages").split("|")]}
        }
    if question("meta") == "userinfo|siteinfo":
        rights = ["edit", "createpage", "move"]
        return {
            "query": {
                "userinfo": {"name": "TestBot", "groups": ["*", "user"], "rights": rights},
                "usergroups": [{"name": "user", "rights": rights}],
            }
        }
    if os.environ.get("ENGLISH") and question("meta") == "allmessages":
        revision, user = question("amargs").split("|")
        return {
            "query": {
                "allmessages": [
                    {
                        "name": "undo-summary",
                        "content": f"Undid revision {revision} by [[Special:Contributions/{user}|{user}]] ([[User talk:{user}|talk]])",
                    }
                ]
            }
        }


def answer_about_reverted(question):
    """Which edits were reverted afterwards."""
    if question("rvprop") == "ids|tags":
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {
                                "revid": int(revision),
                                "tags": (
                                    ["mw-reverted"]
                                    if any(edit.get("text", "").endswith("ongewenst") for edit in EDITS)
                                    else []
                                ),
                            }
                        ]
                    }
                    for revision in question("revids").split("|")
                ]
            }
        }


def help_while_editing(question):
    """Templates, images and titles to choose from."""
    if question("action") == "templatedata" and question("titles") == "Template:Citeer web":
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
    if question("action") == "templatedata":
        return (
            {"pages": {"1": TEMPLATE_DATA}}
            if question("titles") == TEMPLATE_DATA["title"].replace("Sjabloon:", "Template:")
            else {"pages": {"-1": {"title": question("titles"), "missing": True}}}
        )
    if question("titles") == "MediaWiki:Citoid-template-type-map.json":
        return {
            "query": {
                "pages": [
                    {
                        "title": question("titles"),
                        "revisions": [{"slots": {"main": {"content": '{"_default": "Citeer web"}'}}}],
                    }
                ]
            }
        }
    if question("generator") == "search" and question("gsrnamespace") == "6":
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
    if question("list") == "prefixsearch" and question("psnamespace") == "0":
        return {
            "query": {
                "prefixsearch": [
                    {"title": page[0]}
                    for page in WORK_PAGES.values()
                    if page[0].lower().startswith(question("pssearch").lower())
                ][:8]
            }
        }
    if question("list") == "prefixsearch":
        return {
            "query": {"prefixsearch": [{"title": "Sjabloon:Infobox plaats"}, {"title": "Sjabloon:Infobox plaats/doc"}]}
        }


def look_at_links_and_items(question):
    """Whether other pages link to a page, and its item on Wikidata."""
    if question("prop") == "linkshere":
        return {
            "query": {
                "pages": [
                    {
                        "title": title,
                        **({} if title in ("Brugge", "Oude molenweg") else {"linkshere": [{"title": "Een ander"}]}),
                    }
                    for title in question("titles").split("|")
                ]
            }
        }
    if question("ppprop") == "wikibase_item" and question("prop") == "pageprops":
        return {
            "query": {
                "pages": [
                    {
                        "title": title,
                        **({"pageprops": {"wikibase_item": ITEM_OF_PAGE[title]}} if title in ITEM_OF_PAGE else {}),
                    }
                    for title in question("titles").split("|")
                ]
            }
        }


def handle_the_account(question):
    """Logging in, messages and thanking."""
    if question("action") == "login":
        ok = question("lgpassword") in ("secret", "secret" * 6) and question("lgtoken") == "T+\\"
        return {
            "login": (
                {"result": "Success", "lgusername": "TestBot"}
                if ok
                else {"result": "Failed", "reason": "Onjuist wachtwoord"}
            )
        }
    if question("uiprop") == "hasmsg":
        return {"query": {"userinfo": {"name": "TestBot", "messages": bool(NEW_MESSAGES)}}}
    if question("action") == "clearhasmsg":
        assert question("token") == "C+\\" and question("assert") == "user"
        NEW_MESSAGES.clear()
        return {"clearhasmsg": "success"}
    if question("action") == "thank":
        assert question("token") == "C+\\" and question("assert") == "user"
        EDITS.append({"thank": question("rev")})
        return {"result": {"success": 1, "recipient": "X"}}


def save(question):
    """Edits. Each kind has its own rules, which these asserts check."""
    if question("action") != "edit":
        return None
    if question("section") == "new":
        return add_a_section(question)
    if question("createonly"):
        return make_a_page(question)
    if question("undoafter"):
        return revert_changes_of_others(question)
    if question("undo") == "9999":
        return put_a_revert_back(question)
    if question("undo"):
        return revert_an_edit_of_the_app(question)
    return save_a_text(question)


def add_a_section(question):
    """A message on a talk page."""
    assert question("title").startswith("User talk:") and question("token") and question("assert") == "user"
    EDITS.append({key: question(key) for key in ("title", "sectiontitle", "text")})
    return {"edit": {"result": "Success", "newrevid": 991}}


def make_a_page(question):
    assert (
        question("assert") == "user"
        and "nocreate" not in question
        and ("bot" not in question or question("title").startswith("Nieuw"))
    )
    if question("title") in NEW_PAGES:
        return {"error": {"code": "articleexists", "info": "present"}}
    NEW_PAGES[question("title")] = question("text")
    number = 500 + len(NEW_PAGES)
    PAGES[number] = [question("title"), question("text")]
    REVISIONS[number] = 5000 + len(NEW_PAGES)
    EDITS.append({key: question(key) for key in ("title", "text", "summary")})
    return {"edit": {"result": "Success", "pageid": number, "newrevid": REVISIONS[number]}}


def history_of(number):
    """The history of a changed page, by the number of the page."""
    return next(page.history for page in CHANGED_PAGES.values() if page.number == number)


def revert_changes_of_others(question):
    history = history_of(int(question("pageid")))
    assert str(history[0][0]) == question("undo") == question("baserevid") and "bot" not in question
    EDITS.append({key: question(key) for key in ("undo", "undoafter", "summary")})
    history.insert(0, (9999, "TestBot"))
    return {"edit": {"result": "Success", "newrevid": 9999}}


def put_a_revert_back(question):
    """The app takes back its own revert of vandalism, which has number 9999."""
    history = history_of(int(question("pageid")))
    assert history[0][0] == 9999 and "bot" not in question
    EDITS.append({"undo": question("undo"), "summary": question("summary")})
    history.insert(0, (10000, "TestBot"))
    return {"edit": {"result": "Success", "newrevid": 10000}}


def revert_an_edit_of_the_app(question):
    number = int(question("pageid"))
    assert question("undo") in PREVIOUS_TEXTS, PREVIOUS_TEXTS
    PAGES[number][1] = PREVIOUS_TEXTS.pop(question("undo"))
    REVISIONS[number] += 1
    EDITS.append({"undo": question("undo"), "summary": question("summary")})
    return {"edit": {"result": "Success", "newrevid": 990}}


def save_a_text(question):
    """A new text for a page that exists. Only this kind has to name the app in the summary."""
    number = int(question("pageid"))
    assert (
        question("token") == "C+\\"
        and question("assert") == "user"
        and question("nocreate") == "1"
        and question("baserevid") == str(REVISIONS[number])
    ), (question("baserevid"), REVISIONS[number])
    assert ("minor" in question) != ("notminor" in question)
    new_revision = 900 + len(EDITS)
    PREVIOUS_TEXTS[str(new_revision)] = PAGES[number][1]
    assert "via WikiManitas" in question.get("summary", ""), question
    PAGES[number][1] = question("text")
    REVISIONS[number] += 1
    EDITS.append({key: question(key) for key in ("pageid", "text", "summary", "bot", "minor")})
    return {"edit": {"result": "Success", "newrevid": new_revision}}


def act_on_a_page(question):
    """Moving, deleting, protecting, watching and refreshing."""
    if question("action") in ("move", "delete", "protect", "watch"):
        assert question("assert") == "user" and question("token") == "C+\\"
        EDITS.append(
            {
                key: question(key)
                for key in (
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
                if question(key)
            }
        )
        return {question("action"): {}}
    if question("action") == "purge":
        assert question("forcelinkupdate") == "1"
        EDITS.append({"purge": question("titles")})
        return {"purge": []}


def list_pages(question):
    """Lists of pages for a task, and what a page is."""
    if question("list") == "allpages" and question("apnamespace") == "4":
        return {"query": {"allpages": []}}
    if question("list") == "allpages":
        assert question("apnamespace") in ("0", "1")
        return {
            "query": {
                "allpages": [
                    {
                        "ns": int(question("apnamespace")),
                        "title": {"0": "Omleiding", "1": "Overleg:Gent"}[question("apnamespace")],
                    }
                ]
            }
        }
    if question("generator") == "links":
        return {"query": {"pages": [{"ns": 0, "title": "Gent"}, {"ns": 0, "title": "Nieuwstad", "missing": True}]}}
    if question("prop") == "categories":
        return {
            "query": {
                "pages": [
                    {
                        "title": question("titles"),
                        "categories": [
                            {
                                "ns": 14,
                                "title": "Categorie:Verborgen" if question("clshow") == "hidden" else "Categorie:Stad",
                            }
                        ],
                    }
                ]
            }
        }
    if question("list") == "backlinks" and question("blredirect"):
        return {
            "query": {
                "backlinks": [
                    {"title": "Brugge"},
                    {"title": "Omleiding", "redirect": True, "redirlinks": [{"title": "Leuven"}]},
                ]
            }
        }
    if question("prop") == "info":
        titles = question("titles").split("|")
        existing = {PAGES[number][0] for number in PAGES}
        return {
            "query": {
                "pages": [
                    {
                        "title": title,
                        "ns": (
                            1
                            if title.startswith("Overleg:")
                            else (
                                3
                                if title.startswith("User talk:")
                                else 2 if title.startswith("Gebruiker:Ander/") else 0
                            )
                        ),
                        **({"redirect": True} if title == "Omleiding" else {}),
                        **(
                            {"protection": [{"type": "edit", "level": "sysop", "expiry": "infinity"}]}
                            if title == "Slotpoort" and question("inprop") == "protection"
                            else {}
                        ),
                        **({} if title in existing or ":" in title else {"missing": True}),
                    }
                    for title in titles
                ]
            }
        }
    if question("redirects") == "1" and not question("prop"):
        return {
            "query": {
                "redirects": (
                    [{"from": "Omleiding", "to": "Gent"}] if "Omleiding" in question("titles").split("|") else []
                ),
                "pages": [],
            }
        }
    if question("list") == "random":
        assert question("rnfilterredir") == "nonredirects" and question("rnnamespace") == "0"
        return {
            "continue": {"rncontinue": "0.1|0.2|3|0", "continue": "-||"},
            "query": {"random": [{"id": 11, "ns": 0, "title": "Gent"}, {"id": 12, "ns": 0, "title": "Brugge"}]},
        }


def search(question):
    """The search of the wiki."""
    if question("list") != "search":
        return None
    if "definitif" in question("srsearch"):
        assert question("srsearch") == '"definitif"', question
        return {"query": {"search": [{"title": "Gent"}, {"title": "Leuven"}]}}
    if question("srsearch") in SUBJECTS:
        assert question("srnamespace") == "0"
        return {"query": {"search": [{"ns": 0, "title": title} for title in SUBJECTS[question("srsearch")]]}}
    if "-linksto:" in question("srsearch"):
        assert question("srsearch") == '"Oude molenweg" -linksto:"Oude molenweg"', question
        return {"query": {"search": [{"ns": 0, "title": "Oude molenweg"}, {"ns": 0, "title": "Dorpskern"}]}}
    if "insource:" in question("srsearch"):
        assert question("srsort") == "random"
        return {"query": {"search": []}}
    return None


def list_special_pages(question):
    if question("list") == "querypage":
        return {
            "query": {
                "querypage": {
                    "name": question("qppage"),
                    "results": [{"ns": 0, "title": "Weesje", "value": "42"}, {"ns": 1, "title": "Overleg:Weesje"}],
                }
            }
        }
    if question("list") == "watchlistraw":
        assert question("assert") == "user"
        return {"watchlistraw": [{"ns": 0, "title": "Gent"}, {"ns": 0, "title": "Aalst"}]}


def patrol(question):
    if question("uiprop") == "rights":
        return {"query": {"userinfo": {"name": "TestBot", "rights": ["edit", *(["patrol"] if UNPATROLLED else [])]}}}
    if question("action") == "setnotificationtimestamp":
        assert question("token") and question("assert") == "user"
        return {"setnotificationtimestamp": [{"title": question("titles")}]}
    if question("action") == "patrol":
        assert question("token") and question("assert") == "user"
        EDITS.append({"patrol": question("revid")})
        UNPATROLLED.remove(int(question("revid")))
        return {"patrol": {"rcid": 1}}
    if question("list") == "recentchanges" and question("rctitle") in CHANGED_PAGES:
        return {
            "query": {
                "recentchanges": [
                    {"revid": revision, "user": user, "unpatrolled": revision in UNPATROLLED}
                    for revision, user in CHANGED_PAGES[question("rctitle")].history
                ]
            }
        }


def list_changes(question):
    """The watchlist and the recent changes."""
    if question("meta") == "notifications":
        return {"query": {"notifications": {"rawcount": 0, "list": []}}}
    if question("list") == "watchlist" and question("wlshow") == "unread":
        return {"query": {"watchlist": []}}
    if question("list") == "watchlist":
        assert question("assert") == "user"
        if UNPATROLLED:
            return {
                "query": {
                    "watchlist": [
                        {
                            "title": title,
                            "ns": 0,
                            "type": "edit",
                            "revid": revision,
                            "user": CHANGED_PAGES[title].history[0][1],
                            "timestamp": f"2026-12-23T08:0{minute}:00Z",
                            "notificationtimestamp": "2026-12-23T08:00:00Z",
                            "unpatrolled": revision in UNPATROLLED,
                            "comment": "",
                            "newlen": 30,
                            "oldlen": 20,
                        }
                        for minute, title, revision in ((9, "Tram 1", 3103), (8, "Fiets", 3202), (7, "Bus", 3302))
                    ]
                }
            }
        if os.environ.get("ENGLISH"):
            return {
                "query": {
                    "watchlist": [
                        {
                            "title": title,
                            "ns": 0,
                            "type": "edit",
                            "revid": CHANGED_PAGES[title].history[0][0],
                            "user": CHANGED_PAGES[title].history[0][1],
                            "timestamp": f"2026-12-23T08:0{9 - minute}:00Z",
                            "notificationtimestamp": "2026-12-23T08:00:00Z",
                            "comment": "",
                            "newlen": 30,
                            "oldlen": 20,
                        }
                        for minute, title in enumerate(CHANGED_PAGES)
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
    if question("list") == "recentchanges" and question("rctoponly"):
        assert question("rcshow") == "!bot"
        return {
            "query": {
                "recentchanges": [
                    {
                        "title": title,
                        "revid": changed.history[0][0],
                        "user": changed.history[0][1],
                        "temp": changed.history[0][1].startswith("~"),
                        "timestamp": "2026-12-23T08:0%d:00Z" % (changed.number % 10),
                        "comment": "",
                        "newlen": 30,
                        "oldlen": 20,
                    }
                    for title, changed in CHANGED_PAGES.items()
                ]
            }
        }


def describe_users(question):
    """What a user did, and who it is."""
    if question("list") == "usercontribs" and question("uclimit") == "15":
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
    if question("list") == "users|usercontribs":
        is_new = question("ususers") == "Nieuweling"
        return {
            "query": {
                "users": [
                    {
                        "name": question("ususers"),
                        "registration": "2026-12-20T08:00:00Z" if is_new else "2010-01-01T00:00:00Z",
                    }
                ],
                "usercontribs": [{"tags": ["mw-reverted"] if is_new and number < 2 else []} for number in range(4)],
            }
        }
    if question("list") == "users":
        return {
            "query": {
                "users": [
                    {"name": name, "editcount": 3 if name == "Nieuweling" else 5000}
                    for name in question("ususers").split("|")
                ]
            }
        }


def show_history_of_gent(question):
    """Once with texts, for the AI, and once without."""
    if question("titles") == "Gent" and question("rvlimit") == "15":  # the history that goes to the AI
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 11,
                        "revisions": [
                            {
                                "revid": revision,
                                "parentid": revision - 1 if revision > 7001 else 0,
                                "user": user,
                                "timestamp": f"2026-12-{day}T08:00:00Z",
                                "comment": "",
                                "slots": {"main": {"content": HISTORY_TEXTS[revision]}},
                            }
                            for revision, user, day in [(7003, "An", 22), (7002, "Bea", 21), (7001, "An", 20)]
                        ],
                    }
                ]
            }
        }
    if question("titles") == "Gent" and question("rvlimit") == "50":
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 11,
                        "revisions": [
                            {
                                "revid": revision,
                                "user": user,
                                "timestamp": f"2026-12-{day}T08:00:00Z",
                                "comment": comment,
                                "size": len(HISTORY_TEXTS[revision]),
                            }
                            for revision, user, day, comment in [
                                (7003, "An", 22, ""),
                                (7002, "Bea", 21, "/* Kop */ [[Gent|link]]"),
                                (7001, "An", 20, "nieuw"),
                            ]
                        ],
                    }
                ]
            }
        }
    if (
        question("revids")
        and int(question("revids").split("|")[0]) in HISTORY_TEXTS
        and "content" in question("rvprop")
    ):
        return {
            "query": {
                "pages": [{"revisions": [{"slots": {"main": {"content": HISTORY_TEXTS[int(question("revids"))]}}}]}]
            }
        }


def show_changed_pages(question):
    """The pages that vandals and others changed."""
    if question("titles") in CHANGED_PAGES and "content" in question("rvprop") and not question("rvlimit"):
        changed = CHANGED_PAGES[question("titles")]
        return {
            "query": {
                "pages": [
                    {
                        "pageid": changed.number,
                        "ns": 0,
                        "title": question("titles"),
                        "revisions": [
                            {
                                "revid": changed.history[0][0],
                                "user": changed.history[0][1],
                                "timestamp": "2026-12-23T08:09:00Z",
                                "slots": {"main": {"content": changed.texts[changed.history[0][0]]}},
                            }
                        ],
                    }
                ]
            }
        }
    if question("titles") in CHANGED_PAGES and question("rvlimit") in ("1", "50"):
        changed = CHANGED_PAGES[question("titles")]
        return {
            "query": {
                "pages": [
                    {
                        "pageid": changed.number,
                        "revisions": [
                            {
                                "revid": revision,
                                "user": user,
                                "temp": user.startswith("~"),
                                "timestamp": (
                                    "2026-12-22T17:30:00Z"
                                    if os.environ.get("ENGLISH") and revision == changed.history[-1][0]
                                    else "2026-12-23T08:09:00Z"
                                ),
                                "comment": "",
                                "size": len(changed.texts.get(revision, "")),
                            }
                            for revision, user in changed.history
                        ],
                    }
                ]
            }
        }


def show_last_edits(question):
    if question("rvprop") == "ids|user|comment" and not question("rvlimit"):
        number_by_title = {PAGES[number][0]: number for number in PAGES}
        return {
            "query": {
                "pages": [
                    (
                        {
                            "title": title,
                            "revisions": [
                                {
                                    "revid": REVISIONS[number_by_title[title]] + IABOT_EDITS.get(title, 0),
                                    "user": "InternetArchiveBot" if IABOT_EDITS.get(title) else "A",
                                    "comment": "1 bron gered" if IABOT_EDITS.get(title) else "",
                                }
                            ],
                        }
                        if title in number_by_title
                        else {"title": title, "missing": True}
                    )
                    for title in question("titles").split("|")
                ]
            }
        }
    if question("revids") and any(int(question("revids")) in changed.texts for changed in CHANGED_PAGES.values()):
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {
                                "slots": {
                                    "main": {
                                        "content": next(
                                            changed.texts[int(question("revids"))]
                                            for changed in CHANGED_PAGES.values()
                                            if int(question("revids")) in changed.texts
                                        )
                                    }
                                }
                            }
                        ]
                    }
                ]
            }
        }


def give_a_token(question):
    if question("meta") == "tokens":
        return {"query": {"tokens": {question("type") + "token": "T+\\" if question("type") == "login" else "C+\\"}}}


def help_with_translating(question):
    """An article on the English Wikipedia, and the Dutch titles of its links."""
    if question("prop") == "revisions|langlinks|pageprops":
        if question("titles") != "Example tram":
            return {"query": {"pages": [{"title": question("titles"), "missing": True}]}}
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 900,
                        "title": "Example tram",
                        "revisions": [{"revid": 4242, "slots": {"main": {"content": ENGLISH_ARTICLE}}}],
                        "pageprops": {"wikibase_item": "Q42"},
                    }
                ]
            }
        }
    if question("prop") == "langlinks":
        return {
            "query": {
                "pages": [
                    {
                        "title": title,
                        **(
                            {"langlinks": [{"lang": "nl", "title": DUTCH_TITLES[title]}]}
                            if title in DUTCH_TITLES
                            else {}
                        ),
                    }
                    for title in question("titles").split("|")
                ]
            }
        }
    if question("prop") == "imageinfo":
        return {"query": {"pages": [{"title": title, "missing": True} for title in question("titles").split("|")]}}


def show_a_page_or_category(question):
    if question("prop") == "categoryinfo":
        title = question("titles")
        return {
            "query": {
                "pages": [
                    {"title": title, **({"categoryinfo": {"size": 5}} if title in CATEGORIES else {"missing": True})}
                ]
            }
        }
    if question("action") == "parse":
        if os.environ.get("ENGLISH"):
            return {"parse": {"text": "<p><b>Coffee</b> is a drink.</p><p>HAHA cheese LOL</p>"}}
        return {
            "parse": {
                "text": "<p>Voorbeeld van <b>"
                + html.escape(question("title") or question("page"))
                + "</b> <script>document.title='ERROR'</script></p>"
                + (
                    '<ul><li><a href="/wiki/Gent">Gent</a></li><li><a href="/wiki/Leuven">Leuven</a></li><li><a href="/wiki/Speciaal:Voorkeuren">Voorkeuren</a></li></ul>'
                    if question("title") == "Brugge"
                    else ""
                )
            }
        }
    if question("list") == "categorymembers" and question("cmtype") == "page|file":
        # Two batches, to test the continuation.
        titles = [PAGES[number][0] for number in CATEGORIES[question("cmtitle")][0]]
        first = int(question("cmcontinue") or 0)
        return {
            "query": {"categorymembers": [{"title": title} for title in titles[first : first + 3]]},
            **({"continue": {"cmcontinue": str(first + 3), "continue": "-||"}} if first + 3 < len(titles) else {}),
        }
    if question("prop") == "pageprops":
        titles = question("titles").split("|")
        assert question("redirects") == "1" and len(titles) <= 50
        return {
            "query": {
                "pages": [
                    {"title": title, **({"pageprops": {"disambiguation": ""}} if title == "Mercurius" else {})}
                    for title in titles
                ]
            }
        }


def show_a_talk_page(question):
    if question("titles").startswith("User talk:") and "content" in question("rvprop"):
        if question("titles") != "User talk:Nieuweling":
            return {"query": {"pages": [{"title": question("titles"), "missing": True}]}}
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 701,
                        "title": question("titles"),
                        "revisions": [
                            {"revid": 1, "slots": {"main": {"content": "== Welkom ==\nHallo\n== Fiets ==\nLet op."}}}
                        ],
                    }
                ]
            }
        }
    if question("titles").startswith("User talk:"):
        assert question("titles") == "User talk:TestBot"
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {
                                "revid": LAST_TALK_MESSAGE[0],
                                "user": LAST_TALK_MESSAGE[1],
                                "comment": LAST_TALK_MESSAGE[2],
                            }
                        ]
                    }
                ]
            }
        }


def show_texts(question):
    if question("prop") == "revisions" and "content" in question("rvprop") and question("titles"):
        number_by_title = {PAGES[number][0]: number for number in PAGES}
        return {
            "query": {
                "pages": [
                    (
                        page_with_text(number_by_title[title])
                        if title in number_by_title
                        else {"title": title, "missing": True}
                    )
                    for title in question("titles").split("|")
                ]
            }
        }
    if question("list") == "categorymembers":
        return {"query": {"categorymembers": [{"title": title} for title in CATEGORIES[question("cmtitle")][1]]}}
    if question("generator"):
        return {"query": {"pages": [page_with_text(number) for number in CATEGORIES[question("gcmtitle")][0]]}}
    if question("revids"):
        revision = int(question("revids"))
        return {
            "query": {
                "pages": [
                    {"revisions": [{"slots": {"main": {"content": text_of_revision(revision // 100, revision)}}}]}
                ]
            }
        }
    if question("titles"):
        number = next(number for number in PAGES if PAGES[number][0] == question("titles"))
        return {
            "query": {
                "pages": [
                    {
                        "revisions": [
                            {"revid": number * 100 + year, "timestamp": f"{2004 + year}-03-01T00:00:00Z"}
                            for year in range(10)
                        ]
                    }
                ]
            }
        }
    if question("pageids"):
        return {"curtimestamp": "2026-12-23T00:00:00Z", "query": {"pages": [page_with_text(int(question("pageids")))]}}


def text_of_revision(number, revision):
    """A page has ten revisions. The sentence of the test came with the fifth."""
    return PAGES[number][1] if revision % 100 >= 4 else "Oude tekst zonder de zin."


def page_with_text(number):
    return {
        "pageid": number,
        "title": PAGES[number][0],
        "revisions": [
            {
                "revid": REVISIONS[number],
                "user": (
                    "TestBot"
                    if any(edit.get("pageid") == str(number) and edit.get("text") == PAGES[number][1] for edit in EDITS)
                    else ""
                ),
                "slots": {"main": {"content": PAGES[number][1]}},
            }
        ],
    }


# Who answers a question: the first part that knows an answer. The order matters, because the later parts know more
# general questions.
PARTS = [
    answer_about_rights,
    answer_about_reverted,
    help_while_editing,
    look_at_links_and_items,
    handle_the_account,
    save,
    act_on_a_page,
    list_pages,
    search,
    list_special_pages,
    patrol,
    list_changes,
    describe_users,
    show_history_of_gent,
    show_changed_pages,
    show_last_edits,
    give_a_token,
    help_with_translating,
    show_a_page_or_category,
    show_a_talk_page,
    show_texts,
]
