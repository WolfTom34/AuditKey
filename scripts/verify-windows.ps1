# AAK G-08 — Windows 11 26H2 smoke runner.
# This is a smoke/evidence collector, not a qualification claim.
# Run from the repository root in an isolated lab with no Internet access.
$ErrorActionPreference = "Stop"

$repo = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $repo
$outDir = Join-Path $repo "reports\v1\acceptance"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$os = Get-CimInstance Win32_OperatingSystem
$cv = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion"
$fullBuild = "$($os.BuildNumber).$($cv.UBR)"
$expectedBuild = "26300.9974"
$buildExact = $fullBuild -eq $expectedBuild
$cs = Get-CimInstance Win32_ComputerSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1

$cargoVersion = (& cargo --version) 2>&1 | Out-String
$rustcVersion = (& rustc --version) 2>&1 | Out-String
$hostExit = 1
$adapterExit = 1
$readerExit = 1

try {
    & cargo test -p aak-collectors-real -- --nocapture
    $hostExit = $LASTEXITCODE
    & cargo test -p aak-adapters-sim -- --nocapture
    $adapterExit = $LASTEXITCODE
    & cargo build --release -p aak-export --bin aak-verify --no-default-features
    $readerExit = $LASTEXITCODE
} catch {
    $hostExit = 1
    $adapterExit = 1
    $readerExit = 1
}

$result = [ordered]@{
    campaign = "C-HOST-WINDOWS"
    status = if (-not $buildExact) { "BLOCKED_WRONG_BUILD" } elseif ($hostExit -eq 0 -and $adapterExit -eq 0 -and $readerExit -eq 0) { "SMOKE_PASS_TO_REVIEW" } else { "SMOKE_FAIL" }
    expected_build = $expectedBuild
    build_exact = $buildExact
    qualification = "NOT_QUALIFIED"
    timestamp_utc = (Get-Date).ToUniversalTime().ToString("o")
    os = [ordered]@{
        caption = $os.Caption
        version = $os.Version
        build = $fullBuild
    }
    hardware = [ordered]@{
        manufacturer = $cs.Manufacturer
        model = $cs.Model
        cpu = $cpu.Name
        logical_processors = $cs.NumberOfLogicalProcessors
        ram_bytes = [int64]$cs.TotalPhysicalMemory
    }
    toolchain = [ordered]@{
        cargo = $cargoVersion.Trim()
        rustc = $rustcVersion.Trim()
    }
    tests = [ordered]@{
        collectors_real_exit = $hostExit
        adapters_sim_exit = $adapterExit
        t1_1_reader_exit = $readerExit
    }
    evidence = "reports/v1/acceptance/windows-smoke.json"
    notes = "Smoke only. Exact build/model and campaign review are required for G-08 qualification."
}

$json = $result | ConvertTo-Json -Depth 6
$json | Set-Content -Encoding UTF8 (Join-Path $outDir "windows-smoke.json")
Write-Output $json
