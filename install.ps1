# Lucid installer for Windows PowerShell.
# Usage: irm https://codeberg.org/comicsplug-cmd/lucid-skills/raw/branch/main/install.ps1 | iex
#
# Default installs the `lucid.exe` binary plus ONLY the small gateway router skill
# (`lucid`) and single updater skill (`lucid-updater`) into detected harness skill
# directories. It never copies Domains/ or creates a global Domains store.
#
# Optional environment variables:
#   LUCID_REPO, LUCID_BIN_DIR, LUCID_DOMAINS ("cli,database"), LUCID_THEME,
#   LUCID_ALL ("1"), LUCID_INCLUDE_DRAFT ("1"), LUCID_NO_UPDATER ("1")
$ErrorActionPreference = "Stop"

$Repo = if ($env:LUCID_REPO) { $env:LUCID_REPO } else { "https://codeberg.org/comicsplug-cmd/lucid-skills.git" }
$Bin = if ($env:LUCID_BIN_DIR) { $env:LUCID_BIN_DIR } else { Join-Path $env:LOCALAPPDATA "lucid\bin" }

if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw "git is required" }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "Rust cargo is required: https://rustup.rs" }

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("lucid-" + [guid]::NewGuid().ToString("N"))
try {
    git clone --quiet --depth 1 $Repo $Tmp
    if ($LASTEXITCODE -ne 0) { throw "git clone failed" }

    cargo build --release --quiet --locked --manifest-path (Join-Path $Tmp "Cargo.toml") --bin lucid
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

    New-Item -ItemType Directory -Force -Path $Bin | Out-Null
    $LucidExe = Join-Path $Bin "lucid.exe"
    Copy-Item (Join-Path $Tmp "target\release\lucid.exe") $LucidExe -Force

    $InstallArgs = @("install", "--source", (Join-Path $Tmp "Domains"), "--auto", "--router")
    if ($env:LUCID_DOMAINS) { $InstallArgs += @("--domains", $env:LUCID_DOMAINS) }
    if ($env:LUCID_THEME) { $InstallArgs += @("--theme", $env:LUCID_THEME) }
    if ($env:LUCID_ALL -eq "1") { $InstallArgs += "--all" }
    if ($env:LUCID_INCLUDE_DRAFT -eq "1") { $InstallArgs += "--include-draft" }
    if ($env:LUCID_NO_UPDATER -eq "1") { $InstallArgs += "--no-updater" }

    & $LucidExe @InstallArgs
    if ($LASTEXITCODE -ne 0) { throw "lucid install failed" }
} finally {
    if (Test-Path $Tmp) { Remove-Item $Tmp -Recurse -Force -ErrorAction SilentlyContinue }
}

Write-Host ""
Write-Host "Lucid is installed at $(Join-Path $Bin 'lucid.exe')."
Write-Host "Add $Bin to PATH if it is not already."
Write-Host "Install domain packs explicitly with: lucid install --domains a,b --root <skills-dir> (add --include-draft for draft domains)."
