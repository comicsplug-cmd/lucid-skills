#!/usr/bin/env python3
"""lucid — index, search and retrieve Lucid Skills guides.

Markdown is the source of truth. The SQLite database is a build artifact:
delete it, rebuild in under a second, nothing is lost.

    lucid index                 rebuild the index from domains/
    lucid search "<query>"      ranked chunks, ~40 tokens each
    lucid retrieve <id>         one guide or one section
    lucid list [domain]         guide inventory
    lucid check                 lint the corpus
    lucid stale                 guides past their recheck date

Standard library only. No network, no models, no API keys.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sqlite3
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DB = ROOT / "index" / "lucid.db"
BUDGET = 700  # tokens per guide, enforced by `check`

# chars/4.3 is the repository's long-standing estimate. tiktoken is used when
# present so the budget is measured rather than assumed.
try:  # pragma: no cover - depends on environment
    import tiktoken

    _ENC = tiktoken.get_encoding("cl100k_base")

    def count_tokens(text: str) -> int:
        return len(_ENC.encode(text))
except Exception:  # pragma: no cover
    def count_tokens(text: str) -> int:
        return max(1, round(len(text) / 4.3))


# --------------------------------------------------------------------------
# frontmatter
# --------------------------------------------------------------------------

def parse_frontmatter(text: str) -> tuple[dict, str]:
    """Parse the small YAML subset the corpus uses.

    Supported: `key: value`, `key: [a, b]`, `key:` + `- item` lines,
    and `key: |` block scalars. Anything else is left as a string.
    """
    if not text.startswith("---"):
        return {}, text
    close = text.find("\n---", 3)
    if close == -1:
        return {}, text
    raw = text[3:close].strip("\n")
    body = text[close + 4:]
    if body.startswith("\n"):
        body = body[1:]

    meta: dict = {}
    key = None
    block: list[str] = []
    in_block = False

    for line in raw.splitlines():
        if in_block:
            if line.startswith(("  ", "\t")) or not line.strip():
                block.append(line.strip())
                continue
            meta[key] = " ".join(block).strip()
            in_block = False

        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if stripped.startswith("- ") and key is not None:
            meta.setdefault(key, [])
            if isinstance(meta[key], list):
                meta[key].append(stripped[2:].strip())
            continue
        m = re.match(r"^([A-Za-z_][\w-]*):\s*(.*)$", line)
        if not m:
            continue
        key, value = m.group(1), m.group(2).strip()
        if value == "|":
            in_block = True
            block = []
        elif value.startswith("[") and value.endswith("]"):
            meta[key] = [v.strip().strip("'\"") for v in value[1:-1].split(",") if v.strip()]
        elif value == "":
            meta[key] = []
        else:
            meta[key] = value.strip("'\"")
    if in_block and key:
        meta[key] = " ".join(block).strip()
    return meta, body


def slug(heading: str) -> str:
    s = re.sub(r"[^a-z0-9]+", "-", heading.lower()).strip("-")
    return s or "section"


def split_sections(body: str) -> list[tuple[str, str]]:
    """Split a guide body on `## ` headings. Returns [(heading, text)]."""
    parts: list[tuple[str, str]] = []
    current, buf = "", []
    for line in body.splitlines():
        if line.startswith("## "):
            if current or "".join(buf).strip():
                parts.append((current, "\n".join(buf).strip()))
            current, buf = line[3:].strip(), []
        else:
            buf.append(line)
    if current or "".join(buf).strip():
        parts.append((current, "\n".join(buf).strip()))
    return parts


# --------------------------------------------------------------------------
# index
# --------------------------------------------------------------------------

SCHEMA = """
CREATE TABLE chunks(
  rowid INTEGER PRIMARY KEY,
  id TEXT UNIQUE, domain TEXT, guide TEXT, section TEXT,
  summary TEXT, body TEXT, load_when TEXT,
  verified TEXT, recheck_by TEXT, tokens INTEGER, path TEXT, ord INTEGER
);
CREATE VIRTUAL TABLE chunks_fts USING fts5(
  summary, section, body, content='chunks', content_rowid='rowid',
  tokenize='porter unicode61'
);
CREATE TABLE sources(
  id TEXT PRIMARY KEY, url TEXT, title TEXT, status TEXT, accessed TEXT
);
CREATE TABLE citations(
  chunk_id TEXT, source_id TEXT, locator TEXT
);
CREATE TABLE edges(from_id TEXT, to_id TEXT, kind TEXT);
"""


def load_sources(domain_dir: Path) -> dict[str, dict]:
    path = domain_dir / "sources.json"
    if not path.is_file():
        return {}
    data = json.loads(path.read_text(encoding="utf-8"))
    return {s["id"]: s for s in data.get("sources", [])}


def build_index(quiet: bool = False) -> int:
    DB.parent.mkdir(parents=True, exist_ok=True)
    if DB.exists():
        DB.unlink()
    con = sqlite3.connect(DB)
    con.executescript(SCHEMA)

    n_guides = n_chunks = n_sources = 0
    problems: list[str] = []

    for domain_dir in sorted((ROOT / "domains").glob("*/")):
        if not domain_dir.is_dir():
            continue
        domain = domain_dir.name
        sources = load_sources(domain_dir)
        for sid, s in sources.items():
            con.execute(
                "INSERT OR REPLACE INTO sources(id,url,title,status,accessed) VALUES(?,?,?,?,?)",
                (sid, s.get("url", ""), s.get("title", ""), s.get("status", ""), s.get("accessed", "")),
            )
            n_sources += 1

        for guide_path in sorted((domain_dir / "guides").glob("*.md")):
            meta, body = parse_frontmatter(guide_path.read_text(encoding="utf-8"))
            gid = meta.get("id") or guide_path.stem
            gid = f"{domain}/{gid}" if "/" not in gid else gid
            summary = meta.get("summary", "")
            if not summary:
                problems.append(f"{guide_path.relative_to(ROOT)}: missing summary")
            tokens = count_tokens(body)

            con.execute(
                "INSERT OR REPLACE INTO chunks(id,domain,guide,section,summary,body,load_when,"
                "verified,recheck_by,tokens,path,ord) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
                (gid, domain, guide_path.stem, "", summary, "", meta.get("load_when", ""),
                 meta.get("verified", ""), meta.get("recheck_by", ""), tokens,
                 str(guide_path.relative_to(ROOT)), 0),
            )
            n_guides += 1

            for ord_, (heading, text) in enumerate(split_sections(body), start=1):
                cid = f"{gid}#{slug(heading)}" if heading else f"{gid}#body"
                con.execute(
                    "INSERT OR REPLACE INTO chunks(id,domain,guide,section,summary,body,load_when,"
                    "verified,recheck_by,tokens,path,ord) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
                    (cid, domain, guide_path.stem, heading, summary, text, "",
                     meta.get("verified", ""), meta.get("recheck_by", ""),
                     count_tokens(text), str(guide_path.relative_to(ROOT)), ord_),
                )
                n_chunks += 1

            for sid in meta.get("sources", []) or []:
                if sid not in sources:
                    problems.append(f"{guide_path.relative_to(ROOT)}: unknown source '{sid}'")
                    continue
                con.execute("INSERT INTO citations(chunk_id,source_id,locator) VALUES(?,?,?)",
                            (gid, sid, sources[sid].get("locator", "")))

    for d in sorted((ROOT / "domains").glob("*/")):
        edges = d / "edges.json"
        if edges.is_file():
            for e in json.loads(edges.read_text(encoding="utf-8")).get("edges", []):
                con.execute("INSERT INTO edges(from_id,to_id,kind) VALUES(?,?,?)",
                            (e.get("from", ""), e.get("to", ""), e.get("kind", "relates")))

    con.execute("INSERT INTO chunks_fts(chunks_fts) VALUES('rebuild')")
    con.commit()
    con.close()

    if not quiet:
        print(f"indexed {n_guides} guides, {n_chunks} sections, {n_sources} sources -> {DB.relative_to(ROOT)}")
        for p in problems:
            print(f"  ! {p}", file=sys.stderr)
    return 0 if not problems else 1


# --------------------------------------------------------------------------
# query
# --------------------------------------------------------------------------

STOP = {
    "the", "a", "an", "is", "are", "was", "were", "be", "been", "for", "to", "of", "in", "on",
    "and", "or", "which", "what", "how", "do", "does", "i", "my", "we", "it", "this", "that",
    "with", "should", "would", "can", "could", "when", "where", "why", "if", "then", "than",
    "at", "as", "by", "from", "into", "not", "no", "but", "so", "you", "your", "me",
}


def build_match(query: str) -> str | None:
    """Turn a natural-language query into an FTS5 expression.

    FTS5 defaults to AND across bare terms, so "idempotent create" finds nothing
    unless a chunk contains both. Terms are OR-ed instead and bm25 does the
    ranking: a rare term carries more weight than a common one.
    """
    terms = [w for w in re.findall(r"[a-z0-9_]+", query.lower()) if w not in STOP and len(w) > 1]
    if not terms:
        return None
    return " OR ".join(f'"{t}"' for t in terms)


def search(query: str, limit: int, domain: str | None) -> int:
    if not DB.exists():
        print("no index — run `lucid index`", file=sys.stderr)
        return 2
    match = build_match(query)
    if not match:
        print("[]")
        return 1
    con = sqlite3.connect(DB)
    # Sections only: a guide-level row has no body and would rank as noise.
    # Section name is weighted highest — "conflicts" should reach #conflicts.
    sql = ("SELECT c.id, c.summary, c.tokens, bm25(chunks_fts, 1.0, 4.0, 1.0) AS score "
           "FROM chunks_fts JOIN chunks c ON c.rowid = chunks_fts.rowid "
           "WHERE chunks_fts MATCH ? AND c.body != ''")
    params: list = [match]
    if domain:
        sql += " AND c.domain = ?"
        params.append(domain)
    sql += " ORDER BY score LIMIT ?"
    params.append(limit)
    try:
        rows = con.execute(sql, params).fetchall()
    except sqlite3.OperationalError:
        rows = []
    con.close()
    out = [{"id": r[0], "summary": r[1], "tokens": r[2]} for r in rows]
    print(json.dumps(out, indent=1))
    return 0 if out else 1


def retrieve(chunk_id: str) -> int:
    if not DB.exists():
        print("no index — run `lucid index`", file=sys.stderr)
        return 2
    con = sqlite3.connect(DB)
    if "#" in chunk_id:
        row = con.execute("SELECT id, section, body FROM chunks WHERE id = ?", (chunk_id,)).fetchone()
        if not row:
            con.close()
            print(f"not found: {chunk_id}", file=sys.stderr)
            return 1
        print(f"# {row[1] or row[0]}\n\n{row[2]}")
    else:
        rows = con.execute(
            "SELECT section, body FROM chunks WHERE id LIKE ? AND body != '' ORDER BY ord",
            (chunk_id + "#%",)).fetchall()
        if not rows:
            con.close()
            print(f"not found: {chunk_id}", file=sys.stderr)
            return 1
        for section, body in rows:
            print(f"## {section}\n\n{body}\n")
    con.close()
    return 0


def list_guides(domain: str | None) -> int:
    if not DB.exists():
        print("no index — run `lucid index`", file=sys.stderr)
        return 2
    con = sqlite3.connect(DB)
    sql = ("SELECT id, summary, tokens, verified FROM chunks WHERE section = ''")
    params: list = []
    if domain:
        sql += " AND domain = ?"
        params.append(domain)
    sql += " ORDER BY domain, guide"
    for cid, summary, tokens, verified in con.execute(sql, params):
        print(f"{cid:42} {tokens:>4}t  {verified:<11} {summary}")
    con.close()
    return 0


def stale() -> int:
    if not DB.exists():
        print("no index — run `lucid index`", file=sys.stderr)
        return 2
    today = date.today().isoformat()
    con = sqlite3.connect(DB)
    rows = con.execute(
        "SELECT id, recheck_by FROM chunks WHERE section = '' AND recheck_by != '' "
        "AND recheck_by <= ? ORDER BY recheck_by", (today,)).fetchall()
    con.close()
    if not rows:
        print("nothing stale")
        return 0
    for cid, when in rows:
        print(f"{cid:42} recheck was {when}")
    return 1


# --------------------------------------------------------------------------
# lint
# --------------------------------------------------------------------------

# Prohibitions aimed at the reader. Normative quotes (RFC MUST/SHOULD) are
# exempt when they sit inside a blockquote or a code fence, because those are
# the standard speaking, not the guide ordering the model around.
# Imperative prohibitions only: sentence-initial, or a normative MUST NOT.
# Descriptive uses ("the field is never set") are not prohibitions and would
# make the lint noisy enough to be disabled, which defeats it.
PROHIBITION = re.compile(
    r"(?:^|[.!?:]\s+)(Never|Always|Do not|Don't|Must not|Refuse|Avoid)\b"
    r"|\b(MUST NOT|Forbidden|Prohibited)\b",
    re.MULTILINE,
)


def strip_quoted(text: str) -> str:
    out, fence = [], False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            fence = not fence
            continue
        if fence or line.lstrip().startswith(">"):
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def check() -> int:
    errors: list[str] = []
    warnings: list[str] = []
    required = ("id", "summary", "load_when", "verified", "recheck_by")

    for guide_path in sorted((ROOT / "domains").glob("*/guides/*.md")):
        rel = guide_path.relative_to(ROOT)
        text = guide_path.read_text(encoding="utf-8")
        meta, body = parse_frontmatter(text)
        for key in required:
            if not meta.get(key):
                errors.append(f"{rel}: missing frontmatter '{key}'")
        if not meta.get("sources"):
            errors.append(f"{rel}: no sources")
        tokens = count_tokens(body)
        if tokens > BUDGET:
            errors.append(f"{rel}: {tokens}t exceeds budget {BUDGET}t")
        if "## How to" not in body:
            errors.append(f"{rel}: no '## How to' section")
        if "## Variations" not in body:
            errors.append(f"{rel}: no '## Variations' section (guidance must say where it stops applying)")
        # A backticked standards/docs path must resolve. v1 ranked every skill below
        # a document that had been deleted; this is the check that catches that.
        for ref in re.findall(r"`((?:standards|docs|templates)/[^`]+\.md)`", body):
            if not (ROOT / ref).is_file():
                errors.append(f"{rel}: cites missing file '{ref}'")
        for i, line in enumerate(strip_quoted(body).splitlines(), start=1):
            for m in PROHIBITION.finditer(line):
                warnings.append(f"{rel}:{i}: '{m.group(1)}' — state the technique, not the ban")

    for src_path in sorted((ROOT / "domains").glob("*/sources.json")):
        for s in json.loads(src_path.read_text(encoding="utf-8")).get("sources", []):
            for key in ("id", "url", "status", "accessed"):
                if not s.get(key):
                    errors.append(f"{src_path.relative_to(ROOT)}: source '{s.get('id','?')}' missing '{key}'")
            if s.get("status") not in {"rfc", "standard", "draft", "vendor", "practitioner", "opinion"}:
                errors.append(f"{src_path.relative_to(ROOT)}: source '{s.get('id','?')}' has unknown status "
                              f"'{s.get('status')}' (rfc|standard|draft|vendor|practitioner|opinion)")

    for w in warnings:
        print(f"warn  {w}")
    for e in errors:
        print(f"error {e}")
    if not errors:
        print(f"ok — {len(warnings)} warnings, 0 errors")
    return 1 if errors else 0


# --------------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(prog="lucid", description="Lucid Skills index and retrieval")
    sub = ap.add_subparsers(dest="cmd", required=True)

    sub.add_parser("index", help="rebuild the index from domains/")

    p = sub.add_parser("search", help="ranked chunks for a query")
    p.add_argument("query")
    p.add_argument("-n", "--limit", type=int, default=5)
    p.add_argument("-d", "--domain")

    p = sub.add_parser("retrieve", help="print a guide or section")
    p.add_argument("id")

    p = sub.add_parser("list", help="guide inventory")
    p.add_argument("domain", nargs="?")

    sub.add_parser("check", help="lint the corpus")
    sub.add_parser("stale", help="guides past their recheck date")

    args = ap.parse_args()
    if args.cmd == "index":
        return build_index()
    if args.cmd == "search":
        return search(args.query, args.limit, args.domain)
    if args.cmd == "retrieve":
        return retrieve(args.id)
    if args.cmd == "list":
        return list_guides(args.domain)
    if args.cmd == "check":
        return check()
    if args.cmd == "stale":
        return stale()
    return 2


if __name__ == "__main__":
    sys.exit(main())
