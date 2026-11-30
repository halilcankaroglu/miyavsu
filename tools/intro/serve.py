#!/usr/bin/env python3
"""Tanıtım kaydı için küçük sunucu: depo kökünü sunar; /go ve /done ile
kayıt betiğiyle (record.sh) eşgüdüm sağlar."""
import http.server, os, sys, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FLAGS = sys.argv[1] if len(sys.argv) > 1 else "/tmp/miyavsu-intro"

class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=ROOT, **kwargs)

    def do_GET(self):
        if self.path == "/go":
            # Kayıt başladıysa 200, yoksa 204 (sayfa beklemeye devam eder).
            ready = os.path.exists(os.path.join(FLAGS, "recording"))
            if ready and not os.path.exists(os.path.join(FLAGS, "started")):
                open(os.path.join(FLAGS, "started"), "w").write(str(time.time()))
            self.send_response(200 if ready else 204)
            self.end_headers()
        elif self.path == "/done":
            open(os.path.join(FLAGS, "done"), "w").write(str(time.time()))
            self.send_response(200)
            self.end_headers()
        else:
            super().do_GET()

    def log_message(self, *args):
        pass

os.makedirs(FLAGS, exist_ok=True)
http.server.ThreadingHTTPServer(("127.0.0.1", 8799), Handler).serve_forever()
