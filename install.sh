#!/bin/sh
# Lucid installer for Linux and macOS.
# Usage: curl -fsSL https://codeberg.org/comicsplug-cmd/lucid-skills/raw/branch/main/install.sh | sh
#
# Default installs the `lucid` binary plus ONLY the small gateway router skill
# (`lucid`) and single updater skill (`lucid-updater`) into detected harness skill
# directories. It never copies Domains/ or creates ~/.local/share/lucid/Domains.
#
# Optional environment variables:
#   LUCID_REPO            git repository URL (default Codeberg lucid-skills)
#   LUCID_BIN_DIR         where to place the lucid binary (default ~/.local/bin)
#   LUCID_DOMAINS         comma-separated domain IDs to install, e.g. "cli,database"
#   LUCID_THEME           install one theme bundle, e.g. "software"
#   LUCID_ALL=1           install all active domains
#   LUCID_INCLUDE_DRAFT=1 allow draft domains (for future domains not yet active)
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

set -- install --source "$tmp/src/Domains" --auto --router
if [ -n "${LUCID_DOMAINS:-}" ]; then
    set -- "$@" --domains "$LUCID_DOMAINS"
fi
if [ -n "${LUCID_THEME:-}" ]; then
    set -- "$@" --theme "$LUCID_THEME"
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
printf 'Install domain packs explicitly with: lucid install --domains a,b --root <skills-dir> (add --include-draft for draft domains).\n'
