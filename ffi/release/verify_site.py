"""Checks a deployment of `site/` serves each page's go-import tag to the go command.

    verify_site.py [BASE_URL]    # default https://rust2.kixel.ai

`.github/workflows/site.yml` runs it after deploying, so a deploy that detached the domain or served
another page fails the run. Each page under `site/` is fetched at its path with `?go-get=1`, as the
go command does, and must answer 200 with the page's own go-import tag. The edge may serve the
previous deployment until it revalidates, so a failed fetch retries a bounded number of times.
"""

import http.client
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

SITE = Path(__file__).resolve().parent / "site"
HOST = "https://rust2.kixel.ai"
ATTEMPTS = 10
DELAY = 15.0
GO_IMPORT = re.compile(r'<meta name="go-import" content="[^"]*">')


def pages(root):
    """Each page's URL path and the go-import tag it must serve: `std.html` at `/std`."""
    found = {}
    for page in sorted(root.rglob("*.html")):
        tags = GO_IMPORT.findall(page.read_text(encoding="utf-8"))
        if len(tags) != 1:
            raise SystemExit(f"{page} must hold exactly one go-import tag, not {len(tags)}")
        found["/" + page.relative_to(root).with_suffix("").as_posix()] = tags[0]
    if not found:
        raise SystemExit(f"{root} holds no page")
    return found


def fetch(url):
    """The status and body of `url`, as a go command reads it: redirects are not followed, so a
    redirecting domain fails instead of passing on its target's page."""
    class Stop(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, *args):
            return None

    # No proxy: the domain is reached directly, and a loopback test must not go through one.
    opener = urllib.request.build_opener(Stop, urllib.request.ProxyHandler({}))
    try:
        with opener.open(url, timeout=30) as response:
            return response.status, response.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as error:
        error.close()
        return error.code, ""
    except (OSError, http.client.HTTPException) as error:
        # A timeout or a connection dropped mid-response, as the edge revalidates, is a failed
        # attempt like a 404, not a crash that skips the retries.
        return 0, str(error)


def check(base, root=SITE, attempts=ATTEMPTS, delay=DELAY, sleep=time.sleep):
    """Fail unless every page of `root` is served from `base` with its go-import tag."""
    failures = {}
    for path, tag in pages(root).items():
        url = f"{base}{path}?go-get=1"
        for attempt in range(attempts):
            if attempt:
                sleep(delay)
            status, body = fetch(url)
            if status == 200 and tag in body:
                failures.pop(url, None)
                break
            failures[url] = f"HTTP {status}" if status != 200 else f"no {tag}"
    if failures:
        raise SystemExit("\n".join(f"{url}: {why} after {attempts} attempts" for url, why in failures.items()))


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit(__doc__)
    base = sys.argv[1].rstrip("/") if len(sys.argv) == 2 else HOST
    check(base)
    print(f"{base} serves {', '.join(pages(SITE))}")
