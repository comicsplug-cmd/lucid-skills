#!/usr/bin/env python3
"""Vendor a domain's backfilled notes into the repo evidence dir."""
import importlib.util
import os
import shutil
import sys

REPO = os.path.expanduser("~/lucid-skills-v4")


def main(domain):
    HERE = os.path.dirname(os.path.abspath(__file__))
    spec = importlib.util.spec_from_file_location("cfg", os.path.join(HERE, f"cfg_{domain}.py"))
    cfg = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(cfg)
    n = 0
    for comp, notes in cfg.SOURCES.items():
        for nid, kind, *_ in notes:
            sub = "Standards" if kind == "standard" else "Practitioner"
            rel = f"{comp}/Knowledge/{sub}/{nid}.md"
            src = os.path.join("/tmp/lucid-v3/skills", domain, rel)
            if not os.path.isfile(src):
                print("missing", rel)
                continue
            dst = os.path.join(REPO, "plan/tools/convert/evidence", domain, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(src, dst)
            n += 1
    print(f"vendored {n} notes for {domain}")


if __name__ == "__main__":
    main(sys.argv[1])
