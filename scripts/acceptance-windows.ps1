# Windows acceptance runner (evidence collection, not a qualification claim).
# Run on the disposable reference Windows 11 26H2 x64 build 26300.9974.
param(
    [string]$OutDir = "reports\v1\acceptance"
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$cv = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion"
$build = "$((Get-CimInstance Win32_OperatingSystem).BuildNumber).$($cv.UBR)"
$expected = "26300.9974"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$raw = Join-Path $OutDir "windows-acceptance-raw.json"

if ($build -ne $expected) {
    [ordered]@{
        status = "BLOCKED_WRONG_BUILD"
        expectedBuild = $expected
        observedBuild = $build
    } | ConvertTo-Json | Set-Content -Encoding UTF8 $raw
    throw "reference build mismatch: $build (expected $expected)"
}

$steps = [ordered]@{}
try {
    & bash scripts/check-all.sh
    $steps["checkAll"] = $LASTEXITCODE
    & bash scripts/check-release.sh
    $steps["checkRelease"] = $LASTEXITCODE
    & cargo build --release -p aak-export --bin aak-verify --no-default-features
    $steps["readerBuild"] = $LASTEXITCODE
    & .\scripts\verify-windows.ps1
    $steps["smoke"] = $LASTEXITCODE
} catch {
    $steps["error"] = $_.Exception.Message
}

$artifacts = @()
foreach ($path in @(
    "target\release\aak-verify.exe",
    "target\release\aak-tauri.exe",
    "target\release\bundle\msi",
    "target\release\bundle\nsis"
)) {
    if (Test-Path $path) {
        $item = Get-Item $path
        if ($item.PSIsContainer) {
            Get-ChildItem $path -File -Recurse | ForEach-Object {
                $artifacts += [ordered]@{
                    path = $_.FullName
                    sha256 = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
                }
            }
        } else {
            $artifacts += [ordered]@{
                path = $item.FullName
                sha256 = (Get-FileHash $item.FullName -Algorithm SHA256).Hash.ToLower()
            }
        }
    }
}

[ordered]@{
    status = "EVIDENCE_COLLECTED"
    qualification = "NOT_QUALIFIED"
    build = $build
    expectedBuild = $expected
    timestampUtc = (Get-Date).ToUniversalTime().ToString("o")
    steps = $steps
    artifacts = $artifacts
    next = "Run the GUI 3->8 flow, EC kit and produce inputs/acceptance/windows-26h2.json after review."
} | ConvertTo-Json -Depth 8 | Set-Content -Encoding UTF8 $raw

Write-Output "windows-acceptance-raw=$raw"
Write-Output "This is evidence collection, not an acceptance certificate."
