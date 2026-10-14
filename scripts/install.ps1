$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo not found. Install Rust first: https://rustup.rs"
    exit 1
}

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $repoRoot
cargo build --release

$binDir = if ($env:WATSON_INSTALL_DIR) { $env:WATSON_INSTALL_DIR } else { Join-Path $env:USERPROFILE "bin" }
New-Item -ItemType Directory -Force -Path $binDir | Out-Null
Copy-Item (Join-Path $repoRoot "target\release\watson.exe") (Join-Path $binDir "watson.exe") -Force

Write-Host "Installed watson to $(Join-Path $binDir 'watson.exe')"

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$binDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$binDir", "User")
    Write-Host "Added $binDir to your user PATH. Restart your terminal for it to take effect."
}
