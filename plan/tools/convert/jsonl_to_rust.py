#!/usr/bin/env python3
"""Convert corpus/<domain> JSONL into core/src/domains/<snake>.rs (safe Rust data)."""
import json
import os
import shutil
import subprocess
import unicodedata

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
CORPUS = os.path.join(ROOT, "corpus")
OUT = os.path.join(ROOT, "core", "src", "domains")


def rs(s):
    if s is None:
        s = ""
    s = str(s)
    out = []
    for ch in s:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 32:
            out.append("\\u{%x}" % ord(ch))
        elif unicodedata.category(ch) in ("Cc", "Cf"):
            out.append("\\u{%x}" % ord(ch))
        else:
            out.append(ch)
    return '"' + "".join(out) + '".to_string()'


def rs_str_vec(xs):
    return "vec![" + ", ".join(rs(x) for x in xs) + "]"


def load_jsonl(path):
    rows = []
    if not os.path.exists(path):
        return rows
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    return rows


def domain_to_snake(name):
    return name.replace("-", "_")


def convert(domain_dir):
    domain = os.path.basename(domain_dir.rstrip("/"))
    with open(os.path.join(domain_dir, "meta.json"), encoding="utf-8") as f:
        meta = json.load(f)
    components = load_jsonl(os.path.join(domain_dir, "components.jsonl"))
    laws = load_jsonl(os.path.join(domain_dir, "laws.jsonl"))
    guides = load_jsonl(os.path.join(domain_dir, "guides.jsonl"))
    sources = load_jsonl(os.path.join(domain_dir, "sources.jsonl"))

    L = []
    A = L.append
    A("//! Domain: %s" % domain)
    A("//! Generated from corpus/%s JSONL into safe Rust data." % domain)
    A("//! Keep in sync with corpus/<domain>; verified byte-identical by tests.")
    A("")
    A("use crate::store::{Component, DomainStore, Guide, Law, Meta, Source};")
    A("")
    A("pub fn domain() -> DomainStore {")
    A("    DomainStore {")
    A("        meta: Meta {")
    A("            name: %s," % rs(meta.get("name", domain)))
    A("            description: %s," % rs(meta.get("description", "")))
    A("            preamble: %s," % rs(meta.get("preamble", "")))
    A("            updated: %s," % rs(meta.get("updated", "")))
    A("        },")
    A("        components: vec![")
    for c in components:
        A("            Component { id: %s, laws: %s }," % (rs(c["id"]), rs_str_vec(c.get("laws", []))))
    A("        ],")
    A("        laws: vec![")
    for l in laws:
        A("            Law {")
        A("                id: %s," % rs(l.get("id", "")))
        A("                component: %s," % rs(l.get("component", "")))
        A("                name: %s," % rs(l.get("name", "")))
        A("                law: %s," % rs(l.get("law", "")))
        A("                why: %s," % rs(l.get("why", "")))
        A("                do_: %s," % rs(l.get("do", "")))
        A("                break_: %s," % rs(l.get("break", "")))
        A("                guides: %s," % rs_str_vec(l.get("guides", [])))
        A("                src: %s," % rs_str_vec(l.get("src", [])))
        A("            },")
    A("        ],")
    A("        guides: vec![")
    for g in guides:
        A("            Guide {")
        A("                id: %s," % rs(g.get("id", "")))
        A("                component: %s," % rs(g.get("component", "")))
        A("                title: %s," % rs(g.get("title", "")))
        A("                description: %s," % rs(g.get("description", "")))
        A("                principles: %s," % rs_str_vec(g.get("principles", [])))
        A("                when: %s," % rs_str_vec(g.get("when", [])))
        A("                do_: %s," % rs_str_vec(g.get("do", [])))
        A("                code: vec![")
        for block in g.get("code", []):
            A("                    %s," % rs_str_vec(block))
        A("                ],")
        A("                pitfalls: %s," % rs_str_vec(g.get("pitfalls", [])))
        A("                verify: %s," % rs_str_vec(g.get("verify", [])))
        A("                sources: %s," % rs_str_vec(g.get("sources", [])))
        A("                updated: %s," % rs(g.get("updated", "")))
        A("            },")
    A("        ],")
    A("        sources: vec![")
    for s in sources:
        A("            Source {")
        A("                id: %s," % rs(s.get("id", "")))
        A("                kind: %s," % rs(s.get("kind", "")))
        A("                url: %s," % rs(s.get("url", "")))
        A("                title: %s," % rs(s.get("title", "")))
        A("                quotes: vec![")
        for q in s.get("quotes", []):
            A("                    %s," % rs_str_vec(q))
        A("                ],")
        A("                level: %s," % ("Some(%s)" % rs(s["level"]) if s.get("level") is not None else "None"))
        A("            },")
    A("        ],")
    A("    }")
    A("}")
    A("")

    snake = domain_to_snake(domain)
    out_path = os.path.join(OUT, snake + ".rs")
    with open(out_path, "w", encoding="utf-8") as f:
        f.write("\n".join(L))
    return snake, domain, len(components), len(laws), len(guides), len(sources)


def main():
    os.makedirs(OUT, exist_ok=True)
    # Clean old generated domain modules (only *.rs directly in domains/)
    for fn in os.listdir(OUT):
        p = os.path.join(OUT, fn)
        if os.path.isfile(p) and fn.endswith(".rs") and fn not in ("mod.rs", "registry.rs"):
            os.remove(p)
    domains = sorted(d for d in os.listdir(CORPUS) if os.path.isdir(os.path.join(CORPUS, d)))
    rows = []
    for d in domains:
        rows.append(convert(os.path.join(CORPUS, d)))
    mods = []
    for snake, domain, nc, nl, ng, ns in rows:
        mods.append(snake)
        print("%-18s -> %-16s %2d components %3d laws %2d guides %2d sources" % (domain, snake + ".rs", nc, nl, ng, ns))
    # Write mod.rs
    m = [
        "//! Domain data converted from JSONL corpus into safe Rust source.",
        "//! Each module defines one domain's components, laws, guides, and sources as static Rust data.",
        "",
    ]
    for s in mods:
        m.append("pub mod %s;" % s)
    m.append("")
    m.append("pub mod registry;")
    m.append("")
    with open(os.path.join(OUT, "mod.rs"), "w", encoding="utf-8") as f:
        f.write("\n".join(m))

    # Write registry.rs
    R = []
    R.append("//! Routing metadata + payload compilation from Rust-defined domains.")
    R.append("use crate::pack::{compile_domain, Payloads, RoutingMeta};")
    R.append("use crate::store::DomainStore;")
    R.append("")
    R.append("type DomainBuilder = fn() -> DomainStore;")
    R.append("")
    R.append("const DOMAINS: &[(&str, DomainBuilder)] = &[")
    for snake, domain, *_ in rows:
        R.append('    ("%s", super::%s::domain),' % (domain, snake))
    R.append("];")
    R.append("")
    R.append("/// Corpus directory names covered by Rust-defined domain modules.")
    R.append("pub fn domain_names() -> Vec<String> {")
    R.append("    DOMAINS.iter().map(|(name, _)| (*name).to_string()).collect()")
    R.append("}")
    R.append("")
    R.append("pub fn register_all(meta: &mut RoutingMeta, payloads: &mut Payloads) {")
    R.append("    for (_, build) in DOMAINS {")
    R.append("        compile_domain(&build(), meta, payloads);")
    R.append("    }")
    R.append("}")
    R.append("")
    with open(os.path.join(OUT, "registry.rs"), "w", encoding="utf-8") as f:
        f.write("\n".join(R))


if __name__ == "__main__":
    main()
    subprocess.run(["cargo", "fmt", "--all"], cwd=ROOT, check=False)
