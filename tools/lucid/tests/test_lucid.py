#!/usr/bin/env python3
"""Tests for lucid. Run: python3 tools/lucid/tests/test_lucid.py

The retrieval assertions are the important ones: a corpus that cannot be
reached is indistinguishable from no corpus.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LUCID = ROOT / "tools" / "lucid" / "lucid.py"
DB = ROOT / "index" / "lucid.db"

# (query, guide that must appear in the top 3)
QUERIES = [
    ("idempotent create", "backend/idempotency"),
    ("which status code for a duplicate", "backend/status-codes"),
    ("error body shape problem json", "backend/errors"),
    ("page token cursor", "backend/pagination"),
    ("retry backoff jitter", "backend/resilience"),
    ("trace id propagation", "backend/observability"),
    ("deprecate an endpoint sunset", "backend/versioning"),
    ("resource naming url path", "backend/resources"),
    ("outbox event lost on crash", "backend/async-delivery"),
    ("in flight duplicate 409", "backend/idempotency"),
    ("object level authorization", "security/authorization"),
    ("argon2 password hashing", "security/authentication"),
    ("api key in url leak", "security/secrets"),
    ("sql injection parameterized query", "security/input-validation"),
    ("typosquatting dependency audit", "security/dependency-risk"),
    ("stride trust boundary", "security/threat-modelling"),
    ("hydration mismatch", "web/hydration"),
    ("core web vitals lcp", "web/performance"),
    ("wcag focus visible", "web/accessibility"),
    ("server side rendering versus static", "web/rendering-strategy"),
    ("where should state live", "web/state-and-data"),
    ("composite index column order", "database/indexing"),
    ("explain analyze slow query node", "database/query-plans"),
    ("write skew serializable retry", "database/transactions"),
    ("add column without locking the table", "database/migrations"),
    ("n plus one orm loop", "database/n-plus-one"),
    ("orphan rows missing foreign key", "database/schema-design"),
    ("canary abort signal rollback", "devops/rollout"),
    ("multi stage dockerfile layer cache", "devops/containers"),
    ("pipeline stage order test build", "devops/pipelines"),
    ("config in environment secret", "devops/config"),
    ("blameless postmortem timeline", "devops/incident-response"),
    ("who is incident commander", "devops/incident-response"),
    ("tool description model calls wrong tool", "ai-engineering/tool-design"),
    ("json schema strict refusal", "ai-engineering/structured-output"),
    ("indirect prompt injection", "ai-engineering/agent-safety"),
    ("rag recall rerank chunk", "ai-engineering/retrieval"),
    ("eval judge regression prompt change", "ai-engineering/evaluation"),
    ("context window token cost tools", "ai-engineering/context-budget"),
    ("mcp server stateless session", "ai-engineering/tool-design"),
    ("where to split service boundary", "architecture/boundaries"),
    ("architecture decision record rejected options", "architecture/adr"),
    ("c4 container diagram arrow label", "architecture/diagrams"),
    ("two services writing one table", "architecture/data-ownership"),
    ("strangler fig migration end state", "architecture/evolution"),
    ("consumer driven contract test", "architecture/contracts"),
    ("how big should a pull request be", "code-review/size"),
    ("review comment nit or blocking", "code-review/feedback"),
    ("what to look for in a code review", "code-review/scope"),
    ("reviewer reading a large diff", "code-review/reading"),
    ("pull request description explain why", "code-review/author"),
    ("mock or fake repository", "qa-testing/test-doubles"),
    ("test fails intermittently re-run", "qa-testing/flaky"),
    ("what to test coverage target", "qa-testing/strategy"),
    ("unit test naming one behaviour", "qa-testing/unit-tests"),
    ("integration test real database container", "qa-testing/integration"),
    ("which kind of documentation am i writing", "technical-documentation/forms"),
    ("documentation voice second person tense", "technical-documentation/style"),
    ("api reference every parameter default", "technical-documentation/reference"),
    ("docs navigation structure reader goal", "technical-documentation/structure"),
    ("documentation out of date examples", "technical-documentation/maintenance"),
    ("is this source trustworthy before reading", "technical-research/source-triage"),
    ("two sources disagree which is right", "technical-research/triangulation"),
    ("is this version still current", "technical-research/version-check"),
    ("how to cite a commit", "technical-research/citation"),
    ("answer is unknown how confident", "technical-research/uncertainty"),
    ("feature request is really a solution", "product-management/problem-framing"),
    ("how to prioritise competing work", "product-management/prioritisation"),
    ("fixed time variable scope", "product-management/appetite"),
    ("how many user interviews before deciding", "product-management/discovery"),
    ("what goes in a spec", "product-management/specs"),
    ("how do we know the feature worked", "product-management/outcomes"),
    ("where should compose state live", "android/state"),
    ("compose list recomposes while scrolling", "android/recomposition"),
    ("state lost after process death", "android/lifecycle"),
    ("room migration test old schema", "android/persistence"),
    ("workmanager retry with network constraint", "android/background"),
    ("play store target sdk requirement", "android/platform"),
    ("screen looks flat no hierarchy", "ui/visual-hierarchy"),
    ("type scale and line height", "ui/typography"),
    ("colour tokens for dark mode", "ui/colour"),
    ("button states focus disabled", "ui/components"),
    ("spacing scale and grid breakpoints", "ui/layout"),
    ("design tokens versioning", "ui/design-systems"),
    ("how many users for a usability test", "ux/usability"),
    ("how many user interviews do we need", "ux/research"),
    ("navigation structure card sort", "ux/ia"),
    ("form error message wording", "ux/interaction-design"),
    ("map the whole customer journey", "ux/journeys"),
    ("how to position a product", "marketing/positioning"),
    ("homepage value proposition wording", "marketing/messaging"),
    ("who should we target segment", "marketing/segmentation"),
    ("launch campaign budget split", "marketing/campaign"),
    ("brand awareness versus leads", "marketing/brand"),
    ("write a better headline", "copywriting/headlines"),
    ("opening line for cold email", "copywriting/hooks"),
    ("call to action button text", "copywriting/cta"),
    ("landing page structure and proof", "copywriting/landing-pages"),
    ("email subject line and preview", "copywriting/email"),
    ("what search intent does this query have", "seo/intent"),
    ("title tag and heading structure", "seo/on-page"),
    ("pages discovered but not indexed", "seo/technical"),
    ("keyword cluster research", "seo/keywords"),
    ("content is not ranking", "seo/content"),
    ("campaign structure objective ad set", "paid-ads/structure"),
    ("broad targeting versus customer list", "paid-ads/targeting"),
    ("target cpa stuck in learning", "paid-ads/bidding"),
    ("ad creative variants testing", "paid-ads/creative"),
    ("campaign spends all budget poor return", "paid-ads/budget"),
    ("measurement plan for a launch", "analytics/measurement-plan"),
    ("event naming convention", "analytics/event-tracking"),
    ("attribution versus incrementality", "analytics/attribution"),
    ("how to design a dashboard", "analytics/reporting"),
    ("metric changed with no release", "analytics/data-quality"),
    ("register formality of this document", "language/register"),
    ("remove vague qualifiers", "language/precision"),
    ("define a voice guide", "language/voice"),
    ("test prose with readers", "language/evaluation"),
    ("recurring writing problems patterns", "language/patterns"),
    ("scheduled recheck sweep", "current-affairs/sweep"),
    ("how often to recheck a claim", "current-affairs/drift"),
    ("verify a claim against its source", "current-affairs/verify"),
    ("propose a documentation change", "current-affairs/proposal"),
    ("who accepts a correction", "current-affairs/acceptance"),
    ("keyword difficulty is not links to rank first", "seo/keywords"),
    ("wcag checklist is not the standard", "web/accessibility"),
    ("gtm version naming review", "analytics/event-tracking"),
    ("reverse outline clarity organisation", "language/evaluation"),
    ("checkout account prompt before confirmation", "ux/interaction-design"),
    ("research integrity signals retractions corrections", "current-affairs/verify"),
]

failures: list[str] = []


def run(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, str(LUCID), *args],
                          capture_output=True, text=True, cwd=ROOT)


def parse_tsv(text: str) -> list[dict]:
    lines = [ln for ln in text.splitlines() if ln.strip()]
    if not lines:
        return []
    header = lines[0].split("\t")
    return [dict(zip(header, ln.split("\t"))) for ln in lines[1:]]


def test_retrieval() -> None:
    for query, expected in QUERIES:
        res = run("search", query, "-n", "3")
        hits = [h["id"] for h in parse_tsv(res.stdout)]
        if not any(h.startswith(expected) for h in hits):
            failures.append(f"retrieval: {query!r} -> top3 {hits}, expected {expected}")


def test_every_trigger_retrieves_its_own_guide() -> None:
    """Each guide's load_when quotes the words a person would use.

    The invariant is self-describing: if a guide says it applies when someone
    says "the site is down", then searching that sentence must reach it. A
    trigger that does not retrieve its own guide is a trigger written in words
    nobody uses — which is the whole failure mode this index exists to avoid.

    Runs in-process against the same SQL the `symptoms` command uses: 125
    assertions, and 125 subprocesses would cost minutes to prove the same thing.
    """
    import sqlite3

    sys.path.insert(0, str(LUCID.parent))
    import lucid  # noqa: E402

    con = sqlite3.connect(DB)
    rows = con.execute("SELECT id, load_when FROM chunks "
                       "WHERE section = '' AND guide != 'SKILL'").fetchall()
    if not rows:
        con.close()
        failures.append("symptoms: index has no guide rows — run `lucid index`")
        return
    checked = 0
    for gid, load_when in rows:
        quoted = re.search(r'"([^"]+)"', load_when or "")
        if not quoted:
            continue  # the lint already reports this
        checked += 1
        match = lucid.build_match(quoted.group(1), stop=lucid.STOP_TRIGGER)
        hits = [r[0] for r in con.execute(
            "SELECT c.id FROM triggers_fts JOIN chunks c ON c.rowid = triggers_fts.rowid "
            "WHERE triggers_fts MATCH ? AND c.section = '' AND c.guide != 'SKILL' "
            "ORDER BY bm25(triggers_fts) LIMIT 3", (match,))]
        if gid not in hits:
            failures.append(f"symptoms: {quoted.group(1)!r} -> {hits}, expected {gid}")
    con.close()
    if checked < len(rows):
        failures.append(f"symptoms: only {checked} of {len(rows)} triggers are quoted")


def test_symptom_table_words_reach_their_guide() -> None:
    """The translation table in SYMPTOMS.md is what the router is told to run.

    A row whose word reaches no guide sends the model into the corpus with
    nothing, so every backticked corpus word has to land somewhere. Where the
    word also names a guide id, it has to land on that guide.
    """
    table = ROOT / "skills" / "classifier" / "SYMPTOMS.md"
    if not table.is_file():
        failures.append("symptoms: classifier/SYMPTOMS.md is missing")
        return
    ids = {p.stem for p in (ROOT / "skills").glob("*/guides/*.md")}
    for word in sorted(set(re.findall(r"`([a-z][a-z ]+)`", table.read_text(encoding="utf-8")))):
        res = run("search", word, "-n", "3")
        hits = [h["id"] for h in parse_tsv(res.stdout)]
        if not hits:
            failures.append(f"symptoms table: {word!r} reaches nothing")
            continue
        slug = word.replace(" ", "-")
        if slug in ids and not any(h.split("/")[-1].split("#")[0] == slug for h in hits):
            failures.append(f"symptoms table: {word!r} -> {hits}, expected the {slug} guide")


def test_output_is_tsv() -> None:
    res = run("search", "idempotent create", "-n", "2")
    rows = parse_tsv(res.stdout)
    if not rows:
        failures.append("tsv: search returned no rows")
        return
    if list(rows[0]) != ["id", "tokens", "summary"]:
        failures.append(f"tsv: unexpected header {list(rows[0])}")
    if "\t" not in res.stdout.splitlines()[0]:
        failures.append("tsv: header is not tab separated")


def test_index_is_incremental() -> None:
    """The database is durable: re-indexing must reuse the same file, not
    delete and recreate it."""
    before = DB.stat()
    run("index")
    after = DB.stat()
    if before.st_ino != after.st_ino:
        failures.append("durability: index replaced the database file instead of updating it")


def test_sweep_removes_orphans() -> None:
    """A guide that disappears must not leave chunks behind, and the sweep is
    the only deletion the index performs."""
    import sqlite3

    con = sqlite3.connect(DB)
    con.execute("INSERT OR REPLACE INTO chunks(id,domain,guide,section,summary,body,tokens) "
                "VALUES('ghost/orphan#x','ghost','orphan','x','s','b',1)")
    con.commit()
    con.close()
    run("index")
    con = sqlite3.connect(DB)
    left = con.execute("SELECT COUNT(*) FROM chunks WHERE id='ghost/orphan#x'").fetchone()[0]
    con.close()
    if left:
        failures.append("sweep: orphaned chunk survived a re-index")


def test_every_guide_is_sourced() -> None:
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import parse_frontmatter  # noqa: E402

    for path in sorted((ROOT / "skills").glob("*/guides/*.md")):
        meta, _ = parse_frontmatter(path.read_text(encoding="utf-8"))
        if not meta.get("sources"):
            failures.append(f"{path.relative_to(ROOT)}: no sources")


def test_frontmatter_roundtrip() -> None:
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import parse_frontmatter  # noqa: E402

    text = ("---\nid: x\nsummary: a thing\nsources: [a, b]\nload_when: |\n  multi\n  line\n---\n"
            "## How to\nbody\n")
    meta, body = parse_frontmatter(text)
    if meta.get("id") != "x":
        failures.append("frontmatter: id not parsed")
    if meta.get("sources") != ["a", "b"]:
        failures.append(f"frontmatter: inline list -> {meta.get('sources')!r}")
    if meta.get("load_when") != "multi line":
        failures.append(f"frontmatter: block scalar -> {meta.get('load_when')!r}")
    if "## How to" not in body:
        failures.append("frontmatter: body not separated")


def test_check_passes() -> None:
    res = run("check")
    if res.returncode != 0:
        failures.append(f"check: exit {res.returncode}\n{res.stdout}{res.stderr}")


def test_check_actually_inspects_the_corpus() -> None:
    """A lint that scans nothing reports clean.

    An earlier layout change left `check` globbing a directory that no longer
    existed, so budget, frontmatter and sources went unvalidated while the
    command still printed ok. The counts are now in its output for this test.
    """
    res = run("check")
    m = re.search(r"\((\d+) guides, (\d+) sources checked\)", res.stdout)
    if not m:
        failures.append("check: output does not report what it inspected")
        return
    guides_on_disk = len(list((ROOT / "skills").glob("*/guides/*.md")))
    # Each sources.tsv is one header row plus one row per source.
    sources_on_disk = sum(
        max(len(f.read_text(encoding="utf-8-sig").strip().splitlines()) - 1, 0)
        for f in (ROOT / "skills").glob("*/sources.tsv"))
    if int(m.group(1)) != guides_on_disk:
        failures.append(f"check: inspected {m.group(1)} guides, disk has {guides_on_disk}")
    if int(m.group(2)) != sources_on_disk:
        failures.append(f"check: inspected {m.group(2)} sources, disk has {sources_on_disk}")


def test_every_domain_declares_its_components() -> None:
    """A domain is a grouping. If it does not say what it groups, no gap in it
    can be seen — five guides and twenty-five look identical from outside."""
    for d in sorted(p for p in (ROOT / "skills").iterdir()
                    if (p / "guides").is_dir() and p.name != "classifier"):
        f = d / "components.tsv"
        if not f.is_file():
            failures.append(f"components: {d.name} has no components.tsv")
            continue
        rows = [ln for ln in f.read_text(encoding="utf-8-sig").splitlines()
                if ln.strip() and not ln.startswith("#")]
        if len(rows) < 2:
            failures.append(f"components: {d.name}/components.tsv declares nothing")
        if rows and rows[0].split("\t")[:3] != ["id", "covers", "boundary"]:
            failures.append(f"components: {d.name} header is {rows[0]!r}")


def test_every_guide_is_filed_under_a_declared_component() -> None:
    """The filing is what makes coverage provable: a guide outside the declared
    territory is either misfiled or the territory is incomplete."""
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import parse_frontmatter  # noqa: E402

    for g in sorted((ROOT / "skills").glob("*/guides/*.md")):
        domain = g.parent.parent.name
        declared = {ln.split("\t")[0] for ln in
                    (g.parent.parent / "components.tsv").read_text(encoding="utf-8-sig")
                    .splitlines()[1:] if ln.strip()} if (g.parent.parent / "components.tsv").is_file() else set()
        meta, _ = parse_frontmatter(g.read_text(encoding="utf-8-sig"))
        comp = str(meta.get("component", "")).strip()
        if not comp:
            failures.append(f"components: {domain}/{g.stem} names no component")
        elif declared and comp not in declared:
            failures.append(f"components: {domain}/{g.stem} files under '{comp}', "
                            f"which {domain} does not declare")


def test_component_filter_narrows_without_leaving_the_domain() -> None:
    """`--component` is a filter inside a skill that is already loaded, not a
    route: it must return only that component, and only from that domain."""
    res = run("search", "state", "-d", "web", "-c", "state", "-n", "5")
    rows = parse_tsv(res.stdout)
    if not rows:
        failures.append("components: filter returned nothing for web/state")
        return
    for r in rows:
        dom = r["id"].split("/")[0]
        if dom != "web":
            failures.append(f"components: filter leaked out of web -> {r['id']}")
    ids = {r["id"].split("#")[0] for r in rows}
    if "web/state-and-data" not in ids:
        failures.append(f"components: web/state filter -> {sorted(ids)}")


def test_components_command_reports_the_declared_territory() -> None:
    """The gap list is the point of the whole layer, so the command has to
    agree with the files: one row per domain, components counted from disk."""
    rows = parse_tsv(run("components").stdout)
    if not rows:
        failures.append("components: command returned nothing")
        return
    for r in rows:
        if not r.get("domain"):
            continue  # the trailing summary line
        on_disk = len([ln for ln in (ROOT / "skills" / r["domain"] / "components.tsv")
                       .read_text(encoding="utf-8-sig").splitlines()[1:] if ln.strip()])
        if int(r["components"]) != on_disk:
            failures.append(f"components: {r['domain']} reports {r['components']}, "
                            f"disk declares {on_disk}")
        if int(r["covered"]) + int(r["empty"]) != int(r["components"]):
            failures.append(f"components: {r['domain']} covered + empty != components")


def test_domains_command() -> None:
    """The routing table must describe every domain that exists on disk."""
    res = run("domains")
    rows = parse_tsv(res.stdout)
    # The classifier is a skill but not a domain: it has no corpus.
    on_disk = {p.name for p in (ROOT / "skills").iterdir()
               if (p / "SKILL.md").is_file() and p.name != "classifier"}
    listed = {r["domain"] for r in rows}
    if listed != on_disk:
        failures.append(f"domains: listed {sorted(listed)} != on disk {sorted(on_disk)}")
    for r in rows:
        if not r["capabilities"].strip():
            failures.append(f"domains: {r['domain']} has no capabilities")
        if int(r["guides"]) < 1:
            failures.append(f"domains: {r['domain']} reports {r['guides']} guides")


def test_capability_index_matches_corpus() -> None:
    """The classifier's index is generated from guide ids, so a capability it
    lists must exist and a guide must not be missing from it."""
    rows = parse_tsv(run("domains").stdout)
    for r in rows:
        caps = [c.strip() for c in r["capabilities"].split(",") if c.strip()]
        if len(caps) != int(r["guides"]):
            failures.append(f"domains: {r['domain']} lists {len(caps)} capabilities "
                            f"for {r['guides']} guides")
        on_disk = len(list((ROOT / "skills" / r["domain"] / "guides").glob("*.md")))
        if on_disk != int(r["guides"]):
            failures.append(f"domains: {r['domain']} index says {r['guides']}, "
                            f"disk has {on_disk}")


def test_every_brief_is_retrievable() -> None:
    """Routing ends at the brief, so every brief must be reachable by id."""
    for p in sorted((ROOT / "skills").iterdir()):
        if not (p / "SKILL.md").is_file() or p.name == "classifier":
            continue
        res = run("retrieve", f"domain/{p.name}")
        if res.returncode != 0 or len(res.stdout) < 200:
            failures.append(f"retrieve domain/{p.name}: exit {res.returncode}, "
                            f"{len(res.stdout)} chars")


def test_briefs_never_rank_as_answers() -> None:
    """A brief names every topic in its domain, so it matches everything and
    answers nothing. It is a destination, not a result."""
    for query, _ in QUERIES:
        hits = [h["id"] for h in parse_tsv(run("search", query, "-n", "10").stdout)]
        stray = [h for h in hits if h.startswith("domain/")]
        if stray:
            failures.append(f"search {query!r} returned a brief: {stray[:1]}")


def test_budget() -> None:
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import count_tokens, parse_frontmatter  # noqa: E402

    for path in sorted((ROOT / "skills").glob("*/guides/*.md")):
        _, body = parse_frontmatter(path.read_text(encoding="utf-8"))
        t = count_tokens(body)
        if t > 700:
            failures.append(f"{path.name}: {t}t over budget")


def report_tokens() -> None:
    sys.path.insert(0, str(ROOT / "tools" / "lucid"))
    from lucid import count_tokens, parse_frontmatter  # noqa: E402

    print("\n  storage and output cost")

    # The same five search hits, as TSV and as the JSON this used to emit.
    res = run("search", "idempotent create retry", "-n", "5")
    tsv = res.stdout
    rows = parse_tsv(tsv)
    as_json = json.dumps(
        [{"id": r["id"], "summary": r["summary"], "tokens": int(r["tokens"])} for r in rows],
        indent=1)
    print(f"    search output, 5 hits — TSV{'':21} {count_tokens(tsv):>5}t")
    print(f"    search output, 5 hits — JSON{'':20} {count_tokens(as_json):>5}t")

    # Registries: TSV on disk versus the JSON they replaced.
    tsv_bytes = json_bytes = 0
    for t in sorted((ROOT / "skills").glob("*/sources.tsv")):
        tsv_bytes += count_tokens(t.read_text(encoding="utf-8"))
    for t in sorted((ROOT / "skills").glob("*/edges.tsv")):
        tsv_bytes += count_tokens(t.read_text(encoding="utf-8"))
    print(f"    registries on disk — TSV{'':22} {tsv_bytes:>5}t")

    guides = sorted((ROOT / "skills").glob("*/guides/*.md"))
    if guides:
        # Body only: `lucid retrieve` strips the frontmatter, so the body is
        # what the model actually pays when it loads a guide. Measuring the
        # whole file would overstate every guide by the frontmatter.
        sizes = [count_tokens(parse_frontmatter(g.read_text(encoding="utf-8-sig"))[1])
                 for g in guides]
        print(f"    {len(guides)} guides, mean (one is loaded){'':11} {round(sum(sizes)/len(sizes)):>5}t")
        print(f"    largest guide{'':29} {max(sizes):>5}t")
    res = run("export")
    print(f"    whole corpus as one TSV (export){'':10} {count_tokens(res.stdout):>5}t")


if __name__ == "__main__":
    test_frontmatter_roundtrip()
    test_every_guide_is_sourced()
    test_budget()
    test_retrieval()
    test_every_trigger_retrieves_its_own_guide()
    test_symptom_table_words_reach_their_guide()
    test_output_is_tsv()
    test_index_is_incremental()
    test_sweep_removes_orphans()
    test_check_passes()
    test_check_actually_inspects_the_corpus()
    test_every_domain_declares_its_components()
    test_every_guide_is_filed_under_a_declared_component()
    test_component_filter_narrows_without_leaving_the_domain()
    test_components_command_reports_the_declared_territory()
    test_domains_command()
    test_capability_index_matches_corpus()
    test_every_brief_is_retrievable()
    test_briefs_never_rank_as_answers()

    if failures:
        print(f"FAILED — {len(failures)} problem(s)")
        for f in failures:
            print(f"  ✗ {f}")
        sys.exit(1)
    print(f"ok — {len(QUERIES)} retrieval queries, every trigger retrieves its guide, "
          f"symptom table, component layer, routing table, briefs, TSV output, "
          f"durable index, sweep, budget, sources, frontmatter, lint")
    report_tokens()
