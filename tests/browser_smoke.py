#!/usr/bin/env python3
"""Exercise real installed browsers against an isolated, loopback-only test site."""
import argparse
import json
import os
import queue
import shlex
import subprocess
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlsplit


class Page(BaseHTTPRequestHandler):
    def do_GET(self):
        url = urlsplit(self.path)
        query = parse_qs(url.query)
        if url.path == "/probe" and query.get("role", [""])[0] in {"a", "b"}:
            role = query["role"][0]
            # Both browsers hit the same origin. Each sets a different sentinel.
            old_cookie = next((item for item in self.headers.get("Cookie", "").split("; ")
                               if item in {"void_profile=a", "void_profile=b"}), "")
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Set-Cookie", f"void_profile={role}; Path=/; SameSite=Strict; Max-Age=86400")
            self.end_headers()
            script = f"""
              const previous = localStorage.getItem("void_profile");
              localStorage.setItem("void_profile", "{role}");
              const data = new URLSearchParams({{
                role: "{role}", before: previous ?? "",
                cookie: {json.dumps(old_cookie)}, after: localStorage.getItem("void_profile"),
              }});
              fetch("/report?" + data);
            """
            self.wfile.write(f"<!doctype html><title>VOID test {role}</title><script>{script}</script>".encode())
            return
        if url.path == "/report":
            self.server.reports.put({key: values[0] for key, values in parse_qs(url.query, keep_blank_values=True).items()})
        self.send_response(204)
        self.end_headers()

    def log_message(self, *_args):
        pass


def check_engine(binary, engine, cli):
    with tempfile.TemporaryDirectory(prefix="void-browser-smoke-") as temporary, ThreadingHTTPServer(("127.0.0.1", 0), Page) as server:
        root = Path(temporary)
        server.reports = queue.Queue()
        server_thread = threading.Thread(target=server.serve_forever, daemon=True)
        server_thread.start()
        env = os.environ | {"XDG_DATA_HOME": str(root / "data")}
        profiles = {}

        def run(*arguments, **extra_env):
            result = subprocess.run([cli, "--json", *arguments], env=env | extra_env, capture_output=True,
                                    text=True, timeout=18, check=False)
            if result.returncode:
                raise RuntimeError(f"{' '.join(arguments)}: {result.stderr.strip()}")
            return json.loads(result.stdout)

        def start(role):
            wrapper = root / f"launch-{role}"
            test_url = f"http://127.0.0.1:{server.server_port}/probe?role={role}"
            wrapper.write_text(f'#!/bin/sh\nexec {shlex.quote(binary)} "$@" {shlex.quote(test_url)}\n')
            wrapper.chmod(0o700)
            return run("profile", "start", profiles[role], **{f"VOID_{engine.upper()}": str(wrapper)})

        def assert_report(role, first):
            report = server.reports.get(timeout=35)
            assert report["role"] == role, report
            assert report["after"] == role, report
            assert report["before"] == ("" if first else role), report
            assert report["cookie"] == ("" if first else f"void_profile={role}"), report

        try:
            for role in ("a", "b"):
                profiles[role] = run("profile", "create", f"{engine} smoke {role}", engine)["id"]
            assert start("a")["state"] == "running"
            assert_report("a", first=True)
            assert start("b")["state"] == "running"
            assert_report("b", first=True)
            assert {p["state"] for p in run("profile", "list")} == {"running"}
            assert run("profile", "stop", profiles["a"])["state"] == "stopped"
            assert run("profile", "inspect", profiles["b"])["state"] == "running"
            assert start("a")["state"] == "running"
            assert_report("a", first=False)
            for role in ("a", "b"):
                assert run("profile", "stop", profiles[role])["state"] == "stopped"
            print(f"{engine}: separate cookies and localStorage, concurrent sessions and independent restart/stop passed")
        finally:
            for profile_id in profiles.values():
                try:
                    run("profile", "stop", profile_id)
                except (RuntimeError, subprocess.TimeoutExpired):
                    pass
            server.shutdown()
            server_thread.join()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", default="target/debug/void")
    parser.add_argument("--chromium", type=Path)
    parser.add_argument("--firefox", type=Path)
    args = parser.parse_args()
    if not (args.chromium or args.firefox):
        parser.error("provide a trusted installed browser path")
    for name in ("chromium", "firefox"):
        browser = getattr(args, name)
        if browser:
            check_engine(str(browser.resolve(strict=True)), name, args.cli)
