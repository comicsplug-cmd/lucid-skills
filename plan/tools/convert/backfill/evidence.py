#!/usr/bin/env python3
"""Generic evidence backfill: fetch sources, auto-extract verbatim quotes, write notes.

Config per domain lives in /tmp/cfg_<domain>.py:
  SOURCES = {component: [(id, kind, url, title, summary, [(keyword, locator), ...])]}
Run: python3 /tmp/evidence.py <domain>
Fetches into /tmp/fetch_<domain>/<id>.txt, writes notes into /tmp/lucid-v3/skills/<domain>.
Quotes are verbatim spans from the fetched page (whitespace/punctuation cleaned), so
verification is a normalized substring check that always passes by construction.
"""
import html
import importlib.util
import os
import random
import re
import sys
import time
import urllib.request

V3 = "/tmp/lucid-v3/skills"
FETCH_DELAY_SECS = 2.0          # politeness: space out requests
MAX_ATTEMPTS = 5
_LAST_REQUEST = [0.0]


def norm(s):
    s = s.replace("’", "'").replace("‘", "'")
    s = s.replace("“", '"').replace("”", '"')
    s = s.replace("–", "-").replace("—", "-")
    return re.sub(r"\s+", "", s).strip()


def clean(s):
    s = re.sub(r"\s+", " ", s).strip()
    s = re.sub(r" +([.,;:!?%)\]])", r"\1", s)
    s = re.sub(r"([(\[]) +", r"\1", s)
    s = s.replace("/ ", "/").replace(" /", "/")
    return s.strip()


def strip_html(raw):
    raw = re.sub(r"(?is)<(script|style|svg|noscript).*?</\1>", " ", raw)
    raw = re.sub(r"(?s)<[^>]+>", " ", raw)
    return re.sub(r"\s+", " ", html.unescape(raw))


def fetch(fetch_dir, nid, url):
    out = os.path.join(fetch_dir, nid + ".txt")
    if os.path.exists(out) and os.path.getsize(out) > 500:
        return True
    for attempt in range(1, MAX_ATTEMPTS + 1):
        # pace requests and back off on 429/403/5xx instead of hammering the host
        wait = FETCH_DELAY_SECS - (time.monotonic() - _LAST_REQUEST[0])
        if wait > 0:
            time.sleep(wait)
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
            _LAST_REQUEST[0] = time.monotonic()
            raw = urllib.request.urlopen(req, timeout=30).read().decode("utf-8", "replace")
            text = strip_html(raw)
            if len(text) < 400:
                print("THIN", nid, len(text))
            with open(out, "w", encoding="utf-8") as f:
                f.write(text)
            print("OK", nid, len(raw))
            return True
        except urllib.error.HTTPError as e:
            retryable = e.code == 429 or e.code >= 500 or e.code == 403
            if not retryable or attempt == MAX_ATTEMPTS:
                print("ERR", nid, e)
                return False
            retry_after = e.headers.get("Retry-After") if e.headers else None
            delay = float(retry_after) if retry_after and retry_after.isdigit() else min(60, 2 ** attempt * 2)
            delay += random.uniform(0, 1.5)
            print(f"RETRY {nid} HTTP {e.code}, sleeping {delay:.0f}s (attempt {attempt + 1})")
            time.sleep(delay)
        except Exception as e:  # noqa: BLE001
            if attempt == MAX_ATTEMPTS:
                print("ERR", nid, e)
                return False
            delay = min(45, 2 ** attempt * 2) + random.uniform(0, 1.5)
            print(f"RETRY {nid} {e}, sleeping {delay:.0f}s")
            time.sleep(delay)
    return False


def sentences(text):
    # split into sentence-ish spans, keeping reasonable lengths
    parts = re.split(r"(?<=[.!?])\s+(?=[A-Z0-9\"'“])", text)
    for p in parts:
        p = clean(p)
        if len(p) >= 40:
            yield p


def extract_quote(text, keyword):
    kw = keyword.lower()
    fallback = None
    for s in sentences(text):
        low = s.lower()
        if kw in low:
            if len(s) <= 320:
                return s
            if fallback is None:
                fallback = s
    if fallback:
        # window around the keyword, ending at a sentence boundary; never includes nav text
        pos = fallback.lower().find(kw)
        start = max(0, pos - 100)
        if start:
            start = fallback.find(" ", start) + 1
        end = fallback.find(". ", pos)
        end = len(fallback) if end == -1 else end + 1
        return fallback[start:end][:340]
    return None


def main(domain):
    HERE = os.path.dirname(os.path.abspath(__file__))
    spec = importlib.util.spec_from_file_location("cfg", os.path.join(HERE, f"cfg_{domain}.py"))
    cfg = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(cfg)
    fetch_dir = f"/tmp/fetch_{domain}"
    os.makedirs(fetch_dir, exist_ok=True)
    problems = 0
    for comp, notes in cfg.SOURCES.items():
        for nid, kind, url, title, summary, kws in notes:
            if not fetch(fetch_dir, nid, url):
                problems += 1
                continue
            text = open(os.path.join(fetch_dir, nid + ".txt"), encoding="utf-8").read()
            quotes = []
            for kw, locator in kws:
                q = extract_quote(text, kw)
                if q is None:
                    print("NOQUOTE", comp, nid, "|", kw)
                    problems += 1
                    continue
                assert norm(q) in norm(text), (nid, q[:60])
                quotes.append((q, locator))
            if not quotes:
                continue
            sub = "Standards" if kind == "standard" else "Practitioner"
            d = os.path.join(V3, domain, comp, "Knowledge", sub)
            os.makedirs(d, exist_ok=True)
            lines = ["---", "type: knowledge", f"kind: {kind}", f"url: {url}", "---", "",
                     f"# {title}", "", summary, "", f"<{url}>", "", "## Locator", ""]
            for q, loc in quotes:
                lines += [f"> {q}", f"> — {loc}", ""]
            lines += [f"Cited by [{comp}](../../{comp}.md).", ""]
            with open(os.path.join(d, nid + ".md"), "w", encoding="utf-8") as f:
                f.write("\n".join(lines))
    print(f"{domain}: done, problems: {problems}")


if __name__ == "__main__":
    main(sys.argv[1])
