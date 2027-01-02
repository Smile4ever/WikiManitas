"""Outdated sentences, with each way to reach the AI."""

from screens.app import App
from screens.environment import mock


def sentences(name, quota, expected, **settings):
    """Gets proposals for outdated sentences. With `quota` the limit of Claude Code has been reached.
    Returns which routes to the AI were used, and the status and origin of each sentence."""
    app = App(begin="Outdated sentences", **settings)
    if quota:
        mock("/limiet")
    app.click("Search articles")
    app.text("3 new candidates")
    app.click("Make proposals")
    app.text(expected, timeout=60)
    app.shot(name)
    routes = mock("/routes")
    items = app.db("select status,origin from item")
    print(name, routes, items)
    if name == "a-claude":
        app.press("g")
        app.text("approved in test mode")
        assert app.edits() == []
        app.click("Settings")
        app.click("AI")
        app.text("Claude Code)")
        app.shot("8-instellingen")
    app.close()
    return routes, items


def sentences_all():
    """Outdated sentences with each route to the AI, and what happens when one has reached its limit."""
    routes, items = sentences("a-claude", False, "3 sentences assessed, 2 proposals")
    # Some versions of Claude Code send more than one request per sentence.
    requests_per_sentence = routes.count("claude_code") // 3
    routes, items = sentences("b-terugval", True, "the rest went through the API", fallback_api=True)
    assert 1 <= routes.count("claude_code") <= requests_per_sentence and {x[1] for x in items} == {"Anthropic API"}
    routes, items = sentences("c-limiet", True, "The Claude Code limit has been reached")
    assert "api" not in routes and {x[0] for x in items} == {"candidate"}
    routes, items = sentences("d-api", False, "3 sentences assessed", ai_route="api")
    assert "claude_code" not in routes
    routes, items = sentences(
        "e-openai",
        False,
        "3 sentences assessed, 2 proposals",
        ai_route="openai",
        model="gpt-6.2-sol",
        price_in=2,
        price_out=10,
    )
    assert set(routes) == {"openai"} and {x[1] for x in items if x[1]} == {"OpenAI API"}, (routes, items)
