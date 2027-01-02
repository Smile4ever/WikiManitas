"""The wikis in other languages."""

from mock.content import CHANGED_PAGES, EDITS
from mock.question import Question
from mock.wiki import main_wiki

# Other wikis, deliberately with the same titles, page numbers and revisions as above: only the address differs.
OTHER_WIKIS = {
    "mt.wikipedia.org": {11: ["Gent", "Belt."]},
    "en.wikipedia.org": {11: ["Gent", "'''Ghent''' is teh city. [[File:teh.jpg|thumb|x]]\n\n[[Category:Old]]"]},
    "fr.wikipedia.org": {11: ["Gent", "'''Gand''' est une ville."]},
    "fi.wikipedia.org": {11: ["Gent", "Kaupunki."]},
    "de.wikipedia.org": {11: ["Gent", "Stadt."]},
}
NAMESPACES = {
    "mt.wikipedia.org": ("mt", "Kategorija", "Stampa"),
    "en.wikipedia.org": ("en", "Category", "File"),
    "fr.wikipedia.org": ("fr", "Catégorie", "Fichier"),
    "fi.wikipedia.org": ("fi", "Luokka", "Tiedosto"),
    "de.wikipedia.org": ("de", "Kategorie", "Datei"),
}
# Talk pages on enwiki, with their articles: a stub, one that only the model can judge, one with a class in the shell, and one rated by a project.
RATED_PAGES = {
    "Small": "A village.\n{{Belgium-geo-stub}}",
    "Talk:Small": "",
    "Grown": "A river.",
    "Talk:Grown": "{{Talk header}}",
    "Shelled": "A lake.",
    "Talk:Shelled": "{{WPBS|class=B|1=\n{{WikiProject Lakes}}\n}}",
    "Rated": "A hill.",
    "Talk:Rated": "{{WikiProject Hills|class=start}}",
}
OTHER_REVISIONS = {host: 1109 for host in OTHER_WIKIS}


def other_wiki(host, parameters):
    """The answer of one of these wikis to a question."""
    question = Question(parameters)
    for part in PARTS:
        answer = part(host, question)
        if answer is not None:
            return answer
    return {"error": {"code": "x", "info": "onbekende vraag aan " + host}}


def describe_the_wiki(host, question):
    """Its namespaces, and what kind of page something is."""
    language, category, file = NAMESPACES[host]
    if question("meta") == "siteinfo":
        return {
            "query": {
                "general": {"lang": language},
                "namespaces": {
                    "6": {"name": file, "canonical": "File"},
                    "14": {"name": category, "canonical": "Category"},
                },
                "namespacealiases": [{"id": 6, "alias": "Image"}],
            }
        }
    if question("inprop") == "associatedpage":
        return {
            "query": {
                "pages": [
                    {"ns": 1, "title": title, "associatedpage": title[5:]} for title in question("titles").split("|")
                ]
            }
        }
    if question("ppprop") == "disambiguation":
        return {"query": {"pages": [{"title": title} for title in question("titles").split("|")]}}


def show_rated_pages(host, question):
    if (
        question("prop") == "revisions"
        and "content" in question("rvprop")
        and any(title in RATED_PAGES for title in question("titles").split("|"))
    ):
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 50 + number,
                        "title": title,
                        "revisions": [{"revid": 5000 + number, "slots": {"main": {"content": text}}}],
                    }
                    for number, (title, text) in enumerate(RATED_PAGES.items())
                    if title in question("titles").split("|")
                ]
            }
        }


def give_the_summary_of_a_revert(host, question):
    if question("meta") == "allmessages":
        if question("amlang") == "content":
            return {"error": {"code": "x", "info": "onbekende taal"}}
        revision, user = question("amargs").split("|")
        return {
            "query": {
                "allmessages": [
                    {"name": "undo-summary", "content": f"Annulation de la modification {revision} de {user}"}
                ]
            }
        }


def do_as_the_main_wiki(host, question):
    """What is the same on every wiki."""
    if (
        question("action") == "login"
        or question("meta") == "tokens"
        or question("list") in ("users", "recentchanges")
        or question("titles").startswith("User talk:")
        or question("action") == "parse"
    ):
        return main_wiki(question)
    if question("action") == "templatedata" or question("prop") in (
        "revisions|langlinks|pageprops",
        "langlinks",
        "imageinfo",
    ):
        return main_wiki(question)


def describe_the_customs(host, question):
    """The customs of a wiki that is not built in."""
    if question("meta").startswith("siteinfo|allmessages"):

        def namespace(number, name, english_name):
            return {str(number): {"id": number, "name": name, "canonical": english_name}}

        months = "tammikuu helmikuu maaliskuu huhtikuu toukokuu kesäkuu heinäkuu elokuu syyskuu lokakuu marraskuu joulukuu".split()
        messages = question("ammessages").split("|")
        return {
            "query": {
                "general": {"lang": host.split(".")[0], "linktrail": "/^([a-zäö]+)(.*)$/sDu"},
                "namespaces": {
                    **namespace(2, "Käyttäjä", "User"),
                    **namespace(6, "Tiedosto", "File"),
                    **namespace(10, "Malline", "Template"),
                    **namespace(14, "Luokka", "Category"),
                },
                "namespacealiases": [],
                "magicwords": [{"name": "defaultsort", "aliases": ["AAKKOSTUS:", "DEFAULTSORT:"]}],
                "allmessages": [
                    {"name": message, "content": months[number % 12] + ("n" if number > 11 else "")}
                    for number, message in enumerate(messages)
                ],
            }
        }
    if question("action") == "expandtemplates":
        return {"expandtemplates": {"wikitext": "1\u00a0234|1\u00a0234\u00a0567,5"}}
    if question("prop") == "redirects":
        return {"query": {"pages": [{"title": "Malline:Viitteet", "redirects": [{"title": "Malline:Reflist"}]}]}}
    if question("generator") == "search":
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


def import_an_article(host, question):
    """The German Wikipedia: a request, an administrator who imports, and a page that moves to the articles."""
    if question("titles") == "Wikipedia:Importwünsche":
        return {
            "query": {
                "pages": [
                    {
                        "pageid": 77,
                        "title": question("titles"),
                        "revisions": [{"revid": 1, "slots": {"main": {"content": "{{/Intro}}"}}}],
                    }
                ]
            }
        }
    if question("list") == "logevents":
        assert question("letitle") == "Benutzer:Hoofd/Example tram", question
        return {
            "query": {
                "logevents": [{"user": "Admin", "params": {"count": 9, "interwiki_title": "en:Example tram"}}],
                "pages": [
                    {"pageid": 88, "title": question("letitle"), "revisions": [{"revid": 8801, "user": "Admin"}]}
                ],
            }
        }
    if question("pageids") == "88":
        return {
            "curtimestamp": "2026-12-23T00:00:00Z",
            "query": {
                "pages": [
                    {"pageid": 88, "revisions": [{"revid": 8801 + sum(edit.get("pageid") == "88" for edit in EDITS)}]}
                ]
            },
        }
    if question("action") == "move":
        assert question("token") == "C+\\" and question("assert") == "user"
        EDITS.append({key: question(key) for key in ("from", "to", "reason")})
        return {"move": {"from": question("from"), "to": question("to")}}
    if question("action") == "edit" and question("title") == "Wikipedia:Importwünsche":
        assert question("assert") == "user" and question("nocreate")
        EDITS.append({key: question(key) for key in ("title", "appendtext", "summary")})
        return {"edit": {"result": "Success", "newrevid": 2}}
    if question("action") == "edit" and question("pageid") == "88":
        EDITS.append({key: question(key) for key in ("pageid", "text", "summary", "baserevid")})
        return {"edit": {"result": "Success", "newrevid": int(question("baserevid")) + 1}}


def save(host, question):
    if question("action") == "edit":
        assert question("token") == "C+\\" and question("assert") == "user"
        EDITS.append(
            {
                "wiki": host,
                **{key: question(key) for key in ("pageid", "text", "summary", "bot", "undo") if key in question},
            }
        )
        if not question("undo"):
            assert question("baserevid") == str(OTHER_REVISIONS[host])
            OTHER_WIKIS[host][11][1] = question("text")
            OTHER_REVISIONS[host] += 1
        return {"edit": {"result": "Success", "newrevid": 1110}}


def list_pages(host, question):
    if question("prop") == "categoryinfo":
        assert question("titles") == "Category:Work", question
        return {"query": {"pages": [{"title": "Category:Work", "categoryinfo": {"size": 1}}]}}
    if question("list") == "categorymembers":
        assert question("cmtitle") == "Category:Work", question
        return {"query": {"categorymembers": [{"title": "Gent"}] if question("cmtype") == "page|file" else []}}


def show_as_the_main_wiki(host, question):
    """The changes of others are the same on every wiki."""
    if question("titles") in CHANGED_PAGES or (question("revids") and int(question("revids").split("|")[0]) > 3000):
        return main_wiki(question)


def show_gent(host, question):
    """The only page of these wikis."""
    if question("prop") == "revisions" and "content" in question("rvprop"):
        return {
            "query": {
                "pages": [
                    (
                        {
                            "pageid": 11,
                            "title": title,
                            "revisions": [
                                {
                                    "revid": OTHER_REVISIONS[host],
                                    "slots": {"main": {"content": OTHER_WIKIS[host][11][1]}},
                                }
                            ],
                        }
                        if title == "Gent"
                        else {"title": title, "missing": True}
                    )
                    for title in question("titles").split("|")
                ]
            }
        }
    if question("pageids"):
        return {
            "curtimestamp": "2026-12-23T00:00:00Z",
            "query": {
                "pages": [
                    {
                        "pageid": 11,
                        "title": "Gent",
                        "revisions": [
                            {"revid": OTHER_REVISIONS[host], "slots": {"main": {"content": OTHER_WIKIS[host][11][1]}}}
                        ],
                    }
                ]
            },
        }
    if question("list") == "allpages":
        return {"query": {"allpages": []}}
    if question("prop") in ("revisions", "info") and question("titles"):
        return {
            "query": {
                "pages": [
                    {
                        "title": title,
                        **(
                            {"pageid": 11, "ns": 0, "revisions": [{"revid": OTHER_REVISIONS[host]}]}
                            if title == "Gent"
                            else {"missing": True}
                        ),
                    }
                    for title in question("titles").split("|")
                ]
            }
        }


# Who answers a question: the first part that knows an answer. The order matters.
PARTS = [
    describe_the_wiki,
    show_rated_pages,
    give_the_summary_of_a_revert,
    do_as_the_main_wiki,
    describe_the_customs,
    import_an_article,
    save,
    list_pages,
    show_as_the_main_wiki,
    show_gent,
]
