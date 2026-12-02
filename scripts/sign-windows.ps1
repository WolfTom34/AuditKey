# Signs and verifies the Windows release artifacts with Authenticode.
# Usage:
#   .\scripts\sign-windows.ps1 -Thumbprint <CERT_SHA1> [-TimestampUrl <URL>]
param(
    [Parameter(Mandatory = $true)][string]$Thumbprint,
    [string]$TimestampUrl = "http://timestamp.digicert.com"
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$binDir = "artifacts\release\bin"
$bundleDir = "artifacts\release\bundles"
if (-not (Test-Path $binDir)) {
    throw "missing $binDir; run build-release.ps1 first"
}

$files = @()
$files += Get-ChildItem $binDir -Filter *.exe -File
if (Test-Path $bundleDir) {
    $files += Get-ChildItem $bundleDir -Include *.msi, *.exe -File -Recurse
}
if ($files.Count -eq 0) {
    throw "no Windows artifact to sign"
}

foreach ($file in $files) {
    & signtool sign /sha1 $Thumbprint /fd SHA256 /tr $TimestampUrl /td SHA256 $file.FullName
    if ($LASTEXITCODE -ne 0) { throw "signtool sign failed: $($file.FullName)" }
    & signtool verify /pa $file.FullName
    if ($LASTEXITCODE -ne 0) { throw "signtool verify failed: $($file.FullName)" }
}

Write-Output "windows-signing=OK"
