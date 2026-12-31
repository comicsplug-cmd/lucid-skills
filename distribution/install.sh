#!/bin/sh
# Lucid v1 installer for Linux and macOS.
# Usage: curl -fsSL https://codeberg.org/comicsplug-cmd/lucid-skills/raw/branch/main/distribution/install.sh | sh
#
# Installs the `lucid` binary plus ONLY the compact router skill (`lucid-router`,
# index only) into LUCID_SKILLS_ROOT. Frameworks are installed explicitly.
# Installed packs are machine-readable only, paired with generated prose-free
# `SKILL.md` discovery handles (frontmatter + CLI contract only).
#
# Optional environment variables:
#   LUCID_REPO            git repository URL (default Codeberg lucid-skills)
#   LUCID_BIN_DIR         where to place the lucid binary (default ~/.local/bin)
#   LUCID_SKILLS_ROOT     skills root (default ~/.workbuddy/skills)
#   LUCID_FRAMEWORKS      comma-separated framework ids to install
#   LUCID_ALL=1           install every active framework
#   LUCID_INCLUDE_DRAFT=1 allow draft frameworks (not active)
set -eu

REPO="${LUCID_REPO:-https://codeberg.org/comicsplug-cmd/lucid-skills.git}"
BIN="${LUCID_BIN_DIR:-$HOME/.local/bin}"
ROOT="${LUCID_SKILLS_ROOT:-$HOME/.workbuddy/skills}"

command -v git >/dev/null 2>&1 || { echo "error: git is required" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || { echo "error: Rust cargo is required: https://rustup.rs" >&2; exit 1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

git clone --quiet --depth 1 "$REPO" "$tmp/src"
cargo build --release --quiet --locked --manifest-path "$tmp/src/runtime/Cargo.toml" --bin lucid

mkdir -p "$BIN"
cp "$tmp/src/runtime/target/release/lucid" "$BIN/lucid"
chmod +x "$BIN/lucid"

set -- install --source "$tmp/src/frameworks" --root "$ROOT" --router
if [ -n "${LUCID_FRAMEWORKS:-}" ]; then
    set -- "$@" --frameworks "$LUCID_FRAMEWORKS"
fi
if [ "${LUCID_ALL:-0}" = "1" ]; then
    set -- "$@" --all
fi
if [ "${LUCID_INCLUDE_DRAFT:-0}" = "1" ]; then
    set -- "$@" --include-draft
fi

"$BIN/lucid" "$@"
