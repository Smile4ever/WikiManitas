"""A talk page to archive by year. It is only there after a test asked for it with /years."""

from mock.content import EDITS

# title -> [page number, revision, text]
TALK_ARCHIVE = {}


def start_talk_archive():
    talk = "User talk:TestBot"

    def signed(year):
        return f"Hello [[User:An|An]] 10:00, 3 May {year} (UTC)"

    TALK_ARCHIVE.update(
        {
            talk: [
                800,
                10,
                f"{{{{Welcome}}}}\n\n== Old ==\n{signed(2024)}\n\n== Later ==\n{signed(2024)}\n:{signed(2025)}\n\n== Undated ==\nHello\n\n== Keep ==\n{signed(2025)}",
            ],
            talk + "/Archief": [801, 11, f"* [[{talk}/ArchiefDeel1|Archief deel 1]]\n\n[[Category:An]]"],
            talk + "/ArchiefDeel1": [802, 12, f"== First ==\n{signed(2011)}"],
        }
    )


def talk_archive(question):
    """The answer for that talk page, or nothing if the question is about something else."""
    page = next(
        (
            title
            for title, entry in TALK_ARCHIVE.items()
            if title == question("titles") or str(entry[0]) in (question("pageids"), question("pageid"))
        ),
        None,
    )
    if question("action") == "discussiontoolspageinfo":
        return {"error": {"code": "badvalue"}}
    if question("list") == "allpages" and question("apnamespace") == "3":
        return {"query": {"allpages": [{"ns": 3, "title": title} for title in TALK_ARCHIVE if "/" in title]}}
    if question("siprop") == "namespaces|namespacealiases":
        return {
            "query": {
                "namespaces": {"2": {"id": 2, "name": "Gebruiker"}, "3": {"id": 3, "name": "Overleg gebruiker"}},
                "namespacealiases": [],
            }
        }
    if question("action") == "edit" and (page or question("title").startswith("User talk:TestBot/")):
        title = page or question("title")
        assert question("assert") == "user" and question("token") == "C+\\" and not question("bot")
        if page:
            assert question("baserevid") == str(TALK_ARCHIVE[page][1])
            TALK_ARCHIVE[page][1] += 100
            TALK_ARCHIVE[page][2] = question("text")
        else:
            assert question("createonly") == "1"
            TALK_ARCHIVE[title] = [800 + len(TALK_ARCHIVE), 20, question("text")]
        EDITS.append({"title": title, "text": question("text"), "summary": question("summary")})
        return {"edit": {"result": "Success", "pageid": TALK_ARCHIVE[title][0], "newrevid": TALK_ARCHIVE[title][1]}}
    if question("inprop") == "associatedpage" and page:
        return {"query": {"pages": [{"ns": 3, "title": page, "contentmodel": "wikitext", "actions": {"edit": True}}]}}
    if question("prop") == "revisions" and ("content" in question("rvprop") or question("pageids")):
        if not page:
            return (
                {"query": {"pages": [{"title": question("titles"), "missing": True}]}}
                if question("titles").startswith("User talk:TestBot/")
                else None
            )
        number, revision, text = TALK_ARCHIVE[page]
        return {
            "curtimestamp": "2027-01-01T00:00:00Z",
            "query": {
                "pages": [
                    {
                        "pageid": number,
                        "title": page,
                        "revisions": [{"revid": revision, "slots": {"main": {"content": text}}}],
                    }
                ]
            },
        }
