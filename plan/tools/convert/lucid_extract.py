#!/usr/bin/env python3
"""Extract v3 corpus data (principles + locator notes) into a compact JSON summary.

Usage: python lucid_extract.py <domain> [--summary|--json]
Reads /tmp/lucid-v3/skills/<domain>, prints components -> laws with text and sources.
"""
import json
import os
import re
import sys

V3 = os.path.join(os.environ.get("TEMP", "/tmp"), "lucid-v3", "skills")
REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))


def parse_principles_map():
    text = open(os.path.join(REPO, "plan", "PRINCIPLES.md"), encoding="utf-8").read()
    out = {}
    for m in re.finditer(r"^## ([a-z0-9-]+) · (\d+) components · ([^\n]*)", text, re.M):
        name = m.group(1)
        body = text[m.end():].split("\n## ", 1)[0].split("\n---", 1)[0]
        comps = []
        for line in body.splitlines():
            if not line.startswith("- "):
                continue
            comp, rest = line[2:].split(":", 1)
            comp = re.sub(r"\s*\(.*?\)\s*", " ", comp).strip()
            rest = rest.replace("**", "").replace("+", "")
            rest = re.sub(r"\([^)]*\)", "", rest)
            laws = [p.strip() for p in rest.split("·") if p.strip()]
            comps.append((comp, laws))
        out[name] = comps
    return out


def note_info(path):
    t = open(path, encoding="utf-8", errors="replace").read()
    m = re.match(r"^---\n(.*?)\n---\n", t, re.S)
    fm = m.group(1) if m else ""
    url = re.search(r"^url:\s*(\S+)", fm, re.M)
    kind = re.search(r"^kind:\s*(\S+)", fm, re.M)
    level = re.search(r"^level:\s*(\S+)", fm, re.M)
    title = re.search(r"^#\s+(.+)$", t, re.M)
    quotes = []
    if "## Locator" in t:
        loc = t.split("## Locator", 1)[1]
        loc = loc.split("Cited by", 1)[0]
        lines = loc.splitlines()
        i = 0
        while i < len(lines):
            l = lines[i].strip()
            if l.startswith(">") and not l.startswith("> —"):
                q = l[1:].strip().strip('"').strip("“”").strip()
                attribution = ""
                if i + 1 < len(lines) and lines[i + 1].strip().startswith(">"):
                    nxt = lines[i + 1].strip()[1:].strip()
                    if nxt.startswith("—") or nxt.startswith("–") or nxt.startswith("-"):
                        attribution = nxt.lstrip("—–- ").strip()
                        i += 1
                if q and attribution:
                    quotes.append([q, attribution])
            i += 1
    return {
        "id": os.path.splitext(os.path.basename(path))[0],
        "url": url.group(1) if url else "",
        "kind": (kind.group(1) if kind else "").lower(),
        "level": (level.group(1) if level else "").lower(),
        "title": title.group(1).strip() if title else os.path.basename(path),
        "quotes": quotes,
    }


def parse_principle(path):
    t = open(path, encoding="utf-8", errors="replace").read()
    body = t
    m = re.match(r"^---\n.*?\n---\n", t, re.S)
    if m:
        body = t[m.end():]
    lines = [l.rstrip() for l in body.splitlines()]
    statement = ""
    st_idx = -1
    for i, l in enumerate(lines):
        s = l.strip()
        if s.startswith("**") and s.endswith("**") and len(s) > 4:
            statement = s.strip("*").strip()
            st_idx = i
            break
    why_lines, action_lines, sourced = [], [], []
    for l in lines[st_idx + 1:]:
        s = l.strip()
        if not s:
            continue
        if s.startswith("→") or s.startswith("->"):
            action_lines.append(s.lstrip("→-> ").strip())
        elif s.startswith("Sourced from") or s.startswith("Stated by") or s.startswith("Cited by"):
            sourced.append(s)
        elif s.startswith("**") and s.endswith("**"):
            continue
        else:
            why_lines.append(s)
    notes = []
    for s in sourced:
        if s.startswith("Sourced from"):
            for rel in re.findall(r"\(([^)]+\.md)\)", s):
                notes.append(os.path.normpath(os.path.join(os.path.dirname(path), rel)))
    return {"statement": statement, "why": " ".join(why_lines), "action": " ".join(action_lines), "notes": notes}


def sync_evidence(domain):
    """Install repo-vendored locator notes (evidence backfill) over the v3 checkout.

    Grade B/C domains had stub notes in v3; the backfilled notes live in
    plan/tools/convert/evidence/<domain>/ so a fresh v3 clone reproduces the build.
    """
    src_root = os.path.join(REPO, "plan", "tools", "convert", "evidence", domain)
    if not os.path.isdir(src_root):
        return 0
    copied = 0
    for root, _, files in os.walk(src_root):
        for f in files:
            if not f.endswith(".md"):
                continue
            src = os.path.join(root, f)
            rel = os.path.relpath(src, src_root)
            dst = os.path.join(V3, domain, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            with open(src, encoding="utf-8") as fh:
                text = fh.read()
            with open(dst, "w", encoding="utf-8", newline="\n") as fh:
                fh.write(text)
            copied += 1
    return copied


def extract(domain):
    comps = parse_principles_map().get(domain, [])
    base = os.path.join(V3, domain)
    sync_evidence(domain)
    out = {"domain": domain, "components": []}
    all_notes = {}
    for comp, laws in comps:
        cdir = os.path.join(base, comp)
        pdir = os.path.join(cdir, "Principles")
        entry = {"component": comp, "laws": []}
        for law in laws:
            fname = law.replace("/", "_") + ".md"
            p = os.path.join(pdir, fname)
            if os.path.isfile(p):
                info = parse_principle(p)
                srcs = []
                for npath in info["notes"]:
                    if not os.path.isfile(npath):
                        continue
                    ni = note_info(npath)
                    if ni["quotes"] and ni["url"]:
                        key = ni["id"]
                        all_notes[key] = ni
                        srcs.append(key)
                entry["laws"].append({
                    "name": law, "exists": True, "law": info["statement"], "why": info["why"],
                    "do": info["action"], "src": srcs,
                })
            else:
                entry["laws"].append({"name": law, "exists": False})
        # component knowledge notes with quotes (for guide sources)
        knotes = []
        kdir = os.path.join(cdir, "Knowledge")
        for root, _, files in os.walk(kdir):
            for f in sorted(files):
                if f.endswith(".md"):
                    ni = note_info(os.path.join(root, f))
                    if ni["quotes"] and ni["url"]:
                        knotes.append(ni["id"])
                        all_notes[ni["id"]] = ni
        entry["knotes"] = knotes
        out["components"].append(entry)
    out["notes"] = all_notes
    return out


def main():
    domain = sys.argv[1]
    mode = sys.argv[2] if len(sys.argv) > 2 else "--summary"
    data = extract(domain)
    if mode == "--json":
        print(json.dumps(data, ensure_ascii=False, indent=1))
        return
    for c in data["components"]:
        print(f"## {c['component']}")
        for l in c["laws"]:
            if not l["exists"]:
                print(f"  [NEW] {l['name']}")
                continue
            print(f"  - {l['name']} | law: {l['law']}")
            print(f"      why: {l['why']}")
            print(f"      do: {l['do']}")
            print(f"      src: {', '.join(l['src']) or 'NONE'}")
        print(f"    knotes: {', '.join(c['knotes']) or '-'}")
    print(f"\nnotes ({len(data['notes'])}):")
    for k, n in data["notes"].items():
        print(f"  {k} | {n['kind']} | {n['url']} | {len(n['quotes'])} quotes | {n['title']}")


if __name__ == "__main__":
    main()
