"""Local-only SMTP sink for synthetic QA accounts. Never relays mail."""
import email
import email.policy
import pathlib
import re
import socketserver
import sys

output = pathlib.Path(sys.argv[1])
output.mkdir(parents=True, exist_ok=True)
allowed = {"litchi-qa@example.org", "litchi-register@example.org"}

class SMTP(socketserver.StreamRequestHandler):
    def reply(self, value):
        self.wfile.write((value + "\r\n").encode("ascii")); self.wfile.flush()
    def handle(self):
        recipient = None
        self.reply("220 localhost Litchi QA SMTP")
        while line := self.rfile.readline(65537):
            line = line.decode("ascii", "replace").strip()
            verb, _, argument = line.partition(" ")
            verb = verb.upper()
            if verb in {"EHLO", "HELO"}:
                self.reply("250-localhost")
                self.reply("250 8BITMIME")
            elif verb == "MAIL":
                recipient = None; self.reply("250 OK")
            elif verb == "RCPT":
                match = re.search(r"<([^>]+)>", argument)
                recipient = match.group(1).lower() if match else None
                self.reply("250 OK" if recipient in allowed else "550 synthetic recipient only")
            elif verb == "DATA":
                if recipient not in allowed:
                    self.reply("503 RCPT required"); continue
                self.reply("354 End with dot")
                lines = []
                while row := self.rfile.readline(65537):
                    if row in {b".\r\n", b".\n"}: break
                    lines.append(row[1:] if row.startswith(b"..") else row)
                    if sum(map(len, lines)) > 65536:
                        self.reply("552 too large"); return
                msg = email.message_from_bytes(b"".join(lines), policy=email.policy.default)
                body = msg.get_body(preferencelist=("html","plain"))
                codes = re.findall(r">(\d{6})</span>", body.get_content() if body else "")
                if len(codes) != 1:
                    self.reply("550 expected one verification code"); continue
                pending = output / (recipient + ".pending")
                pending.write_text(codes[0], encoding="ascii")
                pending.replace(output / (recipient + ".code"))
                self.reply("250 Accepted for local QA")
                recipient = None
            elif verb == "QUIT":
                self.reply("221 Closing"); return
            elif verb in {"RSET","NOOP"}:
                if verb == "RSET": recipient = None
                self.reply("250 OK")
            else:
                self.reply("502 Not implemented")

class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address=True
with Server(("127.0.0.1",7525),SMTP) as server:
    server.serve_forever()
