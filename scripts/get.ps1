$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo not found. Install Rust first: https://rustup.rs"
    exit 1
}
if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Error "git not found. Install git first."
    exit 1
}

$repoUrl = if ($env:WATSON_REPO_URL) { $env:WATSON_REPO_URL } else { "https://codeberg.org/LikeCapitalism/watson.git" }
$workDir = Join-Path $env:TEMP ("watson-install-" + [guid]::NewGuid())
git clone --depth 1 $repoUrl $workDir

try {
    Set-Location $workDir
    cargo build --release

    $binDir = if ($env:WATSON_INSTALL_DIR) { $env:WATSON_INSTALL_DIR } else { Join-Path $env:USERPROFILE "bin" }
    New-Item -ItemType Directory -Force -Path $binDir | Out-Null
    Copy-Item (Join-Path $workDir "target\release\watson.exe") (Join-Path $binDir "watson.exe") -Force

    Write-Host "Installed watson to $(Join-Path $binDir 'watson.exe')"

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($userPath -notlike "*$binDir*") {
        [Environment]::SetEnvironmentVariable("Path", "$userPath;$binDir", "User")
        Write-Host "Added $binDir to your user PATH. Restart your terminal for it to take effect."
    }
} finally {
    Set-Location $env:TEMP
    Remove-Item -Recurse -Force $workDir
}
