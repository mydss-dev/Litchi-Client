"""Synthetic Bot API loopback fixture, no Telegram network or real token."""
import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/bot123456789:QA_ONLY_SYNTHETIC_TOKEN/getMe":
            payload = {"ok": True, "result": {"id": 123456789, "is_bot": True,
                       "first_name": "Litchi QA", "username": "Litchi_QA_bot"}}
            status = 200
        elif self.path == "/health":
            payload, status = {"ok": True}, 200
        else:
            payload, status = {"ok": False, "description": "Fixture only"}, 404
        body = json.dumps(payload).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args):
        pass

ThreadingHTTPServer(("127.0.0.1", 7455), Handler).serve_forever()
