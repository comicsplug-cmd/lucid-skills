#!/bin/sh
# Lucid installer for Linux and macOS.
# Usage: curl -fsSL https://codeberg.org/comicsplug-cmd/lucid-skills/raw/branch/main/install.sh | sh
#
# Default installs the `lucid` binary plus ONLY the small gateway router skill
# (`lucid`) and single updater skill (`lucid-updater`) into detected harness skill
# directories. Frameworks are installed explicitly, never wholesale.
#
# Optional environment variables:
#   LUCID_REPO            git repository URL (default Codeberg lucid-skills)
#   LUCID_BIN_DIR         where to place the lucid binary (default ~/.local/bin)
#   LUCID_FRAMEWORKS      comma-separated framework IDs to install, e.g. "color-theory"
#   LUCID_ALL=1           install every active framework
#   LUCID_INCLUDE_DRAFT=1 allow draft frameworks (not yet active)
#   LUCID_NO_UPDATER=1    skip installing the lucid-updater skill
set -eu

REPO="${LUCID_REPO:-https://codeberg.org/comicsplug-cmd/lucid-skills.git}"
BIN="${LUCID_BIN_DIR:-$HOME/.local/bin}"

command -v git >/dev/null 2>&1 || { echo "error: git is required" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || { echo "error: Rust cargo is required: https://rustup.rs" >&2; exit 1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

git clone --quiet --depth 1 "$REPO" "$tmp/src"
cargo build --release --quiet --locked --manifest-path "$tmp/src/Cargo.toml" --bin lucid

mkdir -p "$BIN"
cp "$tmp/src/target/release/lucid" "$BIN/lucid"
chmod +x "$BIN/lucid"

set -- install --source "$tmp/src/Frameworks" --router
if [ -n "${LUCID_FRAMEWORKS:-}" ]; then
    set -- "$@" --frameworks "$LUCID_FRAMEWORKS"
fi
if [ "${LUCID_ALL:-0}" = "1" ]; then
    set -- "$@" --all
fi
if [ "${LUCID_INCLUDE_DRAFT:-0}" = "1" ]; then
    set -- "$@" --include-draft
fi
if [ "${LUCID_NO_UPDATER:-0}" = "1" ]; then
    set -- "$@" --no-updater
fi

"$BIN/lucid" "$@"
printf '\nLucid is installed at %s.\nAdd %s to PATH if it is not already.\n' "$BIN/lucid" "$BIN"
printf 'Install frameworks explicitly with: lucid install --frameworks a,b --source <repo>/Frameworks --root <skills-dir>\n'
