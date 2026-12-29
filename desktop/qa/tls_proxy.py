"""Disposable localhost TLS reverse proxy for the actual backend server."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import http.client
import ssl
import sys

class Proxy(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass  # Never log subscription tokens, credentials or request bodies.
    def forward(self):
        conn = http.client.HTTPConnection("127.0.0.1", 7011, timeout=15)
        body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
        headers = {k:v for k,v in self.headers.items() if k.lower() not in ("connection","host","accept-encoding")}
        headers["Host"] = "localhost:7443"
        headers["X-Forwarded-Proto"] = "https"
        conn.request(self.command,self.path,body=body,headers=headers)
        result = conn.getresponse()
        raw = result.read()
        self.send_response(result.status)
        for key,value in result.getheaders():
            if key.lower() not in ("content-length","transfer-encoding","connection","server","date"):
                self.send_header(key,value)
        self.send_header("Content-Length",str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)
        conn.close()
    do_GET = forward
    do_POST = forward
server = ThreadingHTTPServer(("127.0.0.1",7443),Proxy)
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
ctx.load_cert_chain(sys.argv[1],sys.argv[2])
server.socket=ctx.wrap_socket(server.socket,server_side=True)
server.serve_forever()
