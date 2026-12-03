#!/usr/bin/env python3
"""A stand-in for tailscaled's LocalAPI with example devices, for screenshots and UI work.

    python3 tools/demo-tailscaled.py /tmp/demo.sock &
    PIXELSCALE_SOCKET=/tmp/demo.sock pixelscale --window

Answers the read requests Pixelscale makes; every change (PATCH prefs, profile switch, ...)
is accepted and ignored. Standard library only. tools/screenshots.sh uses it.
"""
import json
import os
import socketserver
import sys
from http.server import BaseHTTPRequestHandler


def peer(i, name, os_, ip, online=True, exit_option=False, last_seen=""):
    return {
        "ID": f"n{i}",
        "HostName": name,
        "DNSName": f"{name}.tail2415f8.ts.net.",
        "OS": os_,
        "TailscaleIPs": [ip, f"fd7a:115c:a1e0::{i}"],
        "Online": online,
        "ExitNode": False,
        "ExitNodeOption": exit_option,
        "LastSeen": last_seen or "0001-01-01T00:00:00Z",
    }


PEERS = [
    peer(2, "max-server", "linux", "100.101.12.7", exit_option=True),
    peer(3, "rocky-vostro", "linux", "100.88.41.20"),
    peer(4, "pixel-9a", "android", "100.92.3.55"),
    peer(5, "dubai-vm", "linux", "100.70.8.14", exit_option=True),
    peer(6, "old-laptop", "windows", "100.64.9.2", online=False, last_seen="2026-11-29T18:02:00Z"),
]
SELF = peer(1, "max-l5", "linux", "100.79.115.3")
PROFILE = {
    "ID": "p1",
    "Name": "maxmaster55@github",
    "NetworkProfile": {"DomainName": "tail2415f8.ts.net", "MagicDNSName": "tail2415f8.ts.net"},
    "UserProfile": {"LoginName": "maxmaster55@github", "DisplayName": "Max"},
}
ROUTES = {
    "status": {
        "BackendState": "Running",
        "Self": SELF,
        "Peer": {f"nodekey:{p['ID']}": p for p in PEERS},
        "CurrentTailnet": {"Name": "maxmaster55@github", "MagicDNSSuffix": "tail2415f8.ts.net"},
    },
    "prefs": {
        "WantRunning": True,
        "RouteAll": True,
        "CorpDNS": True,
        "ShieldsUp": False,
        "ExitNodeID": "",
        "ExitNodeAllowLANAccess": True,
        "OperatorUser": "max",
    },
    "profiles/": [PROFILE, {**PROFILE, "ID": "p2", "Name": "work@example.com",
                            "UserProfile": {"LoginName": "work@example.com", "DisplayName": "Work"}}],
    "profiles/current": PROFILE,
    "file-targets": [{"Node": {"StableID": p["ID"], "Name": p["DNSName"]}} for p in PEERS if p["Online"]],
    "files/": [{"Name": "board-v3.pdf", "Size": 2_457_600}, {"Name": "wallpaper.png", "Size": 812_000}],
}


class Handler(BaseHTTPRequestHandler):
    def _answer(self, body):
        data = json.dumps(body).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        path = self.path.split("?")[0].removeprefix("/localapi/v0/")
        if path in ROUTES:
            self._answer(ROUTES[path])
        else:
            self.send_error(404)

    def do_POST(self):
        self._answer({})

    do_PATCH = do_PUT = do_DELETE = do_POST

    def address_string(self):
        return "demo"

    def log_message(self, format, *args):
        pass


class Server(socketserver.ThreadingMixIn, socketserver.UnixStreamServer):
    daemon_threads = True


if __name__ == "__main__":
    sock = sys.argv[1] if len(sys.argv) > 1 else "/tmp/pixelscale-demo.sock"
    if os.path.exists(sock):
        os.unlink(sock)
    Server(sock, Handler).serve_forever()
