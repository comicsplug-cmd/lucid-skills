#!/usr/bin/env python3
"""lucid — index, search and retrieve Lucid Skills guides.

Machine-first storage. The SQLite database is durable and updated incrementally:
it is never deleted, and a re-index only touches what changed. Structured data
lives in TSV rather than JSON, because repeated keys are tokens the model pays
for and does not need.

    lucid index                 update the index from domains/
    lucid search "<query>"      ranked chunks as TSV
    lucid symptoms "<query>"    guides whose trigger condition matches a situation
    lucid retrieve <id>         one guide or one section
    lucid list [domain]         guide inventory as TSV
    lucid export [domain]       the whole corpus as one TSV
    lucid check                 lint the corpus
    lucid stale                 guides past their recheck date

Standard library only. No network, no models, no API keys.
"""

from __future__ import annotations

import os

import argparse
import re
import sqlite3
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Where the domain skills live. The corpus is a set of installed skills, not a
# directory inside this tool, so the location is configurable: a checkout scans
# its own skills/, an installed CLI scans the skills directory.
SKILLS = Path(os.environ.get("LUCID_SKILLS_DIR", ROOT / "skills"))
DB = Path(os.environ.get("LUCID_DB", ROOT / "index" / "lucid.db"))
# v3 adds a `## Principles` section to every component guide: the reason the rules hold, stated
# before the rules themselves. The v2 guides already sat at the 700t ceiling (median 645, max 700),
# so the budget had to move with the structure. 1000t leaves room for 3-5 principles without
# letting the guide grow into a manual. 1100 covers the longest v2 guide (700t) plus one
# full principles layer (~310t) with a little headroom.
BUDGET = 1100  # tokens per guide, enforced by `check`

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
# tsv
# --------------------------------------------------------------------------

def esc(value) -> str:
    """Flatten a value so it survives one TSV cell."""
    return (str(value if value is not None else "")
            .replace("\\", "\\\\").replace("\t", "\\t")
            .replace("\n", "\\n").replace("\r", ""))


def unesc(value: str) -> str:
    return value.replace("\\n", "\n").replace("\\t", "\t").replace("\\\\", "\\")


def read_tsv(path: Path) -> list[dict]:
    """First non-comment line is the header. Columns are named rather than
    positional, so the schema can grow without breaking older readers."""
    if not path.is_file():
        return []
    # utf-8-sig: a leading BOM would otherwise become part of the first header
    # name, so `id` silently reads as `\ufeffid` and every row looks invalid.
    lines = [ln for ln in path.read_text(encoding="utf-8-sig").splitlines()
             if ln.strip() and not ln.startswith("#")]
    if not lines:
        return []
    header = lines[0].split("\t")
    rows = []
    for line in lines[1:]:
        cells = line.split("\t")
        cells += [""] * (len(header) - len(cells))
        rows.append(dict(zip(header, cells)))
    return rows


def read_components(domain_dir: Path) -> list[dict]:
    """The domain's declared territory, one row per component.

    A domain is a grouping. The components are what the grouping covers, and
    writing them down is what turns "is this domain complete?" from an opinion
    into a query. Nothing loads a component: it is a filing cabinet inside the
    skill, not a skill.
    """
    return [c for c in read_tsv(domain_dir / "components.tsv") if c.get("id")]


# --------------------------------------------------------------------------
# frontmatter
# --------------------------------------------------------------------------

def rel(p: Path) -> str:
    """Path for display. The skills directory can sit outside the tool root."""
    try:
        return str(p.relative_to(ROOT))
    except ValueError:
        return str(p)


def first_sentence(text: str) -> str:
    """Frontmatter descriptions run long; the index only needs the gist."""
    text = " ".join(text.split())
    cut = text.find(". ")
    return text[:cut + 1] if 0 < cut < 200 else text[:200]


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
    return re.sub(r"[^a-z0-9]+", "-", heading.lower()).strip("-") or "section"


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
# index — durable and incremental
# --------------------------------------------------------------------------

FTS_SCHEMA = """
CREATE VIRTUAL TABLE IF NOT EXISTS chunks_fts USING fts5(
  id, summary, section, body, content='chunks', content_rowid='rowid',
  tokenize='porter unicode61'
);
CREATE VIRTUAL TABLE IF NOT EXISTS triggers_fts USING fts5(
  load_when, content='chunks', content_rowid='rowid',
  tokenize='porter unicode61'
);
"""

SCHEMA = """
CREATE TABLE IF NOT EXISTS chunks(
  rowid INTEGER PRIMARY KEY,
  id TEXT UNIQUE, domain TEXT, guide TEXT, component TEXT, section TEXT,
  summary TEXT, body TEXT, load_when TEXT,
  verified TEXT, recheck_by TEXT, tokens INTEGER, path TEXT, ord INTEGER
);
CREATE TABLE IF NOT EXISTS sources(
  id TEXT PRIMARY KEY, domain TEXT, url TEXT, title TEXT,
  status TEXT, accessed TEXT, note TEXT
);
CREATE TABLE IF NOT EXISTS citations(chunk_id TEXT, source_id TEXT, locator TEXT);
CREATE TABLE IF NOT EXISTS edges(from_id TEXT, to_id TEXT, kind TEXT);
""" + FTS_SCHEMA


def migrate_chunks(con: sqlite3.Connection) -> None:
    """Add columns a later version reads. The table is durable and holds the
    corpus's provenance, so a new column arrives as an ALTER, not a rebuild."""
    have = {r[1] for r in con.execute("PRAGMA table_info(chunks)")}
    if "component" not in have:
        con.execute("ALTER TABLE chunks ADD COLUMN component TEXT DEFAULT ''")


def migrate_fts(con: sqlite3.Connection) -> None:
    """Bring an older FTS table up to the current column set.

    The FTS tables are derived, so dropping and recreating one costs nothing
    that matters — `chunks` keeps the content and the next insert rebuilds the
    index. This is the one place a drop is correct, because what is dropped is
    a view of the data, not the data.

    Two tables, not one, because there are two questions. `chunks_fts` holds
    what a guide says; `triggers_fts` holds when it applies. Merging them into
    one table with a per-column weight was tried and measured: it moved novice
    phrasing up and pushed seven unambiguous engineering queries out of the top
    three, because a trigger sentence is short, curated, and repeats across a
    guide's sections. Separate indexes let each be ranked on its own terms.
    """
    cols = {r[1] for r in con.execute("PRAGMA table_info(chunks_fts)")}
    if cols and (cols != {"id", "summary", "section", "body"}):
        con.execute("DROP TABLE chunks_fts")
        con.executescript(FTS_SCHEMA)
    trig = {r[1] for r in con.execute("PRAGMA table_info(triggers_fts)")}
    if trig != {"load_when"}:
        con.execute("DROP TABLE IF EXISTS triggers_fts")
        con.executescript(FTS_SCHEMA)


def build_index(quiet: bool = False) -> int:
    """Update the index in place.

    Nothing is dropped and rebuilt: rows are replaced, and rows whose file has
    disappeared are swept. That sweep is the only deletion, and it deletes
    index rows, not content. This is what makes the database durable rather
    than a cache.
    """
    DB.parent.mkdir(parents=True, exist_ok=True)
    con = sqlite3.connect(DB)
    con.executescript(SCHEMA)
    migrate_chunks(con)
    migrate_fts(con)

    seen_chunks: set[str] = set()
    seen_sources: set[str] = set()
    problems: list[str] = []
    n_guides = n_sections = 0

    con.execute("DELETE FROM citations")
    con.execute("DELETE FROM edges")

    for domain_dir in sorted(SKILLS.glob("*/")):
        # Every domain is its own skill; the router is not a domain.
        if not domain_dir.is_dir() or domain_dir.name == "classifier":
            continue
        if not (domain_dir / "guides").is_dir():
            continue
        domain = domain_dir.name
        sources = {s["id"]: s for s in read_tsv(domain_dir / "sources.tsv") if s.get("id")}

        for sid, s in sources.items():
            # Source ids are local to a domain, so the durable index must
            # namespace them. Three pairs are deliberately reused across
            # domains (plainlanguage, google-style, icmje); without the
            # prefix their citations collapse into one another.
            key = f"{domain}/{sid}"
            seen_sources.add(key)
            con.execute(
                "INSERT OR REPLACE INTO sources(id,domain,url,title,status,accessed,note) "
                "VALUES(?,?,?,?,?,?,?)",
                (key, domain, s.get("url", ""), s.get("title", ""), s.get("status", ""),
                 s.get("accessed", ""), s.get("note", "")),
            )

        # The domain brief is the one page that orients a reader inside the
        # domain: what it covers, and what has drifted recently. It is indexed
        # so `lucid retrieve domain/backend` works and so a question about the
        # domain's scope can reach it.
        brief_path = domain_dir / "SKILL.md"
        if brief_path.is_file():
            bmeta, bbody = parse_frontmatter(brief_path.read_text(encoding="utf-8-sig"))
            bid = f"domain/{domain}"
            con.execute(
                "INSERT OR REPLACE INTO chunks(id,domain,guide,component,section,summary,body,"
                "load_when,verified,recheck_by,tokens,path,ord) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (bid, domain, "SKILL", "", "brief", first_sentence(bmeta.get("description", "")),
                 bbody, "", bmeta.get("verified", ""), "", count_tokens(bbody),
                 str(rel(brief_path)), 0),
            )
            seen_chunks.add(bid)

        for guide_path in sorted((domain_dir / "guides").glob("*.md")):
            meta, body = parse_frontmatter(guide_path.read_text(encoding="utf-8-sig"))
            gid = meta.get("id") or guide_path.stem
            if "/" not in gid:
                gid = f"{domain}/{gid}"
            if not meta.get("summary"):
                problems.append(f"{rel(guide_path)}: missing summary")
            tokens = count_tokens(body)
            comp = str(meta.get("component", "")).strip()

            con.execute(
                "INSERT OR REPLACE INTO chunks(id,domain,guide,component,section,summary,body,"
                "load_when,verified,recheck_by,tokens,path,ord) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",
                (gid, domain, guide_path.stem, comp, "", meta.get("summary", ""), "",
                 meta.get("load_when", ""), meta.get("verified", ""), meta.get("recheck_by", ""),
                 tokens, str(rel(guide_path)), 0),
            )
            seen_chunks.add(gid)
            n_guides += 1

            for ord_, (heading, text) in enumerate(split_sections(body), start=1):
                cid = f"{gid}#{slug(heading)}" if heading else f"{gid}#body"
                # A section inherits its guide's load_when. Sections are what
                # search returns, and load_when is the only field written in
                # the words a person uses when they do not know the mechanism
                # yet — "something is down", not "incident response". Without
                # it, a section could only be reached by a query that already
                # used the corpus's own vocabulary.
                con.execute(
                    "INSERT OR REPLACE INTO chunks(id,domain,guide,component,section,summary,body,"
                    "load_when,verified,recheck_by,tokens,path,ord) "
                    "VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",
                    (cid, domain, guide_path.stem, comp, heading, meta.get("summary", ""), text,
                     meta.get("load_when", ""),
                     meta.get("verified", ""), meta.get("recheck_by", ""),
                     count_tokens(text), str(rel(guide_path)), ord_),
                )
                seen_chunks.add(cid)
                n_sections += 1

            for sid in meta.get("sources", []) or []:
                if sid not in sources:
                    problems.append(f"{rel(guide_path)}: unknown source '{sid}'")
                    continue
                con.execute("INSERT INTO citations(chunk_id,source_id,locator) VALUES(?,?,?)",
                            (gid, f"{domain}/{sid}", sources[sid].get("locator", "")))

        for e in read_tsv(domain_dir / "edges.tsv"):
            con.execute("INSERT INTO edges(from_id,to_id,kind) VALUES(?,?,?)",
                        (e.get("from", ""), e.get("to", ""), e.get("kind", "relates")))

    existing = {r[0] for r in con.execute("SELECT id FROM chunks")}
    for gone in existing - seen_chunks:
        con.execute("DELETE FROM chunks WHERE id = ?", (gone,))
    existing_src = {r[0] for r in con.execute("SELECT id FROM sources")}
    for gone in existing_src - seen_sources:
        con.execute("DELETE FROM sources WHERE id = ?", (gone,))

    con.execute("INSERT INTO chunks_fts(chunks_fts) VALUES('rebuild')")
    con.execute("INSERT INTO triggers_fts(triggers_fts) VALUES('rebuild')")
    con.commit()
    removed = len(existing - seen_chunks)
    con.close()

    if not quiet:
        print(f"indexed {n_guides} guides, {n_sections} sections, {len(seen_sources)} sources"
              f" (swept {removed})")
        for p in problems:
            print(f"  ! {p}", file=sys.stderr)
    return 0 if not problems else 1


# --------------------------------------------------------------------------
# query — TSV output, because the model pays per token
# --------------------------------------------------------------------------

STOP = {
    "the", "a", "an", "is", "are", "was", "were", "be", "been", "for", "to", "of", "in", "on",
    "and", "or", "which", "what", "how", "do", "does", "i", "my", "we", "it", "this", "that",
    "with", "should", "would", "can", "could", "when", "where", "why", "if", "then", "than",
    "at", "as", "by", "from", "into", "not", "no", "but", "so", "you", "your", "me",
    # Generic English that carries no topical weight here. A small corpus makes
    # these look rare, so bm25 gives them real weight and they outvote the term
    # that names the topic — "where should state live" lost to a guide that
    # merely said "live table". Dropping them is cheaper than tuning weights.
    "live", "make", "makes", "made", "get", "gets", "got", "put", "use", "used", "uses",
    "using", "need", "needs", "want", "wants", "look", "looks", "see", "say", "says", "go",
    "goes", "also", "just", "only", "very", "much", "other", "some", "any", "each", "both",
    "same", "own", "new", "old", "next", "per", "via", "still", "even", "well", "back",
    "over", "out", "off", "again", "once", "here", "there", "now", "too", "first", "last",
}


# Trigger search reads a different haystack, so it needs a different stop list.
# STOP above exists because a 627-section body corpus makes ordinary English look
# rare and lets it outvote the term that names the topic. The trigger haystack is
# 125 curated sentences; a word that appears in many of them is already discounted
# by bm25's idf, and the words STOP removes — "use", "want", "get" — are exactly
# the words a symptom is made of. "people can't use it" is a query whose only
# surviving term under STOP is "people", which is the same as not searching.
STOP_TRIGGER = {
    "the", "a", "an", "is", "are", "was", "were", "be", "been", "being",
    "of", "to", "in", "on", "at", "by", "for", "with", "from", "into",
    "and", "or", "but", "if", "then", "than", "so", "as",
    "it", "its", "this", "that", "these", "those", "there", "here",
    "i", "my", "me", "we", "our", "you", "your", "he", "she", "they", "them",
    "do", "does", "did", "have", "has", "had", "will", "would", "can", "could",
}


def build_match(query: str, stop: set[str] = STOP) -> str | None:
    """Turn a natural-language query into an FTS5 expression.

    FTS5 defaults to AND across bare terms, so "idempotent create" finds nothing
    unless a chunk contains both. Terms are OR-ed instead and bm25 ranks them.
    """
    terms = [w for w in re.findall(r"[a-z0-9_]+", query.lower()) if w not in stop and len(w) > 1]
    if not terms:
        return None
    return " OR ".join(f'"{t}"' for t in terms)


def open_db() -> sqlite3.Connection | None:
    if not DB.exists():
        print("no index — run `lucid index`", file=sys.stderr)
        return None
    return sqlite3.connect(DB)


def search(query: str, limit: int, domain: str | None,
           component: str | None = None) -> int:
    match = build_match(query)
    con = open_db()
    if con is None:
        return 2
    if not match:
        print("id\ttokens\tsummary")
        con.close()
        return 1
    # Sections only: a guide-level row has no body and ranks as noise.
    # Domain briefs are excluded on purpose — a brief names every topic in its
    # domain, so it matches everything and answers nothing. It is a destination
    # reached by routing (`lucid retrieve domain/<name>`), not a search result.
    # bm25 weights, one per FTS column: id, summary, section, body. The id
    # carries the guide's name, so searching the name of a concept ("n plus
    # one") reaches the guide about it even when the body words differ.
    # load_when is deliberately not here — it has its own index, reached by
    # `lucid symptoms`. Ranking a trigger sentence against body prose was
    # measured and cost more than it bought.
    sql = ("SELECT c.id, c.tokens, c.summary, bm25(chunks_fts, 2.5, 1.0, 4.0, 1.0) AS score "
           "FROM chunks_fts JOIN chunks c ON c.rowid = chunks_fts.rowid "
           "WHERE chunks_fts MATCH ? AND c.body != '' AND c.guide != 'SKILL'")
    params: list = [match]
    if domain:
        sql += " AND c.domain = ?"
        params.append(domain)
    # A component narrows the haystack inside a skill that is already loaded. It
    # is a filter, not a route: the skill is still the domain, and a component
    # is a filing cabinet in it, so nothing here can send the model elsewhere.
    if component:
        sql += " AND c.component = ?"
        params.append(component)
    sql += " ORDER BY score LIMIT ?"
    params.append(limit)
    try:
        rows = con.execute(sql, params).fetchall()
    except sqlite3.OperationalError:
        rows = []
    con.close()
    print("id\ttokens\tsummary")
    for cid, tokens, summary, _ in rows:
        print(f"{cid}\t{tokens}\t{esc(summary)}")
    return 0 if rows else 1


def symptoms(query: str, limit: int, domain: str | None) -> int:
    """Match a situation against trigger conditions only, ignoring content.

    `search` answers "which guide talks about X" — a question asked by someone
    who already knows what X is called. This answers "which guide is for the
    situation I am in" — asked by someone who knows the symptom and not the
    mechanism. Two different questions, so two different haystacks.

    Restricting the match to load_when is what makes it precise. The field is
    one curated sentence per guide, so a term that hits it has already been
    judged relevant by whoever wrote the guide; a term that hits a body has
    not. Guide-level rows only: a guide's sections all carry its load_when, so
    returning them would repeat one answer five times.
    """
    match = build_match(query, stop=STOP_TRIGGER)
    con = open_db()
    if con is None:
        return 2
    if not match:
        print("id\tload_when")
        con.close()
        return 1
    sql = ("SELECT c.id, c.load_when, bm25(triggers_fts) AS score "
           "FROM triggers_fts JOIN chunks c ON c.rowid = triggers_fts.rowid "
           "WHERE triggers_fts MATCH ? AND c.section = '' AND c.guide != 'SKILL'")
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
    print("id\tload_when")
    for cid, load_when, _ in rows:
        print(f"{cid}\t{esc(load_when)}")
    return 0 if rows else 1


def retrieve(chunk_id: str) -> int:
    con = open_db()
    if con is None:
        return 2
    if "#" in chunk_id:
        row = con.execute("SELECT id, section, body FROM chunks WHERE id = ?", (chunk_id,)).fetchone()
        if not row:
            con.close()
            print(f"not found: {chunk_id}", file=sys.stderr)
            return 1
        print(f"# {row[1] or row[0]}\n\n{row[2]}")
    else:
        # A brief (domain/<name>) is a whole chunk with no sections, so try the
        # id itself before treating the argument as a guide to expand.
        exact = con.execute("SELECT section, body FROM chunks WHERE id = ? AND body != ''",
                            (chunk_id,)).fetchone()
        if exact:
            con.close()
            print(exact[1])
            return 0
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
    con = open_db()
    if con is None:
        return 2
    sql = "SELECT id, tokens, verified, summary FROM chunks WHERE section = ''"
    params: list = []
    if domain:
        sql += " AND domain = ?"
        params.append(domain)
    sql += " ORDER BY domain, guide"
    print("id\ttokens\tverified\tsummary")
    for cid, tokens, verified, summary in con.execute(sql, params):
        print(f"{cid}\t{tokens}\t{verified}\t{esc(summary)}")
    con.close()
    return 0


def export(domain: str | None) -> int:
    """The whole corpus as one flat TSV.

    This is the machine-readable artifact: a single file a model can read
    directly, and that git can still diff line by line.
    """
    con = open_db()
    if con is None:
        return 2
    sql = "SELECT id, tokens, verified, recheck_by, summary, body FROM chunks"
    params: list = []
    if domain:
        sql += " WHERE domain = ?"
        params.append(domain)
    sql += " ORDER BY domain, guide, ord"
    print("id\ttokens\tverified\trecheck_by\tsummary\tbody")
    for row in con.execute(sql, params):
        print("\t".join(esc(c) for c in row))
    con.close()
    return 0


def stale() -> int:
    con = open_db()
    if con is None:
        return 2
    today = date.today().isoformat()
    rows = con.execute(
        "SELECT id, recheck_by FROM chunks WHERE section = '' AND recheck_by != '' "
        "AND recheck_by <= ? ORDER BY recheck_by", (today,)).fetchall()
    con.close()
    print("id\trecheck_by")
    for cid, when in rows:
        print(f"{cid}\t{when}")
    return 1 if rows else 0


# --------------------------------------------------------------------------
# lint
# --------------------------------------------------------------------------

# Imperative prohibitions only: sentence-initial, or a normative MUST NOT.
# Descriptive uses ("the field is never set") are not prohibitions and would
# make the lint noisy enough to be disabled, which defeats it.
PROHIBITION = re.compile(
    r"(?:^|[.!?:]\s+)(Never|Always|Do not|Don't|Must not|Refuse|Avoid)\b"
    r"|\b(MUST NOT|Forbidden|Prohibited)\b",
    re.MULTILINE,
)

VALID_STATUS = {"rfc", "standard", "draft", "vendor", "practitioner", "opinion"}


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
    required = ("id", "summary", "load_when", "component", "verified", "recheck_by")
    checked = 0
    no_bend = 0
    no_principles = 0
    thin_principles = 0

    # The declared territory, read before the guides so a filing can be checked
    # against it in one pass.
    declared = {d.name: [c["id"] for c in read_components(d)]
                for d in SKILLS.glob("*/") if (d / "guides").is_dir()}
    filled: dict[str, set[str]] = {}

    for guide_path in sorted(SKILLS.glob("*/guides/*.md")):
        checked += 1
        where = rel(guide_path)
        meta, body = parse_frontmatter(guide_path.read_text(encoding="utf-8-sig"))
        domain = guide_path.parent.parent.name
        for key in required:
            if not meta.get(key):
                errors.append(f"{where}: missing frontmatter '{key}'")
        # A component is a filing, not a route. Naming one the domain never
        # declared means the guide covers ground the domain does not claim to
        # cover — either the filing is wrong or components.tsv is missing a row.
        comp = str(meta.get("component", "")).strip()
        if comp and declared.get(domain) and comp not in declared[domain]:
            errors.append(f"{where}: component '{comp}' is not declared in "
                          f"skills/{domain}/components.tsv")
        if comp:
            filled.setdefault(domain, set()).add(comp)
        # load_when carries two registers: the condition in the corpus's own
        # vocabulary, then the words the person actually used, in quotes. The
        # first is what a reader who knows the mechanism recognises; the second
        # is the only thing a reader who does not can match on. A guide without
        # the second is reachable only by someone who already knew the answer.
        if meta.get("load_when") and '"' not in str(meta.get("load_when")):
            errors.append(f"{where}: load_when has no quoted user utterance")
        if not meta.get("sources"):
            errors.append(f"{where}: no sources")
        tokens = count_tokens(body)
        if tokens > BUDGET:
            errors.append(f"{where}: {tokens}t exceeds budget {BUDGET}t")
        if "## How to" not in body:
            errors.append(f"{where}: no '## How to' section")
        # v3: principles are the leading edge of a component. They must be a
        # section, and there must be enough of them to explain the rules that
        # follow — one or two leaves most of the guide unaccounted for.
        pm = re.search(r"## Principles\n(.*?)(?=\n## |\Z)", body, re.S)
        if not pm:
            no_principles += 1
        else:
            n = len(re.findall(r"^\*\*[^*]+\*\*", pm.group(1), re.M))
            if n < 3:
                thin_principles += 1
        if "## Variations" not in body:
            errors.append(f"{where}: no '## Variations' section (guidance must say where it stops applying)")
        # A bend is the claim that the guide, or the standard behind it, is wrong for this case. That
        # is a different claim from a variation, and it needs evidence: the section must name a source
        # the guide already cites, or it is an opinion wearing a heading. The one-line `bends_when` is
        # counted rather than warned per guide, for the same reason the empty components are: a
        # hundred lines of warning is a warning nobody reads.
        bend = str(meta.get("bends_when", "")).strip()
        if not bend:
            no_bend += 1
        bend_body = re.search(r"## Where this bends\n(.*?)(?=\n## |\Z)", body, re.S)
        # The section is required for the same reason `## Variations` is: a guide that
        # never says where it stops being true is read as unconditional. It is checked
        # here rather than only in the vault so a new guide cannot land without one.
        if not bend_body:
            errors.append(f"{where}: no '## Where this bends' section (guidance must say where "
                          f"the standard stops being true)")
        if bend_body:
            if not bend:
                errors.append(f"{where}: '## Where this bends' with no bends_when frontmatter")
            cited = set(re.findall(r"`([a-z0-9][a-z0-9-]*)`", bend_body.group(1)))
            if not cited & {str(s) for s in (meta.get("sources") or [])}:
                errors.append(f"{where}: '## Where this bends' cites no source from its own "
                              f"sources list")
        # A backticked standards/docs path must resolve. v1 ranked every skill
        # below a document that had been deleted; this is the check for that.
        for ref in re.findall(r"`((?:standards|docs|templates)/[^`]+\.md)`", body):
            # A checkout keeps standards/ beside skills/; an installed CLI keeps
            # it beside the tool. Accept either, so the same corpus validates in
            # both layouts rather than only where it was written.
            if not any((base / ref).is_file() for base in (ROOT, SKILLS.parent)):
                errors.append(f"{where}: cites missing file '{ref}'")
        for i, line in enumerate(strip_quoted(body).splitlines(), start=1):
            for m in PROHIBITION.finditer(line):
                warnings.append(f"{where}:{i}: '{m.group(1)}' — state the technique, not the ban")

    sources = 0
    for src_path in sorted(SKILLS.glob("*/sources.tsv")):
        for s in read_tsv(src_path):
            sources += 1
            for key in ("id", "url", "status", "accessed"):
                if not s.get(key):
                    errors.append(f"{rel(src_path)}: source "
                                  f"'{s.get('id','?')}' missing '{key}'")
            if s.get("status") not in VALID_STATUS:
                errors.append(f"{rel(src_path)}: source '{s.get('id','?')}' has unknown "
                              f"status '{s.get('status')}' ({'|'.join(sorted(VALID_STATUS))})")

    # Edges are the cross-references a reader is meant to follow. A row naming a
    # guide that does not exist is a dead end, and nothing else notices it —
    # the guides still search, the links just go nowhere.
    known = {f"{g.parent.parent.name}/{meta.get('id', g.stem)}"
             for g in SKILLS.glob("*/guides/*.md")
             for meta in [parse_frontmatter(g.read_text(encoding="utf-8-sig"))[0]]}
    for edge_path in sorted(SKILLS.glob("*/edges.tsv")):
        for row in read_tsv(edge_path):
            for side in ("from", "to"):
                ref = row.get(side, "")
                if ref and ref not in known:
                    errors.append(f"{rel(edge_path)}: edge {side} '{ref}' names no guide")

    # A component with no guide is a part of the domain with no standard for the
    # outcome — the model reaching it improvises, and nothing else notices. It
    # is a warning, not an error: declaring the territory first is the point,
    # and the debt is meant to be visible while it is being paid off. Counted
    # rather than listed, because 86 lines of warning is a warning nobody reads;
    # `lucid components` prints which ones.
    undeclared = [d for d in sorted(declared) if not declared[d]]
    for domain in undeclared:
        warnings.append(f"skills/{domain}: no components.tsv — the domain's "
                        f"territory is undeclared, so a gap cannot be seen")
    total = sum(len(v) for v in declared.values())
    empty = sum(1 for d in declared for c in declared[d] if c not in filled.get(d, set()))
    if total:
        warnings.append(f"{empty} of {total} declared components have no guide "
                        f"— run `lucid components` to list them")
    if no_bend:
        warnings.append(f"{no_bend} of {checked} guides have no bends_when — the guide does not say "
                        f"where it stops being true; **Guide with no bend** in Checks/Integrity.base")
    if no_principles:
        warnings.append(f"{no_principles} of {checked} guides have no '## Principles' — the component "
                        f"states what good looks like without explaining why")
    if thin_principles:
        warnings.append(f"{thin_principles} guides have fewer than 3 principles — the rules are not "
                        f"accounted for by their reasons")

    for w in warnings:
        print(f"warn  {w}")
    for e in errors:
        print(f"error {e}")
    if not errors:
        # The counts are printed so a caller can prove the checks ran. An
        # earlier layout change left check scanning a directory that no
        # longer existed, and it reported clean for two domains.
        print(f"ok — {len(warnings)} warnings, 0 errors "
              f"({checked} guides, {sources} sources checked)")
    return 1 if errors else 0


# --------------------------------------------------------------------------

def domains() -> int:
    """One line per domain skill: the routing table, generated from the corpus.

    A hand-written router drifts from what the corpus contains. This cannot,
    because it is the corpus.
    """
    con = open_db()
    if con is None:
        return 2
    rows = con.execute(
        "SELECT domain, guide FROM chunks WHERE section = '' AND guide != 'SKILL' "
        "ORDER BY domain, ord").fetchall()
    con.close()
    by_domain: dict[str, list[str]] = {}
    for dom, guide in rows:
        by_domain.setdefault(dom, []).append(guide.replace("-", " "))
    print("domain\tguides\tcapabilities")
    for dom in sorted(by_domain):
        caps = ", ".join(by_domain[dom])
        print(f"{dom}\t{len(by_domain[dom])}\t{esc(caps)}")
    return 0 if by_domain else 1


def capabilities() -> int:
    """The router's index: what each domain can actually do.

    Emitted as markdown table rows so it can be pasted into the classifier
    without transcription. Generated from the guide ids, so a capability that
    exists is listed and one that does not cannot be.
    """
    con = open_db()
    if con is None:
        return 2
    rows = con.execute(
        "SELECT domain, guide FROM chunks "
        "WHERE section = '' AND guide != 'SKILL' "
        "ORDER BY domain, ord").fetchall()
    con.close()
    by_domain: dict[str, list[str]] = {}
    for dom, guide in rows:
        by_domain.setdefault(dom, []).append(guide.replace("-", " "))
    for dom in sorted(by_domain):
        print(f"| `{dom}` | {', '.join(by_domain[dom])} |")
    return 0


def components(domain: str | None) -> int:
    """Declared territory against what is actually written, per domain.

    The number of guides a domain should have is not a target anybody picks. It
    is the number of components the domain covers, each of which needs at least
    one guide to define what a good outcome looks like. This prints the
    difference, so a domain that is thin says which part of it is thin.

    With a domain named, one row per component. Without, one row per domain.
    """
    con = open_db()
    if con is None:
        return 2

    rows = con.execute(
        "SELECT domain, component, COUNT(*) FROM chunks "
        "WHERE section = '' AND guide != 'SKILL' GROUP BY domain, component").fetchall()
    filled: dict[str, dict[str, int]] = {}
    for dom, comp, n in rows:
        filled.setdefault(dom, {})[comp] = n

    # A component's sources are the sources its guides cite. Derived rather than
    # declared: a source serves a component because a guide in that component
    # relies on it, which cannot drift from the citations themselves.
    cited: dict[tuple[str, str], int] = {}
    for dom, comp, n in con.execute(
            "SELECT c.domain, c.component, COUNT(DISTINCT cit.source_id) FROM chunks c "
            "JOIN citations cit ON cit.chunk_id = c.id "
            "WHERE c.section = '' AND c.guide != 'SKILL' GROUP BY c.domain, c.component"):
        cited[(dom, comp)] = n
    con.close()

    declared: dict[str, list[dict]] = {}
    for domain_dir in sorted(p for p in SKILLS.glob("*/") if (p / "guides").is_dir()):
        declared[domain_dir.name] = read_components(domain_dir)

    if domain:
        if domain not in declared:
            print(f"unknown domain: {domain}", file=sys.stderr)
            return 1
        comps = declared[domain]
        if not comps:
            print(f"{domain} has no components.tsv", file=sys.stderr)
            return 1
        print("component\tguides\tsources\tcovers")
        for c in comps:
            cid = c["id"]
            print(f"{cid}\t{filled.get(domain, {}).get(cid, 0)}\t"
                  f"{cited.get((domain, cid), 0)}\t{esc(c.get('covers', ''))}")
        return 0

    print("domain\tcomponents\tcovered\tempty\tempty_components")
    total = empty_total = 0
    for dom in sorted(declared):
        comps = [c["id"] for c in declared[dom]]
        total += len(comps)
        got = filled.get(dom, {})
        # A guide filed under a component the domain never declared still counts
        # as coverage of something, but it is not coverage of the declared
        # territory — `check` reports the mismatch, this counts what is declared.
        missing = [c for c in comps if not got.get(c)]
        empty_total += len(missing)
        print(f"{dom}\t{len(comps)}\t{len(comps) - len(missing)}\t{len(missing)}\t"
              f"{esc(', '.join(missing))}")
    print(f"\t{total}\t{total - empty_total}\t{empty_total}\t", end="")
    print(f"of {total} declared components, {empty_total} have no guide")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(prog="lucid", description="Lucid Skills index and retrieval")
    sub = ap.add_subparsers(dest="cmd", required=True)

    sub.add_parser("index", help="update the index from domains/")

    p = sub.add_parser("search", help="ranked chunks as TSV")
    p.add_argument("query")
    p.add_argument("-n", "--limit", type=int, default=5)
    p.add_argument("-d", "--domain")
    p.add_argument("-c", "--component", help="narrow to one component of the domain")

    p = sub.add_parser("symptoms", help="match a situation against trigger conditions")
    p.add_argument("query")
    p.add_argument("-n", "--limit", type=int, default=5)
    p.add_argument("-d", "--domain")

    p = sub.add_parser("retrieve", help="print a guide or section")
    p.add_argument("id")

    p = sub.add_parser("list", help="guide inventory as TSV")
    p.add_argument("domain", nargs="?")

    p = sub.add_parser("export", help="the whole corpus as one TSV")
    p.add_argument("domain", nargs="?")

    sub.add_parser("check", help="lint the corpus")
    sub.add_parser("stale", help="guides past their recheck date")
    sub.add_parser("domains", help="routing table: one line per domain")
    sub.add_parser("capabilities", help="router index: capabilities per domain")

    p = sub.add_parser("components", help="declared territory vs guides written")
    p.add_argument("domain", nargs="?")

    args = ap.parse_args()
    if args.cmd == "index":
        return build_index()
    if args.cmd == "search":
        return search(args.query, args.limit, args.domain, args.component)
    if args.cmd == "symptoms":
        return symptoms(args.query, args.limit, args.domain)
    if args.cmd == "retrieve":
        return retrieve(args.id)
    if args.cmd == "list":
        return list_guides(args.domain)
    if args.cmd == "export":
        return export(args.domain)
    if args.cmd == "check":
        return check()
    if args.cmd == "stale":
        return stale()
    if args.cmd == "domains":
        return domains()
    if args.cmd == "capabilities":
        return capabilities()
    if args.cmd == "components":
        return components(args.domain)
    return 2


if __name__ == "__main__":
    sys.exit(main())
