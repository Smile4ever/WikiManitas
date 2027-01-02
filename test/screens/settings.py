"""Settings, accounts, updates and backups."""

import json
import os
import sqlite3
import time

from screens.app import App
from screens.environment import mock

# What a bot password looks like, and pasting a text in the field for the username.
SECRET = "secret" * 6
PASTE = (
    "const d=new DataTransfer();d.setData('text/plain',arguments[0]);"
    "document.querySelector('input[placeholder^=Name]')"
    ".dispatchEvent(new ClipboardEvent('paste',{clipboardData:d,bubbles:true,cancelable:true}))"
)
START = "What do you want to do?"


def sections():
    """Settings: a change survives another section, and a wrong value opens its own section."""
    app = App(begin=None)
    app.text("What do you want to do?")
    app.click("Settings")
    app.text("App language")
    app.fill("Single letters as shortcuts", False)
    app.click("Publish")
    app.text("Minimum number of seconds")
    app.fill("Minimum number of seconds", "999")
    app.click("Storage")
    app.click("Save")
    app.text("Minimum number of seconds")
    assert app.saved_settings()["pause"] == 0
    app.fill("Minimum number of seconds", "7")
    app.click("Storage")
    app.click("Save")
    app.text("Settings saved.")
    settings = app.saved_settings()
    assert (settings["pause"], settings["letters"]) == (7, False)
    app.shot("s1-sections")
    app.close()


def welcome():
    """The welcome screens: language, account, AI model and test mode; then switching accounts and mode from the
    header."""
    app = App(begin=None, user="", welcomed=False, language="")
    choose_a_language(app)
    type_a_wrong_password(app)
    paste_the_bot_password(app)
    choose_a_model(app)
    add_another_account(app)
    start_publishing(app)
    keep_a_favourite_tab(app)
    app.close()


def choose_a_language(app):
    app.wait("document.querySelectorAll('.languages button').length===20", "languages")
    app.shot("w1-language")
    app.click("Nederlands")
    app.text("Stap 2 van 3")
    app.click("Vorige")
    app.click("English")
    app.text("Look around first, or log in?")
    app.shot("w2-choice")
    app.fill("Log in now", True)
    app.text("You don't need a bot.")
    app.text("Edit existing pages")
    app.shot("w2-account")


def type_a_wrong_password(app):
    app.fill("Username", "Jan")
    app.fill("App password", "secret")
    app.click("Log in")
    app.text("That looks like your normal username.")
    assert app.js("return document.querySelector('input[type=password]').value") == ""
    app.fill("Username", "Jan@app")
    app.fill("App password", "secret")
    app.click("Log in")
    app.text("That is not a bot password")
    app.fill("App password", "fout" * 8)
    app.click("Log in")
    app.text("Login failed")


def paste_the_bot_password(app):
    """The text of the page on Wikipedia fills in both fields."""
    app.js(
        PASTE,
        f"The new password to log in with Jan@app is {SECRET}. "
        f"(For old bots you can also use Jan as username and app@{SECRET} as password.)",
    )
    app.text("Both fields are filled in.")
    assert app.js("return document.querySelector('input[placeholder^=Name]').value") == "Jan@app"
    app.click("Log in")
    app.text("Logged in")
    app.click("Next")


def choose_a_model(app):
    app.js(
        "[...document.querySelectorAll('label')].find(l=>l.innerText.includes('OpenAI API, with'))"
        ".querySelector('input').click()"
    )
    app.wait("[...document.querySelectorAll('option')].some(o=>o.text.includes('GPT-6.2 Sol'))", "GPT-6.2 Sol")
    app.text("A ChatGPT subscription is not enough")
    app.shot("w3-openai")
    app.js(
        "[...document.querySelectorAll('label')].find(l=>l.innerText.includes('Claude Code on'))"
        ".querySelector('input').click()"
    )
    app.wait("[...document.querySelectorAll('option')].some(o=>o.text.includes('Claude Sonnet'))", "Claude Sonnet")
    app.fill("Model", "claude-opus-5-6")
    app.shot("w3-ai")
    app.click("Next")
    app.text("Try first or publish")
    app.shot("w4-mode")
    app.click("Get started")
    app.text("What do you want to do?")
    settings = app.saved_settings()
    print(settings)
    assert (
        settings["language"],
        settings["model"],
        settings["price_in"],
        settings["testmode"],
        settings["user"],
        settings["mainuser"],
    ) == (
        "en",
        "claude-opus-5-6",
        4,
        True,
        "Jan@app",
        "Jan@app",
    )


def add_another_account(app):
    app.click("Jan")
    app.text("Talk page")
    app.click("Switch accounts or log out")
    app.click("Add another account")
    app.fill("Username", "JanBot@app")
    app.fill("App password", SECRET)
    app.click("Log in")
    app.text("JanBot@app")
    app.shot("w5-accounts")
    settings = app.saved_settings()
    assert (settings["user"], settings["mainuser"]) == ("JanBot@app", "Jan@app")


def start_publishing(app):
    app.click("Test mode")
    app.click("Start publishing")
    app.wait("document.querySelector('header .mode').ariaChecked === 'false'", "publishing")
    assert app.saved_settings()["testmode"] is False
    app.new_tab("Tasks")
    app.wait("document.querySelector('.account').innerText==='JanBot'", "bot account in the header")


def keep_a_favourite_tab(app):
    """A favourite tab stays in the menu after closing it, and opens again from there."""
    app.new_tab("Link maintenance")
    app.click("Jan")
    app.click("Add this tab to favourites")
    app.close_tab()
    time.sleep(0.3)
    assert "Link maintenance" not in app.tabs()
    app.click("Link maintenance")
    assert (
        "Link maintenance" in app.tabs()
        and '"links"' in app.db("select value from setting where key='favourites'")[0][0]
    )


def login_later():
    """Without an account: look around first, and log in at the moment you want to publish. What you typed stays."""
    app = App(begin=None, user="", welcomed=False, language="en")
    app.click("Next")
    app.text("Look around first, or log in?")
    app.fill("Look around first", True)
    app.click("Next")
    app.text("Step 3 of 3")
    app.click("Get started")
    app.text("What do you want to do?")
    app.new_tab("Edit a single page")
    app.open_page("Damme")
    app.fill("New text of the page", "Mine.")
    app.click("Test mode")
    app.click("Start publishing")
    app.wait("!!document.querySelector('dialog[open]')", "the login")
    app.shot("w6-login")
    app.click("Not now")
    app.wait("!document.querySelector('dialog[open]')", "closed")
    assert is_testmode_on(app) is True
    app.click("Start publishing")
    app.wait("!!document.querySelector('dialog[open]')", "the login again")
    app.js(PASTE, f"Jan@app {SECRET}")
    app.js("[...document.querySelectorAll('dialog .login button')].find(b=>b.innerText==='Log in').click()")
    app.wait(
        "!document.querySelector('dialog[open]') && document.querySelector('header .mode').ariaChecked === 'false'",
        "publishing",
    )
    assert is_testmode_on(app) is False and app.editor_text() == "Mine." and app.edits() == []
    app.close()


def is_testmode_on(app):
    return json.loads(app.db("select value from setting where key='all'")[0][0])["testmode"]


def updates():
    """Downloads a newer version and installs it when the app closes, or at once. Never one with a wrong signature."""
    install_at_once()
    install_by_hand()
    refuse_a_damaged_download()
    look_for_nothing_when_turned_off()


def check_for_updates(app):
    app.click("Settings")
    app.click("About WikiManitas")
    app.click("Check now")


def tried_to_update(app):
    return app.db("select value from setting where key='update_tried'")


def install_at_once():
    app = App(begin=None)
    app.text(START)
    time.sleep(1)
    assert "is available" not in app.body_text() and "9.9.9" not in app.body_text()
    mock("/new_release")
    check_for_updates(app)
    app.text("Version 9.9.9 is ready. It is installed when you close the app.")
    app.shot("y1-about")
    app.new_tab("Log")
    app.click_plus()
    app.text("Version 9.9.9 is ready.")
    app.shot("y2-start")
    assert not tried_to_update(app)
    app.click("Restart now")
    app.wait(
        "!document.body.innerText.includes('is ready')||document.body.innerText.includes('Restart now')", "installed"
    )
    time.sleep(2)
    assert tried_to_update(app), app.body_text()
    app.close()


def install_by_hand():
    """By hand, and not by itself again after an attempt that did not work."""
    app = App(begin=None, auto_update=False)
    app.text(START)
    mock("/new_release")
    check_for_updates(app)
    app.text("Version 9.9.9 of WikiManitas is available.")
    time.sleep(1)
    assert "is ready" not in app.body_text() and not tried_to_update(app)
    app.click("Install now")
    time.sleep(3)
    assert tried_to_update(app)
    app.click("Check now")
    app.text("Installing it did not work last time.")
    app.shot("y4-again")
    app.close()


def refuse_a_damaged_download():
    """A package that was changed on the way is refused."""
    app = App(begin=None, auto_update=False)
    app.text(START)
    mock("/damaged_release")
    check_for_updates(app)
    app.click("Install now")
    app.text("The new version could not be downloaded")
    time.sleep(0.5)
    assert not tried_to_update(app)
    app.shot("y5-damaged")
    app.close()


def look_for_nothing_when_turned_off():
    app = App(begin=None, updates=False)
    app.text(START)
    mock("/new_release")
    app.new_tab("Log")
    app.click_plus()
    time.sleep(1)
    assert "9.9.9" not in app.body_text()
    app.close()


def backups():
    """A backup put back from Settings, a damaged database, and one from a newer version."""
    app = App()
    app.new_task()
    app.add_pages("Gent\nBrugge")
    app.text("2 pages in this task")
    time.sleep(0.6)
    app.quit()
    time.sleep(1)
    database = os.path.join(app.data_folder, "wikimanitas.db")
    os.makedirs(os.path.join(app.data_folder, "backups"), exist_ok=True)
    connection = sqlite3.connect(database)
    connection.execute("VACUUM INTO ?", (os.path.join(app.data_folder, "backups", "wikimanitas-2026-12-01.db"),))
    connection.close()
    app.start()
    app.wait("!!document.querySelector('.tab[data-active=true]')", "the tabs are back")
    app.new_tab("Tasks")
    app.new_task()
    app.add_pages("Leuven")
    app.text("1 page in this task")
    put_a_backup_back(app)
    recover_from_a_damaged_file(app, database)
    ask_in_the_language_of_the_app(app)
    refuse_a_newer_database(app, database)
    app.close()


def put_a_backup_back(app):
    app.click("Settings")
    app.click("Storage")
    app.text("keeps the last seven")
    app.shot("reserve-1")
    app.click("Put this backup back")
    app.click("Yes, replace what I have now")
    app.text("What you had before is in the list of backups.")
    assert (
        app.db("select title from page order by id") == [("Gent",), ("Brugge",)]
        and len(os.listdir(os.path.join(app.data_folder, "backups"))) == 2
    ), os.listdir(os.path.join(app.data_folder, "backups"))


def recover_from_a_damaged_file(app, database):
    """A damaged file: the newest good copy comes in its place."""
    time.sleep(0.6)
    app.quit()
    time.sleep(1)
    open(database, "wb").write(b"kapot" * 2000)
    for suffix in ("-wal", "-shm"):
        if os.path.exists(database + suffix):
            os.remove(database + suffix)
    app.start()
    app.text("was damaged. WikiManitas put back the backup of")
    app.shot("reserve-2")
    assert ("Leuven",) in app.db("select title from page")
    app.click("Close")
    assert "was damaged" not in app.body_text()


def ask_in_the_language_of_the_app(app):
    """A question before something is replaced is in the language of the app."""
    app.tab("Home")
    app.wait("!!document.querySelector('form.wiki > label:last-of-type select')", "the start screen")
    app.js(
        "const e=document.querySelector('form.wiki > label:last-of-type select');e.value='nl';e"
        ".dispatchEvent(new Event('change',{bubbles:true}))"
    )
    app.text("Wat wil je doen?")
    time.sleep(1)
    app.click("Instellingen")
    app.click("Opslag")
    app.click("Deze reservekopie terugzetten")
    app.text("Ja, vervang wat ik nu heb")
    app.text("Wat je nu hebt, wordt ook een reservekopie.")


def refuse_a_newer_database(app, database):
    """A newer version made it: the app says so and touches nothing."""
    time.sleep(0.6)
    app.quit()
    time.sleep(1)
    connection = sqlite3.connect(database)
    connection.execute("PRAGMA user_version=99")
    connection.commit()
    connection.close()
    app.start()
    app.wait("!!document.querySelector('.failed.fatal')", "the message, in the language of the system")
    assert not app.js("return !!document.querySelector('header, .choices')")
    app.shot("reserve-3")
