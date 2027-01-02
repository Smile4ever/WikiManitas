"""Pages for the screenshots in the documentation, as on the English Wikipedia."""

from mock.content import CHANGED_PAGES, ITEM_OF_PAGE, PAGES, TEMPLATE_DATA, ChangedPage
from mock.wikidata import ITEMS, complete_claims, snaks


def use_english_pages():
    """Takes the place of the Dutch pages. Only when the variable ENGLISH is set."""
    PAGES[11] = [
        "London",
        "'''London''' is the capital of the [[United Kingdom]]. It is definately one of the most visited cities in the world.\n\n[[Category:Capitals in Europe]]",
    ]
    PAGES[12] = [
        "Tower Bridge",
        "'''Tower Bridge''' is a bridge over the [[River Thames]] in [[London]].\n\n[[Category:Bridges in London]]",
    ]
    PAGES[15] = [
        "Paris",
        "Paris has a plan that will definately change its traffic. {{Quote|definately}}\n\n[[Category:Capitals in Europe]]",
    ]
    CHANGED_PAGES.clear()
    CHANGED_PAGES.update(
        {
            "Coffee": ChangedPage(
                31,
                [(3103, "~2026-77"), (3102, "~2026-77"), (3101, "Regular")],
                {
                    3103: "Coffee is a drink.\nHAHA cheese\nLOL",
                    3102: "Coffee is a drink.\nHAHA cheese",
                    3101: "Coffee is a drink.\nIt is made from roasted beans.",
                },
            ),
            "Bicycle": ChangedPage(
                32,
                [(3202, "Newcomer"), (3201, "Regular")],
                {3202: "A bicycle is the best vehicle.", 3201: "A bicycle is a vehicle."},
            ),
            "Bus": ChangedPage(
                33,
                [(3302, "Regular"), (3301, "Other")],
                {3302: "A bus drives on the road.", 3301: "A bus drives on the raod."},
            ),
        }
    )
    TEMPLATE_DATA.clear()
    TEMPLATE_DATA.update(
        {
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
    )
    ITEM_OF_PAGE.clear()
    ITEM_OF_PAGE.update({"London": "Q84", "Tower Bridge": "Q83125"})
    change_the_items()


def change_the_items():
    """Gent becomes London, with an architect and a bridge."""
    ITEMS["Q84"] = london = ITEMS.pop("Q100")
    london.update(
        labels={"en": {"value": "London"}, "fr": {"value": "Londres"}},
        descriptions={"en": {"value": "capital of the United Kingdom"}, "fr": {"value": "capitale du Royaume-Uni"}},
        aliases={"en": [{"language": "en", "value": "London, UK"}]},
        sitelinks={"enwiki": {"title": "London"}},
    )
    claims = london["claims"]
    ITEMS["Q145"] = {
        "labels": {"en": {"value": "United Kingdom"}},
        "sitelinks": {"enwiki": {"title": "United Kingdom"}},
    }
    claims["P17"][0]["mainsnak"]["datavalue"]["value"]["id"] = "Q145"
    for number, amount in enumerate(("+8799728", "+8173941")):
        claims["P1082"][number]["mainsnak"]["datavalue"]["value"]["amount"] = amount
    claims["P1082"][0]["qualifiers"]["P585"][0]["datavalue"]["value"]["time"] = "+2021-03-21T00:00:00Z"
    reference = claims["P1082"][0]["references"][0]["snaks"]
    reference["P854"][0]["datavalue"]["value"] = "https://www.ons.gov.uk/census"
    reference["P1476"][0]["datavalue"]["value"] = {"text": "Census 2021", "language": "en"}
    ITEMS["Q400"]["labels"] = {"en": {"value": "Sadiq Khan"}}
    ITEMS["Q10000"]["labels"] = {"en": {"value": "English Wikipedia"}}
    ITEMS.update(
        {
            "P84": {"datatype": "wikibase-item", "labels": {"en": {"value": "architect"}}},
            "P571": {"datatype": "time", "labels": {"en": {"value": "inception"}}},
            "Q500": {
                "labels": {"en": {"value": "Horace Jones"}},
                "sitelinks": {"enwiki": {"title": "Horace Jones (architect)"}},
            },
        }
    )
    ITEMS["Q83125"] = {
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
                    "references": [{"snaks": {"P854": snaks("https://www.towerbridge.org.uk/history")}}],
                }
            ],
        },
    }
    complete_claims(ITEMS["Q83125"]["claims"])
    for item in ITEMS.values():
        if "en" in item.get("labels", {}):
            item["labels"].pop("nl", None)
