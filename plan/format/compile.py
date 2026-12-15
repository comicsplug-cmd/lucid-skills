#!/usr/bin/env python3
"""Compile a Lucid JSONL store into compact, model-facing payloads and report token costs.

Usage:
    python3 compile.py [--store store/ui] [--out out/ui] [--compare]

Store (source of truth, machine-first, one JSON record per line):
    meta.json        domain meta: name, description (trigger block), preamble
    components.jsonl {id, laws:[law names]}            one component per line
    laws.jsonl       {id, component, name, law, why, do, break, guides:[...], src:[...]}
    guides.jsonl     {id, component, title, description, principles:[...], when:[...],
                      do:[...], code:[[lang, source]], pitfalls:[...], verify:[...],
                      sources:[...], updated}
    sources.jsonl    {id, kind, url, title, quote, locator}

Compiled (what a model reads):
    SKILL.md                  frontmatter + component->laws map + payload legend + guide index
    laws/<Component>.txt      one law per line, pipe-separated fields
    guides/<id>.txt           WHEN / DO / CODE / PITFALLS / VERIFY / SRC
"""
import argparse
import json
import os
import sys

try:
    import tiktoken
    _enc = tiktoken.get_encoding("cl100k_base")
    def tok(s):
        return len(_enc.encode(s))
except Exception:  # offline fallback: ~4 chars per token
    def tok(s):
        return (len(s) + 3) // 4


def load_jsonl(path):
    rows = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    return rows


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def validate(meta, components, laws, guides, sources):
    errs, warns = [], []
    law_by_comp = {}
    for l in laws:
        law_by_comp.setdefault(l["component"], {})[l["name"]] = l
        if not l.get("src"):
            warns.append(f"unsourced law: {l['id']} (no src)")
    guide_ids = {g["id"] for g in guides}
    src_ids = {s["id"] for s in sources}
    law_names = {l["name"] for l in laws}
    for g in guides:
        for p in g.get("principles", []):
            if p not in law_names:
                errs.append(f"guide {g['id']}: principle '{p}' has no law record in this domain")
        for s in g.get("sources", []):
            if s not in src_ids:
                errs.append(f"guide {g['id']}: source '{s}' missing")
    missing_laws = 0
    comps_missing = 0
    for c in components:
        miss = 0
        for name in c["laws"]:
            rec = law_by_comp.get(c["id"], {}).get(name)
            if rec is None:
                miss += 1
            else:
                for gid in rec.get("guides", []):
                    if gid not in guide_ids:
                        warns.append(f"law {rec['id']}: guide '{gid}' planned, not written")
        if miss:
            comps_missing += 1
            missing_laws += miss
    if missing_laws:
        warns.append(f"{missing_laws} laws across {comps_missing} components have no record yet (pilot slice)")
    return errs, warns, guide_ids


def check_budgets(meta, components, laws, guides, sources):
    """Token budgets (FORMAT.md §6): the build fails when any payload exceeds its budget."""
    errs = []
    domain = meta["name"]
    guide_ids = {g["id"] for g in guides}
    skill = compile_skill(meta, components, guides, guide_ids)
    parts = skill.split("---\n", 2)
    body = parts[2] if len(parts) == 3 else skill
    if tok(body) > 450:
        errs.append(f"SKILL body {tok(body)} tok > 450")
    by_comp = {}
    for l in laws:
        by_comp.setdefault(l["component"], []).append(l)
    for comp, ls in by_comp.items():
        txt = compile_laws(domain, comp, ls, guide_ids)
        for line in txt.strip().split("\n")[1:]:
            if tok(line) > 140:
                errs.append(f"law line {line.split(' | ')[0]!r} {tok(line)} tok > 140")
    for g in guides:
        t = tok(compile_guide(domain, g))
        if t > 1600:
            errs.append(f"guide {g['id']}: payload {t} tok > 1600")
    for s in sources:
        for line in compile_source(s).strip().split("\n"):
            if tok(line) > 120:
                errs.append(f"source {s['id']}: line {tok(line)} tok > 120")
    return errs


def compile_skill(meta, components, guides, guide_ids):
    out = ["---", f"name: {meta['name']}", "lucid: domain", "agent_created: true", "description: |"]
    out.append("  " + meta["description"])
    out += ["---", "", f"{meta['name']} | laws per component | guide lookup: lucid guide show {meta['name']}/<id>",
            f"RULE: {meta['preamble']}", "", "COMPONENTS"]
    for c in components:
        out.append(f"{c['id']}: " + ", ".join(c["laws"]))
    out += ["", "GUIDES"]
    for g in guides:
        out.append(f"{g['id']} = {g['title']}")
    out += ["", "PAYLOADS",
            f"lucid laws {meta['name']}/<Component>  ->  law lines (Name | law | why | do | break | guides | src)",
            f"lucid guide show {meta['name']}/<id>  ->  WHEN / DO / CODE / PITFALLS / VERIFY / SRC",
            "lucid guide search \"<job>\"  ->  guide ids"]
    return "\n".join(out) + "\n"


def compile_laws(domain, component, comp_laws, guide_ids):
    referenced = []
    lines = []
    for l in comp_laws:
        gs = []
        for gid in l.get("guides", []):
            gs.append(gid if gid in guide_ids else gid + "?")
            if gid not in referenced:
                referenced.append(gid)
        src = ", ".join(l.get("src") or []) or "-"
        lines.append(" | ".join([
            l["name"],
            "law: " + l["law"],
            "why: " + l["why"],
            "do: " + l["do"],
            "break: " + l["break"],
            "guides: " + (", ".join(gs) or "-"),
            "src: " + src,
        ]))
    header = f"{domain}/{component} | {len(comp_laws)} laws | guides: " + (
        ", ".join(g if g in guide_ids else g + "?" for g in referenced) or "-")
    return header + "\n" + "\n".join(lines) + "\n"


def compile_guide(domain, g):
    out = [f"{domain}/{g['id']} | {g['title']}",
           f"principles: {', '.join(g['principles'])} | updated: {g.get('updated','')}",
           "WHEN: " + "; ".join(g["when"]),
           "DO:"]
    out += [f"{i}. {step}" for i, step in enumerate(g["do"], 1)]
    for lang, code in g.get("code", []):
        out += [f"CODE {lang}:", "```" + lang, code, "```"]
    out.append("PITFALLS:")
    out += ["- " + p for p in g["pitfalls"]]
    out.append("VERIFY:")
    out += ["- " + v for v in g["verify"]]
    out.append("SRC: " + ", ".join(g.get("sources", [])))
    return "\n".join(out) + "\n"


def compile_source(s):
    lines = []
    for q in s.get("quotes", []):
        quote = q[0].strip().strip('"')
        loc = q[1] if len(q) > 1 else ""
        lines.append(f'{s["id"]} | {s["kind"]} | {s["url"]} | "{quote}" | {loc}')
    if not lines:
        lines.append(f'{s["id"]} | {s["kind"]} | {s["url"]} | - | -')
    return "\n".join(lines) + "\n"


def report(rows):
    w = max(len(r[0]) for r in rows) + 2
    print(f"{'what'.ljust(w)}{'tokens':>8}{'chars':>8}")
    for name, text, ref in rows:
        flag = ""
        if ref is not None:
            flag = f"   ({ref:+d} vs {ref and 'baseline' or 'baseline'})"
        print(f"{name.ljust(w)}{tok(text):>8}{len(text):>8}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--store", default="store/ui")
    ap.add_argument("--out", default="out/ui")
    ap.add_argument("--compare", action="store_true", help="compare against markdown baselines")
    ap.add_argument("--baseline-dir", default="..")
    a = ap.parse_args()

    meta = json.loads(read(os.path.join(a.store, "meta.json")))
    components = load_jsonl(os.path.join(a.store, "components.jsonl"))
    laws = load_jsonl(os.path.join(a.store, "laws.jsonl"))
    guides = load_jsonl(os.path.join(a.store, "guides.jsonl"))
    sources = load_jsonl(os.path.join(a.store, "sources.jsonl"))

    errs, warns, guide_ids = validate(meta, components, laws, guides, sources)
    errs = errs + check_budgets(meta, components, laws, guides, sources)
    for e in errs:
        print("ERROR  " + e)
    for w in warns:
        print("WARN   " + w)
    if errs:
        sys.exit(1)

    domain = meta["name"]
    os.makedirs(os.path.join(a.out, "laws"), exist_ok=True)
    os.makedirs(os.path.join(a.out, "guides"), exist_ok=True)

    skill = compile_skill(meta, components, guides, guide_ids)
    open(os.path.join(a.out, "SKILL.md"), "w", encoding="utf-8", newline="\n").write(skill)

    by_comp = {}
    for l in laws:
        by_comp.setdefault(l["component"], []).append(l)
    for comp, ls in by_comp.items():
        txt = compile_laws(domain, comp, ls, guide_ids)
        open(os.path.join(a.out, "laws", comp + ".txt"), "w", encoding="utf-8", newline="\n").write(txt)

    for g in guides:
        txt = compile_guide(domain, g)
        p = os.path.join(a.out, "guides", *g["id"].split("/"))
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p + ".txt", "w", encoding="utf-8", newline="\n").write(txt)

    os.makedirs(os.path.join(a.out, "sources"), exist_ok=True)
    for s in sources:
        open(os.path.join(a.out, "sources", s["id"] + ".txt"), "w", encoding="utf-8", newline="\n").write(compile_source(s))

    print(f"\ncompiled -> {a.out}  ({len(by_comp)} component law files, {len(guides)} guides, {len(sources)} sources)")
    print(f"store lines: components={len(components)} laws={len(laws)} guides={len(guides)} sources={len(sources)}")

    if a.compare:
        base = a.baseline_dir
        ex = os.path.join(base, "example-ui")
        repo = os.path.join(base, "..", "references", "lucid-skills", "skills", "ui")
        pairs = [
            ("SKILL.md  compiled vs plan/example-ui/SKILL.md", skill, read(os.path.join(ex, "SKILL.md"))),
            ("SKILL.md  compiled vs repo ui SKILL.md+Default.md", skill,
             read(os.path.join(repo, "SKILL.md")) + read(os.path.join(repo, "Default.md"))),
            ("laws/Layout.txt vs example-ui Layout.md+3 laws", read(os.path.join(a.out, "laws", "Layout.txt")),
             read(os.path.join(ex, "components", "Layout.md")) + "".join(
                 read(os.path.join(ex, "components", "Layout", "Principles", n + ".md"))
                 for n in ("Proximity", "Similarity", "Common Region"))),
            ("guide txt vs example-ui guide.md", read(os.path.join(a.out, "guides", "layout", "group-related-fields.txt")),
             read(os.path.join(ex, "guides", "layout", "group-related-fields.md"))),
        ]
        print("\n== token comparison (cl100k_base) ==")
        for name, new, old in pairs:
            tn, to = tok(new), tok(old)
            print(f"{name:52} {tn:6} vs {to:6}  ({tn-to:+d}, {tn/to-1:+.0%})")


if __name__ == "__main__":
    main()
