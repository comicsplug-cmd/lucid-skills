#!/usr/bin/env python3
"""Audit the release pipeline: no "latest" install may resolve to an older corpus.

    python3 scripts/check-release.py            # audit the real repository
    python3 scripts/check-release.py --json
    python3 scripts/check-release.py --repo owner/name

Checks, in order:

  1. `releases/latest` resolves and its tag is the highest semver among published releases.
  2. The latest release carries the assets the installer downloads for each platform.
  3. Every published release carries assets, except the explicit legacy allowlist.
  4. Asset sizes are non-zero.
  5. `install.py`'s PINNED_VERSION is not ahead of the latest release (a stale pin would make
     the offline fallback install something newer than the API says exists, or a typo would
     make it install nothing).
  6. `install.py` resolves the latest release by default rather than a hard-coded tag.

Exit 0 when the pipeline is consistent, 1 when a check fails. Stdlib only, Python 3.9+.
"""

import argparse
import json
import os
import re
import sys
import urllib.request
from pathlib import Path

DEFAULT_REPO = "comicsplug-cmd/lucid-skills"
USER_AGENT = "lucid-release-check/1.0"

# Releases that predate the Rust CLI and the asset convention. They are allowed to be empty.
LEGACY = {"v3.0.0", "v3.0.1"}

# Assets the installer downloads. Missing required ones break an install on that platform.
REQUIRED = {"lucid-x86_64-linux", "lucid-x86_64-windows.exe"}
OPTIONAL = {"lucid-x86_64-macos", "lucid-aarch64-macos", "lucid-aarch64-linux", "lucid-index.db"}


def headers():
    h = {"User-Agent": USER_AGENT, "Accept": "application/vnd.github+json"}
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token:
        h["Authorization"] = "Bearer " + token
    return h


def get(url):
    request = urllib.request.Request(url, headers=headers())
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.loads(response.read().decode("utf-8"))


def parse_version(tag):
    match = re.match(r"^v?(\d+)\.(\d+)\.(\d+)", tag or "")
    return tuple(int(p) for p in match.groups()) if match else None


def pinned_version(root):
    text = (root / "install.py").read_text(encoding="utf-8")
    match = re.search(r'^PINNED_VERSION\s*=\s*"([^"]+)"', text, re.M)
    if not match:
        match = re.search(r'^DEFAULT_VERSION\s*=\s*os\.environ\.get\("LUCID_VERSION",\s*"([^"]+)"\)',
                          text, re.M)
    return match.group(1) if match else None


def resolves_latest(root):
    """The installer must ask the API for the newest release by default."""
    text = (root / "install.py").read_text(encoding="utf-8")
    return "releases/latest" in text


def main():
    parser = argparse.ArgumentParser(description="Audit the lucid release pipeline")
    parser.add_argument("--repo", default=DEFAULT_REPO)
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[1]))
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    root = Path(args.root)
    problems = []
    warnings = []

    try:
        releases = get(f"https://api.github.com/repos/{args.repo}/releases?per_page=100")
        latest = get(f"https://api.github.com/repos/{args.repo}/releases/latest")
    except Exception as exc:
        print(f"cannot read releases from {args.repo}: {exc}", file=sys.stderr)
        return 2

    published = [r for r in releases if not r.get("draft") and not r.get("prerelease")]
    latest_tag = latest.get("tag_name")

    # 1. latest is really the newest
    newest = max(published, key=lambda r: parse_version(r.get("tag_name")) or (0, 0, 0))
    if latest_tag != newest.get("tag_name"):
        problems.append(
            f"releases/latest points at {latest_tag} but the newest published release is "
            f"{newest.get('tag_name')} — an install would take the older one")

    # 2/3/4. assets
    rows = []
    for r in sorted(published, key=lambda r: parse_version(r.get("tag_name")) or (0, 0, 0),
                    reverse=True):
        tag = r.get("tag_name")
        names = {a["name"]: a.get("size", 0) for a in r.get("assets", [])}
        missing = sorted(REQUIRED - set(names)) if tag == latest_tag else []
        empty = sorted(n for n, s in names.items() if not s)
        rows.append({"tag": tag, "assets": sorted(names), "missing": missing, "empty": empty})
        if tag == latest_tag and missing:
            problems.append(f"{tag}: missing required asset(s) {', '.join(missing)}")
        if tag != latest_tag and not names and tag not in LEGACY:
            problems.append(f"{tag}: published release with no assets and not in the legacy allowlist")
        if empty:
            problems.append(f"{tag}: zero-byte asset(s) {', '.join(empty)}")
        absent_optional = sorted(OPTIONAL - set(names))
        if tag == latest_tag and absent_optional:
            warnings.append(f"{tag}: no asset for {', '.join(absent_optional)} (build from source)")

    # 5. the offline fallback pin
    pin = pinned_version(root)
    if not pin:
        problems.append("install.py: no PINNED_VERSION found")
    else:
        have, want = parse_version(pin), parse_version(latest_tag)
        if have and want and have > want:
            problems.append(f"install.py pins {pin}, ahead of the latest release {latest_tag}")
        elif pin != latest_tag:
            warnings.append(f"install.py pins {pin} while the latest release is {latest_tag} "
                            f"(only used when the API is unreachable)")

    # 6. resolution strategy
    if not resolves_latest(root):
        problems.append("install.py does not resolve releases/latest; a stale default can "
                        "install an older corpus")

    report = {
        "repo": args.repo,
        "latest": latest_tag,
        "releases": rows,
        "problems": problems,
        "warnings": warnings,
        "ok": not problems,
    }
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print(f"repo      {args.repo}")
        print(f"latest    {latest_tag}")
        print(f"pin       {pin}")
        print()
        print(f"{'tag':10}{'assets':>7}  contents")
        for row in rows:
            print(f"{row['tag']:10}{len(row['assets']):>7}  {', '.join(row['assets']) or '—'}")
        print()
        for w in warnings:
            print("WARN     " + w)
        for p in problems:
            print("PROBLEM  " + p)
        print("VERDICT  " + ("consistent" if report["ok"] else "inconsistent"))
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
