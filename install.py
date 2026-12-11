#!/usr/bin/env python3
"""Install Lucid Skills and the lucid CLI from GitHub.

One-line bootstrap:

    curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python3 -
    irm https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.py | python -

The installer is plain Python 3.9+ with no third-party dependencies. It fetches a tagged
release archive, replaces only the 24 skill folders it owns, installs the retrieval tables,
and downloads the Rust `lucid` binary for this platform from the same release.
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
DEFAULT_VERSION = os.environ.get("LUCID_VERSION", "v3.5.1")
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
    print("cli       " + str(bin_dir / release_asset()[1]))

    with tempfile.TemporaryDirectory() as work:
        workdir = Path(work)
        archive = workdir / "corpus.tar.gz"
        download(archive_url(args.version), archive)
        root = extract_archive(archive, workdir)
        source_skills = root / "skills"
        if not source_skills.exists():
            raise SystemExit("archive has no skills/ directory")
        binary, binary_name, asset = download_binary(args.version, workdir)

        replaced, created = install_skills(source_skills, skills_root, args.dry_run)
        cli = install_cli(binary, binary_name, bin_dir, args.dry_run)
        retrieval_dest = skills_root.parent / "retrieval"
        retrieval_tables = install_retrieval(root / "retrieval", retrieval_dest, args.dry_run)

    prefix = "PLAN " if args.dry_run else ""
    print(prefix + "skills    " + str(len(replaced) + len(created)) +
          " total: " + str(len(created)) + " new, " + str(len(replaced)) + " replaced")
    print(prefix + "cli       " + str(cli) + f" ({asset} from {args.version})")
    if retrieval_tables:
        print(prefix + "retrieval " + str(retrieval_dest) + ": " +
              ", ".join(retrieval_tables))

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
