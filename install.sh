#!/bin/sh
# Lucid installer for Linux and macOS.
# Usage: curl -fsSL https://codeberg.org/comicsplug-cmd/lucid-skills-v4/raw/branch/main/install.sh | sh
set -eu

REPO="${LUCID_REPO:-https://codeberg.org/comicsplug-cmd/lucid-skills-v4.git}"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/lucid"
BIN="${LUCID_BIN_DIR:-$HOME/.local/bin}"

command -v git >/dev/null 2>&1 || { echo "error: git is required" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || { echo "error: Rust cargo is required: https://rustup.rs" >&2; exit 1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

git clone --depth 1 "$REPO" "$tmp/src"
cargo build --release --quiet --manifest-path "$tmp/src/Cargo.toml" --bin lucid

mkdir -p "$BIN" "$DATA/Domains"
cp "$tmp/src/target/release/lucid" "$BIN/lucid"
chmod +x "$BIN/lucid"
cp -R "$tmp/src/Domains/." "$DATA/Domains/"

"$BIN/lucid" install --domains "$DATA/Domains" --auto
printf '\nLucid is installed at %s.\nAdd %s to PATH if it is not already.\n' "$BIN/lucid" "$BIN"
