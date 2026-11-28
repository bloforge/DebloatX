# Builds the release binary and packs it with the docs and patch files into dist/.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

cargo build --release --features gui
if ($LASTEXITCODE -ne 0) { throw "build failed" }

$dist = "dist"
$stage = Join-Path $dist "debloatx-windows-x64"
Remove-Item -Recurse -Force $dist -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item "target\release\debloatx-gui.exe" $stage
Copy-Item "target\release\debloatx.exe" $stage
Copy-Item "README.md", "LICENSE", "CHANGELOG.md" $stage
Copy-Item "patches" -Destination (Join-Path $stage "patches") -Recurse

$zip = Join-Path $dist "debloatx-windows-x64.zip"
Compress-Archive -Path "$stage\*" -DestinationPath $zip
Remove-Item -Recurse -Force $stage

$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
Write-Host "wrote $zip"
Write-Host "sha256 $hash"
