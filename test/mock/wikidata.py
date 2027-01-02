"""The simulated Wikidata: a few items and properties, and the app that edits them."""

import json

from mock.content import EDITS, ITEM_OF_PAGE
from mock.question import Question
from mock.wiki import main_wiki

# The items and properties: number -> what Wikidata knows about it.
ITEMS = {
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
ITEM_REVISIONS = {}  # item -> its revision, once it is edited; 1000 before that
EARLIER_ITEMS = {}  # item -> what it was before the last edit, as JSON


def snaks(value):
    """A value, in the list that Wikidata has for a qualifier or a reference."""
    return [{"snaktype": "value", "datavalue": {"value": value}}]


# The population has a date and a source; the mayor only "imported from Wikipedia".
ITEMS["Q100"]["claims"]["P1082"][0].update(
    qualifiers={"P585": snaks({"time": "+2024-01-01T00:00:00Z", "precision": 11})},
    references=[
        {
            "snaks": {
                "P854": snaks("https://stad.gent/cijfers"),
                "P1476": snaks({"text": "Gent in cijfers", "language": "nl"}),
            }
        }
    ],
)
ITEMS["Q100"]["claims"]["P6"] = [
    {
        "rank": "normal",
        "mainsnak": {"snaktype": "value", "datavalue": {"type": "wikibase-entityid", "value": {"id": "Q400"}}},
        "references": [{"snaks": {"P143": snaks({"id": "Q10000"})}}],
    }
]
ITEMS["Q100"]["claims"]["P1082"][0]["id"] = "Q100$1"
for claim in ITEMS["Q100"]["claims"]["P1082"]:
    claim["mainsnak"]["property"] = "P1082"
ITEMS["Q100"]["aliases"] = {"nl": [{"language": "nl", "value": "Arteveldestad"}]}
ITEMS.update(
    {
        "P854": {"datatype": "url", "labels": {"en": {"value": "reference URL"}}},
        "P813": {"datatype": "time", "labels": {"en": {"value": "retrieved"}}},
        "P585": {"datatype": "time", "labels": {"en": {"value": "point in time"}}},
    }
)


def complete_claims(claims):
    """As on Wikidata, every statement has a number and every value a hash and a datatype."""
    for property_id, statements in claims.items():
        for number, statement in enumerate(statements):
            statement.setdefault("id", f"Q100${property_id}-{number}")
            statement["mainsnak"]["property"] = property_id
            complete_snak(property_id, statement["mainsnak"])
            groups = [statement.get("qualifiers", {})] + [r["snaks"] for r in statement.get("references", [])]
            for group in groups:
                for snak_property, snaks_of_property in group.items():
                    for snak in snaks_of_property:
                        complete_snak(snak_property, snak)


def complete_snak(property_id, snak):
    snak["property"] = property_id
    value = snak.get("datavalue")
    if value and "type" not in value:
        value["type"] = (
            "string"
            if isinstance(value["value"], str)
            else {
                "time": "time",
                "text": "monolingualtext",
                "id": "wikibase-entityid",
                "amount": "quantity",
            }[next(name for name in value["value"] if name in ("time", "text", "id", "amount"))]
        )
    snak.setdefault("snaktype", "value")
    snak.setdefault("datatype", ITEMS.get(property_id, {}).get("datatype", "string"))
    snak["hash"] = str(abs(hash(json.dumps(snak.get("datavalue"), sort_keys=True) + property_id)))


for number, name in {
    "P17": "country",
    "P1082": "population",
    "P6": "head of government",
    "Q31": "Belgium",
    "Q400": "Mathias De Clercq",
}.items():
    ITEMS[number]["labels"]["en"] = {"value": name}
ITEMS["P214"] = {"datatype": "external-id", "labels": {"en": {"value": "VIAF ID"}}}
ITEMS["P1476"] = {"datatype": "monolingualtext", "labels": {"en": {"value": "title"}}}
ITEMS["P143"] = {"datatype": "wikibase-item", "labels": {"en": {"value": "imported from Wikimedia project"}}}
ITEMS["Q10000"] = {"labels": {"en": {"value": "Dutch Wikipedia"}}}
complete_claims(ITEMS["Q100"]["claims"])
complete_claims(ITEMS["Q600"]["claims"])
ITEMS["Q701"] = {"labels": {"nl": {"value": "Kleinstad"}}, "sitelinks": {"nlwiki": {"title": "Kleinstad"}}}


def wikidata(parameters):
    """The answer of Wikidata to a question."""
    question = Question(parameters)
    if question("action") == "login" or question("meta") == "tokens":
        return main_wiki(question)
    if question("action") == "wbgetentities":
        return get_items(question)
    if question("action") == "wbsearchentities":
        return search_items(question)
    assert question("token") == "C+\\" and question("assert") == "user", question
    EDITS.append(
        {
            key: question[key]
            for key in ("action", "id", "new", "baserevid", "data", "title", "undo", "summary")
            if question.get(key)
        }
    )
    if question("action") == "edit":
        return revert_an_item(question)
    return change_an_item(question)


def get_items(question):
    if question("titles"):
        return {"entities": {"-1": {"missing": ""}}}
    return {
        "entities": {
            item: (
                {"id": item, "lastrevid": ITEM_REVISIONS.get(item, 1000), **ITEMS[item]}
                if item in ITEMS
                else {"id": item, "missing": ""}
            )
            for item in question("ids").split("|")
        }
    }


def search_items(question):
    if question("search") in ("human", "Mathias"):
        item = {"human": "Q5", "Mathias": "Q400"}[question("search")]
        return {"search": [{"id": item, "label": question("search"), "description": "x"}]}
    if question("type") == "property":
        return {"search": [{"id": "P1082", "label": "inwonertal", "description": "count"}]}
    if question("search") == "qBittorrent":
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
    return {
        "search": [{"id": "Q200", "label": "Damme", "description": "town"}] if question("search") == "Damme" else []
    }


def revert_an_item(question):
    item = question("title")
    assert question("undo") == str(ITEM_REVISIONS[item]) and question("nocreate")
    ITEMS[item] = json.loads(EARLIER_ITEMS[item])
    ITEM_REVISIONS[item] += 1
    return {"edit": {"result": "Success", "newrevid": ITEM_REVISIONS[item]}}


def change_an_item(question):
    data = json.loads(question("data"))
    item = question("id")
    if question("new"):
        return {"success": 1, "entity": {"id": "Q300", "lastrevid": 1}}
    if question("baserevid") != str(ITEM_REVISIONS.get(item, 1000)):
        return {"error": {"code": "editconflict", "info": "conflict"}}
    EARLIER_ITEMS[item] = json.dumps(ITEMS[item])
    ITEM_REVISIONS[item] = ITEM_REVISIONS.get(item, 1000) + 1
    for part in ("labels", "descriptions", "sitelinks"):
        ITEMS[item].setdefault(part, {}).update(data.get(part, {}))
    for part in ("labels", "descriptions", "sitelinks"):
        ITEMS[item][part] = {
            language: value for language, value in ITEMS[item][part].items() if value.get("value", value.get("title"))
        }
    ITEMS[item].setdefault("aliases", {}).update(data.get("aliases", {}))
    for link in data.get("sitelinks", {}).values():
        ITEM_OF_PAGE[link["title"]] = item
    change_claims(item, data.get("claims", []))
    complete_claims(ITEMS[item].get("claims", {}))
    return {"success": 1, "entity": {"id": item, "lastrevid": ITEM_REVISIONS[item]}}


def change_claims(item, changes):
    """Each change removes a statement, replaces one, or adds one."""
    for change in changes:
        if "remove" in change:
            for statements in ITEMS[item]["claims"].values():
                statements[:] = [statement for statement in statements if statement["id"] != change["id"]]
        elif change.get("id"):
            statements = ITEMS[item]["claims"][change["mainsnak"]["property"]]
            place = [statement.get("id") for statement in statements].index(change["id"])
            statements[place] = change
        else:
            claims = ITEMS[item].setdefault("claims", {})
            claims.setdefault(change["mainsnak"]["property"], []).append(change)
