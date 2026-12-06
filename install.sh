#!/usr/bin/env bash
# Lucid Skills — one-command installer.
#
#   curl -fsSL https://raw.githubusercontent.com/comicsplug-cmd/lucid-skills/main/install.sh | bash
#
#   ./install.sh                              # install into every harness found
#   ./install.sh --platform workbuddy         # one harness
#   ./install.sh --dir /tmp/test --dry-run    # verify without writing to a harness
#   ./install.sh --force                      # overwrite existing skills
#
# What it does, in this order, and why:
#   1. finds or fetches a checkout  — a piped script has no repo around it
#   2. detects harnesses            — installing where nothing can read SKILL.md is wasted work
#   3. installs orchestrator first  — its registry is what the agents are routed from
#
# No sudo. Nothing is written outside $HOME except the --dir you name. Re-running is safe:
# existing skills are skipped unless --force.
set -euo pipefail

REPO_URL="${LUCID_REPO:-https://github.com/comicsplug-cmd/lucid-skills.git}"
REF="${LUCID_REF:-main}"
HOME_DIR="${LUCID_HOME:-$HOME/.lucid-skills}"
PLATFORM="${LUCID_PLATFORM:-}"
DEST=""
FORCE=0
DRY=0

say()  { printf '%s\n' "$*"; }
step() { printf '\n\033[1m%s\033[0m\n' "$*"; }
warn() { printf '\033[33mwarning:\033[0m %s\n' "$*" >&2; }
die()  { printf '\033[31merror:\033[0m %s\n' "$*" >&2; exit 1; }

usage() {
  sed -n '2,18p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
}

while [ $# -gt 0 ]; do
  case "$1" in
    --platform) PLATFORM="${2:-}"; shift 2 ;;
    --dir)      DEST="${2:-}";     shift 2 ;;
    --ref)      REF="${2:-}";      shift 2 ;;
    --home)     HOME_DIR="${2:-}"; shift 2 ;;
    --force)    FORCE=1; shift ;;
    --dry-run)  DRY=1; shift ;;
    -h|--help)  usage ;;
    *) die "unknown option '$1' (try --help)" ;;
  esac
done

# ---------------------------------------------------------------- prerequisites
step "Checking prerequisites"

command -v python3 >/dev/null 2>&1 || die "python3 not found. Install Python 3.8+ and re-run."
PYV="$(python3 -c 'import sys; print("%d.%d" % sys.version_info[:2])')"
python3 -c 'import sys; sys.exit(0 if sys.version_info >= (3, 8) else 1)' \
  || die "python3 $PYV is too old; 3.8+ is required."
say "  python3 $PYV"

# ---------------------------------------------------------------- source tree
step "Locating the source tree"

SELF_DIR=""
if [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "${BASH_SOURCE[0]}" ]; then
  SELF_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" 2>/dev/null && pwd || true)"
fi

if [ -n "$SELF_DIR" ] && [ -f "$SELF_DIR/tools/aiskill/aiskill.py" ]; then
  SRC="$SELF_DIR"
  say "  using this checkout: $SRC"
else
  command -v git >/dev/null 2>&1 || die "git not found, and no checkout beside this script."
  SRC="$HOME_DIR"
  if [ -d "$SRC/.git" ]; then
    if [ -n "$(git -C "$SRC" status --porcelain 2>/dev/null)" ]; then
      warn "local changes in $SRC — not updating, installing what is there"
    else
      say "  updating $SRC ($REF)"
      git -C "$SRC" fetch --quiet --depth 1 origin "$REF"
      git -C "$SRC" checkout --quiet "$REF"
      git -C "$SRC" reset --quiet --hard "origin/$REF"
    fi
  else
    say "  cloning $REPO_URL ($REF) → $SRC"
    git clone --quiet --depth 1 --branch "$REF" "$REPO_URL" "$SRC" \
      || die "clone failed. Check the URL and your network, or set LUCID_REPO."
  fi
fi

CLI="$SRC/tools/aiskill/aiskill.py"
[ -f "$CLI" ] || die "no aiskill CLI at $CLI — the checkout looks incomplete."

# ---------------------------------------------------------------- harnesses
step "Detecting harnesses"

if [ -n "$PLATFORM" ]; then
  TARGETS="$PLATFORM"
  say "  requested: $PLATFORM"
elif [ -n "$DEST" ]; then
  TARGETS="workbuddy"          # arbitrary; --dir bypasses the presence check
  say "  --dir given: installing to $DEST"
else
  TARGETS="$(python3 "$CLI" detect --json 2>/dev/null \
    | python3 -c 'import json,sys; print(" ".join(json.load(sys.stdin).get("installable", [])))' \
    || true)"
  if [ -z "$TARGETS" ]; then
    die "no harness with a readable skills directory was found.
       Known harnesses: workbuddy, codebuddy, codex, claude, copilot, gemini, opencode, agents, hermes.
       Install one, or pass --platform <id>, or --dir <path> to write somewhere specific."
  fi
  say "  installable: $TARGETS"
fi

# ---------------------------------------------------------------- install
INSTALL_ARGS=()
[ "$FORCE" = 1 ] && INSTALL_ARGS+=(--force)
[ "$DRY" = 1 ] && INSTALL_ARGS+=(--dry-run)

RC=0
for p in $TARGETS; do
  step "Installing → $p"
  if [ -n "$DEST" ]; then
    python3 "$CLI" install --platform "$p" --dest "$DEST/skills" "${INSTALL_ARGS[@]}" || RC=$?
  else
    python3 "$CLI" install --platform "$p" "${INSTALL_ARGS[@]}" || RC=$?
  fi
done

step "Done"
if [ "$DRY" = 1 ]; then
  say "  dry run — nothing was written."
  exit "$RC"
fi

say "  Skills are installed. The harness reads them at startup, so restart it."
say "  Then, in a session:"
say "    \"Plan this: <objective>. Then delegate it.\""
say ""
say "  Record how this harness may summon an agent (the one thing no script can detect):"
say "    python3 $CLI doctor --platform ${PLATFORM:-workbuddy} --set-mode spawn"
say ""
say "  Source tree kept at: $SRC"
say "  Update later:        $SRC/install.sh --force"
exit "$RC"
