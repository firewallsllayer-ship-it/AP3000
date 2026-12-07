$ErrorActionPreference = "Stop"
Write-Host "Universal Monitor setup"
$missing = @()
foreach ($tool in @("git", "rustc", "cargo")) {
    if (Get-Command $tool -ErrorAction SilentlyContinue) {
        $version = & $tool --version
        Write-Host "OK: $version"
    } else {
        Write-Host "MISSING: $tool"
        $missing += $tool
    }
}
if ($missing.Count -gt 0) {
    Write-Host "Install Git: https://git-scm.com/downloads/win"
    Write-Host "Install Rust: https://rustup.rs/"
    Write-Host "For MSVC builds install Visual Studio Build Tools with Desktop development with C++."
    exit 1
}
cargo fetch --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo run --locked --release
exit $LASTEXITCODE
