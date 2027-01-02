"""Where everything is: the folders, the ports, and the environment variables that the app gets in a test."""

import json
import os
import socket
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request

TEST_FOLDER = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(TEST_FOLDER)
WINDOWS = sys.platform == "win32"
SHOTS = os.environ.get("SHOTS")
TEMP_FOLDER = tempfile.gettempdir() if WINDOWS else "/tmp"

APP_BIN = os.environ.get("APP_BIN")
if not APP_BIN:
    APP_BIN = os.path.join(TEST_FOLDER, "../src-tauri/target/debug/wikimanitas") + (".exe" if WINDOWS else "")


def reserve_ports():
    """Four ports that no other run uses, not even one from another folder.
    The first stays taken while this process runs: that reserves the rest.
    They are below the ports that the system hands out by itself."""
    for first in range(20000, 30000, 10):
        taken = []
        try:
            for number in range(4):
                port = socket.socket()
                taken.append(port)
                port.bind(("127.0.0.1", first + number))
        except OSError:
            for port in taken:
                port.close()
            continue
        for port in taken[1:]:
            port.close()
        return taken[0], first + 1, first + 2, first + 3
    raise RuntimeError("no free ports")


RESERVED, MOCK_PORT, DRIVER_PORT, DEBUG_PORT = reserve_ports()
MOCK = f"http://127.0.0.1:{MOCK_PORT}"
DRIVER = f"http://127.0.0.1:{DRIVER_PORT}"
FIRST_DATA_FOLDER = os.path.join(TEMP_FOLDER, f"wikimanitas-e2e-{MOCK_PORT}")

# The environment of the app. A test can add something to it before it starts the app.
APP_ENV = {
    **os.environ,
    "APP_BIN": APP_BIN,
    "WIKIMANITAS_TEST": "1",
    "WIKIMANITAS_DATA": FIRST_DATA_FOLDER,
    "XDG_DOWNLOAD_DIR": FIRST_DATA_FOLDER,
    # Every server that the app knows is the simulated one.
    "WIKIMANITAS_ADDONS": MOCK,
    "WIKIMANITAS_ARCHIVE": MOCK + "/archief",
    "WIKIMANITAS_COMMONS": MOCK + "/w/api.php",
    "WIKIMANITAS_GITHUB": MOCK,
    "WIKIMANITAS_IABOT": MOCK + "/iabot/index.php",
    "WIKIMANITAS_MODELS": MOCK + "/models/",
    "WIKIMANITAS_QUARRY": MOCK,
    "WIKIMANITAS_RELEASES": MOCK + "/release",
    "WIKIMANITAS_SEARCH": MOCK + "/zoek",
    "WIKIMANITAS_VERSIONS": MOCK + "/meuktracker",
    "WIKIMANITAS_WIKIDATA": MOCK + "/wd",
    "WIKIMANITAS_OPENAI": MOCK,
    "ANTHROPIC_BASE_URL": MOCK,
    "NO_PROXY": "127.0.0.1,localhost",
    "no_proxy": "127.0.0.1,localhost",
    # Passwords and keys that only the simulated server accepts.
    "WIKIMANITAS_WIKI_MAIN": "secret",
    "WIKIMANITAS_WIKI_PASS": "secret",
    "WIKIMANITAS_API_KEY": "k",
    "WIKIMANITAS_OPENAI_KEY": "openai-secret",
    "ANTHROPIC_API_KEY": "sk-test",
    # The public half of the key that signs the simulated updates.
    "WIKIMANITAS_UPDATE_KEY": "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEI5QTdDNkFGNjVGNEY1RTEKUldUaDlmUmxyOGFudWRyckpDVHd0U0laNXQ3TUlKZTZkMHV1aWhneTBha2xVbEUvOTkyTUlWTUUK",
    "PYTHONUTF8": "1",
    "WEBKIT_DISABLE_COMPOSITING_MODE": "1",
    "LIBGL_ALWAYS_SOFTWARE": "1",
}
if not WINDOWS:
    APP_ENV["XDG_DATA_HOME"] = FIRST_DATA_FOLDER + "-webview"

WITHOUT_PROXY = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def http(method, url, body=None, timeout=60):
    """Sends a request, with JSON there and back."""
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(url, method=method, data=data, headers={"content-type": "application/json"})
    try:
        return json.loads(WITHOUT_PROXY.open(request, timeout=timeout).read() or b"null")
    except urllib.error.HTTPError as e:
        raise RuntimeError(e.read().decode()[:3500])


def mock(path):
    """Asks the simulated server what it saw, such as /edits, or has it do something, such as /new_message.
    What it can do is in `answer_test` in test/mock/server.py."""
    return http("GET", MOCK + path)


def stop(process):
    """Stops a process, on Windows with everything it started."""
    if WINDOWS:
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True)
    process.terminate()
