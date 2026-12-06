#!/usr/bin/env python3
"""Register the built plugin with the local harness so it becomes discoverable.

Two files matter, and both were found by reading the harness rather than guessing:

  <harness>/plugins/known_marketplaces.json
      The marketplace registry. A local marketplace is `type: "directory"` with
      `source: {source: "directory", path: <dir>}` and an `installLocation` — the
      same shape the built-in marketplace uses. `manifestName` must equal the
      `name` field of the marketplace's own `.codebuddy-plugin/marketplace.json`.

  <harness>/settings.json  →  `enabledPlugins`
      Keys are `plugin@marketplace`. A plugin that is present but absent from this
      map is installed and switched off.

Without the first entry the harness never lists the marketplace at all — which is
exactly how a perfectly valid plugin sat invisible on disk. Without the second the
marketplace appears but the plugin stays off.

Usage:
    python3 tools/aiskill/register.py --platform workbuddy --dry-run
    python3 tools/aiskill/register.py --platform workbuddy

Exit codes: 0 registered, 1 the built plugin is missing or invalid, 2 bad input.
"""

from __future__ import annotations

import argparse
import datetime
import json
import os
import shutil
import sys

MARKETPLACE = "workbuddy-plugins-local"
PLUGIN = "ai-engineering-skills"

PLATFORM_ROOTS = {
    "workbuddy": "~/.workbuddy",
    "codebuddy": "~/.codebuddy",
}


def read_json(path: str) -> dict:
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def write_json(path: str, data: dict) -> None:
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as fh:
        json.dump(data, fh, indent=2)
        fh.write("\n")
    os.replace(tmp, path)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Register the built plugin locally.")
    ap.add_argument("--platform", default="workbuddy", choices=sorted(PLATFORM_ROOTS))
    ap.add_argument("--marketplace", default=MARKETPLACE)
    ap.add_argument("--plugin", default=PLUGIN)
    ap.add_argument("--dry-run", action="store_true", help="report, write nothing")
    args = ap.parse_args(argv)

    root = os.path.expanduser(PLATFORM_ROOTS[args.platform])
    if not os.path.isdir(root):
        print(f"error: no harness at {root}", file=sys.stderr)
        return 2

    mp_dir = os.path.join(root, "plugins", "marketplaces", args.marketplace)
    mp_manifest = os.path.join(mp_dir, ".codebuddy-plugin", "marketplace.json")
    plugin_dir = os.path.join(mp_dir, args.plugin)
    plugin_manifest = os.path.join(plugin_dir, ".codebuddy-plugin", "plugin.json")

    # Refuse to register something the harness would reject anyway. Registering a
    # broken tree just moves the failure somewhere less obvious.
    for path, what in ((mp_manifest, "marketplace manifest"),
                       (plugin_manifest, "plugin manifest")):
        if not os.path.isfile(path):
            print(f"error: missing {what} at {path}", file=sys.stderr)
            print("       build it first: python3 tools/aiskill/package_plugin.py "
                  f"--target {mp_dir}", file=sys.stderr)
            return 1

    mp = read_json(mp_manifest)
    pl = read_json(plugin_manifest)

    listed = [p.get("name") for p in mp.get("plugins", [])]
    if args.plugin not in listed:
        print(f"error: {args.plugin} is not listed in {mp_manifest}", file=sys.stderr)
        return 1
    if pl.get("name") != args.plugin:
        print(f"error: plugin.json name '{pl.get('name')}' != '{args.plugin}'",
              file=sys.stderr)
        return 1

    km_path = os.path.join(root, "plugins", "known_marketplaces.json")
    set_path = os.path.join(root, "settings.json")
    km = read_json(km_path) if os.path.isfile(km_path) else {}
    settings = read_json(set_path) if os.path.isfile(set_path) else {}

    now = (datetime.datetime.now(datetime.timezone.utc)
           .isoformat(timespec="milliseconds").replace("+00:00", "Z"))
    entry = {
        "manifestName": mp["name"],
        "type": "directory",
        "source": {"source": "directory", "path": mp_dir},
        "installLocation": mp_dir,
        "description": mp.get("description", "Local marketplace"),
        "lastUpdated": now,
        "autoUpdate": False,
        "isBuiltIn": False,
    }
    already = km.get(args.marketplace) == entry or (
        km.get(args.marketplace, {}).get("installLocation") == mp_dir)
    km[args.marketplace] = entry

    key = f"{args.plugin}@{args.marketplace}"
    settings.setdefault("enabledPlugins", {})[key] = True

    print(f"marketplace : {args.marketplace}  ({'already present' if already else 'new'})")
    print(f"  location  : {mp_dir}")
    print(f"  manifest  : {mp['name']} v{pl.get('version')}")
    print(f"plugin      : {key}  → enabled")

    if args.dry_run:
        print("\ndry run — nothing written")
        return 0

    for path in (km_path, set_path):
        if os.path.isfile(path):
            shutil.copy2(path, path + ".bak")
    write_json(km_path, km)
    write_json(set_path, settings)
    print(f"\nwrote {km_path}")
    print(f"wrote {set_path}")
    print("\nThe running harness picks this up on its next plugin refresh or restart.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
