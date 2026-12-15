#!/usr/bin/env python3
"""Gate v2: fail-closed validation of the Lucid JSONL store (PLAN.md §6.1, FORMAT.md §6).

Usage:
    python3 plan/format/gate.py [--store corpus] [--domain cli] [--json]

Checks, per domain (any error fails the gate, exit 1):
    store     files exist, JSON parses, meta fields present
    laws      3-8 per component; id = <domain>.<component>.<name>; law <= 160 chars and
              declarative; why/do/break present; src resolves; law line <= 140 tokens
    guides    id = <component>/<slug>; when 2-4; do 3-7 steps <= 30 words; pitfalls 3-8;
              verify 3-8; >= 1 code block; sources resolve; payload <= 1600 tokens
    coverage  every component has >= 1 guide; every law is served by >= 1 existing guide;
              law.guides and guide.principles agree in both directions
    sources   url + quotes with locators; no duplicate quotes; kind is not a publisher stub;
              source line <= 120 tokens
    skill     description carries MANDATORY + Trigger immediately for + DO NOT trigger for;
              SKILL body <= 450 tokens

Principles resolve domain-wide (a guide may apply laws owned by another component of the
same domain); the law's own `guides` list must name the guide back.
"""
import argparse
import datetime
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import compile as compiler  # noqa: E402  (same directory)

DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
IMPERATIVE_RE = re.compile(
    r"^(use|always|never|avoid|prefer|consider|don't|do not|make sure|remember to|try to|ensure that)\b",
    re.IGNORECASE,
)
SLUG_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
KINDS = {"standard", "practitioner"}
DATE_MIN = datetime.date(2026, 1, 1)


def kebab(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")


def nonempty_str(v):
    return isinstance(v, str) and bool(v.strip())


def check_date(errs, where, value):
    if not isinstance(value, str) or not DATE_RE.match(value):
        errs.append(f"{where}: updated must be YYYY-MM-DD, got {value!r}")
        return
    try:
        d = datetime.date.fromisoformat(value)
    except ValueError:
        errs.append(f"{where}: updated is not a real date: {value!r}")
        return
    if d < DATE_MIN:
        errs.append(f"{where}: updated {value} predates the corpus (stale?)")


def gate_domain(store, domain):
    errs, warns = [], []
    d = os.path.join(store, domain)
    files = {n: os.path.join(d, n) for n in ("meta.json", "components.jsonl", "laws.jsonl", "guides.jsonl", "sources.jsonl")}
    for n, p in files.items():
        if not os.path.isfile(p):
            errs.append(f"{domain}: missing {n}")
    if errs:
        return errs, warns, None
    try:
        meta = json.load(open(files["meta.json"], encoding="utf-8"))
        components = compiler.load_jsonl(files["components.jsonl"])
        laws = compiler.load_jsonl(files["laws.jsonl"])
        guides = compiler.load_jsonl(files["guides.jsonl"])
        sources = compiler.load_jsonl(files["sources.jsonl"])
    except Exception as e:  # noqa: BLE001 - malformed JSON is a gate failure
        return [f"{domain}: store does not parse: {e}"], warns, None

    # ---- meta / SKILL contract
    for k in ("name", "description", "preamble", "updated"):
        if not nonempty_str(meta.get(k)):
            errs.append(f"{domain}: meta.{k} missing or empty")
    if meta.get("name") != domain:
        errs.append(f"{domain}: meta.name {meta.get('name')!r} does not match directory")
    desc = meta.get("description", "")
    for marker in ("MANDATORY", "Trigger immediately for:", "DO NOT trigger for:"):
        if marker not in desc:
            errs.append(f"{domain}: description missing {marker!r}")
    check_date(errs, f"{domain}: meta", meta.get("updated"))

    # ---- compiler-level validation (references) + token budgets
    c_errs, c_warns, guide_ids = compiler.validate(meta, components, laws, guides, sources)
    c_errs = c_errs + compiler.check_budgets(meta, components, laws, guides, sources)
    errs += [f"{domain}: {e}" for e in c_errs]
    warns += [f"{domain}: {w}" for w in c_warns]

    # ---- components
    comp_ids = []
    for c in components:
        cid = c.get("id")
        if not nonempty_str(cid):
            errs.append(f"{domain}: component without id")
            continue
        if cid in comp_ids:
            errs.append(f"{domain}: duplicate component {cid}")
        comp_ids.append(cid)
        cl = c.get("laws")
        if not isinstance(cl, list) or not cl:
            errs.append(f"{domain}/{cid}: laws list missing")
            continue
        if not (3 <= len(cl) <= 8):
            errs.append(f"{domain}/{cid}: {len(cl)} laws (must be 3-8)")
        if len(set(cl)) != len(cl):
            errs.append(f"{domain}/{cid}: duplicate law names in component")

    # ---- sources
    src_ids = []
    for s in sources:
        sid = s.get("id", "?")
        if not nonempty_str(s.get("id")):
            errs.append(f"{domain}: source without id")
            continue
        if sid in src_ids:
            errs.append(f"{domain}: duplicate source id {sid}")
        src_ids.append(sid)
        kind = s.get("kind")
        if kind not in KINDS:
            errs.append(f"{domain}/{sid}: kind {kind!r} not in {sorted(KINDS)}")
        if s.get("level") == "publisher" or kind == "publisher":
            errs.append(f"{domain}/{sid}: publisher stub (hard failure)")
        if not (nonempty_str(s.get("url")) and s["url"].startswith("http")):
            errs.append(f"{domain}/{sid}: url missing or not http(s)")
        if not nonempty_str(s.get("title")):
            errs.append(f"{domain}/{sid}: title missing")
        quotes = s.get("quotes")
        if not isinstance(quotes, list) or not quotes:
            errs.append(f"{domain}/{sid}: no locator quotes")
            continue
        seen = set()
        for i, q in enumerate(quotes):
            if not (isinstance(q, list) and len(q) == 2 and nonempty_str(q[0]) and nonempty_str(q[1])):
                errs.append(f"{domain}/{sid}: quote[{i}] must be [text, locator]")
                continue
            if q[0] in seen:
                errs.append(f"{domain}/{sid}: duplicate quote text {q[0][:50]!r}")
            seen.add(q[0])

    # ---- laws
    law_by_name = {}
    seen_law_ids = set()
    for l in laws:
        lid = l.get("id", "?")
        comp = l.get("component")
        name = l.get("name")
        where = f"{domain}/{lid}"
        if lid in seen_law_ids:
            errs.append(f"{where}: duplicate law id")
        seen_law_ids.add(lid)
        if comp not in comp_ids:
            errs.append(f"{where}: component {comp!r} not in components.jsonl")
        if not nonempty_str(name):
            errs.append(f"{where}: name missing")
            continue
        if comp in comp_ids:
            want = f"{domain}.{kebab(comp)}.{kebab(name)}"
            if lid != want:
                errs.append(f"{where}: id should be {want}")
            if name in law_by_name.get(comp, {}):
                errs.append(f"{where}: duplicate law name {name!r} inside {comp}")
        law_by_name.setdefault(comp, {})[name] = l
        for k in ("law", "why", "do", "break"):
            if not nonempty_str(l.get(k)):
                errs.append(f"{where}: {k} missing or empty")
        law_text = l.get("law", "")
        if len(law_text) > 160:
            errs.append(f"{where}: law is {len(law_text)} chars (> 160)")
        if IMPERATIVE_RE.match(law_text):
            errs.append(f"{where}: law reads as an imperative tip, not a declarative invariant")
        src = l.get("src")
        if not isinstance(src, list) or not src:
            errs.append(f"{where}: src missing (law must be grounded)")
        else:
            for s in src:
                if s not in src_ids:
                    errs.append(f"{where}: src {s!r} does not resolve")
        gs = l.get("guides")
        if not isinstance(gs, list) or not gs:
            errs.append(f"{where}: guides missing (law must be served by >= 1 guide)")
        else:
            for gid in gs:
                if gid not in guide_ids:
                    errs.append(f"{where}: guide {gid!r} does not exist (planned guides fail the gate)")

    # component law lists must match law records 1:1
    for c in components:
        cid = c.get("id")
        listed = list(c.get("laws") or [])
        recorded = law_by_name.get(cid, {})
        for n in listed:
            if n not in recorded:
                errs.append(f"{domain}/{cid}: component lists law {n!r} with no record")
        for n in recorded:
            if n not in listed:
                errs.append(f"{domain}/{cid}: law record {n!r} missing from components.jsonl")

    # ---- guides
    guide_by_id = {}
    law_names = {l.get("name") for l in laws}
    for g in guides:
        gid = g.get("id", "?")
        comp = g.get("component")
        where = f"{domain}/{gid}"
        if gid in guide_by_id:
            errs.append(f"{where}: duplicate guide id")
        guide_by_id[gid] = g
        if comp not in comp_ids:
            errs.append(f"{where}: component {comp!r} not in components.jsonl")
        elif not (gid.startswith(kebab(comp) + "/") and SLUG_RE.match(gid.split("/", 1)[1] or "")):
            errs.append(f"{where}: guide id must be <component-slug>/<slug> ({kebab(comp)}/<slug>)")
        for k in ("title", "description"):
            if not nonempty_str(g.get(k)):
                errs.append(f"{where}: {k} missing or empty")
        check_date(errs, where, g.get("updated"))
        pr = g.get("principles")
        if not isinstance(pr, list) or not pr:
            errs.append(f"{where}: principles missing (guide must cite >= 1 law)")
            pr = []
        if len(set(pr)) != len(pr):
            errs.append(f"{where}: duplicate principle names")
        for p in pr:
            if p not in law_names:
                errs.append(f"{where}: principle {p!r} has no law record in {domain}")
                continue
            owners = [l for l in laws if l.get("name") == p]
            if not any(gid in (l.get("guides") or []) for l in owners):
                errs.append(f"{where}: cites {p!r} but that law's guides list does not name this guide")
        when = g.get("when")
        if not isinstance(when, list) or not (2 <= len(when) <= 4) or not all(nonempty_str(x) for x in when):
            errs.append(f"{where}: when must hold 2-4 non-empty triggers")
        steps = g.get("do")
        if not isinstance(steps, list) or not (3 <= len(steps) <= 7) or not all(nonempty_str(x) for x in steps):
            errs.append(f"{where}: do must hold 3-7 non-empty steps")
        else:
            for i, st in enumerate(steps, 1):
                if len(st.split()) > 30:
                    errs.append(f"{where}: step {i} is {len(st.split())} words (> 30)")
        code = g.get("code")
        if not isinstance(code, list) or not code:
            errs.append(f"{where}: no code/artifact block (G2)")
        else:
            for i, blk in enumerate(code):
                if not (isinstance(blk, list) and len(blk) == 2 and nonempty_str(blk[0]) and nonempty_str(blk[1])):
                    errs.append(f"{where}: code[{i}] must be [lang, source]")
        pitfalls = g.get("pitfalls")
        if not isinstance(pitfalls, list) or not (3 <= len(pitfalls) <= 8) or not all(nonempty_str(x) for x in pitfalls):
            errs.append(f"{where}: pitfalls must hold 3-8 non-empty items")
        verify = g.get("verify")
        if not isinstance(verify, list) or not (3 <= len(verify) <= 8) or not all(nonempty_str(x) for x in verify):
            errs.append(f"{where}: verify must hold 3-8 non-empty items")
        gs = g.get("sources")
        if not isinstance(gs, list) or not gs:
            errs.append(f"{where}: sources missing")
        else:
            for s in gs:
                if s not in src_ids:
                    errs.append(f"{where}: source {s!r} does not resolve")
        try:
            compiler.compile_guide(domain, g)
        except Exception as e:  # noqa: BLE001
            errs.append(f"{where}: does not compile: {e}")

    # ---- coverage
    for cid in comp_ids:
        if not any(g.get("component") == cid for g in guides):
            errs.append(f"{domain}/{cid}: component has no guide")
    for l in laws:
        lid = l.get("id", "?")
        gs = l.get("guides") or []
        if not any(gid in guide_by_id for gid in gs):
            errs.append(f"{domain}/{lid}: law is not served by any existing guide")

    # ---- payload budgets (measured here for the report; errors come from check_budgets)
    skill = compiler.compile_skill(meta, components, guides, guide_ids)
    parts = skill.split("---\n", 2)
    body = parts[2] if len(parts) == 3 else skill
    body_tok = compiler.tok(body)
    max_law_tok, max_law = 0, "-"
    for cid in comp_ids:
        cl = [l for l in laws if l.get("component") == cid]
        if not cl:
            continue
        txt = compiler.compile_laws(domain, cid, cl, guide_ids)
        for ln in txt.strip().split("\n")[1:]:
            t = compiler.tok(ln)
            if t > max_law_tok:
                max_law_tok, max_law = t, ln.split(" | ")[0]
    max_guide_tok, max_guide = 0, "-"
    for g in guides:
        t = compiler.tok(compiler.compile_guide(domain, g))
        if t > max_guide_tok:
            max_guide_tok, max_guide = t, g.get("id", "?")

    stats = {
        "domain": domain,
        "components": len(comp_ids),
        "laws": len(laws),
        "guides": len(guides),
        "sources": len(sources),
        "skill_body_tok": body_tok,
        "max_law_tok": max_law_tok,
        "max_law": max_law,
        "max_guide_tok": max_guide_tok,
        "max_guide": max_guide,
        "errors": len(errs),
        "warnings": len(warns),
    }
    return errs, warns, stats


def main():
    ap = argparse.ArgumentParser(description="Lucid gate v2 (fail-closed store validation)")
    ap.add_argument("--store", default="corpus", help="store root holding <domain>/ directories")
    ap.add_argument("--domain", action="append", help="domain to check (repeatable); default: all")
    ap.add_argument("--json", action="store_true", help="machine-readable envelope")
    a = ap.parse_args()

    if a.domain:
        domains = a.domain
    else:
        domains = sorted(
            n for n in os.listdir(a.store)
            if os.path.isdir(os.path.join(a.store, n)) and os.path.isfile(os.path.join(a.store, n, "meta.json"))
        )
    if not domains:
        print(f"gate: no domains found under {a.store}", file=sys.stderr)
        return 1

    all_errs, all_warns, all_stats = [], [], []
    for d in domains:
        errs, warns, stats = gate_domain(a.store, d)
        all_errs += errs
        all_warns += warns
        if stats:
            all_stats.append(stats)

    ok = not all_errs
    if a.json:
        print(json.dumps({"ok": ok, "command": "gate", "data": {"domains": all_stats, "errors": all_errs, "warnings": all_warns}},
                         ensure_ascii=False, indent=2))
        return 0 if ok else 1

    for w in all_warns:
        print("WARN  " + w)
    for e in all_errs:
        print("FAIL  " + e)
    for s in all_stats:
        print(f"{s['domain']:<8} {'PASS' if s['errors'] == 0 else 'FAIL'}  "
              f"{s['components']} components · {s['laws']} laws · {s['guides']} guides · {s['sources']} sources · "
              f"skill body {s['skill_body_tok']}/450 tok · max law {s['max_law_tok']}/140 tok ({s['max_law']}) · "
              f"max guide {s['max_guide_tok']}/1600 tok ({s['max_guide']})")
    print(f"gate: {'PASS' if ok else 'FAIL'} ({len(all_stats)} domain(s), {len(all_errs)} error(s), {len(all_warns)} warning(s))")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
