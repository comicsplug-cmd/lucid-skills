# Lucid installer for Windows PowerShell.
# Usage: irm https://codeberg.org/comicsplug-cmd/lucid-skills-v4/raw/branch/main/install.ps1 | iex
$ErrorActionPreference = "Stop"

$Repo = if ($env:LUCID_REPO) { $env:LUCID_REPO } else { "https://codeberg.org/comicsplug-cmd/lucid-skills-v4.git" }
$Data = Join-Path $env:LOCALAPPDATA "lucid"
$Bin = if ($env:LUCID_BIN_DIR) { $env:LUCID_BIN_DIR } else { Join-Path $env:LOCALAPPDATA "lucid\bin" }

if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw "git is required" }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "Rust cargo is required: https://rustup.rs" }

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("lucid-" + [guid]::NewGuid().ToString("N"))
git clone --depth 1 $Repo $Tmp
cargo build --release --quiet --manifest-path (Join-Path $Tmp "Cargo.toml") --bin lucid

New-Item -ItemType Directory -Force -Path $Bin, (Join-Path $Data "Domains") | Out-Null
Copy-Item (Join-Path $Tmp "target\release\lucid.exe") (Join-Path $Bin "lucid.exe") -Force
Copy-Item (Join-Path $Tmp "Domains\*") (Join-Path $Data "Domains") -Recurse -Force
& (Join-Path $Bin "lucid.exe") install --domains (Join-Path $Data "Domains") --auto

Remove-Item $Tmp -Recurse -Force
Write-Host ""
Write-Host "Lucid is installed at $(Join-Path $Bin 'lucid.exe')."
Write-Host "Add $Bin to PATH if it is not already."
