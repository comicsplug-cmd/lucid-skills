# Lucid v1 installer for Windows PowerShell.
# Usage: irm https://codeberg.org/comicsplug-cmd/lucid-skills/raw/branch/main/distribution/install.ps1 | iex
#
# Installs the `lucid.exe` binary plus ONLY the compact router skill
# (`lucid-router`, index only) into the chosen skills root. Frameworks are
# installed explicitly. Installed packs are machine-readable only, paired with
# generated prose-free `SKILL.md` discovery handles (frontmatter + CLI contract only).
$ErrorActionPreference = "Stop"

$Repo = if ($env:LUCID_REPO) { $env:LUCID_REPO } else { "https://codeberg.org/comicsplug-cmd/lucid-skills.git" }
$Bin = if ($env:LUCID_BIN_DIR) { $env:LUCID_BIN_DIR } else { Join-Path $env:LOCALAPPDATA "lucid\bin" }
$Root = if ($env:LUCID_SKILLS_ROOT) { $env:LUCID_SKILLS_ROOT } else { Join-Path $env:USERPROFILE ".workbuddy\skills" }

if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw "git is required" }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "Rust cargo is required: https://rustup.rs" }

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("lucid-" + [guid]::NewGuid().ToString("N"))
try {
    git clone --quiet --depth 1 $Repo $Tmp
    if ($LASTEXITCODE -ne 0) { throw "git clone failed" }

    cargo build --release --quiet --locked --manifest-path (Join-Path $Tmp "runtime\Cargo.toml") --bin lucid
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

    New-Item -ItemType Directory -Force -Path $Bin | Out-Null
    $LucidExe = Join-Path $Bin "lucid.exe"
    Copy-Item (Join-Path $Tmp "runtime\target\release\lucid.exe") $LucidExe -Force

    $InstallArgs = @("install", "--source", (Join-Path $Tmp "frameworks"), "--root", $Root, "--router")
    if ($env:LUCID_FRAMEWORKS) { $InstallArgs += @("--frameworks", $env:LUCID_FRAMEWORKS) }
    if ($env:LUCID_ALL -eq "1") { $InstallArgs += "--all" }
    if ($env:LUCID_INCLUDE_DRAFT -eq "1") { $InstallArgs += "--include-draft" }

    & $LucidExe @InstallArgs
    if ($LASTEXITCODE -ne 0) { throw "lucid install failed" }
} finally {
    if (Test-Path $Tmp) { Remove-Item $Tmp -Recurse -Force -ErrorAction SilentlyContinue }
}
