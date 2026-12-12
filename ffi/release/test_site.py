"""verify_site.py against a real local server standing in for the deployed domain."""

import http.server
import importlib.util
import tempfile
import threading
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("site_check", HERE / "verify_site.py")
site = importlib.util.module_from_spec(spec)
spec.loader.exec_module(site)


def serve(routes):
    """A server answering `routes`, by path, with (status, headers, body); 404 elsewhere."""
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            status, headers, body = routes.get(self.path, (404, {}, ""))
            if callable(body):
                status, headers, body = body()
            self.send_response(status)
            for name, value in headers.items():
                self.send_header(name, value)
            self.end_headers()
            self.wfile.write(body.encode())

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


class Check(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.root = Path(self.dir.name)
        (self.root / "std").mkdir()
        self.tags = {"/std": '<meta name="go-import" content="h/std git r d">',
                     "/std/v2": '<meta name="go-import" content="h/std git r d2">'}
        (self.root / "std.html").write_text(f"<head>{self.tags['/std']}</head>")
        (self.root / "std" / "v2.html").write_text(f"<head>{self.tags['/std/v2']}</head>")

    def run_check(self, routes, attempts=3):
        server = serve(routes)
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        slept = []
        base = f"http://127.0.0.1:{server.server_port}"
        try:
            site.check(base, self.root, attempts=attempts, delay=7, sleep=slept.append)
        finally:
            self.slept = slept

    def good(self):
        return {f"{path}?go-get=1": (200, {}, tag) for path, tag in self.tags.items()}

    def test_every_page_is_served_with_its_own_tag(self):
        self.run_check(self.good())
        self.assertEqual(self.slept, [])

    def test_a_missing_page_fails_naming_it_after_the_bound(self):
        routes = self.good()
        del routes["/std/v2?go-get=1"]
        with self.assertRaisesRegex(SystemExit, r"/std/v2\?go-get=1: HTTP 404 after 3 attempts"):
            self.run_check(routes)
        self.assertEqual(self.slept, [7, 7])

    def test_another_pages_tag_fails(self):
        routes = self.good()
        routes["/std/v2?go-get=1"] = routes["/std?go-get=1"]
        with self.assertRaisesRegex(SystemExit, r"/std/v2\?go-get=1: no <meta"):
            self.run_check(routes)

    def test_a_redirect_fails_instead_of_following(self):
        routes = self.good()
        routes["/std?go-get=1"] = (301, {"Location": "/std/v2?go-get=1"}, "")
        with self.assertRaisesRegex(SystemExit, r"/std\?go-get=1: HTTP 301"):
            self.run_check(routes)

    def test_a_stale_edge_that_revalidates_passes(self):
        routes = self.good()
        answers = iter([(404, {}, ""), (200, {}, "<stale>"), (200, {}, self.tags["/std/v2"])])
        routes["/std/v2?go-get=1"] = (0, {}, lambda: next(answers))
        self.run_check(routes)
        self.assertEqual(self.slept, [7, 7])

    def test_a_connection_dropped_mid_response_is_retried(self):
        class Drop(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(200)
                self.send_header("Content-Length", "100")
                self.end_headers()
                self.wfile.write(b"short")

            def log_message(self, *_):
                pass

        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Drop)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        slept = []
        with self.assertRaisesRegex(SystemExit, "HTTP 0 after 2 attempts"):
            site.check(f"http://127.0.0.1:{server.server_port}", self.root, attempts=2, delay=3, sleep=slept.append)
        self.assertEqual(slept, [3, 3])

    def test_an_unreachable_domain_fails(self):
        with self.assertRaisesRegex(SystemExit, "HTTP 0 after 2 attempts"):
            site.check("http://127.0.0.1:9", self.root, attempts=2, delay=0, sleep=lambda _: None)

    def test_a_page_without_one_tag_is_refused(self):
        (self.root / "std.html").write_text("<head></head>")
        with self.assertRaisesRegex(SystemExit, "exactly one go-import tag"):
            site.pages(self.root)

    def test_the_checkouts_pages_are_each_one_module_path(self):
        self.assertIn("/std", site.pages(site.SITE))


if __name__ == "__main__":
    unittest.main()
