# Installs debloatx from its release zip. The URL and checksum come from SHA256SUMS.txt for the
# published release. Replace the placeholder checksum before you pack the package.
$ErrorActionPreference = 'Stop'

$packageName = 'debloatx'
$url64 = 'https://github.com/bloforge/debloatx/releases/download/v0.1.0/debloatx-0.1.0-windows-x64.zip'
$checksum64 = 'REPLACE_WITH_SHA256_FROM_SHA256SUMS'
$toolsDir = Split-Path -Parent $MyInvocation.MyCommand.Definition

Install-ChocolateyZipPackage `
    -PackageName $packageName `
    -Url64bit $url64 `
    -UnzipLocation $toolsDir `
    -Checksum64 $checksum64 `
    -ChecksumType64 'sha256'
