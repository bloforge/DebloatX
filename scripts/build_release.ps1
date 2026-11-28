# Builds both programs and packs them, with the docs and patch files, into dist/.
# Writes SHA256SUMS.txt next to the zip, so people can check what they downloaded.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

cargo build --release --features gui
if ($LASTEXITCODE -ne 0) { throw "build failed" }

$version = (Select-String -Path "Cargo.toml" -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$dist = "dist"
$name = "debloatx-$version-windows-x64"
$stage = Join-Path $dist $name

Remove-Item -Recurse -Force $dist -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item "target\release\debloatx-gui.exe" $stage
Copy-Item "target\release\debloatx.exe" $stage
Copy-Item "README.md", "LICENSE", "CHANGELOG.md" $stage
Copy-Item "patches", "docs" -Destination $stage -Recurse

# .NET writes forward slashes inside the zip, which every unzip tool reads. Compress-Archive
# in Windows PowerShell 5.1 writes backslashes, which some tools can't open.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = Join-Path $dist "$name.zip"
[System.IO.Compression.ZipFile]::CreateFromDirectory((Resolve-Path $stage).Path, (Join-Path (Resolve-Path $dist).Path "$name.zip"))
Remove-Item -Recurse -Force $stage

$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
"$hash  $(Split-Path $zip -Leaf)" | Set-Content -Path (Join-Path $dist "SHA256SUMS.txt") -Encoding ascii

Write-Host "wrote $zip"
Write-Host "sha256 $hash"
