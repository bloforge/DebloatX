# Runs the same checks as CI. Stops at the first failure.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

cargo fmt --check
if ($LASTEXITCODE -ne 0) { throw "formatting check failed, run cargo fmt" }

cargo clippy --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "clippy failed" }

cargo clippy --features gui --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "clippy failed with the window enabled" }

cargo test --all-targets
if ($LASTEXITCODE -ne 0) { throw "tests failed" }

Write-Host "all checks passed"
