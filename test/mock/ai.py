"""The simulated AI: Claude through Claude Code and through the API, and OpenAI. The same prompt always gets the same answer."""

import json
import time

from mock.content import PORT, SOFTWARE_SENTENCE, TRAM_SENTENCE

PROMPTS = []  # every instruction that the AI got
SYSTEM_PROMPTS = []
AI_ROUTES = []  # how the app asked: claude_code, api or openai
QUOTA_USED_UP = []  # holds something once the AI refuses, after /limiet


def data_in(prompt):
    """The JSON in a prompt."""
    return json.JSONDecoder().raw_decode(prompt[prompt.index("{") :])[0]


def claude_api(request):
    """Judges a sentence, through the API of Anthropic."""
    assert request["tools"][0]["name"] == "deliver_answer" and request["tools"][1]["type"] == "web_search_20250305"
    prompt = request["messages"][0]["content"]
    sentence = json.loads(prompt[prompt.index("{") :])["sentence"]
    if sentence == TRAM_SENTENCE and len(request["messages"]) == 1:  # also tests the continuation after a pause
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


def openai(request, key):
    """The same question in the words of OpenAI, with a search and reasoning that has to come back."""
    assert (
        key == "Bearer openai-secret"
        and request["store"] is False
        and request["max_tool_calls"] > 0
        and "web_search" in [tool["type"] for tool in request["tools"]]
        and request["tools"][0]["name"] == "deliver_answer"
    ), request
    prompt = request["input"][0]["content"]
    usage = {"input_tokens": 1000, "output_tokens": 500}
    if len(request["input"]) == 1:
        return {
            "status": "completed",
            "usage": usage,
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
    assert request["input"][1]["encrypted_content"] == "x", request
    return {
        "status": "completed",
        "usage": usage,
        "output": [
            {
                "type": "function_call",
                "call_id": "c",
                "name": "deliver_answer",
                "arguments": json.dumps(verdict(json.loads(prompt[prompt.index("{") :])["sentence"])),
            }
        ],
    }


def claude_code(request):
    """The events that Claude Code gets, one after the other, as from the real service."""
    allowed = {"StructuredOutput", "DeferredToolPlaceholder", "WebSearch"}
    names = {tool["name"] for tool in request["tools"]}
    assert all(name in allowed or name.startswith("mcp__wikimanitas__") for name in names), request["tools"]
    prompt = prompt_of(request)
    tool = "StructuredOutput"
    if ABOUT_THE_WIKI in prompt:
        answer = about_wiki(prompt, results_of_tools(request))
        if isinstance(answer, tuple):
            tool, answer = "mcp__wikimanitas__" + answer[0], answer[1]
    elif ABOUT_THE_APP in prompt:
        assert '<manual page="using-ai">' in prompt, prompt[:300]
        answer = {"answer": "Click {{Settings}} first."}
    else:
        answer = instruction(prompt) or verdict(data_in(prompt)["sentence"])
    return [
        {
            "type": "message_start",
            "message": {
                "id": "m",
                "type": "message",
                "role": "assistant",
                "model": request["model"],
                "content": [],
                "stop_reason": None,
                "usage": {"input_tokens": 100, "output_tokens": 1},
            },
        },
        {
            "type": "content_block_start",
            "index": 0,
            "content_block": {"type": "tool_use", "id": f"toolu_{len(request['messages'])}", "name": tool, "input": {}},
        },
        {
            "type": "content_block_delta",
            "index": 0,
            "delta": {"type": "input_json_delta", "partial_json": json.dumps(answer)},
        },
        {"type": "content_block_stop", "index": 0},
        {"type": "message_delta", "delta": {"stop_reason": "tool_use"}, "usage": {"output_tokens": 50}},
        {"type": "message_stop"},
    ]


def prompt_of(request):
    """The text in the conversation that asks for something. The rest comes from Claude Code itself."""
    known = [*INSTRUCTIONS, ABOUT_THE_WIKI, ABOUT_THE_APP, JUDGE_A_SENTENCE]
    for message in request["messages"]:
        if message["role"] != "user":
            continue
        content = message["content"]
        for part in [{"text": content}] if isinstance(content, str) else content:
            if any(words in part.get("text", "") for words in known):
                return part["text"]
    raise AssertionError("no prompt that this server knows")


def results_of_tools(request):
    """What the tools gave back: a text, or a list with text in it."""
    return [
        part["content"] if isinstance(part["content"], str) else part["content"][0]["text"]
        for message in request["messages"]
        if isinstance(message["content"], list)
        for part in message["content"]
        if part["type"] == "tool_result"
    ]


def verdict(sentence):
    """What the AI thinks of a sentence that may be outdated."""
    if sentence == TRAM_SENTENCE:
        return dict(
            verdict="outdated",
            reason="De jaarcijfers noemen een ander aantal haltes.",
            kind="refresh",
            new_sentence=TRAM_SENTENCE.replace("telt momenteel 40", "telde in 2025 52"),
            source_url=f"http://127.0.0.1:{PORT}/bron",
            source_title="Jaarverslag 2025",
            source_publisher="Voorbeeldtram",
            source_quote="In 2025 telde het net 52 haltes",
        )
    if sentence == SOFTWARE_SENTENCE:
        return dict(
            verdict="outdated",
            reason="De verwachte datum ligt in het verleden. Ik vond geen bron voor de verschijning zelf.",
            kind="date",
            new_sentence="De nieuwe versie was aangekondigd voor 2009.",
        )
    return dict(
        verdict="outdated",
        reason="Een recentere pagina noemt een ander aantal.",
        kind="refresh",
        new_sentence="Het pakket werd in 2025 door 900 bedrijven gebruikt.",
        source_url=f"http://127.0.0.1:{PORT}/bron",
        source_title="Klanten",
        source_quote="900 bedrijven gebruiken het pakket in 2025",
    )


def about_wiki(prompt, read):
    """The conversation about the wiki. First a tool, then an answer with what that tool gave."""
    data = data_in(prompt)
    asked = data["question"]
    if asked == "Wacht.":
        time.sleep(20)
        return {"answer": "Te laat.", "proposals": []}
    if asked == "En nu?":
        conversation = data["conversation_so_far"]
        proposals = conversation[0]["your_proposals"]
        assert [proposal["decision"] for proposal in proposals] == [
            "posted",
            "posted",
            "opened",
            "opened",
            "refused",
        ] and proposals[0]["text"] == "Hallo, welkom.", conversation
        return {"answer": "Klaar.", "proposals": []}
    if asked == "Maak en start de taak.":
        if "your_tasks" not in data:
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
        assert any(
            task["name"] == "Twee steden" and not task["starts_with_a_click"] for task in data["your_tasks"]
        ), data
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
    if asked.startswith("Lees "):
        if not read:
            return ("read_web_page", {"url": asked[5:]})
        page = json.loads(read[0])
        return {"answer": f"{page['title']}: {page['text'].splitlines()[1]}", "proposals": []}
    if asked == "Wat deed Nieuweling?":
        assert data["about"] == {"page": "Fiets", "revision": 3202, "user": "Nieuweling"}, data
        if not read:
            return ("compare_revisions", {"revision": 3202, "older_revision": 3201})
        return {"answer": "Weg: " + json.loads(read[0])["removed_lines"], "proposals": []}
    assert data["your_editor"] == "TestBot" and data["wiki"] == "nl.wikipedia.org", data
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


def instruction(prompt):
    """The answer to one of the INSTRUCTIONS, or nothing if the prompt is about something else."""
    PROMPTS.append(prompt)
    for words, answer in INSTRUCTIONS.items():
        if words in prompt:
            return answer(prompt)
    return None


def choose_titles(prompt):
    """Which page an ambiguous link means."""
    data = data_in(prompt)
    assert "[Mercurius]" in data["links"][0]["context"], data
    return {
        "answers": [
            {"nr": 0, "title": "Mercurius (planeet)", "reason": "draait om de zon"},
            {"nr": 1, "title": "Verzonnen", "reason": "x"},
        ]
    }


def improve_small_things(prompt):
    """Five small things."""
    data = data_in(prompt)
    assert data["description_language"] == "Dutch", data
    answers = []
    for thing in data["things"]:
        opinion, choice, why = advice(thing)
        answers.append({"nr": thing["nr"], "verdict": opinion, "choice": choice, "why": why})
    return {"answers": answers}


def advice(thing):
    """For one small thing: how sure the AI is, what it chooses, and why."""
    if thing["kind"] == "description":
        assert "900 mensen" in thing["context"], thing
        return "yes", "stad in het oosten.", "Dat staat in de tekst."
    if thing["kind"] == "meaning":
        assert "[Mercurius]" in thing["context"] and len(thing["choices"]) == 2, thing
        return "yes", "Mercurius (planeet)", "Het gaat over de zon."
    if thing["kind"] == "markup":
        assert thing["problem"].startswith("Bold text is not"), thing
        return "yes", thing["line"].replace("'''hangbrug is", "'''hangbrug''' is"), "Alleen de naam is vet."
    assert thing["kind"] == "orphan" and thing["target"] == "Oude molenweg", thing
    return "unsure", "", "Er kan nog zo'n weg zijn."


def describe_items(prompt):
    return {
        "descriptions": [
            {"title": "Gent", "description": "stad in Oost-Vlaanderen, België."},
            {"title": "Onbekend", "description": "x"},
        ]
    }


def check_article(prompt):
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


def help_with_new_article(prompt):
    data = data_in(prompt)
    asked = data["question_from_the_editor"]
    if asked == "Andere titel.":
        assert "Gebruiker:Hoofd/Testtram" in data["published_as"], data
        return {"answer": "Zo dan.", "kind": "none", "title": "Gebruiker:Hoofd/Nieuwe naam"}
    if asked.startswith(("Zoek", "Find")):
        return {
            "answer": "Ik vond een jaarverslag.",
            "kind": "none",
            "sources": [
                {
                    "url": "http://127.0.0.1:%d/bron" % PORT,
                    "title": "Jaarverslag 2025",
                    "why": "noemt het aantal haltes",
                }
            ],
        }
    if asked.startswith(("Schrijf", "Write")):
        assert (
            "In 2025 telde het net 52 haltes" in data["sources"][0]["text"] and data["sources"][0]["marker"] == "⟦B1⟧"
        ), data
        return {
            "answer": "Hier is een eerste versie.",
            "kind": "full",
            "wikitext": "'''Testtram''' is een [[tram]]net in [[Gent]] en [[Nergenshuizen]].⟦B1⟧<ref>verzonnen</ref> In 2025 telde het 52 haltes.⟦B1⟧ Het bestaat sinds 1887.⟦B7⟧",
        }
    assert (
        '<ref name="bron1">' in data["current_text"]
        and "⟦" not in data["current_text"]
        and data["sources"][0]["name_in_text"] == "bron1"
        and len(data["conversation_so_far"]) >= 4
    ), data
    return {"answer": "Korter gemaakt.", "kind": "edits", "edits": [{"old": "is een", "updated": "vormt een"}]}


def translate_section(prompt):
    data = data_in(prompt)
    section = data["section"]
    assert "<ref" not in section and "{{" not in section, section
    if "1972" in section:
        assert "tramlijn" in data["already_translated_for_terms"]
        return {
            "translation": "== Geschiedenis ==\nDe lijn werd in 1973 met 5,5 km verlengd.",
            "doubts": ["'extended' kan ook 'uitgebreid' zijn."],
        }
    assert "[[Tram|tram]]" in section and "Nowhere" in section and "Local.png" not in section, section
    return {
        "translation": "De '''Voorbeeldtram''' is een tramlijn, een [[Tram|tram]] in [[Gent|Gent]], geopend in 1950.⟦1⟧ Hij heeft 12 haltes bij [[Nergens]].",
        "doubts": [],
    }


def translate_summaries(prompt):
    data = data_in(prompt)
    assert data["wiki"] == "mt.wikipedia.org" and data["code"] == "mt", data
    # The second one loses its place, so the app must leave it out.
    return {
        "texts": [{"nr": text["nr"], "text": "MT " + text["english"]} for text in data["texts"][2:]]
        + [{"nr": 1, "text": ""}, {"nr": 2, "text": "{9}"}]
    }


def estimate_risks(prompt):
    data = data_in(prompt)
    rules = data["rules"]
    assert (
        len(rules) == 1
        and rules[0]["find"] == "net"
        and data["pages_looked_at"] == 2
        and rules[0]["pages_changed"] == 1
    ), data
    assert "netjes" in rules[0]["samples"][0]["before"] and "netwerkjes" in rules[0]["samples"][0]["after"], data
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


def judge_edit(prompt):
    data = data_in(prompt)
    if "HAHA" in data["added_lines"]:
        assert data["removed_lines"] == "Sinds 1950.", data
        return {"verdict": "vandalism", "explanation": "De regel over 1950 is vervangen door onzin.", "message": ""}
    return {
        "verdict": "goodfaith",
        "explanation": "Er is een mening toegevoegd.",
        "message": "Hallo, bedankt voor je bijdrage. Een mening hoort niet in een artikel.",
        "fix": "Haal de mening weg.",
    }


def carry_out_instruction(prompt):
    """What the editor asks about the text of a page."""
    data = data_in(prompt)
    if data["instruction"] == "Wat ontbreekt er?":
        return {
            "edits": [],
            "summary": "",
            "comment": "Dit ontbreekt:\n\n- **Voorzitter:** verouderd.\n- **Bron:** zie [de site](https://example.org/a_(b)).",
        }
    if data["instruction"] == "En het eerste punt?":
        conversation = data["conversation_so_far"]
        assert (
            len(conversation) == 2
            and conversation[0]["your_edits"] == [{"old": "is netjes", "updated": "is een stad", "decision": "applied"}]
            and "Voorzitter" in conversation[1]["you"]
        ), conversation
        return {"edits": [], "summary": "", "comment": "Dat ging over de voorzitter."}
    if data["instruction"] == "Wat deed Bea?":
        history = data["page_history"]
        assert (
            [change["user"] for change in history] == ["An", "Bea", "An"]
            and history[1]["removed_lines"] == "Twee"
            and history[1]["added_lines"] == "Twee fout"
        ), history
        return {"edits": [], "summary": "", "comment": "Bea verving Twee."}
    if data["instruction"] == "Drie dingen.":
        return {
            "edits": [
                {"old": "Eerste zin.", "updated": "Zin een.", "reason": "eerste"},
                {"old": "Tweede zin.", "updated": "Zin twee.", "reason": "tweede"},
                {"old": "Derde zin.", "updated": "Zin drie.", "reason": "derde"},
            ],
            "summary": "drie zinnen herschreven",
            "comment": "",
        }
    if "netjes" in data["wikitext"]:
        return {
            "edits": [
                {"old": "is netjes", "updated": "is een stad", "reason": "neutrale formulering"},
                {"old": "does not exist", "updated": "x", "reason": "y"},
            ],
            "summary": "a phrase that does not count, because an edit was left out",
            "comment": "",
        }
    return {"edits": [], "summary": "", "comment": "De opdracht is niet van toepassing."}


# What the app asks, by words that are in the prompt.
INSTRUCTIONS = {
    "Choose the right titles": choose_titles,
    "Work out these improvements": improve_small_things,
    "Write descriptions for Wikidata": describe_items,
    "Check this article": check_article,
    "Help with this new article": help_with_new_article,
    "Translate this section": translate_section,
    "Translate these edit summaries": translate_summaries,
    "Estimate the risks of these rules": estimate_risks,
    "Judge this edit": judge_edit,
    "Carry out the instruction": carry_out_instruction,
}
ABOUT_THE_WIKI = "Answer the question of the editor"
ABOUT_THE_APP = "Answer the question about the app"
JUDGE_A_SENTENCE = "Judge the sentence"
