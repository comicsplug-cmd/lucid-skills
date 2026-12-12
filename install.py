#!/usr/bin/env python3
"""Install Lucid Skills and the lucid CLI from GitHub.

One-line bootstrap:

    curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python3 -
    irm https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python -

The installer is plain Python 3.9+ with no third-party dependencies. It resolves the **latest
published release** through the GitHub API, fetches that release archive, replaces only the
skill folders it owns, installs the retrieval tables, and downloads the Rust `lucid` binary for
this platform from the same release.

Version resolution order, highest priority first:

    1. --version TAG            an explicit tag, for pinning or reproducing an older install
    2. LUCID_VERSION env var    same, for scripts
    3. GitHub releases/latest   the default; always the newest published release
    4. PINNED_VERSION           last resort when the API is unreachable

Because the default is resolved at run time, this file never has to be edited to ship a new
corpus — the failure mode where a "latest" install quietly pulled an older tag cannot happen
unless the API is down, and then the run says so before writing anything.
"""

import argparse
import json
import os
import platform
import re
import shutil
import sqlite3
import stat
import sys
import tarfile
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

REPO = "comicsplug-cmd/lucid-skills"
# Only used when the GitHub API cannot be reached. Never the normal path.
PINNED_VERSION = "v3.8.1"
IS_WINDOWS = platform.system() == "Windows"
USER_AGENT = "lucid-installer/2.0"


def api_headers():
    headers = {"User-Agent": USER_AGENT, "Accept": "application/vnd.github+json"}
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token:
        headers["Authorization"] = "Bearer " + token
    return headers


def latest_release_tag(timeout=15):
    """Newest published, non-draft, non-prerelease tag, or None if unknown."""
    url = f"https://api.github.com/repos/{REPO}/releases/latest"
    request = urllib.request.Request(url, headers=api_headers())
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            data = json.loads(response.read().decode("utf-8"))
    except Exception:
        return None
    tag = (data or {}).get("tag_name")
    if not isinstance(tag, str) or not tag:
        return None
    return tag


def parse_version(tag):
    """(3, 5, 1) for 'v3.5.1'; None when the tag is not numeric."""
    if not tag:
        return None
    match = re.match(r"^v?(\d+)\.(\d+)\.(\d+)", tag.strip())
    if not match:
        return None
    return tuple(int(part) for part in match.groups())


def resolve_version(explicit):
    """(tag, how) — explicit flag, env var, GitHub latest, then the pinned fallback."""
    if explicit:
        return explicit, "--version"
    env = os.environ.get("LUCID_VERSION")
    if env:
        return env, "LUCID_VERSION"
    latest = latest_release_tag()
    if latest:
        return latest, "GitHub latest release"
    return PINNED_VERSION, "pinned fallback (GitHub API unreachable)"


def archive_url(version):
    return f"https://github.com/{REPO}/archive/refs/tags/{version}.tar.gz"


def download(url, destination):
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            with open(destination, "wb") as out:
                shutil.copyfileobj(response, out)
    except Exception as exc:
        raise SystemExit(f"download failed: {exc}\n  {url}")


def extract_archive(archive, workdir, version):
    try:
        with tarfile.open(archive, "r:gz") as tar:
            for member in tar.getmembers():
                if member.name.startswith("/") or ".." in Path(member.name).parts:
                    raise SystemExit("archive contains an unsafe path: " + member.name)
            try:
                tar.extractall(workdir, filter="data")  # Python 3.12+
            except TypeError:
                tar.extractall(workdir)  # Python 3.9-3.11
    except tarfile.TarError as exc:
        raise SystemExit("cannot read archive: " + str(exc))
    roots = [p for p in Path(workdir).iterdir() if p.is_dir()]
    if len(roots) != 1:
        raise SystemExit("unexpected archive layout")
    root = roots[0]
    # A release archive is named <repo>-<version>. If the tag and the payload disagree, stop:
    # this is exactly the mismatch that produces a "latest" install of an older corpus.
    expected = "lucid-skills-" + version.lstrip("v")
    if root.name not in (expected, "lucid-skills-" + version):
        raise SystemExit(
            f"archive does not match {version}: expected a top-level '{expected}', "
            f"found '{root.name}'")
    return root


def check_target(path):
    resolved = path.resolve()
    if resolved == Path(resolved.anchor) or resolved == Path.home().resolve():
        raise SystemExit("refusing to install into a root or home directory: " + str(path))


def version_marker(skills_root):
    return skills_root.parent / ".lucid-version"


def installed_version(skills_root):
    marker = version_marker(skills_root)
    if not marker.is_file():
        return None
    try:
        return marker.read_text(encoding="utf-8").strip() or None
    except OSError:
        return None


def guard_downgrade(skills_root, requested, force):
    """Refuse to replace a newer corpus with an older one unless asked explicitly."""
    current = installed_version(skills_root)
    if not current or force:
        return current
    have, want = parse_version(current), parse_version(requested)
    if have and want and want < have:
        raise SystemExit(
            f"installed corpus is {current}, older target is {requested}; refusing to downgrade.\n"
            f"  Re-run with --force to replace {current} anyway, or drop --version to take "
            f"the latest release.")
    return current


def install_skills(source, destination, dry_run):
    check_target(destination)
    sources = sorted(p for p in source.iterdir() if p.is_dir())
    if not sources:
        raise SystemExit("archive has no skills")
    replaced = []
    created = []
    for skill in sources:
        target = destination / skill.name
        if target.exists():
            if not target.is_dir():
                raise SystemExit("not a directory, refusing to replace: " + str(target))
            replaced.append(skill.name)
        else:
            created.append(skill.name)
        if dry_run:
            continue
        if target.exists():
            shutil.rmtree(target)
        shutil.copytree(skill, target)
    return replaced, created


def release_asset():
    """(asset filename, installed binary name) for this platform."""
    system = platform.system()
    machine = platform.machine().lower()
    if system == "Windows" and machine in ("amd64", "x86_64"):
        return "lucid-x86_64-windows.exe", "lucid.exe"
    if system == "Darwin" and machine in ("arm64", "aarch64"):
        return "lucid-aarch64-macos", "lucid"
    if system == "Darwin" and machine in ("x86_64", "amd64"):
        return "lucid-x86_64-macos", "lucid"
    if system == "Linux" and machine in ("x86_64", "amd64"):
        return "lucid-x86_64-linux", "lucid"
    if system == "Linux" and machine in ("aarch64", "arm64"):
        return "lucid-aarch64-linux", "lucid"
    raise SystemExit(
        f"no prebuilt lucid binary for {system}/{platform.machine()}; build from source:\n"
        "  cargo build --release --manifest-path cli/Cargo.toml")


def download_binary(version, workdir):
    asset, binary_name = release_asset()
    url = f"https://github.com/{REPO}/releases/download/{version}/{asset}"
    destination = workdir / asset
    try:
        download(url, destination)
    except SystemExit:
        raise SystemExit(
            f"no lucid binary asset {asset} in release {version}; build from source instead:\n"
            "  cargo build --release --manifest-path cli/Cargo.toml")
    return destination, binary_name, asset


def install_cli(source, binary_name, bin_dir, dry_run):
    check_target(bin_dir)
    if not source.is_file():
        raise SystemExit("downloaded lucid binary is missing")
    target = bin_dir / binary_name
    if not dry_run:
        bin_dir.mkdir(parents=True, exist_ok=True)
        # Remove the pre-Rust Python CLI and its Windows shim: the binary
        # replaces them and nothing else in the bin dir is touched.
        for legacy in ("lucid", "lucid.cmd"):
            stale = bin_dir / legacy
            if stale.is_file():
                stale.unlink()
        shutil.copy2(source, target)
        if not IS_WINDOWS:
            target.chmod(target.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return target


def install_retrieval(source, destination, dry_run):
    """Copy the curated retrieval tables beside the skills root.

    Additive and optional: archives without a retrieval/ directory install
    exactly as before. The sqlite index is derived from these tables plus the
    markdown corpus by `lucid index`; nothing derived is shipped.
    """
    if not source.is_dir():
        return []
    check_target(destination)
    tables = sorted(p for p in source.iterdir() if p.is_file() and p.suffix == ".tsv")
    if dry_run:
        return [p.name for p in tables]
    destination.mkdir(parents=True, exist_ok=True)
    for table in tables:
        shutil.copy2(table, destination / table.name)
    return [p.name for p in tables]


def path_hint(bin_dir):
    if str(bin_dir).lower() in [p.lower() for p in os.environ.get("PATH", "").split(os.pathsep) if p]:
        return None
    if IS_WINDOWS:
        return ('$env:Path += ";' + str(bin_dir) + '"   (current session)\n'
                '[Environment]::SetEnvironmentVariable("Path", '
                '[Environment]::GetEnvironmentVariable("Path","User") + ";' + str(bin_dir) + '", "User")'
                '   (persistent)')
    return 'export PATH="' + str(bin_dir) + ':$PATH"   (add to your shell profile)'


def corpus_fingerprint(root, only=None):
    """FNV-1a over sorted relative paths + file bytes of owned skills. Must match the CLI's."""
    h = 0xcbf29ce484222325
    tops = only if only is not None else None
    files = []
    for pth in root.rglob("*.md"):
        rel = pth.relative_to(root)
        if tops is None or rel.parts[0] in tops:
            files.append(rel.as_posix())
    files = sorted(files)
    for rel in files:
        for b in rel.encode() + b"\0" + (root / rel).read_bytes() + b"\0":
            h = ((h ^ b) * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return format(h, "016x")


def install_index(version, skills_root, owned, dry_run):
    """Best-effort prebuilt search index from the release; older releases have none."""
    dest_dir = skills_root.parent / "index"
    if dry_run:
        return f"would try prebuilt index for {version}"
    tmp = dest_dir / "lucid-index-download.db"
    try:
        dest_dir.mkdir(parents=True, exist_ok=True)
        download(f"https://github.com/{REPO}/releases/download/{version}/lucid-index.db", tmp)
        con = sqlite3.connect(str(tmp))
        row = con.execute("SELECT value FROM meta WHERE key='fingerprint'").fetchone()
        con.close()
        if row and row[0] == corpus_fingerprint(skills_root, owned):
            tmp.replace(dest_dir / "lucid.db")
            return f"prebuilt index installed ({version})"
        tmp.unlink(missing_ok=True)
        return "prebuilt index stale for installed skills - run: lucid index"
    except (Exception, SystemExit):
        try:
            tmp.unlink(missing_ok=True)
        except Exception:
            pass
        return f"no prebuilt index for {version} - run: lucid index"



def main():
    parser = argparse.ArgumentParser(
        description="Install Lucid Skills and the lucid CLI, latest release by default")
    parser.add_argument("--version", help="pin a release tag (default: the latest published release)")
    parser.add_argument("--skills-root", help="skills directory")
    parser.add_argument("--bin-dir", help="CLI install directory")
    parser.add_argument("--force", action="store_true", help="allow replacing a newer corpus")
    parser.add_argument("--dry-run", action="store_true", help="print the plan without writing")
    args = parser.parse_args()

    if sys.version_info < (3, 9):
        raise SystemExit("Python 3.9 or newer is required")

    version, source = resolve_version(args.version)

    config_dir = os.environ.get("WORKBUDDY_CONFIG_DIR")
    skills_root = Path(args.skills_root).expanduser() if args.skills_root else (
        Path(config_dir).expanduser() / "skills" if config_dir
        else Path.home() / ".workbuddy-ai" / "skills"
    )
    bin_dir = Path(args.bin_dir).expanduser() if args.bin_dir else Path.home() / ".local" / "bin"

    current = guard_downgrade(skills_root, version, args.force)

    print("version   " + version + "   (" + source + ")")
    if current:
        print("installed " + current + "   (will be replaced)")
    print("skills    " + str(skills_root))
    print("cli       " + str(bin_dir / release_asset()[1]))

    with tempfile.TemporaryDirectory() as work:
        workdir = Path(work)
        archive = workdir / "corpus.tar.gz"
        download(archive_url(version), archive)
        root = extract_archive(archive, workdir, version)
        source_skills = root / "skills"
        if not source_skills.exists():
            raise SystemExit("archive has no skills/ directory")
        binary, binary_name, asset = download_binary(version, workdir)

        replaced, created = install_skills(source_skills, skills_root, args.dry_run)
        cli = install_cli(binary, binary_name, bin_dir, args.dry_run)
        retrieval_dest = skills_root.parent / "retrieval"
        retrieval_tables = install_retrieval(root / "retrieval", retrieval_dest, args.dry_run)
        index_note = install_index(version, skills_root, set(replaced + created), args.dry_run)

    prefix = "PLAN " if args.dry_run else ""
    print(prefix + "skills    " + str(len(replaced) + len(created)) +
          " total: " + str(len(created)) + " new, " + str(len(replaced)) + " replaced")
    print(prefix + "cli       " + str(cli) + f" ({asset} from {version})")
    if retrieval_tables:
        print(prefix + "retrieval " + str(retrieval_dest) + ": " +
              ", ".join(retrieval_tables))
    if index_note:
        print(prefix + "index     " + index_note)

    if args.dry_run:
        print("dry run: nothing written")
        return

    version_marker(skills_root).write_text(version + "\n", encoding="utf-8")

    hint = path_hint(bin_dir)
    if hint:
        print("\n" + bin_dir.name + " is not on PATH. To fix:\n  " + hint)
    print("\nVerify with:  lucid doctor")
    print("Restart the client afterwards so its skill index reloads.")


if __name__ == "__main__":
    main()
