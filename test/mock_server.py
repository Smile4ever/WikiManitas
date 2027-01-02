"""Simulated Wikipedia and AI service for local tests: python3 test/mock_server.py 8099

The answers are in test/mock/. What a test can ask or order is in `answer_test` in test/mock/server.py.
"""

import os
import sys
from http.server import ThreadingHTTPServer

from mock.content import PORT
from mock.english import use_english_pages
from mock.server import Handler

if os.environ.get("ENGLISH"):
    use_english_pages()
if sys.platform == "win32":
    ThreadingHTTPServer.allow_reuse_address = False  # there it would share the port with a server that is still running
ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
