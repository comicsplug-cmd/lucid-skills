#!/usr/bin/env python3
"""Install Lucid Skills and the lucid CLI from GitHub.

One-line bootstrap:

    curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python3 -
    irm https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python -

The installer is plain Python 3.9+ with no third-party dependencies. It fetches a tagged
release archive, replaces only the 24 skill folders it owns, and installs the CLI.
"""

import argparse
import os
import platform
import shutil
import stat
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path

REPO = "comicsplug-cmd/lucid-skills"
DEFAULT_VERSION = os.environ.get("LUCID_VERSION", "v3.0.1")
IS_WINDOWS = platform.system() == "Windows"


def archive_url(version):
    return f"https://github.com/{REPO}/archive/refs/tags/{version}.tar.gz"


def download(url, destination):
    request = urllib.request.Request(url, headers={"User-Agent": "lucid-installer/1.0"})
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            with open(destination, "wb") as out:
                shutil.copyfileobj(response, out)
    except Exception as exc:
        raise SystemExit(f"download failed: {exc}\n  {url}")


def extract_archive(archive, workdir):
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
    return roots[0]


def check_target(path):
    resolved = path.resolve()
    if resolved == Path(resolved.anchor) or resolved == Path.home().resolve():
        raise SystemExit("refusing to install into a root or home directory: " + str(path))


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


def install_cli(source, bin_dir, dry_run):
    check_target(bin_dir)
    if not source.is_file():
        raise SystemExit("archive has no cli/lucid")
    target = bin_dir / "lucid"
    shim = bin_dir / "lucid.cmd"
    if not dry_run:
        bin_dir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
        target.chmod(target.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
        if IS_WINDOWS:
            shim.write_bytes(b'@echo off\r\npython "%~dp0lucid" %*\r\n')
    return target, shim if IS_WINDOWS else None


def install_retrieval(source_root, skills_root, dry_run):
    """The curated trigger sentences live beside skills/, not inside it, so the
    corpus directories stay exactly as authored."""
    source = source_root / "retrieval"
    if not source.is_dir():
        return None
    target = skills_root.parent / "retrieval"
    if dry_run:
        return target
    if target.exists():
        shutil.rmtree(target)
    shutil.copytree(source, target)
    return target


def build_index(cli, dry_run):
    """Build the SQLite FTS5 index. Failure is a warning, not an install
    failure: the CLI falls back to scanning the markdown."""
    if dry_run:
        return "skipped (dry run)"
    import subprocess
    try:
        p = subprocess.run([sys.executable, str(cli), "index"],
                           capture_output=True, text=True, timeout=120)
    except Exception as exc:  # pragma: no cover - environment dependent
        return "skipped (" + str(exc) + ")"
    if p.returncode != 0:
        return "skipped (" + (p.stderr.strip().splitlines() or ["unknown error"])[-1] + ")"
    return p.stdout.strip() or "ok"


def path_hint(bin_dir):
    if str(bin_dir).lower() in [p.lower() for p in os.environ.get("PATH", "").split(os.pathsep) if p]:
        return None
    if IS_WINDOWS:
        return ('$env:Path += ";' + str(bin_dir) + '"   (current session)\n'
                '[Environment]::SetEnvironmentVariable("Path", '
                '[Environment]::GetEnvironmentVariable("Path","User") + ";' + str(bin_dir) + '", "User")'
                '   (persistent)')
    return 'export PATH="' + str(bin_dir) + ':$PATH"   (add to your shell profile)'


def main():
    parser = argparse.ArgumentParser(description="Install Lucid Skills and the lucid CLI")
    parser.add_argument("--version", default=DEFAULT_VERSION,
                        help="release tag (default: " + DEFAULT_VERSION + ", or LUCID_VERSION)")
    parser.add_argument("--skills-root", help="skills directory")
    parser.add_argument("--bin-dir", help="CLI install directory")
    parser.add_argument("--dry-run", action="store_true", help="print the plan without writing")
    args = parser.parse_args()

    if sys.version_info < (3, 9):
        raise SystemExit("Python 3.9 or newer is required")

    config_dir = os.environ.get("WORKBUDDY_CONFIG_DIR")
    skills_root = Path(args.skills_root).expanduser() if args.skills_root else (
        Path(config_dir).expanduser() / "skills" if config_dir
        else Path.home() / ".workbuddy-ai" / "skills"
    )
    bin_dir = Path(args.bin_dir).expanduser() if args.bin_dir else Path.home() / ".local" / "bin"

    print("version   " + args.version)
    print("skills    " + str(skills_root))
    print("cli       " + str(bin_dir / "lucid"))

    with tempfile.TemporaryDirectory() as work:
        workdir = Path(work)
        archive = workdir / "corpus.tar.gz"
        download(archive_url(args.version), archive)
        root = extract_archive(archive, workdir)
        source_skills = root / "skills"
        source_cli = root / "cli" / "lucid"
        if not source_skills.exists():
            raise SystemExit("archive has no skills/ directory")

        replaced, created = install_skills(source_skills, skills_root, args.dry_run)
        retrieval = install_retrieval(root, skills_root, args.dry_run)
        cli, shim = install_cli(source_cli, bin_dir, args.dry_run)
        index = build_index(cli, args.dry_run) if not args.dry_run else "skipped (dry run)"

    prefix = "PLAN " if args.dry_run else ""
    print(prefix + "skills    " + str(len(replaced) + len(created)) +
          " total: " + str(len(created)) + " new, " + str(len(replaced)) + " replaced")
    print(prefix + "retrieval " + (str(retrieval) if retrieval else "not in release"))
    print(prefix + "cli       " + str(cli) + (" + " + str(shim) if shim else ""))
    print(prefix + "index     " + index)

    if args.dry_run:
        print("dry run: nothing written")
        return

    hint = path_hint(bin_dir)
    if hint:
        print("\n" + bin_dir.name + " is not on PATH. To fix:\n  " + hint)
    print("\nVerify with:  lucid doctor")
    print("Restart the client afterwards so its skill index reloads.")


if __name__ == "__main__":
    main()
