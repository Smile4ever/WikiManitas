"""Operates the real app through tauri-driver (on Windows: driver-windows.mjs) against test/mock_server.py.

python3 test/e2e.py [names of tests]. The tests are in test/screens/; docs/development.md explains the rest.
"""

import os
import re
import shutil
import subprocess
import sys
import time
import traceback
from concurrent.futures import ThreadPoolExecutor, as_completed

from screens.app import App
from screens.articles import fresh_article, reviewing, translating
from screens.awb import classes, parity, plugins
from screens.chat import ailanguage, chat_names, chatting, keeping
from screens.comfort import comfort
from screens.editor import editor, losing, merging, new_page
from screens.environment import TEMP_FOLDER
from screens.extensions import catalog, extensions, pages_extension, userscript
from screens.five import five_ai, five_things
from screens.sentences import sentences_all
from screens.settings import backups, login_later, sections, updates, welcome
from screens.tasks import (
    automatic,
    fresh,
    further,
    keyboard,
    long_list,
    planned,
    problemlist,
    recover,
    reverting,
    workbench,
)
from screens.vandalism import archive_by_year, message, outdated, screens, testmode
from screens.wikidata import data, items, software, statements
from screens.wikis import customs, every_part, other_wikis, own_summaries
from screens.window import (
    at_login,
    context_menu,
    dark,
    docshots,
    handing_over,
    handled,
    languages,
    memory,
    righttoleft,
    startscreen,
    toolbar,
)

sys.stdout.reconfigure(encoding="utf-8")

# The longest ones first: then nothing long is left at the end, when the other places are empty.
TESTS = [
    automatic,
    docshots,
    parity,
    comfort,
    editor,
    toolbar,
    startscreen,
    chatting,
    chat_names,
    keeping,
    updates,
    extensions,
    pages_extension,
    catalog,
    userscript,
    handled,
    five_things,
    five_ai,
    context_menu,
    screens,
    archive_by_year,
    backups,
    data,
    sentences_all,
    other_wikis,
    every_part,
    customs,
    own_summaries,
    further,
    languages,
    workbench,
    reviewing,
    fresh,
    items,
    software,
    planned,
    at_login,
    reverting,
    translating,
    fresh_article,
    merging,
    problemlist,
    plugins,
    classes,
    handing_over,
    welcome,
    login_later,
    recover,
    outdated,
    statements,
    keyboard,
    ailanguage,
    testmode,
    righttoleft,
    message,
    dark,
    new_page,
    sections,
    long_list,
    losing,
]
# These only run when you ask for them by name.
ON_REQUEST = [memory]
BY_NAME = {test.__name__: test for test in TESTS + ON_REQUEST}

# More at once is hardly faster and makes the waiting times unreliable: each has an app, a WebView and sometimes
# Claude Code.
JOBS = int(os.environ.get("JOBS") or max(1, min(4, (os.cpu_count() or 2) // 2)))


def run_here(name):
    """Runs one test in this process. True if it passed."""
    App.test_name = name
    start = time.time()
    try:
        BY_NAME[name]()
    except Exception:
        traceback.print_exc()
        print("FAILED", name, f"{time.time() - start:.0f}s", flush=True)
        if App.last:
            App.last.shot("error-" + name)
            App.last.close()
        return False
    print("OK", name, f"{time.time() - start:.0f}s", flush=True)
    return True


def run_apart(name):
    """Runs one test in a process of its own, and keeps what it prints together."""
    # Programs on one X display share one primary selection: text selected in one test would take away the selection
    # in the other.
    own_display = []
    if shutil.which("xvfb-run"):
        number = 200 + list(BY_NAME).index(name)
        own_display = ["xvfb-run", "-n", str(number), "-s", "-screen 0 1280x840x24"]
    result = subprocess.run(
        [*own_display, sys.executable, os.path.abspath(__file__), name],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        encoding="utf-8",
        errors="replace",
        env={**os.environ, "PYTHONUTF8": "1"},
    )
    return name, result.returncode == 0, result.stdout


def remove_leftovers(folder=TEMP_FOLDER):
    """Removes the data folders of earlier runs, which Windows often still holds when a test ends.
    Another run can be busy, so what was used in the last hour stays."""

    def last_used(path):
        try:
            return os.path.getmtime(path)
        except OSError:
            return 0

    def is_old(name):
        data = os.path.join(folder, name.removesuffix("-webview"))
        paths = [data, data + "/wikimanitas.db", data + "/wikimanitas.db-wal", data + "-webview"]
        return time.time() - max(map(last_used, paths)) > 3600

    def is_ours(entry):
        ours = re.fullmatch(r"wikimanitas-e2e-\d+(-\d+)?(-webview)?", entry.name)
        return ours and entry.is_dir(follow_symlinks=False)

    names = [entry.name for entry in os.scandir(folder) if is_ours(entry)]
    names = [name for name in names if is_old(name)]
    with ThreadPoolExecutor(8) as pool:
        list(pool.map(lambda name: shutil.rmtree(os.path.join(folder, name), ignore_errors=True), names))
    if names:
        print(f"Removed the data of earlier runs: {len(names)} folders", flush=True)


def main():
    names = sys.argv[1:] or [test.__name__ for test in TESTS]
    start = time.time()
    unknown = [name for name in names if name not in BY_NAME]
    if unknown:
        sys.exit("Unknown: " + ", ".join(unknown))
    remove_leftovers()
    if len(names) == 1:
        sys.exit(0 if run_here(names[0]) else 1)
    # All tests run, also after a failure, so that one run shows everything that is wrong.
    failed = []
    with ThreadPoolExecutor(JOBS) as pool:
        for finished in as_completed([pool.submit(run_apart, name) for name in names]):
            name, passed, output = finished.result()
            print(output, end="", flush=True)
            if not passed:
                failed.append(name)
    verdict = "FAILED: " + ", ".join(failed) if failed else "ALL TESTS PASSED"
    print(verdict, f"({len(names)} tests, {JOBS} at once, {time.time() - start:.0f}s)")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
