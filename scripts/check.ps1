# Runs the same checks as CI on Windows. Stops at the first failure.
# The shell script (scripts/check.sh) covers the Rust, JavaScript, and Python parts on any system.

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

function Invoke-Step($name, [scriptblock]$command) {
    Write-Host ""
    Write-Host "== $name"
    & $command
    if ($LASTEXITCODE -ne 0) { throw "$name failed" }
}

Invoke-Step "rust: formatting" { cargo fmt --check }
Invoke-Step "rust: clippy" { cargo clippy --all-targets -- -D warnings }
Invoke-Step "rust: clippy with the window" { cargo clippy --features gui --all-targets -- -D warnings }
Invoke-Step "rust: tests" { cargo test --all-targets }
Invoke-Step "javascript: the browser builds the same .reg as the program" { node site/test/build-reg.test.js }
Invoke-Step "python: the patch checker" { python -m unittest discover -s tools -p "test_*.py" }

Write-Host ""
Write-Host "all checks passed"
