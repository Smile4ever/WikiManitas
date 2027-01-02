"""What the simulated wiki has: its pages, categories and changes, and what the app did with them.

Other parts change these lists and dictionaries while a test runs. Each test has a server of its own.
"""

import sys
from typing import NamedTuple

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8099

# What the app did, for the tests to look at.
EDITS = []

# Sentences that the AI has an answer for.
TRAM_SENTENCE = (
    "Het netwerk telt momenteel 40 [[tramhalte|haltes]].<ref>{{Citeer web|url=http://oud.example|titel=Oud}}</ref>"
)
SOFTWARE_SENTENCE = "De nieuwe versie zal in 2009 verschijnen."
COMPANIES_SENTENCE = "Het pakket wordt momenteel door 300 bedrijven gebruikt."

# The pages: number -> [title, text].
PAGES = {
    1: [
        "Voorbeeldtram",
        "'''Voorbeeldtram''' is een tramnet. " + TRAM_SENTENCE + "\n\n== Geschiedenis ==\nHet net opende in 1950.",
    ],
    2: [
        "Voorbeeldsoftware",
        "'''Voorbeeldsoftware''' is een programma. " + SOFTWARE_SENTENCE + " " + COMPANIES_SENTENCE,
    ],
}
# The categories: title -> (numbers of the pages, subcategories).
CATEGORIES = {
    "Categorie:Informatica": ([2], []),
    "Categorie:Mobiliteit": ([], ["Categorie:Tram"]),
    "Categorie:Tram": ([1], ["Categorie:Mobiliteit"]),
}

# Pages for the tests of tasks and of the editor.
WORK_PAGES = {
    11: [
        "Gent",
        "'''Gent''' is een stad. Het is definitif de de mooiste [[Stad|stad]].\n\n==Kop==\nTekst.<ref>{{Citeer web |url=http://127.0.0.1:%d/dood |titel=Oud |bezochtdatum=3 mei 2009}}</ref>\n\n[[Categorie:Oud]]"
        % PORT,
    ],
    12: ["Brugge", "Brugge is netjes.\n\n==Kop==\n[[Categorie:Oud]]"],
    13: ["Omleiding", "#DOORVERWIJZING [[Gent]]"],
    14: ["Bezig", "{{meebezig}} definitif"],
    15: ["Leuven", "Leuven heeft een definitif plan. {{x|definitif}}\n\n[[Categorie:Oud]]"],
}
WORK_PAGES[16] = [
    "Astronomie",
    "De [[Mercurius]] draait om de zon. De god [[mercurius|Mercurius]] is wiens naam hij draagt, zie [[Gent]]. Een definitif besluit.\n\n{{Infobox hemel\n| naam = Zon\n| straal = \n}}\n[[Bestand:Oud.jpg|mini|Tekst]]\n\n[[Categorie:Hemel]]",
]
WORK_PAGES[17] = [
    "Mercurius",
    "Mercurius kan zijn:\n* [[Mercurius (planeet)]], een planeet\n* [[Mercurius (god)]], een Romeinse god\n{{dp}}",
]
WORK_PAGES[18] = [
    "Gebruiker:T/Typo",
    '<Typo word="x" find="\\b([Dd])efinitif\\b" replace="$1efinitief" />\n<Typo word="stuk" find="(" replace="" />',
]
WORK_PAGES[19] = [
    "Linkpagina",
    "Zie [http://127.0.0.1:%d/dood Titel 2009].<ref>http://127.0.0.1:%d/diep/pagina</ref> En [http://127.0.0.1:%d/bron Goed]."
    % (PORT, PORT, PORT),
]
WORK_PAGES[20] = ["Damme", "Damme is netjes."]
WORK_PAGES[21] = [
    "Wikipedia:Werklijst",
    "== Toon ==\n* [[Brugge]]: klinkt als reclame\n* [[Damme]] idem\n== Spelling ==\n* [[leuven]]: tikfout\n",
]
for number in range(25):
    WORK_PAGES[100 + number] = [
        f"Groot {number}",
        "\n\n".join(
            f"Alinea {paragraph} van pagina {number}. " + "Een gewone zin met [[een link]] en wat tekst. " * 8
            for paragraph in range(400)
        ),
    ]


class ChangedPage(NamedTuple):
    """A page with changes by others."""

    number: int
    history: list  # (revision, user), the newest first
    texts: dict  # revision -> text


CHANGED_PAGES = {
    "Tram 1": ChangedPage(
        31,
        [(3103, "~2026-77"), (3102, "~2026-77"), (3101, "Vaste")],
        {3103: "Tram 1 rijdt.\nHAHA kaas\nLOL", 3102: "Tram 1 rijdt.\nHAHA kaas", 3101: "Tram 1 rijdt.\nSinds 1950."},
    ),
    "Fiets": ChangedPage(
        32,
        [(3202, "Nieuweling"), (3201, "Vaste")],
        {3202: "Een fiets is het beste vervoermiddel.", 3201: "Een fiets is een vervoermiddel."},
    ),
    "Bus": ChangedPage(
        33,
        [(3302, "Vaste"), (3301, "Ander")],
        {3302: "Een bus rijdt op straat.", 3301: "Een bus rijdt op staat."},
    ),
}
UNPATROLLED = []  # after /patrol: the changes that wait for a patroller
IABOT_EDITS = {}  # title -> 1, once IABot has edited the page
NEW_PAGES = {}  # title -> text, of the pages that the app made
NEW_MESSAGES = []  # holds something while there is a message that the bot has not read
LOSE_NEXT_ANSWER = []  # holds something if the next edit is saved without an answer

TEMPLATE_DATA = {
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
ENGLISH_ARTICLE = "The '''Voorbeeldtram''' is a [[tram]] in [[Ghent]], opened in 1950.<ref>{{cite web |last=Doe |title=Trams |url=http://x.be |access-date=3 May 2009}}</ref> It has 12 stops near [[Nowhere]].\n[[File:Local.png|thumb|A [[tram]]]]\n\n== History ==\nThe line was extended in 1972 by {{convert|5.5|km|mi}}. {{Weird|x}}\n\n== References ==\n{{reflist}}\n\n[[Category:Trams]]\n[[Category:Odd]]"
DUTCH_TITLES = {"Tram": "Tram", "Ghent": "Gent", "Category:Trams": "Categorie:Tram"}
# Five small things: one of each kind, and the same without the dead link, because the AI would read the saved copy on the real internet.
# Slotpoort has a mistake too, but not everybody can edit it.
SMALL_THINGS = {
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
        % PORT,
    ],
    966: ["Hangbrug", "Een '''hangbrug is een brug die aan kabels hangt."],
    967: ["Slotpoort", "Een '''slotpoort is de poort van een slot."],
}
SUBJECTS = {
    "kleine dingen": ["Kleinstad", "Zonnestelsel", "Oude molenweg", "Veerpont", "Slotpoort", "Hangbrug"],
    "vier dingen": ["Kleinstad", "Zonnestelsel", "Oude molenweg", "Slotpoort", "Hangbrug"],
}
PAGES.update(SMALL_THINGS)
# The items on Wikidata of these pages.
ITEM_OF_PAGE = {"Gent": "Q100", "Kleinstad": "Q701"}
PREVIOUS_TEXTS = {}  # revision of an edit -> the text before it, for a revert
# The last edit of the talk page of the bot: [revision, user, summary].
LAST_TALK_MESSAGE = [700, "TestBot", ""]
PAGES.update(WORK_PAGES)
PAGES[791] = ["Overleg:Brugge", "== Bron ==\nWaar komt dit vandaan? An\n\n== Ander ==\nTekst"]
PAGES[790] = [
    "Wikipedia:Wensen",
    "== Vervoer ==\n* [[Gent]]\n* [[Zweefbrug van X]] ([[:en:Example bridge]])\n* [[Oude tram]]",
]
REVISIONS = {number: number * 100 + 9 for number in PAGES}
CATEGORIES["Categorie:Werk"] = ([11, 12, 13, 14, 15], [])

# Versions of Gent, for its history.
HISTORY_TEXTS = {7001: "Een\nTwee\nDrie", 7002: "Een\nTwee fout\nDrie", 7003: "Een\nTwee fout\nDrie\nVier"}
