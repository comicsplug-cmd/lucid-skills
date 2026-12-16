#!/usr/bin/env python3
"""Build corpus/<domain>/ from the v3 corpus + authored content file.

Usage: python lucid_build.py <domain> <content.py>

The content file defines:
    BREAKS   = {law name: "breaking it, on purpose clause"}
    OVERRIDES= {law name: {"law"|"why"|"do"|"src": ...}}   (optional)
    META     = {"description": "..."}
    GUIDES   = [{id, component, title, description, principles?, when, do, code, pitfalls, verify, sources?}]

Law text/why/do and locator-quoted sources come from /tmp/lucid-v3/skills/<domain>.
"""
import importlib.util
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lucid_extract import REPO, extract  # noqa: E402

sys.path.insert(0, os.path.join(REPO, "plan", "format"))
import compile as compiler  # noqa: E402

PREAMBLE = (
    "Name the default answer, name its opposite, then move to the third answer that comes from a "
    "fact of this case. Laws apply by default; breaking one on purpose is a design decision — state the reason."
)
UPDATED = "2026-12-15"


def kebab(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")


def load_content(path):
    spec = importlib.util.spec_from_file_location("content", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def build(domain, content_path, out_root=None):
    mod = load_content(content_path)
    data = extract(domain)
    out_root = out_root or os.path.join(REPO, "corpus", domain)
    os.makedirs(out_root, exist_ok=True)

    breaks = getattr(mod, "BREAKS", {})
    overrides = getattr(mod, "OVERRIDES", {})
    meta_desc = mod.META["description"]
    guides_in = mod.GUIDES
    drop = set(getattr(mod, "DROP_LAWS", []))
    drop_comps = set(getattr(mod, "DROP_COMPONENTS", []))

    components = []
    laws = []
    law_names = set()
    for c in data["components"]:
        comp = c["component"]
        if comp in drop_comps:
            continue
        names = []
        for l in c["laws"]:
            if l["name"] in drop:
                continue
            names.append(l["name"])
        if not names:
            continue
        components.append({"id": comp, "laws": names})
        for l in c["laws"]:
            name = l["name"]
            if name in drop:
                continue
            ov = {**overrides.get(name, {}), **overrides.get(f"{comp}/{name}", {})}
            if not l.get("exists") and not ov:
                raise SystemExit(f"{domain}/{comp}/{name}: law missing in v3 and no OVERRIDES entry")
            law_text = ov.get("law", l.get("law", ""))
            why = ov.get("why", l.get("why", ""))
            do = ov.get("do", l.get("do", ""))
            src = ov.get("src", l.get("src", []))
            brk = ov.get("break", breaks.get(f"{comp}/{name}", breaks.get(name, "")))
            if not brk:
                raise SystemExit(f"{domain}/{comp}/{name}: missing BREAKS entry")
            if not src:
                raise SystemExit(f"{domain}/{comp}/{name}: no sourced locator note")
            law_names.add(name)
            laws.append({
                "id": f"{domain}.{kebab(comp)}.{kebab(name)}",
                "component": comp,
                "name": name,
                "law": law_text.strip(),
                "why": why.strip(),
                "do": do.strip(),
                "break": brk.strip(),
                "guides": [],
                "src": list(src),
            })

    comp_names = [c["id"] for c in components]
    comp_laws = {c["id"]: c["laws"] for c in components}
    knotes = {}
    for c in data["components"]:
        knotes[c["component"]] = c.get("knotes", [])

    guides = []
    guide_ids = set()
    for g in guides_in:
        gid = g["id"]
        if gid in guide_ids:
            raise SystemExit(f"duplicate guide id {gid}")
        guide_ids.add(gid)
        comp = g["component"]
        if comp not in comp_names:
            raise SystemExit(f"guide {gid}: unknown component {comp}")
        principles = g.get("principles") or list(comp_laws[comp])
        for p in principles:
            if p not in law_names:
                raise SystemExit(f"guide {gid}: principle {p!r} is not a law in {domain}")
        rec = {
            "id": gid,
            "component": comp,
            "title": g["title"],
            "description": g["description"],
            "principles": list(principles),
            "when": g["when"],
            "do": g["do"],
            "code": [[lang, src] for lang, src in g["code"]],
            "pitfalls": g["pitfalls"],
            "verify": g["verify"],
            "sources": list(g.get("sources") or [k for k in knotes.get(comp, []) if k in data["notes"]][:3]),
            "updated": g.get("updated", UPDATED),
        }
        guides.append(rec)
        for p in principles:
            for l in laws:
                if l["name"] == p and gid not in l["guides"]:
                    l["guides"].append(gid)

    # every law must be served; every component needs >= 1 guide
    for l in laws:
        if not l["guides"]:
            raise SystemExit(f"law not served by any guide: {l['id']} ({l['name']})")
    for c in components:
        if not any(g["component"] == c["id"] for g in guides):
            raise SystemExit(f"component without guide: {c['id']}")

    # sources: only those cited by laws or guides
    used = []
    for l in laws:
        for s in l["src"]:
            if s not in used:
                used.append(s)
    for g in guides:
        for s in g["sources"]:
            if s not in data["notes"]:
                raise SystemExit(f"guide {g['id']}: source {s!r} has no locator note")
            if s not in used:
                used.append(s)
    sources = []
    for sid in used:
        n = data["notes"][sid]
        kind = n["kind"] if n["kind"] in ("standard", "practitioner") else "practitioner"
        sources.append({
            "id": sid, "kind": kind, "url": n["url"], "title": n["title"],
            "quotes": n["quotes"],
        })

    meta = {"name": domain, "description": meta_desc, "preamble": PREAMBLE, "updated": UPDATED}

    # ---- write store
    def dump_jsonl(name, rows):
        with open(os.path.join(out_root, name), "w", encoding="utf-8", newline="\n") as f:
            for r in rows:
                f.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")

    with open(os.path.join(out_root, "meta.json"), "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(meta, ensure_ascii=False, separators=(",", ":")) + "\n")
    dump_jsonl("components.jsonl", components)
    dump_jsonl("laws.jsonl", laws)
    dump_jsonl("guides.jsonl", guides)
    dump_jsonl("sources.jsonl", sources)

    # ---- pre-flight budget report
    guide_ids = {g["id"] for g in guides}
    errs, warns, _ = compiler.validate(meta, components, laws, guides, sources)
    errs += compiler.check_budgets(meta, components, laws, guides, sources)
    for w in warns:
        print("WARN ", w)
    for e in errs:
        print("ERROR", e)
    by_comp = {}
    for l in laws:
        by_comp.setdefault(l["component"], []).append(l)
    worst = []
    for comp, ls in by_comp.items():
        txt = compiler.compile_laws(domain, comp, ls, guide_ids)
        for line in txt.strip().split("\n")[1:]:
            worst.append((compiler.tok(line), line.split(" | ")[0]))
    worst.sort(reverse=True)
    gtok = sorted(((compiler.tok(compiler.compile_guide(domain, g)), g["id"]) for g in guides), reverse=True)
    skill = compiler.compile_skill(meta, components, guides, guide_ids)
    body = skill.split("---\n", 2)[2]
    print(f"built corpus/{domain}: {len(components)} components · {len(laws)} laws · {len(guides)} guides · {len(sources)} sources")
    print(f"budgets: skill body {compiler.tok(body)} tok · top law lines {worst[:3]} · top guides {gtok[:2]}")
    return 0 if not errs else 1


if __name__ == "__main__":
    sys.exit(build(sys.argv[1], sys.argv[2]))
