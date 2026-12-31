"""Local emulator-only HTTP forward-proxy and direct host health fixture."""
import socketserver
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread
from urllib.parse import urlsplit

class Direct(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path != "/plain":
            self.send_error(404)
            return
        body=b"native-network-ok"
        self.send_response(200)
        self.send_header("Content-Length",str(len(body)))
        self.end_headers()
        self.wfile.write(body)

class ProxyHandler(socketserver.StreamRequestHandler):
    def handle(self):
        self.connection.settimeout(10)
        first=self.rfile.readline(4096).decode("ascii",errors="replace").strip().split()
        while self.rfile.readline(4096).strip():
            pass
        target="198.51.100.111:18081"
        if len(first)!=3 or first[1] not in ("http://"+target+"/litchi-tun",target):
            self.wfile.write(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n")
            return
        if first[0]=="CONNECT":
            self.wfile.write(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            first=self.rfile.readline(4096).decode("ascii",errors="replace").strip().split()
            while self.rfile.readline(4096).strip():
                pass
            if len(first)!=3 or first[0]!="GET" or first[1]!="/litchi-tun":
                return
        elif first[0]!="GET":
            return
        body=b"litchi-tun-ok"
        self.wfile.write(b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: "+str(len(body)).encode()+b"\r\n\r\n"+body)

class ProxyServer(socketserver.ThreadingTCPServer):
    allow_reuse_address=True

host=ThreadingHTTPServer(("127.0.0.1",18081),Direct)
Thread(target=host.serve_forever,daemon=True).start()
with ProxyServer(("127.0.0.1",18080),ProxyHandler) as server:
    server.serve_forever()
